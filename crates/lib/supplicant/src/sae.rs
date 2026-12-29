/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * SAE (Simultaneous Authentication of Equals) with group 19, the station's side.
 */

use alloc::vec::Vec;

use devkit_crypto::ct::{self, Choice};
use devkit_crypto::hash::Sha256;
use devkit_crypto::kdf::Hkdf;
use devkit_crypto::mac::Hmac;
use devkit_crypto::p256::{self, FieldElement, Point, Scalar, y_squared};

use crate::Error;
use crate::prf::kdf_sha256;

const GROUP: u16 = 19;
const STATUS_SUCCESS: u16 = 0;
const STATUS_TOKEN_REQUIRED: u16 = 76;
const STATUS_HASH_TO_ELEMENT: u16 = 126;
const EID_EXTENSION: u8 = 255;
const EXT_REJECTED_GROUPS: u8 = 92;
const EXT_TOKEN_CONTAINER: u8 = 93;
const MIN_ITERATIONS: u8 = 40;

/// What to do after the AP's commit.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum SaeCommit {
    /// Send our confirm.
    Accepted,
    /// The AP wants an anti-clogging token (status 76): send `commit(Some(token))` again.
    Token(Vec<u8>),
    /// A reflection of our own commit: ignore the frame.
    Discard,
}

struct Keys {
    peer_scalar: Scalar,
    peer_element: [u8; 64],
    kck: [u8; 32],
    pmk: [u8; 32],
    pmkid: [u8; 16],
}

impl Drop for Keys {
    fn drop(&mut self) {
        ct::zeroize(&mut self.kck);
        ct::zeroize(&mut self.pmk);
    }
}

/// One SAE exchange with an AP.
pub struct Sae {
    h2e: bool,
    pwe: Point,
    rand: Scalar,
    scalar: Scalar,
    element: [u8; 64],
    keys: Option<Keys>,
    send_confirm: u16,
}

fn max_min(a: &[u8; 6], b: &[u8; 6]) -> [u8; 12] {
    let (max, min) = if a > b { (a, b) } else { (b, a) };
    let mut out = [0u8; 12];
    out[..6].copy_from_slice(max);
    out[6..].copy_from_slice(min);
    out
}

fn select_choice(a: Choice, b: Choice, choice: Choice) -> Choice {
    (a & !choice) | (b & choice)
}

fn hunting_and_pecking(password: &[u8], own: &[u8; 6], ap: &[u8; 6]) -> Option<Point> {
    let key = max_min(own, ap);
    let mut found = Choice::FALSE;
    let mut x = FieldElement::ZERO;
    let mut odd = Choice::FALSE;
    let mut counter = 1u8;
    // Past the first root, the loop goes on with the same work, so that its length does not
    // tell how soon one was found.
    loop {
        let mut mac = Hmac::<Sha256>::new(&key);
        mac.update(password);
        mac.update(&[counter]);
        let mut seed = mac.finalize();
        let mut value = [0u8; 32];
        kdf_sha256(&seed, b"SAE Hunting and Pecking", &[&p256::PRIME], &mut value);
        let candidate = FieldElement::from_bytes_reduced(&value);
        let ok = ct::less_be(&value, &p256::PRIME) & y_squared(&candidate).is_square() & !found;
        x = FieldElement::select(&x, &candidate, ok);
        odd = select_choice(odd, Choice::new(seed[31] & 1), ok);
        found = found | ok;
        ct::zeroize(&mut seed);
        ct::zeroize(&mut value);
        if counter >= MIN_ITERATIONS && found.reveal() {
            break;
        }
        if counter == 200 {
            return None;
        }
        counter += 1;
    }
    let y = y_squared(&x).sqrt();
    let y = FieldElement::select(&-y, &y, !(y.is_odd() ^ odd));
    Point::from_affine(x, y)
}

