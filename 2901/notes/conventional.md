# Ticket 2901: conventional encoders, metrics and JPEG XL facts

Research for ticket 2901: the encoders and quality metrics a `cargo xtask`
measurement tool needs (never shipped), on Windows 11 with the GNU toolchain
(`x86_64-pc-windows-gnu`, MSYS2 mingw-w64 gcc/g++, no MSVC), and the facts
about JPEG XL itself.

Every source below was read on **2026-12-02** ("checked 2026-12-02" is
written once per source line as `[checked 2026-12-02]`). Versions and dates
come from the crates.io API (`https://crates.io/api/v1/crates/<name>`, which
publishes each version's Cargo.toml `license` field, features and
dependencies) unless another URL is given. "Pure Rust" means no C/C++ and no
assembler in the build. Nothing was downloaded, installed or built; build
claims are read from build scripts, READMEs and CI files, not tried.

**Already in the engine's build** (`Cargo.lock`): `image` 0.25.10, `png`
0.18.1 and 0.17.16, `fdeflate` 0.3.7, `image-webp` 0.2.4, `zune-jpeg`
0.5.15, `zune-core` 0.5.3, `qoi` 0.4.1, `jxl-oxide` 0.12.6 and its `jxl-*`
crates. None of the encoders or metrics below is in it (no `oxipng`,
`zopfli`, `libdeflater`, `jpeg-encoder`, `mozjpeg`, `libwebp-sys`, `ravif`,
`rav1e`, `rav1d`, `ssimulacra2`, `butteraugli`).

**The engine's license gate** (`deny.toml`, `[licenses] allow`): MIT,
MIT-0, Apache-2.0, Apache-2.0 WITH LLVM-exception, BSD-2-Clause,
BSD-3-Clause, 0BSD, ISC, Zlib, BSL-1.0, Unicode-3.0, Unicode-DFS-2016,
CC0-1.0, Unlicense, OFL-1.1. So **IJG** (jpeg-encoder, mozjpeg), **MPL-2.0**
(avif-parse), **GPL-3.0** (jpegxl-rs) and **AGPL-3.0** (every imazen `zen*`
crate) are not on it. That gates any crate added to the engine workspace,
the xtask included. A separate repository with its own `deny.toml` can make
its own (still permissive) choice.

---

## 1. JPEG XL encoding

### 1.1 libjxl / `cjxl` (the reference)

- **Latest:** libjxl **v0.13.0**, released 2026-11-11 (previous: v0.12.0,
  2026-07-01). https://github.com/libjxl/libjxl/releases/tag/v0.13.0
  [checked 2026-12-02]
