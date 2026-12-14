/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 *
 * The curve P-256 (y² = x³ − 3x + b), in constant time over 32-bit limbs.
 */

use core::ops::{Add, Mul, Neg, Sub};

use crate::ct::{self, Choice};

type Limbs = [u32; 8];

const fn from_be(b: &[u8; 32]) -> Limbs {
    let mut out = [0u32; 8];
    let mut i = 0;
    while i < 8 {
        let k = 28 - 4 * i;
        out[i] = u32::from_be_bytes([b[k], b[k + 1], b[k + 2], b[k + 3]]);
        i += 1;
    }
    out
}

fn to_be(l: &Limbs) -> [u8; 32] {
    let mut out = [0u8; 32];
    for (i, w) in l.iter().enumerate() {
        out[28 - 4 * i..32 - 4 * i].copy_from_slice(&w.to_be_bytes());
    }
    out
}

const fn hex(s: &str) -> Limbs {
    let s = s.as_bytes();
    let mut b = [0u8; 32];
    let mut i = 0;
    while i < 64 {
        let c = s[i];
        let v = if c <= b'9' { c - b'0' } else { c - b'a' + 10 };
        b[i / 2] |= v << (4 * (1 - i % 2));
        i += 1;
    }
    from_be(&b)
}

const fn add_raw(a: &Limbs, b: &Limbs) -> (Limbs, u32) {
    let mut out = [0u32; 8];
    let mut carry = 0u64;
    let mut i = 0;
    while i < 8 {
        let s = a[i] as u64 + b[i] as u64 + carry;
        out[i] = s as u32;
        carry = s >> 32;
        i += 1;
    }
    (out, carry as u32)
}

const fn sub_raw(a: &Limbs, b: &Limbs) -> (Limbs, u32) {
    let mut out = [0u32; 8];
    let mut borrow = 0u64;
    let mut i = 0;
    while i < 8 {
        let d = (a[i] as u64).wrapping_sub(b[i] as u64 + borrow);
        out[i] = d as u32;
        borrow = d >> 63;
        i += 1;
    }
    (out, borrow as u32)
}

// The optimizer must not see that the mask is 0 or all ones, or it may branch on it
// where the CPU has no conditional move.
const fn mask(bit: u32) -> u32 {
    core::hint::black_box(bit & 1).wrapping_neg()
}

/// `b` where `mask` is all ones, else `a`.
const fn select(mask: u32, a: &Limbs, b: &Limbs) -> Limbs {
    let mut out = [0u32; 8];
    let mut i = 0;
    while i < 8 {
        out[i] = a[i] ^ (mask & (a[i] ^ b[i]));
        i += 1;
    }
    out
}

const fn shr(a: &Limbs, n: u32) -> Limbs {
    let mut out = [0u32; 8];
    let mut i = 0;
    while i < 8 {
        out[i] = a[i] >> n;
        if i < 7 {
            out[i] |= a[i + 1] << (32 - n);
        }
        i += 1;
    }
    out
}

const fn small(v: u32) -> Limbs {
    let mut out = [0u32; 8];
    out[0] = v;
    out
}

fn is_zero(a: &Limbs) -> Choice {
    let mut acc = 0u32;
    for w in a {
        acc |= w;
    }
    Choice::new(((acc | acc.wrapping_neg()) >> 31 ^ 1) as u8)
}

fn limbs_eq(a: &Limbs, b: &Limbs) -> Choice {
    let mut d = [0u32; 8];
    for i in 0..8 {
        d[i] = a[i] ^ b[i];
    }
    is_zero(&d)
}

/// Arithmetic modulo an odd `m` above 2^255, on values in Montgomery form
/// (times 2^256) unless a function says otherwise.
struct Modulus {
    m: Limbs,
    inv: u32,
    one: Limbs,
    r2: Limbs,
}

