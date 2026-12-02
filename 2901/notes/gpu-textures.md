# Ticket 2901: GPU texture compression and "supercompressed" textures

Research for ticket 2901: GPU block compression (BCn, ETC2, ASTC) and Basis Universal/KTX2, for Shuyi Engine (macroquad 0.4.16 over miniquad 0.4.11, Windows GNU toolchain, macroquad's own web loader).

Every source is listed at the end with its URL. All were read on **2026-12-02**. Claims cite them as [S#]. Claims marked **(local)** come from reading the cargo registry copies:
- `%USERPROFILE%\.cargo\registry\src\index.crates.io-1949cf8c6b5b557f\miniquad-0.4.11`
- `...\macroquad-0.4.16`

Claims about this repository cite `crates/app/src/render.rs` at this worktree's HEAD (`c04c0464`).

**Nothing was built or run.** "Builds on windows-gnu" is always an inference from build scripts, file lists and CI matrices, never a test. The measurement step has to confirm it.

---

## 0. Summary for the report

- **Memory.** GPU block formats cut GPU memory 4× to 8× against RGBA8:
  - BC7, ASTC 4x4 and ETC2 RGBA: 1 byte per pixel.
  - BC1 and ETC2 RGB: 0.5 byte per pixel.
  - RGBA8: 4 bytes per pixel.

  They do not make the download smaller than PNG or JPEG XL [S20, S22, S23]. Supercompression (Basis ETC1S, UASTC with RDO and Zstandard, XUASTC) narrows the download gap [S14, S15].
- **Pixel art.** These formats are lossy on exactly what pixel art is made of: a few exact colours with hard edges in each 4x4 block. Godot, Unity and Defold all keep 2D and pixel-art textures uncompressed by default, or tell users to [S21, S30, S31, S32].
- **The engine can't do it today.** miniquad 0.4.11 and master have no compressed `TextureFormat`. macroquad's web `gl.js` has no `glCompressedTexImage2D`, so it would be stubbed with a console warning. No upstream PR exists, only open issue #650 and one GL-only DXT fork (local; [S1, S2, S3]).
- **Determinism.**
  - Bit-exact on the GPU: BC7/BPTC, BC6H, ETC2 and ASTC.
  - Not bit-exact on the GPU: BC1–BC5. NVIDIA, AMD and Intel each interpolate differently [S10, S11, S12, S13].
  - A pure-Rust Basis transcoder exists that claims byte-identical output to the C++ reference [S16].
- **Measuring on Windows GNU.** Pure-Rust crates cover BC1–BC7 encoding and decoding (`block_compression`, `texpresso`, `bcdec_rs`, `texture2ddecoder`). They cover Basis transcoding (`basisu`) and KTX2 reading (`ktx2`). The Basis encoder is C++, and its MinGW build is unproven (§3.4, §8).

---

## 1. miniquad 0.4.11 / macroquad 0.4 texture API

### 1.1 What exists

- `TextureFormat` has `RGB8, RGBA8, RGBA16F, Depth, Depth32, Alpha`. The doc comment says the list is "built by intersection of texture formats supported by 3.3 core profile and webgl1". `size()` is `bytes-per-pixel × w × h` with no block formats (local: `src/graphics.rs` lines 318–342).
- Master on GitHub is identical. `src/graphics.rs` last changed on 2025-02-07, and the newest master commit is 2026-07-25 [S1].
- crates.io's newest versions are miniquad 0.4.11 (2026-06-03) and macroquad 0.4.16 (2026-07-30) [S4].
- `new_texture` (GL) always calls `glTexImage2D(internal_format, format, pixel_type)`. It asserts `bytes.len() == format.size(w, h)`. There is no compressed path (local: `src/graphics/gl.rs` lines 180–290).
- Mip levels arrive through `TextureSource::Array`, which is `[face][level][bytes]` (local: `graphics.rs` line 979).

### 1.2 The GL entry points are there

- **Native.** `miniquad::gl` is public (`pub use native::gl`, local `src/lib.rs` line 27). `glCompressedTexImage2D` and `glCompressedTexImage3D` are `pub unsafe fn`s loaded through `getprocaddr` (local: `src/native/gl.rs` lines 317–328 and 419–438).
  - No `GL_COMPRESSED_*` constants are defined. The engine would add them, for example `0x83F1`/`0x83F3` (S3TC DXT1/DXT5) and `0x8E8C` (`COMPRESSED_RGBA_BPTC_UNORM`) [S7, S8].
- **Web.** `src/native/wasm/webgl.rs` declares `glCompressedTexImage2D` and `glCompressedTexSubImage2D` as wasm imports (local: lines 354–373). miniquad's `js/gl.js` does **not** implement them; only `glTexImage2D` and `glTexSubImage2D` exist (local: `gl.js` lines 686–693).
  - At load, `add_missing_functions_stabs` replaces any missing import with a stub that only logs `"Missed function: …"` (local: `gl.js` lines 1510–1524). A compressed upload on the web would therefore silently do nothing.
  - `gl.js` never calls `getExtension` for any `WEBGL_compressed_texture_*` extension (local: `gl.js` lines 33–87).
  - `glGetString(GL_EXTENSIONS)` maps to `gl.getParameter(id).toString()`. WebGL has no such parameter, so it can't list extensions (local: lines 1002–1011).
  - The default is WebGL 1 (`WebGLVersion::WebGL1`, local `src/conf.rs` lines 96–102).
- **Raw textures.** `TextureId::from_raw_id(RawId::OpenGl(id))` plus macroquad's `Texture2D::from_miniquad_texture` wraps a GL texture made by hand (local: `graphics.rs` line 439; macroquad `texture.rs` line 726).
  - The catch: a raw id's `texture_params` are `Default`, so `width = height = 0` (local: `gl.rs` lines 499–511 and 1046–1049).
  - macroquad's `draw_texture_ex` divides source coordinates by `texture.size()` to make UVs (local: macroquad `texture.rs` lines 529–608). A raw texture would therefore get NaN UVs through the API the engine uses (`crates/app/src/render.rs` lines 362, 496, 539 and 668; `backend.rs` line 521).
  - `delete_texture` does work on raw ids, with `glDeleteTextures` (local: `gl.rs` lines 913–925).

### 1.3 Upstream state

- **Issue #650**, "DXT texture compression" (open, 2026-07-20, no replies), links a fork branch, `CptPotato:dxt-compression` [S2]. That branch is one commit, 2026-07-20, 6 commits behind master [S3]. It adds:
  - `TextureFormat::{DXT1, DXT1Alpha, DXT3, DXT5}`;
  - `is_compressed()`;
  - a block-aware `size()` that asserts width and height are multiples of 4;
  - S3TC constants;
  - a compressed upload path in `graphics/gl.rs` (+91/−29 lines).

  The fork is GL only, with nothing for WebGL or Metal [S2, S3].
- **No PR.** No miniquad or macroquad PR mentions "compressed", ktx, basis, ETC2 or ASTC (GitHub search, 2026-12-02 [S1]).
- Rule 12 (AGENTS.md) forbids opening one, so any change lives here as a patch or fork.

### 1.4 What a change would take (engine side)

There are two routes.

**Route A: a patched miniquad** (`[patch.crates-io]`, kept in this repository).
1. Add `TextureFormat::{Bc1Rgba, Bc3, Bc7, Etc2Rgba8, Astc4x4}` (or whichever the measurement keeps), a block-aware `size()`, and `is_compressed()`.
2. In `GlContext::new_texture`, upload with `glCompressedTexImage2D` per mip level.
3. Refuse `texture_update`, `texture_read_pixels`, render targets and generated mipmaps for compressed formats.
4. Answer `texture_size` from the stored params so macroquad's `draw_texture_ex` keeps working.
5. Extend `js/gl.js`, or ship a miniquad JS plugin registered with `miniquad_add_plugin` (local `gl.js` lines 1466–1507):
   - call `gl.getExtension('WEBGL_compressed_texture_s3tc' | 'EXT_texture_compression_bptc' | 'WEBGL_compressed_texture_etc' | 'WEBGL_compressed_texture_astc')`;
   - implement `glCompressedTexImage2D` from wasm memory;
   - report supported formats, for example from `getSupportedExtensions()`.

The CptPotato fork is about 170 lines for the GL half [S3].

**Route B: no fork.** Create the GL texture by hand on native: `glGenTextures`, `glCompressedTexImage2D`, filters. Wrap it with `from_raw_id`, and draw it with macroquad's `draw_mesh` and explicit UVs, never `draw_texture_ex`, because of the zero size.
- The engine must also respect miniquad's texture-binding cache, restoring binding 0 after the raw calls.
- The web still needs the JS plugin.
- Route B is cheaper to try, but leaks raw GL into `shuyi-app`.

**Either way, the engine must:**
- query support at run time and fall back to RGBA8 (§2);
- keep atlas sides, and sprite placement inside atlases, on 4-pixel boundaries. WebGL requires width and height to be multiples of 4 for S3TC and BPTC [S7, S9]. With nearest sampling, a block shared by two sprites leaks compression error across their border;
- rethink CPU recolouring. Silhouette, Dimmed and Shaded copies are built from decoded RGBA today (`crates/app/src/render.rs` lines 52, 456–458 and 756). A compressed source would need shader recolouring, or a CPU block decode that gives up the memory win for those copies.

---

## 2. Support today

### 2.1 WebGL

No compressed format is core in WebGL 1 or 2: "By default, no compressed formats are available" [S5]. Each must be enabled with `getExtension`. MDN's best-practices page names S3TC for desktop and ETC/ETC1 for mobile. It says WebGL 2 reaches near-universal coverage by combining S3TC and ETC, and points at Basis Universal as a one-file answer [S6]. `EXT_texture_compression_bptc` is written against WebGL 1.0, so it works in macroquad's default WebGL 1. It requires a top-level mip whose width and height are multiples of 4 [S9].

web3dsurvey.com, share of reports exposing each extension (WebGL 2 pages; the WebGL 1 S3TC page gives 86.82% overall) [S24]:

| Extension | All | Windows | macOS | Linux | ChromeOS | Android | iOS |
|---|---|---|---|---|---|---|---|
| `WEBGL_compressed_texture_s3tc` (BC1–3) | 86.85% | 99.96% | 88.89% | 93.19% | 80.87% | 30.1% | 54.23% |
| `WEBGL_compressed_texture_s3tc_srgb` | 86.84% | 99.96% | 88.89% | 93.04% | 80.87% | 30.1% | 54.23% |
| `EXT_texture_compression_bptc` (BC6H/BC7) | 85.52% | 99.73% | 86.69% | 91.84% | 80.81% | 22.76% | 54.23% |
| `EXT_texture_compression_rgtc` (BC4/5) | 86.23% | 99.95% | 88.69% | 92.06% | 80.86% | 24.39% | 54.23% |
| `WEBGL_compressed_texture_etc` (ETC2/EAC) | 45.33% | 2.99% | 86.69% | 90.66% | 99.86% | 99.66% | 99.92% |
| `WEBGL_compressed_texture_astc` | 45.67% | 2.98% | 90.36% | 82.61% | 98.86% | 99.56% | 99.92% |

**Reading the table.**
- Desktop Windows browsers expose BCn, through ANGLE on D3D11, and almost never ETC2 or ASTC.
- Phones are the reverse.
- A web build that ships one GPU format leaves a large share of players on an RGBA fallback.
- Two formats (BC7 + ASTC, or BC7 + ETC2), or one Basis file transcoded at load, are needed for coverage. That is MDN's advice too [S6].

By browser: Safari exposes S3TC on 60.2% of reports, and Samsung Internet on 55.8% [S24].

### 2.2 Native

- **Desktop GL.**
  - BPTC (BC6H/BC7): `ARB_texture_compression_bptc`, approved 2010, and its issue 7 says decompression is bit-exact [S8].
  - S3TC: `EXT_texture_compression_s3tc`, an extension, not core [S7].
  - Aras P. and Themaister both describe BCn as universal on desktop and absent on mobile [S12, S22]. Android's guide says "The S3TC formats are supported by all desktop GPUs" [S25].
  - The Khronos OpenGL wiki pages on formats sit behind a Cloudflare challenge (HTTP 403), so the core-version table could not be quoted.
- **ETC2 on desktop GL** (core since GL 4.3) is reported as driver-decompressed, so it saves no memory:
  - AnandTech (2012, via search) reported NVIDIA decompressing ETC in the driver;
  - an NVIDIA forum post (2020-03-24) reports "a huge stall" on ETC2 with no vendor reply [S26].

  Treat this as unconfirmed for current drivers. Don't ship ETC2 to desktops.
- **Phones (GLES 3).**
  - Android: "ETC2: Supported by all devices that support OpenGL ES 3.0 and higher", on more than 95% of Google Play devices; ASTC on more than 80% [S25].
  - Themaister: "ETC2 was mandated for OpenGLES 3.0 GPUs" [S12].

---

## 3. Basis Universal and KTX2

### 3.1 Project and license

- `BinomialLLC/basis_universal` is Apache-2.0: the encoder, the transcoder and most specs [S14].
  - The encoder bundles third-party modules (wuffs, tinydds, tinyexr, Zstd) under their own licenses, listed in `LICENSES/` [S14].
  - The transcoder has no third-party code except optional Zstd [S14].
- Current release: **v2.50** (2026-08-03, "XUASTC with in-loop deblocking, XUBC7, DDS support"). Earlier: v2.10 (2026-05-09) and v2.0 (2026-01-25) [S14].
- **Codecs.**
  - ETC1S: about 0.3–3 bpp, low to medium quality.
  - UASTC LDR 4x4: 8 bpp, "high quality", optional RDO.
  - XUASTC LDR 4x4–12x12, "GPU Photo": about 0.3–5.7 bpp on disk; for 4x4, typically 1.15–3.5 bpp on disk and 8 bpp in memory.
  - XUBC7: supercompressed BC7. About 3.5–5.6 bpp lossless and 0.8–3.5 bpp lossy; "fully fixed-point" decompression.
  - HDR modes [S14].
- **Transcode targets.**
  - LDR codecs transcode to ASTC 4x4, BC1–5, BC7, ETC1/ETC2, PVRTC, ATC/FXT1, and uncompressed 8888, 565 and 4444 [S14].
  - UASTC→BC7 and UASTC→ASTC are "particularly fast and simple", because UASTC is a common subset of both [S14].
  - The CLI help gives ETC1S as roughly 0.8–2.5 bpp and UASTC as roughly 5–8 bpp [S15].
- **Builds.**
  - Upstream builds and tests with MSVC/clang-cl on Windows, gcc/clang on Linux and clang on macOS [S14].
  - A MinGW build issue (#436, "Cannot build for Windows using a compiler that is not MS Visual C++") was closed as a custom setup. It was CMake-level (`if (MSVC)` vs `WIN32`). The reporter says they build for MinGW with GCC [S27].
  - Rust bindings that compile the sources with the `cc` crate avoid CMake, but upstream does not test MinGW.

### 3.2 KTX2 and supercompression

- KTX 2.0 defines supercompression schemes [S17]:
  - 0 = none;
  - 1 = BasisLZ (ETC1S);
  - **2 = Zstandard (RFC 8478)**;
  - 3 = ZLIB.
- "UASTC images can be supercompressed with Zstandard … with or without first conditioning the data with Rate-distortion Optimization" [S17].
- `basisu -ktx2_zstandard_level X` sets the level [S15].
- **RDO.**
  - UASTC RDO (`-uastc_rdo_l` lambda, range about 0.25–10) shapes blocks so LZ compresses them better [S15].
  - The UASTC wiki reports Deflate bitrates of 2–7 bpp, with a sweet spot of about 5–6 bpp [S18].
  - bc7enc_rdo, the same author's BCn RDO, quotes "10-50%" size reductions after LZ [S19].
- The **Khronos KTX Artist Guide** [S20]:
  - "ETC1S … works better with large areas of solid colors or mostly monochromatic values" but "doesn't produce quality results on complex textures";
  - UASTC is for "high-contrast high-detail color textures";
  - suggested UASTC settings: `--uastc_quality 4 --uastc_rdo_l .5 --uastc_rdo_d 65536 --zcmp 22`;
  - KTX files "are similar to JPEG but can be larger". Smaller files than PNG or JPEG are "not guaranteed". Duck example: 118 KB PNG against 116 KB KTX;
  - GPU memory: 96 MB down to 21 MB (lamp example), and 1.5 MB down to 277 KB (duck).

### 3.3 Quality numbers found

| Measure | Value | Source |
|---|---|---|
| Original→near-optimal BC7, average RGB PSNR, 33 textures | 46.67 dB | [S28] |
| Original→UASTC | 45.14 dB | [S28] |
| UASTC→BC7 | 44.41 dB (about 0.75 dB loss) | [S28] |
| Original→near-optimal BC1 | 36.96 dB | [S28] |
| UASTC→BC1 | 36.20 dB | [S28] |
| BC7 and ASTC 4x4 (8 bpp), Unity texture set incl. sprites and UI | above 42 dB Luma-PSNR | [S22] |
| BC1/BC3, ASTC 6x6, ETC2 | 35–40 dB | [S22] |
| ASTC 8x8 | below 35 dB | [S22] |
| Best BC7 encoder | `bc7e`, above 45 dB at 10–20 Mpix/s | [S22] |

UASTC data is from January 2020, an older encoder. Nothing was found for **ETC1S PSNR**, beyond "low/medium quality".

**No published head-to-head of Basis (ETC1S, UASTC or XUASTC) against JPEG XL at equal bytes was found** (searches 2026-12-02). Binomial's XUASTC rate-distortion graphs, made with PSNR-HVS-M on a 151-image corpus, exist only as images, and its benchmark code ships in v2.5 [S29]. This comparison has to be measured.

**Transcode speed.** No published megapixels-per-second figure was found. The README claims ETC1S transcodes "slightly faster … vs. libjpeg" [S14]. This must be measured.

### 3.4 Rust crates (crates.io API, 2026-12-02 [S4])

| Crate | Version (date) | License | What it is | Windows-GNU outlook | Web (macroquad loader) |
|---|---|---|---|---|---|
| `basis-universal` / `-sys` | 0.3.1 (2023-11-02) | MIT OR Apache-2.0, wrapping Apache-2.0 | Encoder and transcoder bindings. The vendored upstream commit is `ad9386a` (2023-04-27, the v1.16 era). Bindings are pre-generated; the build is `cc` only, with gcc-style flags; `BASISD_SUPPORT_KTX2_ZSTD=0` [S33] | **Most likely to build** with MinGW g++: no bindgen, no CMake. Untested. Repo last pushed 2024-04; open issues include "Support KTX2 transcoding" (#6) and a 2026-10-01 RGBA32 row-pitch buffer-overrun bug (#21) [S33] | No: `wasm32-unknown-unknown` is unsupported (#10). Bevy uses this crate behind `basis-universal` [S34] |
| `basisu_c_sys` | 0.9.1 (2026-09-21) | MIT OR Apache-2.0 | Bindings to Basis v2's C API. `encoder` feature, per-target `transcode_*` features [S35] | Needs **bindgen (libclang)** at build time. CI's Windows job is `windows-latest`, so MSVC. MinGW untested [S35] | Yes, through the vendored musl and libc++ (`basisu_wasm_libcxx`). Needs clang 21 [S35] |
| **`basisu`** | 0.1.0 (2026-07-18) | Apache-2.0 | **Pure-Rust transcoder**, a port of upstream v2_1_0, "verified byte-for-byte identical". Covers all codecs to all targets, KTX2 and .basis, Zstd through `ruzstd`, `no_std` [S16] | Pure Rust, so no toolchain issue. Its `xtask doctor` targets Linux and macOS only [S16] | Yes: no wasm-bindgen in the library (only a dev-dependency) [S36]. Code size is **unknown**: the generated tables alone are about 12 MB of Rust source [S16]. Single author, 5 stars, no cloud CI |
| `ktx2` | 0.5.0 (2026-04-19) | Apache-2.0 | KTX2 reader and validator; depends only on `bitflags` [S37, S36] | Pure Rust | Yes |

The full C++ transcoder in WebAssembly, `webgl/transcoder/build/basis_transcoder.wasm` in v2.5 with every codec and embind, is **1,056,522 bytes**, plus 52,777 bytes of JS [S14]. `basisu_c_sys` advises turning off unused transcode targets to save size [S35]. The pure-Rust crate's wasm size must be measured.

---

## 4. BCn encoders and decoders usable from Rust

### 4.1 Encoders

| Crate | Version | License | Formats | Notes and Windows-GNU outlook |
|---|---|---|---|---|
| **`block_compression`** | 0.11.0 (2026-10-24) | MIT | BC1–BC7 | Port of Intel's ISPC kernels. A CPU path, `encode::compress_rgba8`, works without wgpu: features `bc15`, `bc7`, plus `default-features = false`, which leaves only `bytemuck` (and `half` for BC6H). Has BC7 presets `opaque_ultra_fast … opaque_slow` and `alpha_* …`, and a CPU decoder. **Pure Rust** [S38] |
| **`texpresso`** | 2.0.2 (2025-05-26) | MIT | BC1–BC5 | Pure-Rust libsquish successor, `no_std`; depends on `libm` and optionally `rayon`. BC7 is not done [S39] |
| `intel_tex_2` | 0.5.0 (2025-07-02) | MIT/Apache-2.0 | BC1–7, ETC1, ASTC | Ships **prebuilt** ISPC libs for `*-pc-windows-msvc` (`.lib`), Linux, macOS, iOS and Android. **None for `x86_64-pc-windows-gnu`.** Its build.rs looks for a lib named after the target, so a GNU build would fail to link. The `ispc` feature needs the ISPC compiler and libclang [S40] |
| `image_dds` | 0.7.2 | MIT | encode feature | Encoding goes through `intel_tex_2` 0.4, so it has the same GNU problem [S36] |
| `ctt` and its `ctt-*` backends | 0.6.1 (2026-10-28) | MIT OR Apache-2.0 OR Zlib, plus each backend's license | bc7enc_rdo (bc7e), BC7F, Intel ISPC, etcpak, Compressonator, astcenc; KTX2/DDS out | Prebuilt ISPC libs only for `windows-x86_64` as a `.lib` (MSVC). CI tests `x86_64-pc-windows-msvc` only. The C++ backends (astcenc, etcpak, Compressonator, BC7F) compile with `cc`, so MinGW is plausible but unproven. Bevy's `compressed_image_saver` uses `ctt` [S41, S34] |
| `rgbcx` (safe Rust) | 0.1.2 | **MPL-2.0** | BC1/3/4/5 | **Denied** by `deny.toml` |
| `rgbcx-sys` | 1.1.3 | MIT OR Unlicense | BC1–5 (C++) | `cc`; untested on GNU [S4] |
| New and unvetted (2026, under 6,000 downloads each) | | | | `rustbcx` 0.9.0 (Apache-2.0, created 2026-11-15, 0 stars; claims bit-identical pure-Rust ports of bc7enc_rdo, RDO included [S42]); `texture-compressor` 0.2.4; `mipple` (MIT-0); `imgio`; `rusty_dds`; `bcn-decode` [S4]. Worth a look for RDO BC7 in pure Rust, but too young to rely on |

### 4.2 Decoders, to measure quality

| Crate | Version | License | Formats | Notes |
|---|---|---|---|---|
| **`bcdec_rs`** | 0.2.1 (2026-10-22) | MIT | BC1–BC7 | Safe, `no_std`, no dependencies; port of iOrange/bcdec, "fuzzed against bindings to the original C code" [S36, S43] |
| **`texture2ddecoder`** | 0.1.2 | MIT OR Apache-2.0 (codec sources MIT; crunch PD/Zlib) | BCn, ETC1/2, EAC, **ASTC**, PVRTC, ATC, crunch | Pure Rust, `no_std` [S44] |
| `astc-decode` | 0.3.1 (2021) | Apache-2.0 | ASTC | [S4] |
| `bcndecode` | 0.2.0 (2017) | MIT | DXTn | C code through the old `gcc` crate; stale [S4] |

**Caveat for BC1–BC3 quality.** A CPU decoder gives *one* reading of BC1. GPUs differ: NVIDIA, AMD and Intel interpolation formulas are in [S10]. bcdec's BC1 interpolation uses coefficients tuned to match floating-point decoding (search result citing bcdec_rs credits [S43]). For BC7 and BC6H, CPU decoders must match the bit-exact spec [S11].

---

## 5. GPU memory per pixel, and pixel art

| Format | bits/px | bytes/px | vs RGBA8 | Source |
|---|---|---|---|---|
| RGBA8 (today) | 32 | 4 | 1× | |
| BC1 (RGB, 1-bit alpha) | 4 | 0.5 | 1/8 | 8 bytes per 4x4 block [S21b] |
| BC3, BC7 | 8 | 1 | 1/4 | 16 bytes per block [S21b, S11] |
| ETC2 RGB / RGB with punch-through alpha | 4 | 0.5 | 1/8 | 64 bits per block [S45] |
| ETC2 RGBA (EAC alpha) | 8 | 1 | 1/4 | 128 bits per block [S45] |
| ASTC 4x4 / 6x6 / 8x8 | 8 / 3.56 / 2 | 1 / 0.44 / 0.25 | 1/4 / 1/9 / 1/16 | [S15] |
| Basis ETC1S | about 0.3–2.5 on disk | 0.5 opaque (BC1/ETC1) or 1 with alpha (BC3/BC7/ETC2/ASTC) once transcoded | | [S14, S15] |
| Basis UASTC LDR | 8 raw; about 2–7 with RDO+LZ on disk | 1 (BC7/ASTC 4x4) | | [S15, S18] |
| Basis XUASTC LDR 4x4 | 1.15–3.5 on disk | 1 | | [S14] |

Godot's table (with mips) is the same arithmetic: 1024² RGBA8 is 5.33 MiB, against 1.33 MiB VRAM-compressed or Basis [S21].

The engine draws sprites with nearest filtering and no mipmaps (`render.rs` lines 736–740). Memory is therefore just width × height × bytes per pixel. For example, a 2048² atlas is 16 MiB in RGBA8 and 4 MiB in BC7.

**Evidence that these formats hurt pixel art and 2D:**
- Godot 4.7 docs:
  - VRAM Compressed "should be avoided for 2D as it exhibits noticeable artifacts, especially for lower-resolution textures";
  - "Even in 3D, 'pixel art' textures should have VRAM compression disabled";
  - Lossless is "the default and most common compression mode for 2D assets" and recommended for pixel art [S21].
- Unity 6.6, pixel-perfect sprite setup: set Filter Mode to Point and Compression to None [S30]. The Aseprite importer defaults to Compression: None and Filter mode: Point [S31].
- Defold: textures are **not** hardware-compressed by default; compression must be turned on [S32].
- **Format mechanics (why).**
  - BC1 holds 2 endpoints in RGB 5:6:5 and interpolates 2 more, so at most 4 colours per 4x4 block, on one line in RGB space [S21b, S10].
  - BC7 uses 1–3 subsets per block, each "a palette of colors on an approximate line between two endpoints", with 4–7-bit endpoint precision plus p-bits [S11].
  - ETC1S, Basis's small mode, has *one* 5:5:5 base colour per block plus an intensity table and 2-bit selectors: four shades of one hue per 4x4 block [S46].

  A 4x4 pixel-art block often holds an outline, a fill, a highlight and transparency. When its colours don't fit those shapes, they shift, and edges bleed into neighbouring pixels. Nearest-filtered upscaling makes this plainly visible. *No study measuring this on pixel art was found.* The measurement should report the share of pixels, or of 4x4 blocks, that come back **identical**, not only PSNR.
- **Palette recolouring.** Any palette or recolour scheme that relies on exact RGB values, like the CPU recolours in `render.rs`, breaks unless recolouring happens before encoding or in a shader.

---

## 6. Determinism

- **D3D11 functional spec.** For BC formats other than BC6H/BC7, the decoded value must be within `absolute_error + 0.03 × |endpoint difference|`. Values decoding to 0, 1 or −1 must be exact. "For BC6H and BC7, decompression hardware is required to be bit accurate" [S13]. Microsoft's BC7 page says the same [S11].
- **OpenGL BPTC:** "Does this spec require bit-exact decompression? RESOLVED: Yes." [S8].
- **Vendors really differ on BC1.** Fabian Giesen, 2021 [S10]:
  - Intel: 8-bit fixed point;
  - AMD: 6-bit fixed point, BC7-style;
  - NVIDIA: its own formulas, an effective 80.25/256 instead of 1/3 for green.

  All are within D3D's tolerance, but they don't match each other.
- **ETC and ASTC.**
  - "ETC has a bit-exact decode". EAC's final fixed-point value is exact, but its float conversion has options [S12].
  - ASTC names "Bit exact decode" as a design goal "for conformance testing and reproducibility". Its decode precision (FP16 vs UNORM8, 8-bit for sRGB) is fixed by the mode or the `EXT_texture_compression_astc_decode_mode` extension, which forbids decoding at a higher precision than requested [S47].
- **So:** BC7, ETC2 and ASTC texels decode identically on every conformant GPU. BC1 and BC3 do not. Filtering, blending and sRGB conversion add their own differences, but the engine samples nearest at 1:1.
- **Encoders.** Encoding happens at bake time, but bakes should be reproducible.
  - basisu: `-uastc_rdo_m` "Disable RDO multithreading (slightly higher compression, deterministic)", which implies multithreaded UASTC RDO is not deterministic [S15].
  - bc7enc_rdo has `-zt` to turn off RDO multithreading [S19].
  - Bakes should run encoders single-threaded, or per-image deterministic, and record the output hash.
- **CPU transcode (Basis).**
  - The pure-Rust `basisu` claims byte-identical output to the C++ reference: 500 source/target pairs over a corpus, with committed SHA-256 goldens replayed in pure Rust and run on wasm32 and Cortex-M [S16].
  - Its float use goes through correctly-rounded IEEE operations (`sqrt`, `round`, `ceil`, `abs`), which match between std and libm [S48].
  - XUBC7 decode is "fully fixed-point" [S14].
  - A CPU transcode in Rust is therefore a reasonable candidate for "same bytes on every machine". The engine's float ban covers simulations, not asset decoding (AGENTS.md rule 5).

---

## 7. What other engines do

- **Godot 4.7.**
  - Per-texture import mode: Lossless (2D default), Lossy, VRAM Compressed (3D default; S3TC/ETC2, or BPTC/ASTC with "High Quality"), VRAM Uncompressed, and Basis Universal ("very small files", VRAM like VRAM Compressed, "moderate" quality loss).
  - It explicitly advises against VRAM compression for 2D and pixel art [S21].
- **Bevy (main, v0.20.1, 2026-10-28)** [S34]:
  - features `ktx2`, `dds`, `basis-universal` (through the `basis-universal` 0.3 crate), `zstd_rust` (`ruzstd`) or `zstd_c`, and `zlib`;
  - opt-in asset processors: `compressed_image_saver` (BCn for desktop, ASTC for mobile, through `ctt`) and `compressed_image_saver_universal` (Basis);
  - nothing is compressed unless the game turns it on;
  - a third-party `bevy_basisu_loader` exists because the `basis-universal` crate can't target wasm32 [S35].
- **Defold.**
  - Texture profiles map path globs to per-platform formats and compressors (BasisU, ASTC, Uncompressed).
  - The built-in profile is **uncompressed RGBA**.
  - Hardware compression is "lossy", and users are told to test on their own art [S32].
- **Unity.**
  - Desktop guidance: DXT1/BC1 for RGB, BC7 or DXT5 for RGBA.
  - Android: ASTC, ETC2 or ETC as the default, with runtime decompression to RGBA32 when unsupported (more memory).
  - iOS: ASTC; Crunch is available on top of ETC.
  - Pixel art: Compression **None** and Point filtering [S49, S30, S31].
- **Why 2D games often stay uncompressed.**
  - Block formats are lossy on hard edges and exact palettes, the core of pixel art [S21, S11, S46].
  - 2D sprite sets are small, so the absolute VRAM saving is small. Godot: "no meaningful performance gain at their low resolution" [S21].
  - Compressed textures are usually larger on disk than PNG or JPEG unless supercompressed [S5, S20].
  - Web coverage needs two formats or a transcoder [S24, S6].
  - CPU-side tricks (palette swaps, recolouring, reading pixels) need raw RGBA.

---

## 8. Recommendation: what to measure, with what, on Windows GNU

The measurement tool lives in `xtask` or the research repository, never in the shipped engine. The crate versions below were current on crates.io on 2026-12-02 [S4].

**Encode BC1, BC3 and BC7, pure Rust:**
```toml
block_compression = { version = "0.11.0", default-features = false, features = ["bc15", "bc7"] }  # MIT; CPU encode::compress_rgba8 + decode
texpresso = "2.0.2"   # MIT; second BC1/BC3 encoder (squish cluster fit) to cross-check
```
Run BC7 at `BC7Settings::opaque_slow()` / `alpha_slow()`, and at a fast preset, to show the speed and quality trade.

**Decode for quality, pure Rust:**
```toml
bcdec_rs = "0.2.1"          # MIT; BC1-BC7 to RGBA; BC7 matches every GPU
texture2ddecoder = "0.1.2"  # MIT OR Apache-2.0; also ETC2/EAC and ASTC, for mobile targets
```
- For BC1/BC3, also decode with the three vendor formulas from [S10], each a few lines, to report the spread between GPUs.
- Report PSNR and SSIM, the **share of identical pixels and of identical 4x4 blocks**, and bytes:
  - raw blocks;
  - blocks + Zstandard (the `zstd` crate, C through `cc`, or pure-Rust `ruzstd` for decoding only);
  - against PNG and JPEG XL (2203's `jxl-oxide`).

**Basis ETC1S and UASTC.** The encoder is C++, with three options in order of build risk.
1. `basis-universal = "0.3.1"` (MIT OR Apache-2.0, wraps Apache-2.0).
   - Compiles the 2023 Basis sources with `cc` and checked-in bindings, no bindgen, so it is the best bet for MinGW g++.
   - It writes `.basis`, not KTX2, and has no Zstd.
   - Use `-uastc_rdo_m`-equivalent single-threaded settings for reproducible output.
2. `basisu_c_sys = { version = "0.9.1", features = ["encoder"] }`.
   - Basis v2, so ETC1S, UASTC and XUASTC with KTX2 and Zstandard.
   - Needs libclang for bindgen: MSYS2 `mingw-w64-x86_64-clang`. Untested on GNU.
3. Fallback, if neither builds: upstream's prebuilt WASI tool `bin/basisu_st.wasm` (8.5 MB, Apache-2.0) under wasmtime [S14]. It is a download-and-run of a third-party binary, so it is an explicit decision for the caller or Nick, not something to do silently.

Transcode with the pure-Rust **`basisu = "0.1.0"`** (Apache-2.0, `features = ["std", "zstd"]`), native and `wasm32-unknown-unknown`:
- to BC7, BC1, ETC2, ASTC 4x4 and RGBA32;
- time it;
- **record the web build's size increase**, the deciding cost for a shipped loader;
- check that 0.3.1's v1.16-era `.basis` files transcode. Backward compatibility is expected but unverified.

Read and write containers with `ktx2 = "0.5.0"` (Apache-2.0, reader only).

**Avoid on this machine:**
- `intel_tex_2` and `image_dds`'s `encode` feature: no windows-gnu prebuilt;
- `ctt`'s ISPC backends: MSVC `.lib` only;
- `rgbcx`: MPL-2.0.

### What the engine would need to draw such a texture

See §1.4 for details.
1. A patched miniquad: compressed `TextureFormat`s, a block-aware `size()`, and a `glCompressedTexImage2D` upload that keeps texture params. Alternatively, raw GL textures drawn with `draw_mesh`.
2. A JS plugin for the web: `getExtension`, `compressedTexImage2D` from wasm memory, and a supported-formats query.
3. A run-time format choice from what the GPU offers (BC7 on desktop and Windows browsers; ASTC or ETC2 on phones), with an RGBA8 fallback.
4. Atlases with 4-aligned sides and sprites aligned to the 4-pixel grid.
5. Shader recolouring instead of the CPU recolours.
6. If Basis: the `basisu` transcoder behind a cargo feature, off by default (rule 13 of AGENTS.md: the ticket must state its size cost), plus `ktx2`.

Bit-exact formats (BC7, ETC2, ASTC) keep "same pixels on every machine". BC1 and BC3 do not.

---

## Sources

All sources were checked on 2026-12-02.

- [S1] miniquad repository, master `src/graphics.rs`, commits and search: https://github.com/not-fl3/miniquad (raw: https://github.com/not-fl3/miniquad/blob/master/src/graphics.rs).
- [S2] miniquad issue #650, "DXT texture compression": https://github.com/not-fl3/miniquad/issues/650.
- [S3] CptPotato fork compare: https://github.com/not-fl3/miniquad/compare/master...CptPotato:dxt-compression.
- [S4] crates.io API (versions, licenses, dependencies, search): https://crates.io/api/v1/crates/ (for example https://crates.io/api/v1/crates/miniquad, https://crates.io/api/v1/crates/block_compression).
- [S5] MDN, Compressed texture formats: https://developer.mozilla.org/en-US/docs/Web/API/WebGL_API/Compressed_texture_formats.
- [S6] MDN, WebGL best practices: https://developer.mozilla.org/en-US/docs/Web/API/WebGL_API/WebGL_best_practices.
- [S7] EXT_texture_compression_s3tc: https://registry.khronos.org/OpenGL/extensions/EXT/EXT_texture_compression_s3tc.txt.
- [S8] ARB_texture_compression_bptc: https://registry.khronos.org/OpenGL/extensions/ARB/ARB_texture_compression_bptc.txt.
- [S9] WebGL EXT_texture_compression_bptc: https://registry.khronos.org/webgl/extensions/EXT_texture_compression_bptc/.
- [S10] F. Giesen, "GPU BCn decoding" (2021): https://fgiesen.wordpress.com/2021/10/04/gpu-bcn-decoding/.
- [S11] Microsoft, BC7 Format: https://learn.microsoft.com/en-us/windows/win32/direct3d11/bc7-format.
- [S12] Themaister, "Compressed GPU texture formats – a review and compute shader decoders – part 1": https://themaister.net/blog/2020/08/12/compressed-gpu-texture-formats-a-review-and-compute-shader-decoders-part-1/.
- [S13] D3D11.3 Functional Spec §19.5: https://microsoft.github.io/DirectX-Specs/d3d/archive/D3D11_3_FunctionalSpec.htm.
- [S14] Basis Universal README, releases and repository tree, v2.50: https://github.com/BinomialLLC/basis_universal (releases: https://github.com/BinomialLLC/basis_universal/releases).
- [S15] basisu command help: https://github.com/BinomialLLC/basis_universal/blob/master/cmd_help/cmd_help.txt.
- [S16] pure-Rust `basisu` README and tree: https://github.com/marcogomez/basisu.
- [S17] KTX 2.0 specification: https://registry.khronos.org/KTX/specs/2.0/ktxspec.v2.html.
- [S18] Basis wiki, UASTC LDR 4x4 implementation details: https://github.com/BinomialLLC/basis_universal/wiki/UASTC-LDR-4x4-implementation-details.
- [S19] bc7enc_rdo README: https://github.com/richgel999/bc7enc_rdo.
- [S20] Khronos KTX Artist Guide: https://github.com/KhronosGroup/3D-Formats-Guidelines/blob/main/KTXArtistGuide.md.
- [S21] Godot 4.7, Importing images: https://docs.godotengine.org/en/stable/tutorials/assets_pipeline/importing_images.html.
- [S21b] Microsoft, Texture Block Compression in Direct3D 11: https://learn.microsoft.com/en-us/windows/win32/direct3d11/texture-block-compression-in-direct3d-11.
- [S22] A. Pranckevičius, "Texture Compression in 2020": https://aras-p.info/blog/2020/12/08/Texture-Compression-in-2020/. Also "Comparing BCn texture decoders" (2022): https://aras-p.info/blog/2022/06/23/Comparing-BCn-texture-decoders/.
- [S23] (see S5 and S20 on download size).
- [S24] web3dsurvey:
  - https://web3dsurvey.com/webgl2/extensions/WEBGL_compressed_texture_s3tc
  - https://web3dsurvey.com/webgl2/extensions/WEBGL_compressed_texture_s3tc_srgb
  - https://web3dsurvey.com/webgl2/extensions/EXT_texture_compression_bptc
  - https://web3dsurvey.com/webgl2/extensions/EXT_texture_compression_rgtc
  - https://web3dsurvey.com/webgl2/extensions/WEBGL_compressed_texture_etc
  - https://web3dsurvey.com/webgl2/extensions/WEBGL_compressed_texture_astc
  - https://web3dsurvey.com/webgl/extensions/WEBGL_compressed_texture_s3tc
  - https://web3dsurvey.com/webgl/extensions/EXT_texture_compression_bptc
- [S25] Android developers, Target texture compression formats: https://developer.android.com/guide/playcore/asset-delivery/texture-compression.
- [S26] NVIDIA forum, "Support for HW accelerated ETC2 on OpenGL 4.3+": https://forums.developer.nvidia.com/t/support-for-hw-accellerated-etc2-on-opengl-4-3/116878. The AnandTech 2012 OpenGL 4.3 article (https://www.anandtech.com/show/6134/khronos-announces-opengl-es-30-opengl-43-astc-texture-compression-clu/3) now redirects, so it is known only through a search snippet.
- [S27] Basis Universal issue #436: https://github.com/BinomialLLC/basis_universal/issues/436.
- [S28] R. Geldreich, "Universal ASTC (UASTC) Tech Details" (2020-01-25): https://richg42.blogspot.com/2020/01/universal-astc-uastc-tech-details.html.
- [S29] Basis wiki, JPEG for ASTC: https://github.com/BinomialLLC/basis_universal/wiki/JPEG-for-ASTC.
- [S30] Unity 6.6, 2D Pixel Perfect, prepare sprites: https://docs.unity.com/en-us/engine/current/manual/unity2d/2d-urp/2d-pixelperfect/prep-sprites.
- [S31] Unity Aseprite Importer features: https://docs.unity3d.com/Packages/com.unity.2d.aseprite@1.1/manual/ImporterFeatures.html.
- [S32] Defold, Texture profiles: https://defold.com/manuals/texture-profiles/.
- [S33] basis-universal-rs: https://github.com/aclysma/basis-universal-rs (build.rs: https://github.com/aclysma/basis-universal-rs/blob/master/basis-universal-sys/build.rs; issues: https://github.com/aclysma/basis-universal-rs/issues).
- [S34] Bevy cargo features and bevy_image Cargo.toml: https://github.com/bevyengine/bevy/blob/main/docs/cargo_features.md, https://github.com/bevyengine/bevy/blob/main/crates/bevy_image/Cargo.toml.
- [S35] basisu_c_sys, its CI and bevy_basisu_loader: https://github.com/beicause/basisu_c_sys.
- [S36] crates.io dependency lists: https://crates.io/api/v1/crates/{crate}/{version}/dependencies (for example https://crates.io/api/v1/crates/basisu/0.1.0/dependencies).
- [S37] ktx2 crate: https://github.com/BVE-Reborn/ktx2.
- [S38] block_compression: https://github.com/hasenbanck/block_compression (src/encode.rs, src/settings.rs).
- [S39] texpresso: https://github.com/jansol/texpresso.
- [S40] intel-tex-rs-2 (file list, build.rs): https://github.com/Traverse-Research/intel-tex-rs-2.
- [S41] ctt (README, prebuilt tree, ci.yml): https://github.com/cwfitzgerald/ctt.
- [S42] rustbcx: https://github.com/nrp-foundry/rustbcx.
- [S43] bcdec_rs: https://github.com/ScanMountGoat/image_dds/tree/main/bcdec_rs; bcdec: https://github.com/iOrange/bcdec.
- [S44] texture2ddecoder: https://github.com/UniversalGameExtraction/texture2ddecoder.
- [S45] Khronos Data Format Specification 1.3, §22 (ETC2): https://registry.khronos.org/DataFormat/specs/1.3/dataformat.1.3.html.
- [S46] Basis wiki, .basis file format and ETC1S: https://github.com/BinomialLLC/basis_universal/wiki/.basis-File-Format-and-ETC1S-Texture-Video-Specification.
- [S47] KHR_texture_compression_astc_hdr: https://registry.khronos.org/OpenGL/extensions/KHR/KHR_texture_compression_astc_hdr.txt. EXT_texture_compression_astc_decode_mode: https://registry.khronos.org/OpenGL/extensions/EXT/EXT_texture_compression_astc_decode_mode.txt.
- [S48] basisu `mathf.rs`: https://github.com/marcogomez/basisu/blob/main/basisu/src/mathf.rs.
- [S49] Unity, Choose a texture format by platform: https://docs.unity3d.com/6000.2/Documentation/Manual/texture-choose-format-by-platform.html.

**Not reachable on the day:** the Khronos OpenGL wiki and gpuinfo.org (opengl and opengles) answer with Cloudflare challenges or HTTP 403, so desktop and GLES extension-coverage percentages come from Android's guide and web3dsurvey instead.