- **License:** BSD-3-Clause
  (https://raw.githubusercontent.com/libjxl/libjxl/v0.13.0/LICENSE), plus a
  royalty-free patent grant from Google in `PATENTS`
  (https://raw.githubusercontent.com/libjxl/libjxl/v0.13.0/PATENTS)
  [checked 2026-12-02].
- **What 0.13.0 changes for us:** "rewrote LZ77 implementation for lossless
  image compression (#4928)", "re-enabled squeezed delta palette (#4930)",
  and "fixed mingw32 build (#4940)" (the PR only drops `libavif` from the
  MSYS2 mingw32 CI job).
  https://raw.githubusercontent.com/libjxl/libjxl/v0.13.0/CHANGELOG.md
  [checked 2026-12-02]. Measure with 0.13.0 and record the version: the
  op111 comparison (§7.3) saw cjxl 0.12.0 write screenshots up to 45%
  larger than 0.11.1.

**Official Windows binaries** (GitHub release assets, sizes from the GitHub
API https://api.github.com/repos/libjxl/libjxl/releases [checked 2026-12-02]):

| Asset | Bytes | CRT |
|---|---:|---|
| `jxl-x64-windows-static.7z` | 8,196,177 | static |
| `jxl-x64-windows-static.zip` | 40,648,942 | static |
| `jxl-x64-windows.7z` | 4,896,445 | dynamic |
| `jxl-x64-windows.zip` | 23,641,931 | dynamic |
| `jxl-linux-x86_64-static.tar.lz` (for Linux CI) | 4,112,139 | n/a |

URL pattern: `https://github.com/libjxl/libjxl/releases/download/v0.13.0/<asset>`.

- **How they are built:** vcpkg 2025.10.17, `cmake ... -T ClangCL`,
  `-DJPEGXL_ENABLE_TOOLS=ON -DJPEGXL_ENABLE_DEVTOOLS=ON`, triplets
  `x64-windows-static` and `x64-windows`.
  https://raw.githubusercontent.com/libjxl/libjxl/v0.13.0/.github/workflows/release.yaml
  [checked 2026-12-02]
- **Do they need the MSVC runtime DLLs?** The vcpkg triplet
  `x64-windows-static` sets `VCPKG_CRT_LINKAGE static`, so the static
  build links the C runtime in and needs **no** Visual C++ redistributable.
  `x64-windows` sets `VCPKG_CRT_LINKAGE dynamic`, so that build needs
  `vcruntime140.dll`/`msvcp140.dll` (the VC++ redistributable) besides the
  DLLs it ships.
  https://raw.githubusercontent.com/microsoft/vcpkg/2025.10.17/triplets/x64-windows-static.cmake
  and .../x64-windows.cmake [checked 2026-12-02]. This is inferred from the
  triplets, not checked on the binaries. Running a prebuilt MSVC-built
  `.exe` needs no MSVC toolchain.
- **Dev tools in the zip:** `JPEGXL_ENABLE_DEVTOOLS=ON` adds `ssimulacra2`
  and `butteraugli_main` to the installed tool binaries
  (`tools/CMakeLists.txt` lines 175–200 and 312–345,
  https://raw.githubusercontent.com/libjxl/libjxl/v0.13.0/tools/CMakeLists.txt
  [checked 2026-12-02]). The release zip should therefore carry reference
  `ssimulacra2.exe` and `butteraugli_main.exe` to check the Rust metrics
  against. That is inferred from the build files; nothing was downloaded.
  `cjpegli` is no longer built by libjxl 0.13; jpegli lives in
  https://github.com/google/jpegli (BSD-3-Clause, no GitHub releases)
  [checked 2026-12-02].
- **A windows-gnu-native cjxl:** MSYS2 `mingw-w64-x86_64-libjxl`
  **0.13.0-1**, built 2026-11-12, BSD-3-Clause, 17.71 MB installed. It
  ships `cjxl.exe`, `djxl.exe`, `jxlinfo.exe` and `jxltran.exe`, and links
  MSYS2's brotli, highway, lcms2, libjpeg-turbo, libpng, giflib, openexr and
  libwinpthread. https://packages.msys2.org/packages/mingw-w64-x86_64-libjxl
  [checked 2026-12-02]. Install with `pacman -S mingw-w64-x86_64-libjxl`.
  libjxl's own CI builds on MSYS2 `mingw64` and `clang64` with Ninja
  (https://raw.githubusercontent.com/libjxl/libjxl/v0.13.0/.github/workflows/build_test_msys2.yml
  [checked 2026-12-02]).

**cjxl options** (https://raw.githubusercontent.com/libjxl/libjxl/v0.13.0/tools/cjxl_main.cc
and https://raw.githubusercontent.com/libjxl/libjxl/v0.13.0/doc/encode_effort.md
[checked 2026-12-02]):

- `-d/--distance` 0.0–25.0 in JND units. 0.0 is "mathematically lossless,
  default for JPEG/GIF input"; 1.0 is "visually lossless, default for other
  input"; the recommended range is 0.5–3.0. `-q/--quality` 0–100 maps to
  distance (100 is lossless, 90 visually lossless, recommended 68–96).
- `-e/--effort` 1–10, default 7. e11 needs `--allow_expert_options` and is
  for lossless only. `-d 0` from a PNG is **Modular** lossless (lossless
  coding is Modular mode). `-m 0|1` forces VarDCT or Modular.
  `-j/--lossless_jpeg` (default 1) transcodes a JPEG input losslessly,
  through VarDCT.
- **Effort ladder for lossless (Modular):**
  - e1: fast-lossless; fixed YCoCg RCT and ClampedGradient predictor;
    simple palette detection; no MA tree; Huffman; RLE-only LZ77.
  - e2: global channel palette, fixed MA tree, ANS.
  - e3: fixed Weighted predictor.
  - e4: tries both predictors; learned MA tree.
  - e5: adds patches, local palette and local RCTs.
  - e6–e9: more RCTs, MA-tree properties and WP parameters.
  - e10: global MA tree, all predictors, no chunked encoding.
  - e11: tries several e10 configurations.
- **Effort ladder for lossy (VarDCT):**
  - e1–e2: 8×8 only ("basically XYB jpeg with ANS").
  - e3: better ANS.
  - e4: coefficient reordering.
  - e5: variable blocks, adaptive quantization, gaborish, chroma-from-luma.
  - e6: error diffusion and full block heuristics.
  - e7: adds patches.
  - e8–e9: Butteraugli iterations.
  - e10: more thorough adaptive quantization and iterative downsampling.
  - The libjxl docs warn that for lossless, "e2 can be better than e3 for
    non-photographic images".
- **Useful for game art:**
  - `--faster_decoding 0..4` trades density for decode speed.
  - `--patches 0|1`.
  - `--resampling 1|2|4|8` with `--already_downsampled` and
    `--upsampling_mode 0` ("nearest neighbor (useful for pixel art)") stores
    pixel art at its native grid and has the decoder upscale it.
  - `--num_threads`.
  - Whether jxl-oxide 0.12.6 honours `upsampling_mode 0` is **not
    verified**: test it.

### 1.2 `jpegxl-rs` / `jpegxl-sys` / `jpegxl-src` (bindings to libjxl)

- `jpegxl-rs` **0.17.0+libjxl-0.13.0** (2026-11-21) and `jpegxl-sys`
  0.14.0+libjxl-0.13.0 (2026-11-21) are **GPL-3.0-or-later**, so the gate
  denies them. https://crates.io/crates/jpegxl-rs,
  https://github.com/inflation/jpegxl-rs [checked 2026-12-02]
- `jpegxl-src` **0.13.0** (2026-11-21) is **BSD-3-Clause**: Cargo.toml says
  so, and so does its LICENSE file
  (https://raw.githubusercontent.com/inflation/jpegxl-rs/master/jpegxl-src/Cargo.toml,
  .../jpegxl-src/LICENSE [checked 2026-12-02]). Its `src/lib.rs` still
  carries a GPL header comment, an inconsistency worth noting.
- **Build:** it vendors libjxl (crate size 4,992,627 bytes) and builds it
  with the `cmake` crate, so it needs CMake, a C++ compiler and a generator
  (Ninja or make). Its `build()` maps `("windows", _, "gnu", _)` to linking
  `stdc++` (and `c++` for gnullvm), so **windows-gnu is handled in code**.
  jpegxl-rs's CI matrix is ubuntu, macos, `windows-latest` (MSVC) and arm,
  with **no windows-gnu job**.
  https://raw.githubusercontent.com/inflation/jpegxl-rs/master/jpegxl-src/src/lib.rs,
  https://raw.githubusercontent.com/inflation/jpegxl-rs/master/.github/workflows/ci.yml
  [checked 2026-12-02]. Verdict: plausible on windows-gnu with MSYS2
  `mingw-w64-x86_64-cmake` 4.5.1-1 and `mingw-w64-x86_64-ninja` 1.13.2-1
  (https://packages.msys2.org/packages/mingw-w64-x86_64-cmake [checked
  2026-12-02]), untested.
- **Permissive alternatives over the same libjxl:**
  - `gamut-jxl-sys` 0.1.1 (MIT OR Apache-2.0, 2026-10-23): hand-written FFI
    over `jpegxl-src =0.12.0`, built with cmake.
  - `jxl-sys` 0.1.13+libjxl-0.13.0 (MIT OR Apache-2.0, 2026-12-01): cmake,
    and it runs **bindgen at build time**, so it needs libclang. Its
    build.rs special-cases MSVC only
    (https://raw.githubusercontent.com/zetier/jxl-sys/main/build.rs
    [checked 2026-12-02]).
  - `kettle-jxl` 0.1.0 (MIT OR Apache-2.0, 2026-11-11): binds the
    **system** libjxl through pkg-config, which MSYS2's package provides.
  - For a measurement tool, calling the `cjxl` binary is simpler than any
    binding, and it is the reference.

### 1.3 Pure-Rust JPEG XL encoders on crates.io today

Searched crates.io for "jxl", "jpegxl", "jpeg-xl" and "jpeg xl"
(https://crates.io/api/v1/crates?q=jxl and so on [checked 2026-12-02]).
Every encoder found:

| Crate | Version (date) | License | Lossless | Lossy | Notes |
|---|---|---|---|---|---|
| **`jixel`** | 0.5.14 (2026-11-27), 55 releases since 2026-05-27, ~122k downloads | **BSD-3-Clause OR Apache-2.0** | yes | yes | See below |
| `zune-jpegxl` | 0.5.3 (2026-11-29) | MIT OR Apache-2.0 OR Zlib | yes, fast-lossless only | no | Port of libjxl's fast-lossless (e1 class) |
| `jflib-img-jxl-enc` | 0.2.1 (2026-11-16), 199 downloads | (MIT OR Apache-2.0) AND BSD-3-Clause | yes | yes | Port of libjxl 0.11.1's encoder inside the JFLib framework |
| `jpxl-encode` (JPXL) | 0.3.0 (2026-09-08) | MIT | yes | yes, RGB only | **No alpha**: rejects non-opaque alpha |
| `jxl-encoder` (imazen) | 0.3.4 (2026-10-25) | **AGPL-3.0-only** OR commercial | yes | yes | Denied |
| `zenjxl` (imazen) | 0.2.1 | AGPL-3.0-only OR commercial | | | Wraps `jxl-encoder`; denied |
| `ferrisma-libjxl` | 0.1.0 (2026-11-27) | BSD-3-Clause AND MIT AND Apache-2.0 WITH LLVM-exception | one fixed config | no | Its public encoder API "encodes no pixels yet"; not usable |

Decoders only, with no encoder: `jxl` (jxl-rs) 0.8.0, `oxideav-jpegxl`,
`rff-codec-jxl`, the `ps-jxl-*`/`malmal-*` forks of jxl-oxide.

**`jixel`** (https://github.com/awxkee/jixel, https://docs.rs/jixel/latest/jixel/
[checked 2026-12-02]):

- **Origin:** by Radzivon Bartoshyk. The README calls it "ported and
  reworked from libjxl/libjxl-tiny".
- **Pure Rust:** no `build.rs`. Its dependencies are `msssim-lite`, and
  optionally `cvvdp-lite` and `ssimu2-lite`, all by the same author, all
  BSD-3-Clause OR Apache-2.0, and none has dependencies of its own.
  MSRV 1.94.
- **Features:** default `["avx","neon","sse","wasm","splines","extraslow"]`.
  `extraslow` pulls `cvvdp-lite` and `ssimu2-lite`. The SIMD uses
  `std::arch`, so windows-gnu is plausible.
- **API:**
  - Functions: `encode_image`, `encode_image_with_alpha` (8/10/12/16-bit,
    f16/f32, gray, CMYK), `encode_fast_lossless`, `encode_jpeg_lossless`.
  - `EncodeConfig` fields: `lossless`, `near_lossless`, `distance`,
    `with_quality` (a 0–100 scale like libjpeg's), `speed`, `arbiter`
    (the metric the lossy encoder tunes for; default SSIMULACRA2),
    `decoding_speed`, `patches`, `upsampling` (lossless: "codes
    integer-upscaled content at its cell grid", relevant to pixel art),
    `num_threads` (default `available_parallelism()`), progressive options
    and more.
  - Default `speed` is `Speed::Fast`; default `lossless` is false (from
    `src/encode_image.rs` lines 682–716).
  - `Speed` tiers: UltraFast, Fastest, Fast, Medium, MediumSlow, Slow,
    ExtraSlow. They are **not** mapped to cjxl efforts.
- **Watch out:** the `function_fields` field defaults to true and works at
  Medium speed and above. The field `function_fields_portable` (default
  false) is documented as "Keep `function_fields` to syntax jxl-oxide 0.12.6
  decodes". So with defaults at Medium+, the output **may not decode in the
  engine's jxl-oxide 0.12.6**. Set `function_fields_portable = true` (or
  turn `function_fields` off), and round-trip every file through jxl-oxide
  0.12.6.
- **Quality vs cjxl:** **none published**. The repository has `stats` and
  `meanstats` tools whose script compares against libjxl at efforts 3, 6
  and 7 with butteraugli, SSIMULACRA2 and CVVDP
  (https://raw.githubusercontent.com/awxkee/jixel/master/stats.sh [checked
  2026-12-02]), but no results are committed in the README.
- **Determinism** across thread counts is not documented.

**`zune-jpegxl`** (https://docs.rs/zune-jpegxl/latest/zune_jpegxl/ [checked
2026-12-02]):

- What its docs say: "a small POC encoder for JPEG-XL format based on the
  POC over at the libjxl crate"; lossless; up to 16 bits and 4 channels; no
  palette.
- Its `encoder.rs` is libjxl's `fast_lossless_*` code, and `effort` (0–127)
  sets how many rows it samples for its histograms
  (https://raw.githubusercontent.com/etemesi254/zune-image/dev/crates/zune-jpegxl/src/encoder.rs
  [checked 2026-12-02]).
- Pure Rust. Its only dependency is `zune-core ^0.5.4`; the lock has 0.5.3,
  so adding it bumps that compatibly.
- libjxl's own fast-lossless README says its compression "is slightly worse
  than PNG for 8-bit nonphoto content"
  (https://raw.githubusercontent.com/libjxl/libjxl/v0.13.0/tools/fast_lossless/README.md
  [checked 2026-12-02]). Expect it to **lose to oxipng on pixel art and
  UI**. It is the "e1" row, not a contender.

**`jflib-img-jxl-enc`** (README at
https://crates.io/api/v1/crates/jflib-img-jxl-enc/0.2.1/readme [checked
2026-12-02]):

- What its README says: "a port of the encoder of libjxl 0.11.1 ... in plain
  Rust, without the standard library and without a line of unsafe code".
- Efforts 1–9 as in libjxl. Lossless uses palettes, RCTs, WP, learned trees,
  and LZ77 at e8+. Lossy uses VarDCT with the butteraugli loop at e8–9.
  Patches.
- "the file is the same byte for byte for any number of threads".
- 8-bit samples only; alpha yes; no animation.
- It drags in the whole JFLib framework (`jflib-rt`, `-plat`, `-simd`,
  `-gfx`..., all MIT OR Apache-2.0, MSRV 1.98) and works on JFLib surfaces.
- Three releases, first on 2026-11-08, so very new. Windows-gnu is unknown,
  because `jflib-plat` is a platform layer.

**`jxl-encoder` (imazen)** is the only one with a published comparison to
cjxl (https://raw.githubusercontent.com/imazen/jxl-encoder/main/README.md
[checked 2026-12-02]):

- Scoreboard of 280 cells vs cjxl 0.12.0: cjxl dominates 38%, mixed 32%,
  jxl-encoder dominates 28%.
- 8-bit lossless at e6: mean −10.7% bytes vs cjxl.
- Wall time is 1.1–10.8× cjxl.
- It is **AGPL** and denied. Quote it only as evidence that a pure-Rust
  encoder can reach cjxl's density.

### 1.4 What to measure

- **Reference rows:** cjxl 0.13.0 at
  - `-d 0 -e 1/2/3/7/9/10`;
  - `-d 0.5/1/2/3 -e 7` (and `-e 9`);
  - for pixel art, `-d 0` with `--resampling N --already_downsampled
    --upsampling_mode 0`.
- **Pure-Rust candidate rows:** `jixel` at
  - `with_lossless(true)` at Fast and Slow speed;
  - `with_distance(1.0)` at Fast and Slow;
  - with `function_fields_portable = true`.
- **e1 row:** `zune-jpegxl`.
- **Every output:** decode with jxl-oxide 0.12.6; require exact pixels for
  lossless.

---

## 2. PNG optimization: `oxipng`

- **`oxipng` 10.2.1** (2026-09-02), **MIT**, MSRV 1.88.
  https://crates.io/crates/oxipng, https://github.com/oxipng/oxipng
  [checked 2026-12-02]
- **Features:**
  - Default is `["binary","parallel","zopfli"]`. The others are
    `freestanding`, `system-libdeflate` and `sanity-checks`.
  - The README recommends turning `binary` off for library use: "it has to
    be done by disabling default features and specifying the desired ones".
    Its example also names `filetime`, which **no longer exists** in 10.2.1.
    https://raw.githubusercontent.com/oxipng/oxipng/master/README.md
    [checked 2026-12-02]
  - Use `oxipng = { version = "10.2.1", default-features = false, features = ["parallel", "zopfli"] }`.
- **`libdeflater` is a required dependency.** `libdeflater` 1.26.1
  (Apache-2.0) uses `libdeflate-sys` 1.26.1, which compiles libdeflate's C
  with the `cc` crate (no cmake). So oxipng needs a C compiler, which
  MSYS2's gcc provides. libdeflate supports "gcc: v4.9 and later".
  https://raw.githubusercontent.com/libdeflater/libdeflater/master/libdeflate-sys/build.rs,
  https://raw.githubusercontent.com/ebiggers/libdeflate/master/README.md
  [checked 2026-12-02]. Plausible on windows-gnu.
- **`zopfli` 0.8.4** (2026-10-11), **Apache-2.0**, **pure Rust**
  (dependencies: bumpalo, crc32fast, simd-adler32, log). Optional in
  oxipng. https://crates.io/crates/zopfli [checked 2026-12-02]
- **Options** (https://docs.rs/oxipng/10.2.1/oxipng/struct.Options.html,
  .../enum.Deflater.html [checked 2026-12-02]):
  - `Options::from_preset(0..=6)` and `Options::max_compression()`.
  - `deflater` is `Deflater::Libdeflater { compression: 0..=12 }` (the
    default) or `Deflater::Zopfli(ZopfliOptions)`.
  - Also `filters`, `optimize_alpha` (off by default; changes fully
    transparent pixels), `bit_depth_reduction`, `color_type_reduction`,
    `palette_reduction`, `grayscale_reduction`, `strip`, `fast_evaluation`,
    `timeout`.
  - Rows to measure: `from_preset(2)` (the default), `max_compression()`,
    and max plus Zopfli. Keep `optimize_alpha` off when the pixels must be
    "identical".

---

## 3. Lossy JPEG

- **`jpeg-encoder` 0.7.1** (2026-07-27), pure Rust.
  https://crates.io/crates/jpeg-encoder,
  https://github.com/vstroebel/jpeg-encoder [checked 2026-12-02]
  - **License:** Cargo.toml says `(MIT OR Apache-2.0) AND IJG`. The repo
    has `LICENSE-IJG`, and `src/fdct.rs` "was part of the Independent JPEG
    Group's software" (https://raw.githubusercontent.com/vstroebel/jpeg-encoder/main/Cargo.toml
    [checked 2026-12-02]). IJG is permissive but **not on the engine's
    allow list**, so using it in the engine workspace needs a
    `[licenses.exceptions]` entry.
  - **Features:** `std` (default) and `simd` (AVX2; adds unsafe). no_std is
    possible.
  - **Options:** `set_quality` 1–100, `set_sampling_factor` (chroma
    subsampling), `set_progressive` with `set_progressive_scans`,
    `set_optimized_huffman_tables`, `set_quantization_tables`,
    `set_restart_interval`, `add_icc_profile`
    (https://docs.rs/jpeg-encoder/0.7.1/jpeg_encoder/struct.Encoder.html
    [checked 2026-12-02]).
  - It is a libjpeg-class encoder, with no trellis quantization.
- **`mozjpeg` 0.10.13** (2025-02-18, **IJG**) over **`mozjpeg-sys` 2.2.3**
  (2025-02-10; `IJG AND Zlib AND BSD-3-Clause`; 2.2.4-beta.1 is a
  pre-release). https://crates.io/crates/mozjpeg,
  https://crates.io/crates/mozjpeg-sys [checked 2026-12-02]
  - **Build:** C through `cc`. The default features are
    `["parallel","unwinding","nasm_simd"]`, and `nasm_simd` needs **nasm**
    ("Requires nasm and a C compiler" says the crate description; README:
    https://raw.githubusercontent.com/kornelski/mozjpeg-sys/main/README.md
    [checked 2026-12-02]). `default-features = false` builds plain C
    without nasm, which is slower. Alternatively MSYS2 has
    `mingw-w64-x86_64-nasm` 3.02-1
    (https://packages.msys2.org/packages/mingw-w64-x86_64-nasm [checked
    2026-12-02]). Plausible on windows-gnu.
  - **Options:** `set_quality` ("60-80 are recommended"),
    `set_progressive_mode`, `set_optimize_scans`, `set_optimize_coding`,
    `set_use_scans_in_trellis`, `set_smoothing_factor`,
    `set_chroma_sampling_pixel_sizes`, `set_luma_qtable`/`set_chroma_qtable`
    (https://docs.rs/mozjpeg/0.10.13/mozjpeg/compress/struct.Compress.html
    [checked 2026-12-02]).