fn sswu(u: &FieldElement) -> Option<Point> {
    let (a, b) = (FieldElement::A, FieldElement::B);
    let z = -FieldElement::from_u32(10);
    let t1 = z * u.square();
    let m = t1.square() + t1;
    let x1a = b * (z * a).invert();
    let x1b = -b * a.invert() * (FieldElement::ONE + m.invert());
    let x1 = FieldElement::select(&x1b, &x1a, m.is_zero());
    let gx1 = y_squared(&x1);
    let x2 = t1 * x1;
    let gx2 = y_squared(&x2);
    let square = gx1.is_square();
    let x = FieldElement::select(&x2, &x1, square);
    let y = FieldElement::select(&gx2, &gx1, square).sqrt();
    let y = FieldElement::select(&-y, &y, !(u.is_odd() ^ y.is_odd()));
    Point::from_affine(x, y)
}

/// The password element's base PT of hash-to-element, of `password` (with a password
/// identifier appended, if there were one) and `ssid`.
fn derive_pt(ssid: &[u8], password: &[u8]) -> Option<Point> {
    let hkdf = Hkdf::<Sha256>::new(ssid, password);
    let mut value = [0u8; 48];
    let mut point = |label: &[u8]| {
        hkdf.expand(&[label], &mut value).ok()?;
        let p = sswu(&FieldElement::from_bytes_reduced(&value));
        ct::zeroize(&mut value);
        p
    };
    let p1 = point(b"SAE Hash to Element u1 P1")?;
    let p2 = point(b"SAE Hash to Element u2 P2")?;
    Some(p1 + p2)
}

fn pwe_from_pt(pt: &Point, own: &[u8; 6], ap: &[u8; 6]) -> Point {
    let val = Hkdf::<Sha256>::extract(&[0; 32], &max_min(own, ap));
    let mut n_minus_1 = p256::ORDER;
    n_minus_1[31] -= 1;
    let val = Scalar::from_bytes(&p256::reduce_be(&val, &n_minus_1)).unwrap() + Scalar::ONE;
    pt.mul(&val)
}

fn random_scalar(rng: &mut dyn FnMut(&mut [u8])) -> Scalar {
    loop {
        let mut bytes = [0u8; 32];
        rng(&mut bytes);
        let s = Scalar::from_bytes(&bytes);
        ct::zeroize(&mut bytes);
        if let Some(s) = s
            && !s.is_zero().reveal()
            && !s.ct_eq(&Scalar::ONE).reveal()
        {
            return s;
        }
    }
}

fn confirm_hash(
    kck: &[u8; 32],
    sc: &[u8],
    scalar1: &Scalar,
    element1: &[u8; 64],
    scalar2: &Scalar,
    element2: &[u8; 64],
) -> [u8; 32] {
    let mut mac = Hmac::<Sha256>::new(kck);
    mac.update(sc);
    mac.update(&scalar1.to_bytes());
    mac.update(element1);
    mac.update(&scalar2.to_bytes());
    mac.update(element2);
    mac.finalize()
}

fn token_container(body: &[u8]) -> Option<&[u8]> {
    let mut rest = body;
    while rest.len() >= 2 {
        let len = rest[1] as usize;
        let element = rest.get(..2 + len)?;
        if element[0] == EID_EXTENSION && len >= 1 && element[2] == EXT_TOKEN_CONTAINER {
            return Some(&element[3..]);
        }
        rest = &rest[2 + len..];
    }
    None
}

impl Sae {
    /// Derives the password element, which takes the most time, and our commit. `password`
    /// is the passphrase as configured; `ssid` is only used with `h2e`.
    pub fn new(
        password: &[u8],
        ssid: &[u8],
        own: [u8; 6],
        ap: [u8; 6],
        h2e: bool,
        rng: &mut dyn FnMut(&mut [u8]),
    ) -> Result<Self, Error> {
        let pwe = if h2e {
            if ssid.len() > 32 {
                return Err(Error::Invalid);
            }
            pwe_from_pt(&derive_pt(ssid, password).ok_or(Error::Sae)?, &own, &ap)
        } else {
            hunting_and_pecking(password, &own, &ap).ok_or(Error::Sae)?
        };
        loop {
            let rand = random_scalar(rng);
            let mask = random_scalar(rng);
            let sae = Self::from_secrets(h2e, pwe, rand, mask);
            if let Some(sae) = sae {
                return Ok(sae);
            }
        }
    }