impl Modulus {
    const fn new(m: Limbs) -> Self {
        let mut inv: u32 = 1;
        let mut i = 0;
        while i < 5 {
            inv = inv.wrapping_mul(2u32.wrapping_sub(m[0].wrapping_mul(inv)));
            i += 1;
        }
        let one = sub_raw(&[0; 8], &m).0;
        let mut this = Self { m, inv: inv.wrapping_neg(), one, r2: one };
        let mut i = 0;
        while i < 256 {
            this.r2 = this.add(&this.r2, &this.r2);
            i += 1;
        }
        this
    }

    const fn add(&self, a: &Limbs, b: &Limbs) -> Limbs {
        let (s, carry) = add_raw(a, b);
        let (d, borrow) = sub_raw(&s, &self.m);
        select(mask(carry | (borrow ^ 1)), &s, &d)
    }

    const fn sub(&self, a: &Limbs, b: &Limbs) -> Limbs {
        let (d, borrow) = sub_raw(a, b);
        let (s, _) = add_raw(&d, &self.m);
        select(mask(borrow), &d, &s)
    }

    /// `a · b / 2^256`, so plain times Montgomery gives plain.
    const fn mul(&self, a: &Limbs, b: &Limbs) -> Limbs {
        let m = &self.m;
        let mut t = [0u32; 8];
        let mut hi = 0u32;
        let mut i = 0;
        while i < 8 {
            let bi = b[i] as u64;
            let mut c = 0u64;
            let mut j = 0;
            while j < 8 {
                let s = t[j] as u64 + a[j] as u64 * bi + c;
                t[j] = s as u32;
                c = s >> 32;
                j += 1;
            }
            let s = hi as u64 + c;
            let (top, top2) = (s as u32, (s >> 32) as u32);
            let q = t[0].wrapping_mul(self.inv) as u64;
            let mut c = (t[0] as u64 + q * m[0] as u64) >> 32;
            let mut j = 1;
            while j < 8 {
                let s = t[j] as u64 + q * m[j] as u64 + c;
                t[j - 1] = s as u32;
                c = s >> 32;
                j += 1;
            }
            let s = top as u64 + c;
            t[7] = s as u32;
            hi = top2 + (s >> 32) as u32;
            i += 1;
        }
        let (d, borrow) = sub_raw(&t, m);
        select(mask(hi | (borrow ^ 1)), &t, &d)
    }

    /// From plain, which must be below `m`.
    const fn to_mont(&self, a: &Limbs) -> Limbs {
        self.mul(a, &self.r2)
    }

    const fn to_plain(&self, a: &Limbs) -> Limbs {
        self.mul(a, &small(1))
    }

    /// `e` is public: the time depends on it.
    fn pow(&self, a: &Limbs, e: &Limbs) -> Limbs {
        let mut r = self.one;
        let mut started = false;
        for i in (0..256).rev() {
            if started {
                r = self.mul(&r, &r);
            }
            if (e[i / 32] >> (i % 32)) & 1 == 1 {
                r = if started { self.mul(&r, a) } else { *a };
                started = true;
            }
        }
        r
    }
}

const P: Modulus = Modulus::new(hex("ffffffff00000001000000000000000000000000ffffffffffffffffffffffff"));
const N: Modulus = Modulus::new(hex("ffffffff00000000ffffffffffffffffbce6faada7179e84f3b9cac2fc632551"));
const P_MINUS_2: Limbs = sub_raw(&P.m, &small(2)).0;
const P_PLUS_1_DIV_4: Limbs = shr(&add_raw(&P.m, &small(1)).0, 2);
const P_MINUS_1_DIV_2: Limbs = shr(&P.m, 1);
const N_MINUS_2: Limbs = sub_raw(&N.m, &small(2)).0;

/// The prime of the field, big-endian.
pub const PRIME: [u8; 32] = [
    0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
];

/// The order of the group, big-endian.
pub const ORDER: [u8; 32] = [
    0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xbc, 0xe6, 0xfa,
    0xad, 0xa7, 0x17, 0x9e, 0x84, 0xf3, 0xb9, 0xca, 0xc2, 0xfc, 0x63, 0x25, 0x51,
];