- **Not usable:** `jpegli-rs` 0.12.0 (pure-Rust jpegli port) is
  AGPL-3.0-or-later. `zenjpeg` 0.8.4 is AGPL-3.0-only OR commercial.

---

## 4. WebP

- **`image-webp` 0.2.5**, **published 2026-12-02 (today)**, MIT OR
  Apache-2.0, pure Rust, MSRV 1.80.1.
  https://crates.io/crates/image-webp [checked 2026-12-02]
  - The changelog says 0.2.5 "Added initial support for lossy encoding via
    `EncoderParams`" and "Made lossless encoder output deterministic when
    Huffman code lengths are tied"
    (https://raw.githubusercontent.com/image-rs/image-webp/main/CHANGES.md
    [checked 2026-12-02]). So it is **no longer lossless-only**.
  - `EncoderParams { use_predictor_transform, use_lossy, lossy_quality: u8 }`;
    quality is 0–100 and defaults to 95. There is no method/effort knob
    (https://docs.rs/image-webp/0.2.5/image_webp/struct.EncoderParams.html
    [checked 2026-12-02]).
  - README: the encoder "is relatively basic which makes it very fast, but
    it doesn't get as good compression ratios as libwebp can"
    (https://raw.githubusercontent.com/image-rs/image-webp/main/README.md
    [checked 2026-12-02]).
  - The engine pins 0.2.4 for decoding; 0.2.5 is a compatible bump.
