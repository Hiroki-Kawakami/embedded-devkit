# AAC decoder (`devkit_audio::aac`)

`src/aac/`: AAC-LC with SBR (HE-AAC v1) and parametric stereo (v2). Every
target produces the same samples.

## Scope

- AAC-LC, one or two channels, 1024-sample frames, raw (AudioSpecificConfig)
  or ADTS. A PCE is accepted when it describes at most two channels.
- SBR at twice the core rate. PS is the baseline decoder: 20-band hybrid
  filterbank, IID/ICC and IPD/OPD. 34-band parameters are folded onto the 20
  bands, so such streams (conformance `al_sbr_ps_06`) play but not to spec.
- Not supported: 960-sample frames, more than two channels, downsampled SBR,
  AAC Main/SSR/LTP and the ER object types.
- **The output format is fixed at creation.** With SBR enabled, a core of 24 kHz
  or less always decodes at twice the rate, even before or without SBR data,
  and `HeMode::V2` always gives stereo. HE-AAC is often signalled only
  inside the frames, and a format change after the first frame would make the
  caller reopen its output. `HeMode::Off` plays an HE stream's core at the
  core rate; `HeMode::V1` plays a PS stream as mono.

## Numbers and bit-exactness

- Spectra are `16 x` the dequantized value, clamped to 2^29. The IMDCT's
  DCT-IV is scaled by 1/(2M). Time samples are PCM x 8, which keeps three
  fraction bits through the windows and the SBR analysis. Coefficients are
  Q15; data stays 32-bit, and a 32x16 product is taken from 16-bit halves
  (`split`), which SIMD with 16-bit multipliers can do too.
- The control path is float: the TNS filter, SBR envelopes, gains and HF
  generation, and in PS the hybrid filterbank, band powers, transient gains
  and mixing matrices. It must not use fused multiply-adds: one on some targets
  and not on others changes the result.
- The SBR band tables need `log2` and `pow` in double precision, which
  `src/math.rs` computes with additions and multiplications only, so that they
  round alike everywhere.
- HE-AAC touches about as much memory a frame as a cache of 128 KB holds. A table
  walked whole every frame therefore belongs in the decoder's memory and not in
  flash, as the noise table does (4 KB) and, on the ESP32-P4 with the decoder in
  external memory, those of the transforms (14 KB), and a buffer added for speed
  has to win back what the core and PS lose to the lines it evicts. `estimate`
  converts each `x_low` sample once, and the helpers of HF generation that run
  once a frame are `#[optimize(size)]`, since their cost is the lines fetched.

## Kernels

The loops over whole rows, in integers, laid out for vectors of four 32-bit
lanes. `src/aac/kernels/scalar.rs` has them for every chip, and
`src/aac/kernels/esp32p4.S` for PIE of the ESP32-P4, with the same results.
`dct4_128` in `src/aac/kernels.rs` is scalar everywhere, as short windows are
rare.

| kernel | use |
|---|---|
| `qmf_analysis`, `qmf_synthesis` | SBR QMF windows |
| `dct4_64x4` | four DCT-IV(64) side by side in the lanes |
| `dct4_1024` | the long-window IMDCT |
| `dct4_128` | the short-window IMDCT, with Q31 twiddles |
| `syn_in4`, `syn_v4` | QMF synthesis input and output reordering for four slots |
| `pack` | rounding, saturation and interleaving to S16 |
| `ps_allpass`, `ps_gain`, `ps_mix`, `ps_mix_real` | PS decorrelation, transient gain and mixing |
| `ps_unzip`, `ps_zip` | QMF rows to and from the PS lane layout |

- **QMF analysis is a DCT-IV(64).** The 32 complex subbands are
  `(C[k], -C[63 - k])`, where C is the DCT-IV of the window output u
  reordered as `u63, u62, -u0, u61, -u1, ..., -u30, u32`. So analysis and
  synthesis share `dct4_64x4`, four slots per call.
- **The 1024-point IMDCT runs in lanes too.** Its FFT512 is split by
  `n mod 4` into four FFT128s, one per lane. A 4x4 transpose and a radix-4 step
  across the lanes finish it. The result is left as `x[k] = X[2k]`,
  `x[512 + k] = X[1023 - 2k]`, which the windowing reads directly, so there is
  no interleave pass. Q15 twiddles cost about 1 dB of SNR against Q31 (83 to
  82 dB on LC). They are stored once per vector, as `[wr x4, wi x4]`.
- **PS keeps each slot in lanes**: four subbands per group stored as
  `[re x4, im x4]`. The 71 hybrid subbands sit in lanes 0-9 and 11-71; lane 10
  stays empty so the QMF bands 4-63 land on whole groups. The mixing matrix
  is interpolated per subband as Q30 accumulators and used as Q14, rounded.
  Streams without IPD/OPD (fdk-aac writes none) take the real-only mix.
  Against a float version this costs at most 0.7 dB of SNR.