    fn from_secrets(h2e: bool, pwe: Point, rand: Scalar, mut mask: Scalar) -> Option<Self> {
        let scalar = rand + mask;
        if scalar.is_zero().reveal() || scalar.ct_eq(&Scalar::ONE).reveal() {
            return None;
        }
        let element = (-pwe.mul(&mask)).to_bytes();
        mask.zeroize();
        Some(Self { h2e, pwe, rand, scalar, element: element?, keys: None, send_confirm: 0 })
    }

    /// The status code of our commit frames: 126 (SAE_HASH_TO_ELEMENT) with H2E, else 0.
    pub fn status(&self) -> u16 {
        if self.h2e { STATUS_HASH_TO_ELEMENT } else { STATUS_SUCCESS }
    }

    /// The body of the commit Authentication frame after the status code: group id, the
    /// token if any (before the scalar, or after the element in a token container element with
    /// H2E), scalar, element. The same scalar and element each time.
    pub fn commit(&mut self, token: Option<&[u8]>) -> Vec<u8> {
        let mut body = Vec::with_capacity(2 + 96 + token.map_or(0, |t| t.len() + 3));
        body.extend_from_slice(&GROUP.to_le_bytes());
        if let (false, Some(token)) = (self.h2e, token) {
            body.extend_from_slice(token);
        }
        body.extend_from_slice(&self.scalar.to_bytes());
        body.extend_from_slice(&self.element);
        if let (true, Some(token)) = (self.h2e, token) {
            let token = &token[..token.len().min(254)];
            body.extend_from_slice(&[EID_EXTENSION, 1 + token.len() as u8, EXT_TOKEN_CONTAINER]);
            body.extend_from_slice(token);
        }
        body
    }

    /// `status` is that of the AP's commit frame and `body` what follows it.
    pub fn receive_commit(&mut self, status: u16, body: &[u8]) -> Result<SaeCommit, Error> {
        if body.len() < 2 || u16::from_le_bytes([body[0], body[1]]) != GROUP {
            return Err(Error::Sae);
        }
        if status == STATUS_TOKEN_REQUIRED {
            let token = if self.h2e { token_container(&body[2..]).ok_or(Error::Sae)? } else { &body[2..] };
            return Ok(SaeCommit::Token(token.to_vec()));
        }
        if status != self.status() {
            return Err(Error::Sae);
        }
        let mut pos = 2;
        let extra = body.len() - 2;
        if !self.h2e && extra >= 96 + 32 {
            pos += extra - 96;
        }
        let fields = body.get(pos..pos + 96).ok_or(Error::Sae)?;
        let peer_scalar = Scalar::from_bytes(fields[..32].try_into().unwrap()).ok_or(Error::Sae)?;
        if peer_scalar.is_zero().reveal() || peer_scalar.ct_eq(&Scalar::ONE).reveal() {
            return Err(Error::Sae);
        }
        let peer_element: [u8; 64] = fields[32..].try_into().unwrap();
        let peer_point = Point::from_bytes(&peer_element).ok_or(Error::Sae)?;
        if peer_scalar.ct_eq(&self.scalar).reveal() && peer_element == self.element {
            return Ok(SaeCommit::Discard);
        }
        let rejected = if self.h2e { rejected_groups(&body[pos + 96..]) } else { None };

        let k = (self.pwe.mul(&peer_scalar) + peer_point).mul(&self.rand);
        let mut k = k.to_bytes().ok_or(Error::Sae)?;
        let mut keyseed = Hmac::<Sha256>::mac(rejected.unwrap_or(&[0; 32]), &k[..32]);
        ct::zeroize(&mut k);
        let context = (self.scalar + peer_scalar).to_bytes();
        let mut out = [0u8; 64];
        kdf_sha256(&keyseed, b"SAE KCK and PMK", &[&context], &mut out);
        ct::zeroize(&mut keyseed);
        let mut keys = Keys { peer_scalar, peer_element, kck: [0; 32], pmk: [0; 32], pmkid: [0; 16] };
        keys.kck.copy_from_slice(&out[..32]);
        keys.pmk.copy_from_slice(&out[32..]);
        keys.pmkid.copy_from_slice(&context[..16]);
        ct::zeroize(&mut out);
        self.keys = Some(keys);
        Ok(SaeCommit::Accepted)
    }