- **libwebp (the reference):** **1.6.0** is the latest tag
  (https://api.github.com/repos/webmproject/libwebp/tags [checked
  2026-12-02]).
  - **`libwebp-sys` 0.14.5** (2026-11-28, MIT; libwebp itself is
    BSD-3-Clause) builds the bundled libwebp 1.6.0 statically "using the
    `cc` crate. A C compiler is required; CMake is not". It ships
    pregenerated bindings, so no libclang is needed unless
    `generate-bindings` is on. Features `std`, `parallel`, `system-dylib`,
    `sse41`, `avx2`, `neon`.
    https://raw.githubusercontent.com/NoXF/libwebp-sys/master/README.md,
    .../build.rs [checked 2026-12-02]. Plausible on windows-gnu.
  - The **`webp` crate 0.3.1** (2025-08-29, MIT OR Apache-2.0) still
    depends on `libwebp-sys ^0.9.3`, an older bundled libwebp. For the
    measurement, prefer `libwebp-sys` 0.14.5's `WebPConfig` directly, or the
    `cwebp` binary.
  - **`cwebp` binaries:**
    - `libwebp-1.6.0-windows-x64.zip`, 4,106,264 bytes,
      https://storage.googleapis.com/downloads.webmproject.org/releases/webp/libwebp-1.6.0-windows-x64.zip
      [checked 2026-12-02]. Its CRT linkage is unknown: libwebp's
      `Makefile.vc` defaults to `/MD` unless `RTLIBCFG=static`.
    - MSYS2 `mingw-w64-x86_64-libwebp` 1.6.0-1.
  - **Options (cwebp):** `-q` 0–100 (default 75); `-m` speed/size trade-off
    0–6; `-lossless`; `-z 0..9` (lossless preset level); `-near_lossless`;
    `-exact` ("Preserve RGB values in transparent area"); `-sharp_yuv`;
    `-preset`; `-alpha_q`.
    https://developers.google.com/speed/webp/docs/cwebp [checked
    2026-12-02]. For "identical" lossless use `-lossless -exact`.