/// `input`, big-endian and of any length, modulo `modulus`, which is odd or at least nonzero.
pub fn reduce_be(input: &[u8], modulus: &[u8; 32]) -> [u8; 32] {
    let m = from_be(modulus);
    let mut r = [0u32; 8];
    for &byte in input {
        for bit in (0..8).rev() {
            let (mut s, carry) = add_raw(&r, &r);
            s[0] |= ((byte >> bit) & 1) as u32;
            let (d, borrow) = sub_raw(&s, &m);
            r = select(mask(carry | (borrow ^ 1)), &s, &d);
        }
    }
    to_be(&r)
}

#[derive(Clone, Copy, Debug)]
pub struct FieldElement(Limbs);

impl FieldElement {
    pub const ZERO: Self = Self([0; 8]);
    pub const ONE: Self = Self(P.one);
    /// The curve's coefficient a, −3.
    pub const A: Self = Self(P.sub(&[0; 8], &P.to_mont(&small(3))));
    /// The curve's coefficient b.
    pub const B: Self = Self(P.to_mont(&hex("5ac635d8aa3a93e7b3ebbd55769886bc651d06b0cc53b0f63bce3c3e27d2604b")));

    /// `None` unless below the prime.
    pub fn from_bytes(bytes: &[u8; 32]) -> Option<Self> {
        ct::less_be(bytes, &PRIME).reveal().then(|| Self(P.to_mont(&from_be(bytes))))
    }

    /// Big-endian bytes of any length, reduced modulo the prime.
    pub fn from_bytes_reduced(bytes: &[u8]) -> Self {
        Self(P.to_mont(&from_be(&reduce_be(bytes, &PRIME))))
    }

    pub fn from_u32(v: u32) -> Self {
        Self(P.to_mont(&small(v)))
    }

    pub fn to_bytes(&self) -> [u8; 32] {
        to_be(&P.to_plain(&self.0))
    }

    pub fn square(&self) -> Self {
        Self(P.mul(&self.0, &self.0))
    }

    pub fn double(&self) -> Self {
        Self(P.add(&self.0, &self.0))
    }

    /// Zero for zero.
    pub fn invert(&self) -> Self {
        Self(P.pow(&self.0, &P_MINUS_2))
    }

    /// A square root if this is a square; something else otherwise.
    pub fn sqrt(&self) -> Self {
        Self(P.pow(&self.0, &P_PLUS_1_DIV_4))
    }

    /// Whether this is a quadratic residue or zero.
    pub fn is_square(&self) -> Choice {
        let l = P.pow(&self.0, &P_MINUS_1_DIV_2);
        limbs_eq(&l, &P.one) | is_zero(&l)
    }

    pub fn is_zero(&self) -> Choice {
        is_zero(&self.0)
    }

    /// Whether the plain value is odd.
    pub fn is_odd(&self) -> Choice {
        Choice::new((P.to_plain(&self.0)[0] & 1) as u8)
    }

    pub fn ct_eq(&self, other: &Self) -> Choice {
        limbs_eq(&self.0, &other.0)
    }

    /// `b` if `choice`, else `a`.
    pub fn select(a: &Self, b: &Self, choice: Choice) -> Self {
        Self(select(choice.mask(), &a.0, &b.0))
    }
}

impl Add for FieldElement {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        Self(P.add(&self.0, &rhs.0))
    }
}

impl Sub for FieldElement {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        Self(P.sub(&self.0, &rhs.0))
    }
}

impl Mul for FieldElement {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self {
        Self(P.mul(&self.0, &rhs.0))
    }
}

impl Neg for FieldElement {
    type Output = Self;
    fn neg(self) -> Self {
        Self(P.sub(&[0; 8], &self.0))
    }
}

/// x³ + ax + b: what y² is for a point at `x`.
pub fn y_squared(x: &FieldElement) -> FieldElement {
    (x.square() + FieldElement::A) * *x + FieldElement::B
}

/// An integer modulo the order of the group.
#[derive(Clone, Copy, Debug)]
pub struct Scalar(Limbs);

impl Scalar {
    pub const ZERO: Self = Self([0; 8]);
    pub const ONE: Self = Self(small(1));