    /// The body of our confirm frame after the status code: send-confirm, confirm. Only after
    /// `receive_commit` accepted; panics otherwise.
    pub fn confirm(&mut self) -> Vec<u8> {
        let keys = self.keys.as_ref().expect("an accepted commit");
        self.send_confirm = self.send_confirm.saturating_add(1);
        let sc = self.send_confirm.to_le_bytes();
        let hash = confirm_hash(&keys.kck, &sc, &self.scalar, &self.element, &keys.peer_scalar, &keys.peer_element);
        let mut body = Vec::with_capacity(34);
        body.extend_from_slice(&sc);
        body.extend_from_slice(&hash);
        body
    }

    /// Once the AP's confirm checks, the PMK and PMKID.
    pub fn receive_confirm(&mut self, body: &[u8]) -> Result<([u8; 32], [u8; 16]), Error> {
        let keys = self.keys.as_ref().ok_or(Error::Sae)?;
        if body.len() < 34 {
            return Err(Error::Sae);
        }
        let verifier =
            confirm_hash(&keys.kck, &body[..2], &keys.peer_scalar, &keys.peer_element, &self.scalar, &self.element);
        if !ct::eq(&verifier, &body[2..34]) {
            return Err(Error::Sae);
        }
        Ok((keys.pmk, keys.pmkid))
    }
}

fn rejected_groups(mut rest: &[u8]) -> Option<&[u8]> {
    while rest.len() >= 3 {
        let len = rest[1] as usize;
        let element = rest.get(..2 + len)?;
        if element[0] == EID_EXTENSION && len >= 3 && element[2] == EXT_REJECTED_GROUPS {
            return Some(&element[3..]);
        }
        rest = &rest[2 + len..];
    }
    None
}

impl Drop for Sae {
    fn drop(&mut self) {
        self.rand.zeroize();
    }
}

#[cfg(test)]
pub(crate) mod testing {
    use super::*;

    pub(crate) fn with_secrets(password: &[u8], own: [u8; 6], ap: [u8; 6], rand: &[u8; 32], mask: &[u8; 32]) -> Sae {
        let pwe = hunting_and_pecking(password, &own, &ap).unwrap();
        Sae::from_secrets(false, pwe, Scalar::from_bytes(rand).unwrap(), Scalar::from_bytes(mask).unwrap()).unwrap()
    }

    pub(crate) fn kck(sae: &Sae) -> [u8; 32] {
        sae.keys.as_ref().unwrap().kck
    }

    pub(crate) fn pmk(sae: &Sae) -> ([u8; 32], [u8; 16]) {
        let keys = sae.keys.as_ref().unwrap();
        (keys.pmk, keys.pmkid)
    }

    pub(crate) fn h2e_pwe(ssid: &[u8], password: &[u8], own: [u8; 6], ap: [u8; 6]) -> [u8; 64] {
        pwe_from_pt(&derive_pt(ssid, password).unwrap(), &own, &ap).to_bytes().unwrap()
    }
}