- **Other pure-Rust lossy WebP encoders** (all new; quality behind
  libwebp):
  - `webp-lossy` 0.1.0 (2026-11-27, MIT OR Apache-2.0).
  - `tiny-webp` 0.1.1 (MIT OR Apache-2.0). At q75 its own table records
    0.78–1.59× cwebp's bytes on most fixtures, up to 13.1× on alpha
    (https://raw.githubusercontent.com/hey-jj/tiny-webp/main/README.md
    [checked 2026-12-02]).
  - `oxideav-webp` 0.3.2 (MIT).
  - `webp-rust` 0.5.0 (MIT).
  - `gamut-webp` 0.3.1 (MIT OR Apache-2.0).
  - `zenwebp` 0.4.6 is AGPL and denied.

---

## 5. AVIF (a reference row; the engine does not ship it)

**Encoder: `ravif` 0.13.0** (2026-01-19), **BSD-3-Clause**, over
**`rav1e` 0.8.1** (2025-06-16, BSD-2-Clause).

- https://crates.io/crates/ravif,
  https://raw.githubusercontent.com/kornelski/cavif-rs/main/ravif/Cargo.toml
  [checked 2026-12-02]
- **Features:** default `["asm","threading"]`. `asm` turns on `rav1e/asm`,
  which uses `nasm-rs` and needs **nasm**. ravif already depends on rav1e
  with `default-features = false`, so
  `ravif = { version = "0.13.0", default-features = false, features = ["threading"] }`
  is **pure Rust, with no nasm** (slower).
- **Other dependencies:** `avif-serialize` 0.8.9 (BSD-3-Clause), `imgref`
  (CC0-1.0 OR Apache-2.0), `loop9` (MIT), `rgb`, `rayon`. rav1e brings
  `v_frame` (BSD-2-Clause), `av-scenechange` (MIT AND BSD-2-Clause AND ISC),
  `bitstream-io` (MIT/Apache-2.0).
