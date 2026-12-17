# devkit_ieee80211

An IEEE 802.11 station on a soft MAC, a [`hal::wlan::Mac`](../devkit/README.md#hal):
a [wireless device](../devkit/docs/device.md) with Wi-Fi, and its network
interface, whatever the chip. It scans, joins open and WPA personal networks,
and carries Ethernet frames. The keys are those of
[`devkit_supplicant`](../supplicant/README.md); the frames' protection is done
here, in software.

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

The first operation spawns a thread, `wifi`, with the stack of the setting
`ieee80211.stack_size`, 8192 bytes by default: one task receives and handles frames, another sends what the
interface and the handshakes queue, 16 frames at most; `transmit` fails with
`Busy` while the queue is full, and `transmit_ready` follows. Starting,
stopping, scanning, joining with SAE and leaving run there too, and the
device's handle waits for them.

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
   RSNXE of H2E, and a WMM Information element (without U-APSD) when the AP
   has a WMM element; status 0 is needed, else `Other(status)`.
3. The 4-way handshake within 10 s, and the group key handshake with WPA:
   `AuthFailed` if it does not end, or if the AP leaves during it.

Then the radio reports `connected` and the interface is up. With a handshake,
that is 100 ms after our last EAPOL frame is sent, for the AP to install the
keys: it drops what is protected before that.

## Frames

Frames to the AP go with To DS and LLC/SNAP before the ethertype: as QoS Data
of best effort (TID 0) on a network joined with WMM, else as Data. They come
back from Data or QoS Data with From DS; A-MSDUs are dropped. Group frames that
the AP sends back from us are dropped. CCMP and TKIP protect them with the
pairwise key, with a PN or TSC that grows from 1; received ones are checked
with the pairwise key or the group key of their key ID, and dropped when their
PN does not grow, for each TID apart. Once a network has keys, unprotected
frames other than EAPOL are dropped. With WMM, the MAC contends with the AIFSN
and windows of best effort from the AP's WMM Parameter element.

With PMF, our Deauthentication frames and SA Query responses are protected with
CCMP; Deauthentication and Disassociation frames from the AP count only if they
are protected, or, to a group, if their BIP-CMAC-128 MMIE checks with the IGTK
and its IPN grows. The AP's SA Query requests are answered.

Data goes at the rates that both sides have, starting at the fastest up to
24 Mb/s: one step down when a frame is not acknowledged after 7 retries, one
step up after 20 acknowledged in a row. Management frames and EAPOL go at the
AP's slowest basic rate.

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

HT, VHT and HE (only legacy rates are offered, so there are no A-MPDUs or
A-MSDUs), access categories other than best effort, PS-Poll, U-APSD, TWT, access points, fragments, WEP, 5 GHz and 6 GHz, and roaming.

`devkit test devkit_ieee80211` runs on the host: beacons and their security,
the authentication and association frames, WMM and QoS frames, the TIM and
beacon timing, Data to Ethernet, the Michael
vectors of IEEE 802.11, TKIP both ways, and BIP.