    /// `None` unless below the order.
    pub fn from_bytes(bytes: &[u8; 32]) -> Option<Self> {
        ct::less_be(bytes, &ORDER).reveal().then(|| Self(from_be(bytes)))
    }

    /// Big-endian bytes of any length, reduced modulo the order.
    pub fn from_bytes_reduced(bytes: &[u8]) -> Self {
        Self(from_be(&reduce_be(bytes, &ORDER)))
    }

    pub fn to_bytes(&self) -> [u8; 32] {
        to_be(&self.0)
    }

    /// Zero for zero.
    pub fn invert(&self) -> Self {
        Self(N.to_plain(&N.pow(&N.to_mont(&self.0), &N_MINUS_2)))
    }

    pub fn is_zero(&self) -> Choice {
        is_zero(&self.0)
    }

    pub fn ct_eq(&self, other: &Self) -> Choice {
        limbs_eq(&self.0, &other.0)
    }

    /// Clears it in a way the optimizer cannot drop.
    pub fn zeroize(&mut self) {
        for w in self.0.iter_mut() {
            unsafe { core::ptr::write_volatile(w, 0) };
        }
    }

    fn nibble(&self, i: usize) -> u32 {
        (self.0[i / 8] >> (4 * (i % 8))) & 0xf
    }
}

impl Add for Scalar {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        Self(N.add(&self.0, &rhs.0))
    }
}

impl Sub for Scalar {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        Self(N.sub(&self.0, &rhs.0))
    }
}

impl Mul for Scalar {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self {
        Self(N.mul(&N.mul(&self.0, &rhs.0), &N.r2))
    }
}

impl Neg for Scalar {
    type Output = Self;
    fn neg(self) -> Self {
        Self(N.sub(&[0; 8], &self.0))
    }
}

/// A point of the curve, in projective coordinates; the identity is a point too.
#[derive(Clone, Copy, Debug)]
pub struct Point {
    x: FieldElement,
    y: FieldElement,
    z: FieldElement,
}

impl Point {
    pub const IDENTITY: Self = Self { x: FieldElement::ZERO, y: FieldElement::ONE, z: FieldElement::ZERO };

    pub fn generator() -> Self {
        let gx = hex("6b17d1f2e12c4247f8bce6e563a440f277037d812deb33a0f4a13945d898c296");
        let gy = hex("4fe342e2fe1a7f9b8ee7eb4a7c0f9e162bce33576b315ececbb6406837bf51f5");
        Self { x: FieldElement(P.to_mont(&gx)), y: FieldElement(P.to_mont(&gy)), z: FieldElement::ONE }
    }

    /// `None` unless (x, y) is on the curve.
    pub fn from_affine(x: FieldElement, y: FieldElement) -> Option<Self> {
        y.square().ct_eq(&y_squared(&x)).reveal().then_some(Self { x, y, z: FieldElement::ONE })
    }

    /// x ‖ y, big-endian; `None` unless both are below the prime and the point is on the curve.
    pub fn from_bytes(xy: &[u8; 64]) -> Option<Self> {
        let x = FieldElement::from_bytes(xy[..32].try_into().unwrap())?;
        let y = FieldElement::from_bytes(xy[32..].try_into().unwrap())?;
        Self::from_affine(x, y)
    }

    /// `None` for the identity.
    pub fn to_affine(&self) -> Option<(FieldElement, FieldElement)> {
        if self.is_identity().reveal() {
            return None;
        }
        let zi = self.z.invert();
        Some((self.x * zi, self.y * zi))
    }

    /// x ‖ y, big-endian; `None` for the identity.
    pub fn to_bytes(&self) -> Option<[u8; 64]> {
        let (x, y) = self.to_affine()?;
        let mut out = [0u8; 64];
        out[..32].copy_from_slice(&x.to_bytes());
        out[32..].copy_from_slice(&y.to_bytes());
        Some(out)
    }

    pub fn is_identity(&self) -> Choice {
        self.z.is_zero()
    }

