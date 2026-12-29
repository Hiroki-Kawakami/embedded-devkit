# devkit_supplicant

The station's side of the key management of WPA personal, for Wi-Fi drivers
whatever the chip: which ciphers and AKM to use with an AP, SAE, the 4-way and
group key handshakes, and CCMP of whole frames in software. It does no I/O: the
driver gives it what it receives and does what it returns. Randomness comes from
the caller, as `&mut dyn FnMut(&mut [u8])`. The crypto is that of
[`devkit_crypto`](../crypto/README.md).

```rust
use devkit_supplicant::{Action, Akm, Handshake, Sae, SaeCommit, psk, select};

let network = select(rsne, wpa_ie, rsnxe)?;
// The association request carries network.ie(), and network.rsnxe() if Some.
let pmk = if network.akm == Akm::Sae {
    let mut sae = Sae::new(password, ssid, own, bssid, network.h2e, &mut rng)?;
    send_auth(1, sae.status(), &sae.commit(None));
    // On the AP's commit:
    match sae.receive_commit(status, body)? {
        SaeCommit::Accepted => send_auth(2, 0, &sae.confirm()),
        SaeCommit::Token(token) => send_auth(1, sae.status(), &sae.commit(Some(&token))),
        SaeCommit::Discard => {}
    }
    // On the AP's confirm:
    sae.receive_confirm(body)?.0
} else {
    psk(password, ssid)?
};
let mut handshake = Handshake::new(network, &pmk, own, bssid, &network.ie(), ap_ie).with_ap_rsnxe(rsnxe);
// On each EAPOL frame from the AP:
for action in handshake.receive(eapol, &mut rng)? {
    match action {
        Action::Send(pdu) => send_eapol(&pdu),
        Action::InstallPairwise { cipher, key } => install_ptk(cipher, &key),
        Action::InstallGroup { cipher, index, key, rsc, tx } => install_gtk(cipher, index, &key, rsc),
        Action::InstallIgtk { index, key, ipn } => install_igtk(index, &key, ipn),
        Action::Complete => connected(),
    }
}
```

## Selecting

`select` takes the AP's RSN element, WPA vendor element and RSNXE from its
beacon or probe response, each whole, with id and length. It prefers RSN to WPA,
SAE to PSK-SHA256 to PSK, and CCMP to TKIP for the pairwise cipher; the group
cipher is the AP's, CCMP or TKIP. If the RSN element offers nothing usable, the
WPA element is tried. It fails with `Unsupported` when nothing fits, such as
an AP with only 802.1X or GCMP.

PMF, with BIP-CMAC-128, is used whenever the AP is capable of it and the pairwise
cipher is CCMP: `mgmt_group` is `Some` and our element says capable.
`pmf_required` is set when the AP requires PMF, or offers SAE and no PSK. SAE is
only chosen with PMF. An AP that requires PMF with TKIP, or with another group
management cipher, is `Unsupported`. `h2e` is set for SAE when the AP's RSNXE has
the hash-to-element bit.

`parse` reads an RSN element or WPA element, whole, into an `Offer`: the
protocol, the group cipher, the pairwise ciphers and AKMs, the capabilities and
the group management cipher, each suite by its type, or `None` for one of
another OUI; fields past the end of the element take the defaults of the
standard. It is for drivers whose chip chooses the suites itself and asks for
what an AP offers.

`Network::ie` is our RSN element, or WPA element, whole, with one suite of each
kind and the capabilities. `Network::rsnxe` is our RSNXE when `h2e`. Both go
into the association request: message 2 carries them too, and an AP checks that
they are the same.

## SAE

`Sae` is group 19 only, with hunting and pecking, or hash-to-element when `h2e`.
`Sae::new` derives the password element and our commit, which takes most of the
time: 40 rounds of hunting and pecking and one scalar multiplication, or two maps
to the curve and two scalar multiplications with H2E; `receive_commit` does two
more. All of it takes the same time whatever the password, but for one in about
2^40 that needs more rounds. The frames
are Authentication frames with algorithm 3; the bodies are what follows the
status code:

| | sequence | status | body |
|---|---|---|---|
| our commit | 1 | `status()`: 126 with H2E, else 0 | `commit(token)`: group 19, the token if any, scalar, element |
| our confirm | 2 | 0 | `confirm()`: send-confirm, confirm |

Without H2E, a token goes before the scalar; with H2E, after the element in an
anti-clogging token container element. `commit` returns the same scalar and
element each time.

`receive_commit` takes the status and body of the AP's commit. Status 76 returns
`Token`, for the commit to be sent again with it. Status 0, or 126 with H2E, is
checked: a scalar that is not between 1 and the order, an element that is not on
the curve, another group or another status fail with `Sae`. A commit equal to
ours is a reflection: `Discard`, and the frame is ignored. `Accepted` derives the
keys; `confirm` is only valid after it, and panics before. `receive_confirm`
returns the PMK and the PMKID once the AP's confirm checks, and `Sae` otherwise.
Timers, retransmissions and a new `Sae` after a failure are the driver's.

