/*
 * SPDX-License-Identifier: MIT
 * Copyright (c) 2026 Hiroki Kawakami
 */

use std::vec;
use std::vec::Vec;

use super::aes::{self, Aes};
use super::ct::Choice;
use super::hash::{Hash, Md5, Sha1, Sha256};
use super::kdf::{Hkdf, pbkdf2_hmac_sha1};
use super::mac::{Cmac, Hmac, siphash};
use super::p256::{self, FieldElement, Point, Scalar};
use super::rc4::Rc4;
use super::*;

fn h(s: &str) -> Vec<u8> {
    let s: Vec<u8> = s.bytes().filter(|c| !c.is_ascii_whitespace()).collect();
    s.chunks(2).map(|c| u8::from_str_radix(core::str::from_utf8(c).unwrap(), 16).unwrap()).collect()
}

fn h32(s: &str) -> [u8; 32] {
    h(s).try_into().unwrap()
}

fn digest_split<H: Hash>(data: &[u8]) -> Vec<u8> {
    let mut hash = H::new();
    for chunk in data.chunks(7) {
        hash.update(chunk);
    }
    hash.finalize().as_ref().to_vec()
}

#[test]
fn sha1() {
    let cases: [(&[u8], &str); 3] = [
        (b"", "da39a3ee5e6b4b0d3255bfef95601890afd80709"),
        (b"abc", "a9993e364706816aba3e25717850c26c9cd0d89d"),
        (b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq", "84983e441c3bd26ebaae4aa1f95129e5e54670f1"),
    ];
    for (input, want) in cases {
        assert_eq!(Sha1::digest(input).to_vec(), h(want));
        assert_eq!(digest_split::<Sha1>(input), h(want));
    }
    assert_eq!(digest_split::<Sha1>(&vec![b'a'; 1_000_000]), h("34aa973cd4c4daa4f61eeb2bdbad27316534016f"));
}

#[test]
fn sha256() {
    let cases: [(&[u8], &str); 3] = [
        (b"", "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"),
        (b"abc", "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"),
        (
            b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq",
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1",
        ),
    ];
    for (input, want) in cases {
        assert_eq!(Sha256::digest(input).to_vec(), h(want));
        assert_eq!(digest_split::<Sha256>(input), h(want));
    }
    assert_eq!(
        Sha256::digest(&vec![b'a'; 1_000_000]).to_vec(),
        h("cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0")
    );
}

#[test]
fn md5() {
    let cases: [(&[u8], &str); 3] = [
        (b"", "d41d8cd98f00b204e9800998ecf8427e"),
        (b"abc", "900150983cd24fb0d6963f7d28e17f72"),
        (b"message digest", "f96b697d7cb7938d525a2f31aaf161d0"),
    ];
    for (input, want) in cases {
        assert_eq!(digest_split::<Md5>(input), h(want));
    }
}

#[test]
fn hmac() {
    let long_key = [0xaau8; 131];
    let long_msg: &[u8] = b"Test Using Larger Than Block-Size Key - Hash Key First";
    assert_eq!(
        Hmac::<Sha256>::mac(&[0x0b; 20], b"Hi There").to_vec(),
        h("b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7")
    );
    assert_eq!(
        Hmac::<Sha256>::mac(b"Jefe", b"what do ya want for nothing?").to_vec(),
        h("5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843")
    );
    assert_eq!(
        Hmac::<Sha256>::mac(&long_key, long_msg).to_vec(),
        h("60e431591ee0b67f0d8a26aacbf5b77f8e0bc6213728c5140546040f0ee37f54")
    );
    assert_eq!(Hmac::<Sha1>::mac(&[0x0b; 20], b"Hi There").to_vec(), h("b617318655057264e28bc0b6fb378c8ef146be00"));
    assert_eq!(
        Hmac::<Sha1>::mac(b"Jefe", b"what do ya want for nothing?").to_vec(),
        h("effcdf6ae5eb2fa2d27416d5f184df9c259a7c79")
    );
    assert_eq!(Hmac::<Sha1>::mac(&long_key[..80], long_msg).to_vec(), h("aa4ae5e15272d00e95705637ce8a3b55ed402112"));
    assert_eq!(Hmac::<Md5>::mac(&[0x0b; 16], b"Hi There").to_vec(), h("9294727a3638bb1c13f48ef8158bfc9d"));
    assert_eq!(Hmac::<Md5>::mac(&long_key[..80], long_msg).to_vec(), h("6b1ab7fe4bd7bf8f0b62e6ce61b9d0cd"));

    let mut mac = Hmac::<Sha1>::new(b"Jefe");
    mac.update(b"what do ya want for nothing?");
    assert!(mac.clone().verify(&h("effcdf6ae5eb2fa2d27416d5f184df9c")));
    assert!(!mac.verify(&h("effcdf6ae5eb2fa2d27416d5f184df9d")));
}

#[test]
fn pbkdf2() {
    let cases: [(&[u8], &[u8], u32, &str); 4] = [
        (b"password", b"salt", 1, "0c60c80f961f0e71f3a9b524af6012062fe037a6"),
        (b"password", b"salt", 2, "ea6c014dc72d6f8ccd1ed92ace1d41f0d8de8957"),
        (b"password", b"salt", 4096, "4b007901b765489abead49d926f721d065a429c1"),
        (
            b"passwordPASSWORDpassword",
            b"saltSALTsaltSALTsaltSALTsaltSALTsalt",
            4096,
            "3d2eec4fe41c849b80c8d83662c0e44a8b291a964cf2f07038",
        ),
    ];
    for (password, salt, iterations, want) in cases {
        let mut out = vec![0u8; want.len() / 2];
        pbkdf2_hmac_sha1(password, salt, iterations, &mut out);
        assert_eq!(out, h(want));
    }
}

#[test]
fn hkdf() {
    let hkdf = Hkdf::<Sha256>::new(&h("000102030405060708090a0b0c"), &[0x0b; 22]);
    assert_eq!(
        Hkdf::<Sha256>::extract(&h("000102030405060708090a0b0c"), &[0x0b; 22]).to_vec(),
        h("077709362c2e32df0ddc3f0dc47bba6390b6c73bb50f9c3122ec844ad7c2b3e5")
    );
    let mut okm = [0u8; 42];
    let info = h("f0f1f2f3f4f5f6f7f8f9");
    hkdf.expand(&[&info[..4], &info[4..]], &mut okm).unwrap();
    assert_eq!(okm.to_vec(), h("3cb25f25faacd57a90434f64d0362f2a2d2d0a90cf1a5a4c5db02d56ecc4c5bf34007208d5b887185865"));

    let hkdf = Hkdf::<Sha256>::new(&[], &[0x0b; 22]);
    hkdf.expand(&[], &mut okm).unwrap();
    assert_eq!(okm.to_vec(), h("8da4e775a563c18f715f802a063c5a31b8a11f5c5ee1879ec3454e5f3c738d2d9d201395faa4b61a96c8"));
    assert_eq!(hkdf.expand(&[], &mut [0; 255 * 32 + 1]), Err(Error::InvalidLength));
}

#[test]
fn aes_blocks() {
    let plain: [u8; 16] = h("00112233445566778899aabbccddeeff").try_into().unwrap();
    let cases = [
        ("000102030405060708090a0b0c0d0e0f", "69c4e0d86a7b0430d8cdb78070b4c55a"),
        ("000102030405060708090a0b0c0d0e0f1011121314151617", "dda97ca4864cdfe06eaf70a0ec0d7191"),
        ("000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f", "8ea2b7ca516745bfeafc49904b496089"),
    ];
    for (key, want) in cases {
        let aes = Aes::new(&h(key)).unwrap();
        let mut block = plain;
        aes.encrypt_block(&mut block);
        assert_eq!(block.to_vec(), h(want));
        aes.decrypt_block(&mut block);
        assert_eq!(block, plain);
    }
    assert!(Aes::new(&[0; 15]).is_err());
}

#[test]
fn aes_cbc() {
    let aes = Aes::new(&h("2b7e151628aed2a6abf7158809cf4f3c")).unwrap();
    let iv: [u8; 16] = h("000102030405060708090a0b0c0d0e0f").try_into().unwrap();
    let plain = h("6bc1bee22e409f96e93d7e117393172aae2d8a571e03ac9c9eb76fac45af8e51");
    let mut data = plain.clone();
    aes::cbc_encrypt(&aes, &iv, &mut data).unwrap();
    assert_eq!(data, h("7649abac8119b246cee98e9b12e9197d5086cb9b507219ee95db113a917678b2"));
    aes::cbc_decrypt(&aes, &iv, &mut data).unwrap();
    assert_eq!(data, plain);
    assert!(aes::cbc_encrypt(&aes, &iv, &mut [0; 15]).is_err());
}

#[test]
fn aes_key_wrap() {
    let kek = Aes::new(&h("000102030405060708090a0b0c0d0e0f")).unwrap();
    let plain = h("00112233445566778899aabbccddeeff");
    let wrapped = aes::wrap(&kek, &plain).unwrap();
    assert_eq!(wrapped, h("1fa68b0a8112b447aef34bd8fb5a7b829d3e862371d2cfe5"));
    assert_eq!(aes::unwrap(&kek, &wrapped).unwrap(), plain);

    let kek = Aes::new(&h("000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f")).unwrap();
    let plain = h("00112233445566778899aabbccddeeff000102030405060708090a0b0c0d0e0f");
    let wrapped = aes::wrap(&kek, &plain).unwrap();
    assert_eq!(wrapped, h("28c9f404c4b810f4cbccb35cfb87f8263f5786e2d80ed326cbc7f0e71a99f43bfb988b9b7a02dd21"));
    assert_eq!(aes::unwrap(&kek, &wrapped).unwrap(), plain);

    let mut bad = wrapped.clone();
    bad[10] ^= 1;
    assert_eq!(aes::unwrap(&kek, &bad), Err(Error::Integrity));
    assert_eq!(aes::wrap(&kek, &[0; 12]), Err(Error::InvalidLength));
}

#[test]
fn aes_cmac() {
    let aes = Aes::new(&h("2b7e151628aed2a6abf7158809cf4f3c")).unwrap();
    let msg = h("6bc1bee22e409f96e93d7e117393172aae2d8a571e03ac9c9eb76fac45af8e51\
                 30c81c46a35ce411e5fbc1191a0a52eff69f2445df4f9b17ad2b417be66c3710");
    let cases = [
        (0, "bb1d6929e95937287fa37d129b756746"),
        (16, "070a16b46b4d4144f79bdd9dd04a287c"),
        (40, "dfa66747de9ae63030ca32611497c827"),
        (64, "51f0bebf7e3b9d92fc49741779363cfe"),
    ];
    for (len, want) in cases {
        assert_eq!(Cmac::mac(&aes, &msg[..len]).to_vec(), h(want));
        let mut mac = Cmac::new(aes.clone());
        for chunk in msg[..len].chunks(5) {
            mac.update(chunk);
        }
        assert!(mac.verify(&h(want)[..8]));
    }
}

#[test]
fn aes_ccm() {
    let aes = Aes::new(&h("c0c1c2c3c4c5c6c7c8c9cacbcccdcecf")).unwrap();
    let nonce = h("00000003020100a0a1a2a3a4a5");
    let aad = h("0001020304050607");
    let plain = h("08090a0b0c0d0e0f101112131415161718191a1b1c1d1e");
    let mut data = plain.clone();
    let mut tag = [0u8; 8];
    aes::ccm_encrypt(&aes, &nonce, &aad, &mut data, &mut tag).unwrap();
    assert_eq!(data, h("588c979a61c663d2f066d0c2c0f989806d5f6b61dac384"));
    assert_eq!(tag.to_vec(), h("17e8d12cfdf926e0"));
    aes::ccm_decrypt(&aes, &nonce, &aad, &mut data, &tag).unwrap();
    assert_eq!(data, plain);

    aes::ccm_encrypt(&aes, &nonce, &aad, &mut data, &mut tag).unwrap();
    tag[0] ^= 1;
    assert_eq!(aes::ccm_decrypt(&aes, &nonce, &aad, &mut data, &tag), Err(Error::Integrity));
    assert_eq!(aes::ccm_encrypt(&aes, &nonce, &aad, &mut data, &mut [0; 5]), Err(Error::InvalidLength));
}

#[test]
fn aes_gcm() {
    let aes = Aes::new(&[0; 16]).unwrap();
    assert_eq!(aes::gmac(&aes, &[0; 12], &[]).unwrap().to_vec(), h("58e2fccefa7e3061367f1d57a4e7455a"));
    let mut data = [0u8; 16];
    let tag = aes::gcm_encrypt(&aes, &[0; 12], &[], &mut data).unwrap();
    assert_eq!(data.to_vec(), h("0388dace60b6a392f328c2b971b2fe78"));
    assert_eq!(tag.to_vec(), h("ab6e47d42cec13bdf53a67b21257bddf"));

    let aes = Aes::new(&h("feffe9928665731c6d6a8f9467308308")).unwrap();
    let iv = h("cafebabefacedbaddecaf888");
    let aad = h("feedfacedeadbeeffeedfacedeadbeefabaddad2");
    let plain = h("d9313225f88406e5a55909c5aff5269a86a7a9531534f7da2e4c303d8a318a721c3c0c95956809532fcf0e2449a6b525\
                   b16aedf5aa0de657ba637b39");
    let mut data = plain.clone();
    let tag = aes::gcm_encrypt(&aes, &iv, &aad, &mut data).unwrap();
    assert_eq!(
        data,
        h("42831ec2217774244b7221b784d0d49ce3aa212f2c02a4e035c17e2329aca12e21d514b25466931c7d8f6a5aac84aa05\
           1ba30b396a0aac973d58e091")
    );
    assert_eq!(tag.to_vec(), h("5bc94fbc3221a5db94fae95ae7121a47"));
    aes::gcm_decrypt(&aes, &iv, &aad, &mut data, &tag).unwrap();
    assert_eq!(data, plain);
    let mut bad = tag;
    bad[15] ^= 1;
    assert_eq!(aes::gcm_decrypt(&aes, &iv, &aad, &mut data, &bad), Err(Error::Integrity));

    let iv = h("cafebabefacedbad");
    let mut data = plain.clone();
    let tag = aes::gcm_encrypt(&aes, &iv, &aad, &mut data).unwrap();
    assert_eq!(
        data,
        h("61353b4c2806934a777ff51fa22a4755699b2a714fcdc6f83766e5f97b6c742373806900e49f24b22b097544d4896b42\
           4989b5e1ebac0f07c23f4598")
    );
    assert_eq!(tag.to_vec(), h("3612d2e79e3b0785561be14aaca2fccb"));
}

#[test]
fn rc4() {
    let cases: [(&[u8], &[u8], &str); 3] = [
        (b"Key", b"Plaintext", "bbf316e8d940af0ad3"),
        (b"Wiki", b"pedia", "1021bf0420"),
        (b"Secret", b"Attack at dawn", "45a01f645fc35b383552544b9bf5"),
    ];
    for (key, plain, want) in cases {
        let mut data = plain.to_vec();
        Rc4::new(key).apply(&mut data);
        assert_eq!(data, h(want));
    }
    let mut stream = [0u8; 300];
    Rc4::new(b"Key").apply(&mut stream);
    let mut skipped = [0u8; 44];
    let mut rc4 = Rc4::new(b"Key");
    rc4.skip(256);
    rc4.apply(&mut skipped);
    assert_eq!(skipped, stream[256..]);
}

#[test]
fn crc32() {
    assert_eq!(crc32::crc32(b"123456789"), 0xcbf43926);
    assert_eq!(crc32::crc32_update(crc32::crc32(b"1234"), b"56789"), 0xcbf43926);
    assert_eq!(crc32::crc32(b""), 0);
}

#[test]
fn ct_helpers() {
    assert!(ct::eq(b"abc", b"abc"));
    assert!(!ct::eq(b"abc", b"abd"));
    assert!(!ct::eq(b"abc", b"ab"));
    assert!(ct::less_be(&[0, 1], &[1, 0]).reveal());
    assert!(!ct::less_be(&[1, 0], &[1, 0]).reveal());
    assert!(!ct::less_be(&[1, 1], &[1, 0]).reveal());
    let mut a = [1u8, 2];
    ct::assign_if(Choice::FALSE, &mut a, &[3, 4]);
    assert_eq!(a, [1, 2]);
    ct::assign_if(Choice::TRUE, &mut a, &[3, 4]);
    assert_eq!(a, [3, 4]);
}

fn point(x: &str, y: &str) -> Point {
    let mut xy = [0u8; 64];
    xy[..32].copy_from_slice(&h(x));
    xy[32..].copy_from_slice(&h(y));
    Point::from_bytes(&xy).unwrap()
}

fn scalar(s: &str) -> Scalar {
    Scalar::from_bytes(&h32(s)).unwrap()
}

#[test]
fn p256_multiples() {
    let g = Point::generator();
    let cases = [
        (
            "0000000000000000000000000000000000000000000000000000000000000002",
            "7cf27b188d034f7e8a52380304b51ac3c08969e277f21b35a60b48fc47669978",
            "07775510db8ed040293d9ac69f7430dbba7dade63ce982299e04b79d227873d1",
        ),
        (
            "0000000000000000000000000000000000000000000000000000000000000003",
            "5ecbe4d1a6330a44c8f7ef951d4bf165e6c6b721efada985fb41661bc6e7fd6c",
            "8734640c4998ff7e374b06ce1a64a2ecd82ab036384fb83d9a79b127a27d5032",
        ),
        (
            "00000000000000000000000000000000000000000000000018ebbb95eed0e13",
            "339150844ec15234807fe862a86be77977dbfb3ae3d96f4c22795513aeaab82f",
            "b1c14ddfdc8ec1b2583f51e85a5eb3a155840f2034730e9b5ada38b674336a21",
        ),
        (
            "ffffffff00000000ffffffffffffffffbce6faada7179e84f3b9cac2fc632550",
            "6b17d1f2e12c4247f8bce6e563a440f277037d812deb33a0f4a13945d898c296",
            "b01cbd1c01e58065711814b583f061e9d431cca994cea1313449bf97c840ae0a",
        ),
    ];
    for (k, x, y) in cases {
        let k = Scalar::from_bytes(&h32(&format!("{k:0>64}"))).unwrap();
        assert!(g.mul(&k).ct_eq(&point(x, y)).reveal());
    }
    let two = g.double();
    assert!(two.ct_eq(&(g + g)).reveal());
    assert!((two + g).ct_eq(&(g + two)).reveal());
    assert!((g + -g).is_identity().reveal());
    assert!((Point::IDENTITY + g).ct_eq(&g).reveal());
    assert!(Point::IDENTITY.double().is_identity().reveal());
    assert!(g.mul(&Scalar::ZERO).is_identity().reveal());
    let n_minus_1 = scalar("ffffffff00000000ffffffffffffffffbce6faada7179e84f3b9cac2fc632550");
    assert!((g.mul(&n_minus_1) + g).is_identity().reveal());
    assert!(g.to_bytes().is_some() && Point::IDENTITY.to_bytes().is_none());
}

#[test]
fn p256_rejects_points() {
    let mut xy = Point::generator().to_bytes().unwrap();
    assert!(Point::from_bytes(&xy).is_some());
    xy[63] ^= 1;
    assert!(Point::from_bytes(&xy).is_none());
    let mut xy = [0xffu8; 64];
    xy[32..].copy_from_slice(&Point::generator().to_bytes().unwrap()[32..]);
    assert!(Point::from_bytes(&xy).is_none());
}

#[test]
fn p256_field() {
    let x = FieldElement::from_bytes(&h32("6b17d1f2e12c4247f8bce6e563a440f277037d812deb33a0f4a13945d898c296")).unwrap();
    let y2 = p256::y_squared(&x);
    assert!(y2.is_square().reveal());
    let y = y2.sqrt();
    assert!(y.square().ct_eq(&y2).reveal());
    assert!((x * x.invert()).ct_eq(&FieldElement::ONE).reveal());
    assert!(FieldElement::from_bytes(&p256::PRIME).is_none());
    let minus_one = -FieldElement::ONE;
    assert!(!minus_one.is_square().reveal());
    assert!(FieldElement::ZERO.is_square().reveal());
    assert!((minus_one + FieldElement::ONE).is_zero().reveal());
    assert!(FieldElement::from_u32(3).is_odd().reveal() && !FieldElement::from_u32(4).is_odd().reveal());
    assert_eq!(FieldElement::A.to_bytes(), h32("ffffffff00000001000000000000000000000000fffffffffffffffffffffffc"));
    let wide = [0xffu8; 48];
    let reduced = FieldElement::from_bytes_reduced(&wide);
    assert_eq!(reduced.to_bytes(), h32("fffffffe00000001000000000000000200000002fffffffffffffffefffffffd"));
}

#[test]
fn p256_scalars() {
    let a = scalar("00000000000000000000000000000000000000000000000000000000000000ff");
    let b = scalar("ffffffff00000000ffffffffffffffffbce6faada7179e84f3b9cac2fc632550");
    assert_eq!((a + b).to_bytes(), h32("00000000000000000000000000000000000000000000000000000000000000fe"));
    assert_eq!((a * b).to_bytes(), (-a).to_bytes());
    assert!((a * a.invert()).ct_eq(&Scalar::ONE).reveal());
    assert!((a - a).is_zero().reveal());
    assert!(Scalar::from_bytes(&p256::ORDER).is_none());
    assert!(Scalar::from_bytes_reduced(&p256::ORDER).is_zero().reveal());
    assert_eq!(p256::reduce_be(&[1, 0], &h32("00000000000000000000000000000000000000000000000000000000000000ff")), {
        let mut want = [0u8; 32];
        want[31] = 1;
        want
    });
}

#[test]
fn siphash_matches_the_reference() {
    let message: [u8; 15] = core::array::from_fn(|i| i as u8);
    assert_eq!(siphash(0x0706050403020100, 0x0f0e0d0c0b0a0908, &message), 0xa129ca6149be45e5);
}
