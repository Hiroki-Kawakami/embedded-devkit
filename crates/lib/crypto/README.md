# devkit_crypto

Hashes, MACs, key derivation, ciphers and the curve P-256, in software, for the
protocols that drivers and middleware implement. Each algorithm is a small type
or function, so that a hardware accelerator can take its place without changing
the callers.

```rust
use devkit_crypto::aes::{self, Aes};
use devkit_crypto::hash::{Hash, Sha256};
use devkit_crypto::mac::Hmac;

let digest = Sha256::digest(b"abc");
let tag = Hmac::<Sha256>::mac(b"key", b"message");
let kek = Aes::new(&key)?;
let wrapped = aes::wrap(&kek, &plain)?;
```

| module | |
|---|---|
| `hash` | the `Hash` trait (streaming `update` and `finalize`, `OUTPUT` and `BLOCK` sizes) and `Sha1`, `Sha256`, `Md5` |
| `mac` | `Hmac<H>` over any `Hash`, `Cmac`, AES-CMAC (OMAC1), and `siphash`, SipHash-2-4 |
| `kdf` | `pbkdf2_hmac::<H>` and `pbkdf2_hmac_sha1`, and `Hkdf<H>` (extract and expand) |
| `aes` | `Aes`, an expanded key of 128, 192 or 256 bits, with block encryption and decryption; CBC; key wrap; CCM; GCM and GMAC |
| `rc4` | `Rc4`, with `skip` for the bytes a protocol drops |
| `crc32` | the CRC-32 of IEEE 802.3 |
| `p256` | field elements, scalars and points of P-256, and `reduce_be` |
| `ct` | `Choice`, a secret condition, and comparisons, selection and clearing that take the same time whatever the values |

`Error` is `InvalidLength` for a key, nonce, tag or input of a length the
algorithm does not take, and `Integrity` when a tag, or the check value of a key
wrap, does not match.

## Modes of AES

The modes work in place on `&mut [u8]`. `cbc_encrypt` and `cbc_decrypt` take a
whole number of blocks and do not pad. `wrap` takes a multiple of 8 bytes, at
least 16, and returns 8 bytes more; `unwrap` fails with `Integrity` for anything
that was not wrapped with the key. `ccm_encrypt` takes a nonce of 7 to 13 bytes,
which sets L to 15 minus its length, and fills a tag of the length it is given,
even and 4 to 16 bytes. `gcm_encrypt` returns a
tag of 16 bytes and takes an IV of any length. The decryptions check the tag in
constant time; `ccm_decrypt` clears the data when it fails, and `gcm_decrypt`
leaves it encrypted.

## P-256

`FieldElement` is an integer modulo the prime and `Scalar` one modulo the order,
with `+`, `-`, `*` and unary `-`, `invert`, and conversions to and from 32
bytes, big-endian. `from_bytes` returns `None` for a value that is not below the
modulus; `from_bytes_reduced` reduces bytes of any length, such as hash
outputs. `FieldElement` also has `square`, `sqrt` (a root of a square),
`is_square` (a quadratic residue or zero), `is_odd`, and the constants `A` and
`B` of the curve; `y_squared(x)` is x³ + ax + b. `reduce_be` reduces big-endian
bytes modulo any 256-bit modulus, such as the order minus one.

`Point` is a point in projective coordinates, the identity included.
`from_bytes` takes x ‖ y, 64 bytes, and checks that the coordinates are below the
prime and the point is on the curve; `to_bytes` returns x ‖ y, or `None` for the
identity. `+`, `double`, unary `-` and `mul` by a `Scalar` use complete formulas.

Arithmetic, comparisons and selections of field elements, scalars and points
take the same time whatever their values, and so does `mul`, whatever the
scalar. What tells a condition, such as `Choice::reveal` or the `Option` of
`from_bytes`, is for values that are public, or for an outcome that the protocol
makes public anyway. `invert` and `sqrt` are exponentiations by fixed exponents.

## Costs and side channels

AES looks bytes up in tables, so its time can depend on the key and the data
where a data cache can be probed; hardware AES takes its place where that
matters. HMAC and CMAC compare tags in constant time with `verify`. `Aes` and
`Rc4` clear their keys when they are dropped, and `Scalar::zeroize` clears a
scalar; other values are the caller's to clear, with `ct::zeroize`.

`devkit test devkit_crypto` checks each algorithm against published test
vectors on the host.