    pub fn ct_eq(&self, other: &Self) -> Choice {
        let x = (self.x * other.z).ct_eq(&(other.x * self.z));
        let y = (self.y * other.z).ct_eq(&(other.y * self.z));
        let both = self.is_identity() & other.is_identity();
        let neither = !self.is_identity() & !other.is_identity();
        both | (neither & x & y)
    }

    /// `b` if `choice`, else `a`.
    pub fn select(a: &Self, b: &Self, choice: Choice) -> Self {
        Self {
            x: FieldElement::select(&a.x, &b.x, choice),
            y: FieldElement::select(&a.y, &b.y, choice),
            z: FieldElement::select(&a.z, &b.z, choice),
        }
    }

    // Complete formulas: no case for the identity or equal points that would branch.
    pub fn double(&self) -> Self {
        let b = FieldElement::B;
        let (x, y, z) = (self.x, self.y, self.z);
        let t0 = x.square();
        let t1 = y.square();
        let mut t2 = z.square();
        let mut t3 = (x * y).double();
        let mut z3 = (x * z).double();
        let mut y3 = b * t2 - z3;
        let mut x3 = y3.double();
        y3 = x3 + y3;
        x3 = t1 - y3;
        y3 = t1 + y3;
        y3 = x3 * y3;
        x3 = x3 * t3;
        t3 = t2.double();
        t2 = t2 + t3;
        z3 = b * z3 - t2 - t0;
        t3 = z3.double();
        z3 = z3 + t3;
        t3 = t0.double();
        let mut t0 = t3 + t0 - t2;
        t0 = t0 * z3;
        y3 = y3 + t0;
        t0 = (y * z).double();
        z3 = t0 * z3;
        x3 = x3 - z3;
        z3 = (t0 * t1).double().double();
        Self { x: x3, y: y3, z: z3 }
    }

    /// `k` times this point, in a time that depends on neither.
    pub fn mul(&self, k: &Scalar) -> Self {
        let mut table = [Self::IDENTITY; 16];
        for i in 1..16 {
            table[i] = table[i - 1] + *self;
        }
        let mut r = Self::IDENTITY;
        for i in (0..64).rev() {
            r = r.double().double().double().double();
            let digit = k.nibble(i);
            let mut t = Self::IDENTITY;
            for (j, entry) in table.iter().enumerate() {
                let d = digit ^ j as u32;
                t = Self::select(&t, entry, Choice::new((((d | d.wrapping_neg()) >> 31) ^ 1) as u8));
            }
            r = r + t;
        }
        r
    }
}

impl Add for Point {
    type Output = Self;
    fn add(self, q: Self) -> Self {
        let b = FieldElement::B;
        let (x1, y1, z1) = (self.x, self.y, self.z);
        let (x2, y2, z2) = (q.x, q.y, q.z);
        let mut t0 = x1 * x2;
        let mut t1 = y1 * y2;
        let mut t2 = z1 * z2;
        let mut t3 = (x1 + y1) * (x2 + y2);
        let mut t4 = t0 + t1;
        t3 = t3 - t4;
        t4 = (y1 + z1) * (y2 + z2);
        let mut x3 = t1 + t2;
        t4 = t4 - x3;
        x3 = (x1 + z1) * (x2 + z2);
        let mut y3 = t0 + t2;
        y3 = x3 - y3;
        let mut z3 = b * t2;
        x3 = y3 - z3;
        z3 = x3.double();
        x3 = x3 + z3;
        z3 = t1 - x3;
        x3 = t1 + x3;
        y3 = b * y3;
        t1 = t2.double();
        t2 = t1 + t2;
        y3 = y3 - t2 - t0;
        t1 = y3.double();
        y3 = t1 + y3;
        t1 = t0.double();
        t0 = t1 + t0 - t2;
        t1 = t4 * y3;
        t2 = t0 * y3;
        y3 = x3 * z3 + t2;
        x3 = t3 * x3 - t1;
        z3 = t4 * z3 + t3 * t0;
        Self { x: x3, y: y3, z: z3 }
    }
}

impl Neg for Point {
    type Output = Self;
    fn neg(self) -> Self {
        Self { x: self.x, y: -self.y, z: self.z }
    }
}