- **Options** (cavif README,
  https://raw.githubusercontent.com/kornelski/cavif-rs/main/README.md
  [checked 2026-12-02]):
  - quality 1–100 (default 80);
  - speed 1–10 (default 4; "7 and above degrade compression
    significantly");
  - alpha quality;
  - colour model YCbCr or RGB;
  - depth 8 or 10.
  - "There is **no lossless compression support**."

**Decoders to read AVIF back:**

| Crate | Version (date) | License | Build | windows-gnu |
|---|---|---|---|---|
| `avif-decode` | 3.0.0 (2026-09-20), MSRV 1.98 | BSD-3-Clause | On x86/x86_64 it depends on `rav1d` 1.1.0 **with default features (asm)**: needs **nasm ≥ 2.14** and `cc`. It also depends on **`avif-parse` 2.1.0, MPL-2.0**, which the gate denies. | Plausible with MSYS2 nasm |
| `rav1d` | 1.1.0 (2025-05-07) | BSD-2-Clause | `asm` is default; the build panics "Make sure you have nasm installed or disable the "asm" feature" | `default-features = false, features = ["bitdepth_8","bitdepth_16"]` is pure Rust |
| `dav1d` | 0.12.1 (2026-11-28) | MIT (bindings); dav1d is BSD-2-Clause | `dav1d-sys` 0.9.1 finds a **system** libdav1d through `system-deps`/pkg-config | MSYS2 `mingw-w64-x86_64-dav1d` 1.5.5-1 |
| **`av1oxide`** | 0.6.1 (2026-11-30) | BSD-2-Clause | **Pure stable Rust**, with its own AVIF/ISOBMFF reader. Claims "156 still images and 6 animated sequences matched bit for bit" against libavif 1.4.2. | Yes, but **MSRV 1.100.1**, above the engine's pinned 1.100.0 |
| `avifdec` (binary) | libavif 1.4.2 (MSYS2 `mingw-w64-x86_64-libavif` 1.4.2-2) | BSD-2-Clause | External tool | Yes |

Sources for the table [all checked 2026-12-02]:

- https://raw.githubusercontent.com/kornelski/avif-decode/main/Cargo.toml
- https://raw.githubusercontent.com/memorysafety/rav1d/main/build.rs
- https://crates.io/crates/avif-parse
- https://crates.io/crates/dav1d-sys
- https://raw.githubusercontent.com/hakantr/av1oxide/main/README.md
- https://packages.msys2.org/packages/mingw-w64-x86_64-dav1d
- https://packages.msys2.org/packages/mingw-w64-x86_64-libavif

`rav1d-safe` 0.6.0 and `zenavif` are AGPL, and denied.

---

## 6. Quality metrics in Rust

| Metric | Crate | Version (date) | License | Pure Rust | Notes |
|---|---|---|---|---|---|
| PSNR | own code | — | — | — | MSE over the RGB(A) bytes; write it ourselves |
| SSIM | own code (Wang et al. 2004, 11×11 Gaussian with σ 1.5, on luma) | — | — | — | About 100 lines; full control of windowing on small sprites |
| SSIM / MS-SSIM | `blazediff-ssim` | 6.2.1 (2026-11-16) | MIT | yes, **zero dependencies** by default | "held to the reference MATLAB scripts". It downsamples to about 256 px on the short edge, as MATLAB's `ssim.m` does, so it treats small sprites differently from big backdrops. MS-SSIM needs at least 176 px. |
| SSIM | `image-compare` | 0.5.0 (2025-08-18) | MIT | yes (`image` 0.25, `rayon`) | Gray and RGB SSIM, RMS |
| SSIM | `msssim-lite` | 0.1.1 (2026-11-13) | BSD-3-Clause OR Apache-2.0 | yes | Block-window MS-SSIM "for encoder decisions", not the reference definition |
| **SSIMULACRA 2** | **`ssimulacra2`** (rust-av) | 0.5.1 (2024-12-29) | **BSD-2-Clause** | yes (`yuvxyb` MIT, `num-traits`, `thiserror`, optional `rayon`) | The usual Rust implementation; no release for two years |
| SSIMULACRA 2 | `fast-ssim2` (imazen) | 0.9.1 (2026-11-01) | BSD-2-Clause AND BSD-3-Clause AND MIT | yes, SIMD (`archmage`/`magetypes`/`zenpixels`, all MIT OR Apache-2.0) | Scalar and SIMD give "identical scores"; spot-tested against the Cloudinary/libjxl tool |
| SSIMULACRA 2 | `ssimu2-lite` | 0.1.4 (2026-11-13) | BSD-3-Clause OR Apache-2.0 | yes, dependency-free | jixel's author |
| **Butteraugli** | **`butteraugli`** (imazen) | 0.9.3 (2026-05-28) | **BSD-3-Clause** | yes (`archmage`, `magetypes`, `imgref`, `rgb`, optional `rayon`) | "Scores are validated against libjxl's `butteraugli_main` to within FMA rounding noise". The README's `Numerics::LibjxlExact` and cache API may be from unreleased 0.9.4; check docs.rs for 0.9.3. |
| — | `dssim` / `dssim-core` | 3.5.1 | **AGPL-3.0** | — | **Denied**, as the brief says |
| — | `iqa` | 1.2.1 | MIT OR Apache-2.0 | **no**: its `ssimulacra2` and `butteraugli` features compile C through `cc` | Not needed |

Sources for the table [all checked 2026-12-02]:

- https://crates.io/crates/ssimulacra2,
  https://raw.githubusercontent.com/rust-av/ssimulacra2/main/README.md
- https://raw.githubusercontent.com/imazen/fast-ssim2/main/README.md
- https://raw.githubusercontent.com/awxkee/ssimu2-lite/master/README.md
- https://raw.githubusercontent.com/imazen/butteraugli/main/README.md
- https://raw.githubusercontent.com/teimurjan/blazediff/main/crates/blazediff-ssim/README.md
- https://crates.io/crates/dssim
- https://crates.io/crates/iqa

Cross-check whichever Rust SSIMULACRA2 and butteraugli are chosen against
libjxl's `ssimulacra2.exe` and `butteraugli_main.exe` from the v0.13.0
static zip (§1.1) on a handful of pairs.

---

## 7. JPEG XL facts

### 7.1 jxl-oxide on wasm32

- **Published decode speed on wasm32: none found.** Its README publishes no
  numbers (https://raw.githubusercontent.com/tirr-c/jxl-oxide/main/README.md
  [checked 2026-12-02]), and a web search found no benchmark (search on
  2026-12-02).
- **Size, published:**
  - The npm package `jxl-oxide-wasm` 0.12.6 (2026-05-29) unpacks to
    1,737,741 bytes in 8 files, JS glue included
    (https://registry.npmjs.org/jxl-oxide-wasm [checked 2026-12-02]).
  - The engine's own measure: the `jpeg-xl` feature adds **1,668,481 bytes
    (1,629 KiB)** to a web build (`docs/formats.md`, "Formats behind a
    feature", in this repository [checked 2026-12-02]).
- **Native, qualitative:** one libjxl PR found jxl-oxide "considerably
  faster for Progressive Lossless and our new level 4 Faster Decoding"
  (libjxl PR #4201, quoted on
  https://discuss.pixls.us/t/jpeg-xl-file-format/25925?page=7 [checked
  2026-12-02]).
- **An alternative pure-Rust decoder:** `jxl` (jxl-rs) 0.8.0, BSD-3-Clause,
  is Chrome's and Firefox's decoder. Its README says its performance
  "closely matches (and sometimes exceeds)" libjxl
  (https://raw.githubusercontent.com/libjxl/jxl-rs/main/README.md [checked
  2026-12-02]).

### 7.2 Browser support in 2026

The engine's web build decodes with jxl-oxide in wasm, so browser support
matters only if images were ever handed to the browser's own decoder.

- **Chrome:**
  - "Shipping JPEG XL in Chrome" (2026-10-06): Chrome **155** ships JPEG XL
    decoding through **jxl-rs**.
    https://developer.chrome.com/blog/jpeg-xl-in-chrome [checked
    2026-12-02]
  - caniuse: Chrome 155+ full support; behind a flag in 91–109 and
    145–154.