## The handshakes

`Handshake::new` takes the network, the PMK, our address and the AP's, our
element as it went into the association request, and the AP's element of the
same protocol from its beacon or probe response, or an empty slice when the
driver does not have it, and then message 3 is not compared with it. `with_ap_rsnxe` adds the AP's
RSNXE, or `None` if it had none; message 3 must then match it, else its RSNXE is
not checked.

`receive` takes an EAPOL frame as received: the 802.1X PDU, from the version on;
bytes past its length are ignored. On error, there is nothing to send or
install, and the frame is dropped:

| error | |
|---|---|
| `Mic` | the MIC does not check |
| `Replay` | the replay counter is not above that of the last frame whose MIC checked |
| `Mismatch` | the element in message 3 is not the AP's from its beacon or probe response |
| `Unexpected` | message 3 without message 1, or with another ANonce; a group message before a PTK |
| `Invalid` | malformed, of another descriptor version or type, or a request |

The actions are in the order they are to be done:

| message | actions |
|---|---|
| 1 of 4 | `Send(message 2)` |
| 3 of 4 | `Send(message 4)`, `InstallPairwise`, then with RSN `InstallGroup`, `InstallIgtk` with PMF, and `Complete` the first time |
| 1 of 2 | `Send(message 2)`, `InstallGroup`, `InstallIgtk` with PMF, and `Complete` the first time (WPA) |

`InstallPairwise` comes after the `Send` of message 4 so that message 4 is queued
before the PTK is installed, and goes out unencrypted. A message 3 sent again
with the same ANonce gets message 4 again, but the PTK is not installed again, and
neither is a GTK or IGTK that is already installed. Message 1 after the handshake
starts a rekey of the PTK with a new SNonce; message 1 sent again during a
handshake keeps the SNonce. With WPA, the GTK comes in the group key handshake
that follows the 4-way handshake, and `Complete` with it.

`in_progress` is true from message 1 to message 3; `is_complete` once the PTK and
a GTK are installed. During a rekey, frames to the AP are still encrypted with
the old PTK until `InstallPairwise`.

The descriptor version follows the AKM and the pairwise cipher: 1 (HMAC-MD5 and
RC4) for PSK with TKIP, 2 (HMAC-SHA1 and AES key wrap) for PSK with CCMP, 3
(AES-CMAC and key wrap) for PSK-SHA256, and 0 (AES-CMAC and key wrap) for SAE.
The PTK comes from PRF-SHA1 for PSK, and from KDF-SHA256 for PSK-SHA256 and SAE.

## Keys

| | key |
|---|---|
| `InstallPairwise` | the TK of the PTK: 16 bytes for CCMP; 32 for TKIP: the TK, then the Michael key of frames from the AP (the receive key), then the one of frames to it |
| `InstallGroup` | the GTK as received, in the same layout for TKIP; `index` its key ID; `rsc` the key RSC field, little-endian as on the air; `tx` as the AP set it, which a station ignores |
| `InstallIgtk` | the IGTK of BIP-CMAC-128; `index` 4 or 5; `ipn` little-endian as in the KDE |

After a Michael MIC failure of TKIP, `michael_mic_failure(unicast)` returns the
EAPOL-Key request to send. The countermeasures, a disassociation and 60 seconds
without TKIP after a second failure within 60 seconds, are the driver's.

## CCMP

`ccmp::encrypt(tk, frame, header_len, pn, key_id)` protects a whole MPDU of
`header_len` bytes of header and plaintext: it sets the Protected bit, inserts
the CCMP header and appends the 8-byte MIC. The nonce and AAD come from the
header as IEEE 802.11 specifies: A2, the PN and the TID or the management flag;
the masked frame control, A1 to A3, the fragment number, A4 and the TID of QoS
data. The header must be at least as long as its frame control asks for, or it
panics. `pn` is 6 bytes, PN5 first. `ccmp::decrypt(tk, frame, header_len)`
returns the frame without the CCMP header and MIC, with the Protected bit
cleared, or `None` if the MIC does not check; `ccmp::pn` reads the PN of a
protected frame, for the caller's replay check.

## Not supported

Enterprise (802.1X) AKMs, FT, OWE, FILS, PMKSA caching, SAE groups other than 19,
SAE-PK, SAE password identifiers, GCMP, CCMP-256, BIP other than CMAC-128, and
WEP. The PTK and GTK rekeys of the AP are followed; the station does not ask for
them, except for the Michael MIC failure report.

`devkit test devkit_supplicant` runs on the host: the passphrase and PRF vectors
of IEEE 802.11, the SAE vectors of IEEE 802.11 annex J for hunting and pecking
and hash-to-element, the CCMP vector, SAE between two `Sae`, and each descriptor
version through the 4-way and group key handshakes with an authenticator of the
tests.
