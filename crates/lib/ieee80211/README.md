# devkit_ieee80211

An IEEE 802.11 station on a soft MAC, a [`hal::wlan::Mac`](../../devkit/README.md#hal):
a [wireless device](../../devkit/docs/device.md) with Wi-Fi, and its network
interface, whatever the chip. It scans, joins open and WPA personal networks,
and carries Ethernet frames. The keys are those of
[`devkit_supplicant`](../supplicant/README.md); the frames are protected by
the MAC for the ciphers of its `capabilities`, else here, in software.

```rust
use devkit::device::netif::Netif;
use devkit::device::wireless::Wireless;
use devkit_ieee80211::Radio;

let radio = Radio::new(mac, fill_random);
let station = Netif::register(radio.station());
Wireless::register(radio.with_station(station.id()));
```

`Radio::new` takes the soft MAC and a function that fills a buffer with random
bytes, for the nonces and SAE. A board registers the station's interface first,
then the radio with its id.

## Threads

The first operation spawns a thread, `wifi`, whose
[stack, priority and core](../../../docs/configuration.md#threads) are the setting
`ieee80211.thread`, by default 8192 bytes and priority 5. One task receives and
handles frames, another sends what the interface and the handshakes queue, 16
frames at most; `transmit` fails with `Busy` while the queue is full, and
`transmit_ready` follows. Starting, stopping, scanning, joining with SAE and
leaving run there too, and the device's handle waits for them.

## Countries

The rules of a country are its channels and its most EIRP, as ESP-IDF v6.1
has them; `set_country` fails with `InvalidArgument` for a code without rules.
With `Country::AUTO`, they are those of the Country element of the network
joined or being joined, else channels 1 to 11 at 20 dBm. The most EIRP goes
to the MAC's `set_max_power` at each scan and connection.

## Scanning

Each channel from 1 to 13 in turn: on those of the rules, a probe request with
the wildcard SSID at 1 Mb/s, then 120 ms of beacons and probe responses. The
others are only listened to with `Country::AUTO`, and skipped with a country
set. Networks on them are joined only if their Country element allows it. A record has the SSID, the
BSSID, the channel of the DS element, the strongest RSSI seen, and the security
of the RSN and WPA elements:

| | |
|---|---|
| `Wpa3Personal` | the RSN element offers SAE |
| `Wpa2Personal` | the RSN element offers PSK, or PSK-SHA256 |
| `Enterprise` | the RSN or WPA element offers only 802.1X |
| `WpaPersonal` | only a WPA element, with PSK |
| `Wep`, `Open` | no element, with or without the Privacy bit |

Hidden networks are left out. While joined, a scan goes back to the network's
channel afterwards.

## Joining

`connect` scans with probe requests for the SSID, so hidden networks are found
too, and picks the strongest that matches the BSSID and channel if given:
`NotFound` otherwise. A network with an RSN or WPA element needs a password,
and gets `AuthFailed` without one; one with neither is joined as open whatever
the password. `devkit_supplicant::select` chooses the protocol, AKM and ciphers,
and `Unsupported` comes back if nothing fits.

1. Authentication: open system, or SAE, each frame sent up to 3 times and
   answered within 500 ms. An anti-clogging token is sent back with the commit.
2. Association: the SSID, the 12 legacy rates, our RSN or WPA element, the
   RSNXE of H2E, an HT Capabilities element when both the MAC and the AP have
   HT and the pairwise cipher is not TKIP, and a WMM Information element
   (without U-APSD) when the AP has a WMM element; status 0 is needed, else
   `Other(status)`. With status 30, the AP still holds an association of
   ours with PMF and checks it first: the request goes again after the
   Association Comeback Time, 2 s at most. Protected Deauthentication and
   Disassociation frames meanwhile end that old association and are ignored.
3. The 4-way handshake within 10 s, and the group key handshake with WPA:
   `AuthFailed` if it does not end, or if the AP leaves during it.

Then the radio reports `connected` and the interface is up. With a handshake,
that is 100 ms after our last EAPOL frame is sent, for the AP to install the
keys: it drops what is protected before that.

## Frames

Frames to the AP go with To DS and LLC/SNAP before the ethertype: as QoS Data
of best effort (TID 0) on a network joined with WMM, with sequence numbers of
their own, else as Data. Sequence numbers and PNs are given as frames leave the
queue, so that frames dropped from a full one leave no gap, which the AP's
reordering would wait for. They come back from Data or QoS Data with From DS,
and the MSDUs of an A-MSDU each as a frame. Group frames that the AP sends
back from us are dropped. CCMP and TKIP protect them with the pairwise key,
with a PN or TSC that grows from 1; received ones are checked with the
pairwise key or the group key of their key ID, and dropped when their PN does
not grow, for each TID apart, for data without QoS, and for management frames.
Once a network has keys, unprotected frames other than EAPOL are dropped. With
WMM, the MAC contends with the AIFSN and windows of best effort from the AP's
WMM Parameter element.

The pairwise key and each group key go to the MAC with `add_key` when it has
their cipher, and come out of it when the link ends, after our
Deauthentication. Then our frames carry the cipher's header with the PN and
space for the MIC, for the MAC to encrypt, and what the MAC decrypted is only
stripped of the header and checked for replays; what it did not decrypt, such
as frames of a group key it does not have yet, is decrypted here. The keys
stay here as well, as do BIP and the ciphers that the MAC lacks.

With PMF, our Deauthentication frames and SA Query responses are protected with
CCMP; Deauthentication and Disassociation frames from the AP count only if they
are protected, or, to a group, if their BIP-CMAC-128 MMIE checks with the IGTK
and its IPN grows. The AP's SA Query requests are answered.

Data goes at the rates that both sides have: with HT, MCS 0 to 7 of those the
AP receives, starting at MCS 3, with a short guard interval only at MCS 7 and
only if both sides have it at the channel's width; without HT, the legacy
rates, starting at the fastest up to 24 Mb/s. A frame goes twice at the rate,
twice one step lower, then four times at the slowest common OFDM rate (else
the slowest basic one). The rate goes one step down when a frame is not
acknowledged, or when less than half of an A-MPDU is, and one step up after
20 frames acknowledged since. Management frames and EAPOL go at the AP's
slowest basic rate, 8 times.

## HT

With HT, the channel is 20 MHz unless `set_bandwidth` asked for 40 MHz, the
MAC can, the AP's HT Operation element allows a secondary channel, and the
rules hold both channels (above: up to 4 channels below the last; below:
from channel 5). Our HT Capabilities then offer 40 MHz, and the width follows
the AP's beacons while joined.

Block Ack, for QoS Data:

- **As recipient**, for an AP's ADDBA Request on any TID, while the MAC has
  room for it (`rx_block_acks`): buffer size 6 at most, immediate, without
  A-MSDUs, no timeout; status 37 otherwise. The MAC answers the A-MPDUs; the
  station passes the frames on in order of their sequence numbers, holding up
  to the buffer size, gives up a gap after 300 ms, moves on at a Block Ack
  Request, and checks the PN once a frame is in order. Until the first frame
  of an A-MPDU, an older one starts the window again. A DELBA from the AP, or
  an ADDBA Response that is not acknowledged, ends it.
- **As originator**, of TID 0: an ADDBA Request (buffer size 64, immediate,
  no timeout) goes before the first data, again 1 s after for the first 3
  tries, then every 10 s; a decline stops it until the next connection, a
  DELBA starts it over. Under it, data goes in A-MPDUs of what waits, within
  the agreed buffer size from the oldest and the AP's Maximum A-MPDU Length,
  64 frames waiting at most. What a Block Ack does not acknowledge goes again
  with the Retry bit, up to 8 times, after which a Block Ack Request moves
  the AP on; one also goes when no Block Ack comes.

With 40 MHz, the station takes part in 20/40 BSS coexistence: our Extended
Capabilities say so, and every BSS Width Trigger Scan Interval of the AP's
OBSS Scan Parameters, 120 s without them, it tells the AP that it dozes and
scans all channels; data waits meanwhile. If networks without HT, or one that
forbids 40 MHz, were found, a 20/40 BSS Coexistence Management frame reports
their channels (operating class 81) and asks for 20 MHz.

## HE

With HT at 20 MHz, an AP with HE Capabilities and HE Operation, and a MAC with
HE, the association request carries the MAC's HE Capabilities with HE-MCS up to
its highest; at 40 MHz, HT goes before HE. Once associated, `set_he` gives the
MAC the AID, the BSS Color, the Default PE Duration, the packet extension that
the AP's HE Capabilities ask for (16 µs with PPE thresholds) and whether ER SU
is allowed, and again whenever the HE Operation of the beacons changes. Data
then goes at HE-MCS 0 up to the highest of both sides, with a 0.8 µs guard
interval and 2x HE-LTF, starting at MCS 3, as A-MPDUs once Block Ack runs and
as single MPDUs before; the rest goes as without HE.

## Roaming

With `set_roaming`, the station moves to another AP of the network it joined:
one with the same SSID, whose security `select` takes, and SAE where the
network joined had it. Every second it averages the RSSI of the AP's beacons;
`backoff` after it joined or last tried, it looks for an AP when the RSSI falls
below the threshold, which starts at `low_rssi`, goes `rssi_offset` lower after
each look and back once the RSSI is above `low_rssi` again, for any stronger
one; or below `scan_below`, every `scan_interval`, for one `better_by` dB
stronger. It looks with the AP's neighbors when it can, as below, else on all
channels, telling the AP that it dozes as for coexistence, and takes the
strongest.

With an AP whose Extended Capabilities have BSS Transition, it first sends a
BSS Transition Management Query (reason 16, low RSSI, or 6, a better AP) with up to 5 of the
APs found, strongest first, and leaves the move to the AP's request; after
`assisted_retries` more tries, the next one goes by itself, if `legacy`.

To move, it authenticates with the new AP, sends a Reassociation Request with
the address of the AP that it leaves, and does the 4-way handshake again; the
PMK of a passphrase is derived once per network. The interface stays up and
reports `reconnected`, and the radio reports `connected` with the new BSSID.
If the new AP does not take it, it reassociates with the old one, which is
`reconnected` too, else reports `Lost`.

While roaming is set at association, the station offers these to any AP:

- **Radio measurements (802.11k).** RRM Enabled Capabilities with neighbor
  reports and beacon reports of each mode. From an AP whose RRM Enabled
  Capabilities have neighbor reports, before it looks, and every
  `neighbor_reports` if set, it asks for a Neighbor Report, and looks on the
  channels of the neighbors and its own, if any come within 500 ms. A Beacon
  Request of 2.4 GHz is answered with a Beacon Report of each AP found on the
  channel, all of them (channel 0), or those of its AP Channel Reports
  (channel 255), that matches its BSSID and SSID: a scan of 120 ms per
  channel, passive or active, or the last scan for the table mode. The frame
  body goes with the reporting detail asked for, 2 by default, cut at a whole
  element within 224 bytes. Other measurements are answered as incapable.
- **BSS transition management (802.11v).** Extended Capabilities with BSS
  Transition. A BSS Transition Management Request is accepted for the first
  of its candidates, by preference, that a scan of their channels finds
  joinable; without candidates and with Disassociation Imminent, for the
  strongest AP found on all channels. Otherwise it is answered with status 7,
  no suitable candidate, or 1, rejected, while roaming is not set.

## Power save

The radio sleeps while the station is started and not joined, except while it
scans or joins. Joined, `PowerSave::None` keeps it awake. With `Min` it sleeps
between DTIM beacons, and with `Max` it wakes for the first DTIM beacon at
least 3 beacon intervals after the last one. The station
wakes 1 ms before the beacon's time, which comes from the timestamp and
interval of the AP's previous beacon. It sleeps again once the beacon is in,
or after 30 ms without one. When it comes to doze while a beacon that it
wakes for may be on the air, it stays awake for that beacon and the group
frames after it.

After 100 ms without a frame sent or received, a Null frame (QoS Null with
WMM) with the Power Management bit tells the AP that the station dozes, and it
buffers what comes for it. When a beacon's TIM has the station's AID, a Null
frame without the bit fetches the buffered frames. When a DTIM beacon
announces group frames, the station stays awake for them: 15 ms after the
beacon and after each that has More Data, and 5 ms after one without it.
Sending wakes the radio.

With WMM, our frames go without the bit: the AP takes the station as awake
until 100 ms after the last frame. Without WMM, a station that dozes sends
with the bit and keeps dozing, and listens to every beacon for 300 ms after,
for what answers it.

A Null frame goes as a keep-alive every 10 s. In power save it goes with the
bit, at the first moment the station dozes, whatever data goes meanwhile, and
the station stays awake 5 ms after it for the AP's answer: some APs check on a
station in power save only right after such a frame, and disassociate one
that they could not check. Without power save, it goes without the bit, 10 s
after the last data that the AP acknowledged.

## Leaving

`disconnect` and `stop` send a Deauthentication, reason 3. Without a beacon
from the AP for 10 s, the radio reports `Lost`; a Deauthentication or
Disassociation from it reports `Other` with its reason. RSSI is that of the
latest beacon.

## Not supported

VHT, UL OFDMA, BSS Color collisions, sending A-MSDUs, HT or HE with more than
one spatial stream, STBC to send, LDPC, Greenfield, Notify Channel Width and SM Power Save frames, access
categories other than best effort, PS-Poll, U-APSD, TWT, access points,
fragments, WEP, 5 GHz and 6 GHz, fast BSS transition (802.11r), PMKSA
caching, and avoiding APs that failed to take the station.

`devkit test devkit_ieee80211` runs on the host: beacons and their security,
the authentication, association and reassociation frames, WMM and QoS frames,
the HT and HE elements, Block Ack and 20/40 frames, the frames of radio
measurements and BSS transitions, A-MSDUs, the reordering of Block Ack,
the TIM and beacon timing, Data to Ethernet, the Michael vectors of IEEE
802.11, TKIP both ways, and BIP.