- **Firefox:**
  - Mozilla, "Intent to Ship: JPEG XL" (2026-08-24): jxl-rs is "the core of
    our JPEG XL support in Firefox".
    https://hacks.mozilla.org/?p=48385 [checked 2026-12-02]
  - caniuse: Firefox **158+** full support.
- **Safari:**
  - caniuse: Safari **17.0+** (desktop and iOS), **partial** support.
  - Mozilla: "Although Safari shipped JPEG XL in 2023, their implementation
    lacked some key features of JPEG XL" (progressive rendering).
- **Others:**
  - Edge: not supported (110–158) per caniuse.
  - Opera: 139+.
  - Samsung Internet: no.
  - Global share: 53.99% full plus 15.26% partial.
  - https://caniuse.com/jpegxl [checked 2026-12-02]

### 7.3 Lossless gains over optimized PNG (graphics, UI)

No published benchmark targets **pixel art** specifically (web search on
2026-12-02), so the ticket's own test set has to answer that. The closest
evidence, on UI-like images:

- **op111.net, "2026 update" (2026-11-21).** 14 graphics images
  (screenshots, logos, charts, a map), comparing `cjxl` 0.12.0
  `-q 100 --effort 9` against `oxipng` 10.2.1 `--opt max --zopfli` and
  `cwebp` 1.6.0 `-lossless -mt -z 9 -exact`.
  https://op111.net/posts/2026/11/png-and-modern-formats-lossless-image-compression-2026-update/
  [checked 2026-12-02]
  - From its table, our arithmetic: JPEG XL is **10.6–68.3% smaller than
    the oxipng+zopfli PNG**, median 21.5%, and 23.8% on the total bytes.
  - WebP lossless is 4.3–90.1% smaller, median 27.1%, and 17.4% on the
    total.
  - **WebP beat JPEG XL on 8 of the 14**: the map, the GitHub and goaccess
    screenshots, the chart, three logos and a synthetic image. JPEG XL won
    on the 6 others.
  - The author notes cjxl 0.12.0 was "3–7 times faster on most screenshots,
    but files are sometimes much larger (up to 45%)" than 0.11.1.
  - The 2025 run with cjxl 0.11.1 is at
    https://op111.net/posts/2025/10/png-and-modern-formats-lossless-image-compression/
    [checked 2026-12-02].
- **Mozilla (2026-08-24), lossless:**
  - a screenshot: JPEG XL 92 kB, WebP 96 kB, AVIF 164 kB;
  - a photo: JPEG XL 1.45 MB, WebP 1.55 MB, AVIF 1.76 MB.
  - https://hacks.mozilla.org/?p=48385 [checked 2026-12-02]
- **Cloudinary, "JPEG XL and the Pareto front"** (Jon Sneyers, 2024-02-28,
  libjxl 0.10), non-photo/manga set:
  - libjxl e7 4.04 bpp and e5 4.25 bpp, against WebP's default 4.30 bpp.
  - Lossless AVIF on non-photo "compresses worse than PNG".
  - https://cloudinary.com/blog/jpeg-xl-and-the-pareto-front [checked
    2026-12-02]

### 7.4 Lossy gains at equal quality

- **Cloudinary, Pareto front (2024-02-28), at SSIMULACRA2 90 ("visually
  lossless"):**
  - libavif is 20% smaller than libjpeg-turbo, and libjxl is "20% smaller
    than libavif and 2.5 times as fast".
  - WebP cannot reach 90.
  - At about 85, "AVIF is not on the Pareto front".
  - At about 60, JPEG XL matches AVIF's density.
  - Same URL as above [checked 2026-12-02].
- **Cloudinary, "The case for JPEG XL"** (2022-11-02, a subjective study):
  - "10 to 15% better compression than AVIF";
  - about 20–25% better than WebP;
  - about 30–35% better than MozJPEG.
  - https://cloudinary.com/blog/the-case-for-jpeg-xl [checked 2026-12-02]
- **Mozilla (2026-08-24), counter-evidence at medium and low quality:**
  - at SSIMULACRA2 62.8: AVIF 116 kB, JPEG XL 134 kB;
  - at 80: AVIF 227 kB, JPEG XL 264 kB;
  - a screenshot at 78: AVIF 11.6 kB, **JPEG XL 23.8 kB**.
  - So AVIF can win below visually lossless, especially on screen content.
  - https://hacks.mozilla.org/?p=48385 [checked 2026-12-02]
- **Chrome's post:** JPEG XL "offers 30-50% better compression than JPEG"
  (https://developer.chrome.com/blog/jpeg-xl-in-chrome [checked
  2026-12-02]).
- **Conclusion:** published results disagree by quality range and content,
  so the ticket's own measurement at equal SSIMULACRA2 decides.

### 7.5 Fast lossless (effort 1) and decode speed: Modular vs VarDCT

- **Effort 1:**
  - It is libjxl's fast-lossless (§1.1 ladder). Cloudinary measured the
    lowest effort on photos at 11.5 bpp at **427 Mpx/s**: 2.7× as fast as
    QOI (17 bpp at 154 Mpx/s) and 32.5% smaller. On the non-photo set it was
    "twice as fast and 31% smaller" than QOI.
    https://cloudinary.com/blog/jpeg-xl-and-the-pareto-front [checked
    2026-12-02]
  - But for 8-bit non-photo content its compression "is slightly worse
    than PNG"
    (https://raw.githubusercontent.com/libjxl/libjxl/v0.13.0/tools/fast_lossless/README.md
    [checked 2026-12-02]).
  - Rust ports of the same code: `zune-jpegxl` 0.5.3, and
    `jixel::encode_fast_lossless`.
- **Decode speed, Modular lossless (libjxl):**
  - On a 10 MP image encoded at e7 (Ryzen 5600H), default lossless decodes
    at **43.01 MP/s**.
  - `--faster_decoding` 1–4 goes up to 134.56 MP/s on main, and to 169.22
    MP/s at level 4 with the rebalanced PR.
  - Progressive lossless decodes at 35.41 MP/s.
  - Source: libjxl PR #4201 as quoted on
    https://discuss.pixls.us/t/jpeg-xl-file-format/25925?page=7 [checked
    2026-12-02].
  - Jon Sneyers (2021): Modular mode "is even slower — both in encode and
    decode" than VarDCT
    (https://github.com/phoronix-test-suite/test-profiles/issues/186
    [checked 2026-12-02]; numbers from cjxl 0.3.1, old).
- **Decode speed, VarDCT:** no clean, current, same-machine published
  comparison against Modular was found (searches on 2026-12-02). The
  measurement must produce it, natively and on wasm32, with jxl-oxide
  0.12.6.
  - Cloudinary 2024 says only that JPEG XL decodes between sequential and
    progressive JPEG.

---

## Recommended list (for the measurement xtask on x86_64-pc-windows-gnu)

Prefer pure Rust. Where the reference encoder is C/C++, call its binary
instead of linking it.

### JPEG XL (reference)

- **Binary:** `cjxl` / `djxl` **0.13.0**, either way:
  - MSYS2: `pacman -S mingw-w64-x86_64-libjxl` (0.13.0-1, 17.71 MB
    installed, mingw-built, Windows-GNU-native); or
  - the official static build:
    https://github.com/libjxl/libjxl/releases/download/v0.13.0/jxl-x64-windows-static.7z
    (8,196,177 bytes; the .zip is 40,648,942 bytes). It links the CRT
    statically, so it needs no VC++ redistributable, and it carries
    `ssimulacra2.exe` and `butteraugli_main.exe` as oracles.
  - Linux CI: `jxl-linux-x86_64-static.tar.lz` (4,112,139 bytes).
- **Do not link `jpegxl-rs`** (GPL-3.0-or-later). If linking is ever
  needed, use `jpegxl-src = "0.13.0"` (BSD-3-Clause; CMake plus g++) with
  our own FFI.

### JPEG XL (pure Rust)

- `jixel = "=0.5.14"` (BSD-3-Clause OR Apache-2.0) with default features.
  - Lossless: `EncodeConfig::default().with_lossless(true)`.
  - Lossy: `with_distance(d)`.
  - Speed tiers Fast and Slow.
  - Set `function_fields_portable = true`.
  - Decode every output with `jxl-oxide` 0.12.6.
- `zune-jpegxl = "=0.5.3"` for the fast-lossless (e1) row.
- `jflib-img-jxl-enc` 0.2.1 only if a second permissive libjxl-port row is
  wanted.
- Excluded:
  - `jxl-encoder` and `zenjxl` (AGPL);
  - `jpxl-encode` (no alpha);
  - `ferrisma-libjxl` (no working encoder).

### PNG

- `oxipng = { version = "=10.2.1", default-features = false, features = ["parallel", "zopfli"] }`.
  - It needs gcc through `libdeflater` 1.26.1 (`cc`), which MSYS2 has.
  - `zopfli` 0.8.4 is pure Rust.
  - Rows: `Options::from_preset(2)`, `Options::max_compression()`, and max
    with `Deflater::Zopfli`.

### Lossy JPEG

- `jpeg-encoder = "=0.7.1"`: pure Rust, `(MIT OR Apache-2.0) AND IJG`. IJG
  needs a deny exception if the tool is in the engine workspace.
- `mozjpeg = "=0.10.13"` (`mozjpeg-sys` 2.2.3, IJG AND Zlib AND
  BSD-3-Clause):
  - `default-features = false` to avoid nasm; or keep `nasm_simd` with
    MSYS2 `mingw-w64-x86_64-nasm` 3.02-1.
  - Settings: progressive, optimize scans, trellis.
  - It is the strong JPEG row.

### WebP

- `image-webp = "=0.2.5"`: pure Rust, lossless, plus the new lossy mode
  (`EncoderParams { use_lossy, lossy_quality }`).
- Reference: libwebp **1.6.0** through `libwebp-sys = "=0.14.5"` (MIT; `cc`
  only, no cmake or libclang), or through the `cwebp` binary:
  - MSYS2 `mingw-w64-x86_64-libwebp` 1.6.0-1; or
  - https://storage.googleapis.com/downloads.webmproject.org/releases/webp/libwebp-1.6.0-windows-x64.zip
    (4,106,264 bytes).
  - Rows: `-lossless -z 9 -exact`; lossy `-q N -m 6` (`-sharp_yuv`).

### AVIF (reference row)

- **Encode:**
  `ravif = { version = "=0.13.0", default-features = false, features = ["threading"] }`.
  Pure Rust `rav1e` 0.8.1, no nasm; lossy only.
- **Decode:** `av1oxide = "=0.6.1"` (BSD-2-Clause, pure Rust, its own AVIF
  parser), once the tool's toolchain is at least 1.100.1. Until then, use
  the `avifdec` binary from MSYS2 `mingw-w64-x86_64-libavif` 1.4.2-2.
  - Avoid `avif-decode` 3.0.0 inside the engine workspace: it needs nasm
    through rav1d's asm, and `avif-parse` is MPL-2.0.

### Metrics

- **PSNR:** our own code.
- **SSIM:** our own code (Gaussian 11×11, σ 1.5), or
  `blazediff-ssim = "=6.2.1"` (MIT, zero dependencies; mind its 256 px
  downsampling).
- **SSIMULACRA 2:** `ssimulacra2 = "=0.5.1"` (BSD-2-Clause, pure Rust), or
  `fast-ssim2 = "=0.9.1"` (BSD-2-Clause AND BSD-3-Clause AND MIT, pure Rust
  SIMD). Cross-check against libjxl's `ssimulacra2.exe`.
- **Butteraugli:** `butteraugli = "=0.9.3"` (BSD-3-Clause, pure Rust).
  Cross-check against `butteraugli_main.exe`.
- **Never** `dssim` / `dssim-core` (AGPL-3.0).

### Toolchain extras from MSYS2

All are optional, each only for the row that needs it:

- `mingw-w64-x86_64-libjxl`
- `mingw-w64-x86_64-libwebp`
- `mingw-w64-x86_64-libavif`
- `mingw-w64-x86_64-nasm` (only for asm builds of mozjpeg, rav1e or rav1d)
- `mingw-w64-x86_64-cmake` and `mingw-w64-x86_64-ninja` (only if
  `jpegxl-src` is ever linked)
