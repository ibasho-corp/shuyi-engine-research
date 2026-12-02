# Better game images: learned compression, GPU textures and upscaling, against JPEG XL

Shuyi Engine ticket 2901, measured **2026-12-02** at engine commit
[`c04c0464`](https://github.com/ibasho-corp/shuyi-engine/tree/c04c046461edfd974b450415f0b317655e255652).
Nick asked, on 2026-10-14, whether "AI black magic" could make a game's
PNG and JPEG pictures better, to ship as a separate repository with a
loader plugin
([decisions](https://github.com/ibasho-corp/shuyi-engine/blob/c04c046461edfd974b450415f0b317655e255652/docs/decisions.md#formats-as-plugins);
[ADR-0007](https://github.com/ibasho-corp/shuyi-engine/blob/c04c046461edfd974b450415f0b317655e255652/docs/adr/0007-formats-are-plugins-standard-files-always-optimized-ones-optional.md)
§6). This is the full report; the engine keeps its result
([`docs/research/2901-better-images.md`](https://github.com/ibasho-corp/shuyi-engine/blob/main/docs/research/2901-better-images.md)).

**In short: machine learning made nothing better.**

- **Learned compression** (Cool-chic 5.0.1, the only learned codec a
  game could ship) was, at equal looks, from half of JPEG XL's bytes to
  about a fifth more on five paintings and portraits. Its decoder needs
  about 3.4 s and 0.5 GB to show one 1920 × 1080 backdrop in wasm32, and
  baking costs minutes of GPU a picture.
- **Neural upscaling** scored below a plain Lanczos filter on all 15
  paintings and portraits: the models repaint in an anime style. On pixel
  art they break the palette, which the engine's whole-number scaling
  keeps.
- **GPU block formats** quarter the GPU memory; at the quality of a
  lossy file their download is 5 to 8 times bigger (ETC1S is as small,
  and looks far worse), and they are worst on pixel art; the engine can't
  draw them.
- **What did work is ordinary.** An optimized PNG, or lossless WebP,
  keeps every pixel in 82 to 100 % of the optimized PNG's bytes, and 67
  to 82 % of what a plain PNG encoder writes. A lossy WebP, JPEG or JPEG
  XL of a painting or portrait is 12 to 18 % of its PNG at high quality.
  The engine reads all of these already.

**Nick's answer (2026-12-02):** the experiment failed; no separate
repository. Its materials are here, and the engine records the result
and the versions tried.

## What "better" means

The ticket names three kinds of better, and each idea below delivers at
most one of them:

| Idea | Smaller download | Faster or less memory | Better looking |
| --- | --- | --- | --- |
| JPEG XL, lossless | on paintings and portraits (−21 to −28 %) and UI (−15 %), not on pixel art | no: 17 to 59 times slower to decode than PNG | no: the same pixels |
| JPEG XL, lossy | yes, 13 to 16 % of the PNG | no | no: close to the source, never better |
| A learned codec (Cool-chic) | sometimes, against JPEG XL | no: about 5 times slower than JPEG XL natively, 0.5 GB to decode | no |
| GPU block formats (BC7, Basis) | no | yes: a quarter of the GPU memory | no: worse, and worst on pixel art |
| A neural upscaler | no: bigger files | no | no: a repainting, below a plain filter |

## Method

- **The machine:** Nick's laptop (Windows 11, x86-64, 24 threads, an RTX
  5090 Laptop GPU), Rust 1.100.0 (`x86_64-pc-windows-gnu`), wasmtime 50.
- **The test set:** 30 pictures in four groups, 5 of the engine's own and
  25 CC0, listed and credited in [`test-set.md`](test-set.md). No bought
  art and nothing of Visions of Shuyi.
- **The tool:** [`tool/`](tool/), a package of its own that depends on
  the engine at `c04c0464`:
  - **bytes:** each picture written by each candidate, against the PNG
    optimized by oxipng 10.2.1's `max_compression` preset, without
    Zopfli (the baseline, "the PNG" below);
  - **decode time:** the engine's own decoders (`Formats::standard()`
    with the `png`, `jpeg`, `webp`, `qoi` and `jpeg-xl` features of
    `shuyi-assets`), the fastest of 5 decodes (`measure --runs 5`),
    natively in release and for wasm32-wasip1 under wasmtime (the web
    build's decoders, without a browser). The learned codec's and the
    upscalers' runs shared the machine, so the fastest of several is the
    figure, not the median. The probe resolved the engine's decoder crates
    at their `c04c0464` versions but two: `image-webp` 0.2.5 (the engine
    locks 0.2.4; 0.2.5 came out that day) and `zune-core` 0.5.4. A
    group's "median" is the upper middle one when it has an even count;
  - **peak heap:** the most one decode had live, counted by
    `shuyi-alloc-count`, the decoded pixels included (4 bytes a pixel);
  - **quality:** whether every pixel came back (where alpha is 0, only
    the alpha counts), PSNR over the premultiplied channels, SSIM of the
    luma (8 × 8 windows), and SSIMULACRA 2 (the `ssimulacra2` crate,
    laid over mid grey). For SSIMULACRA 2, about 90 is visually lossless,
    70 high quality and 50 medium;
  - **determinism:** a hash of the pixels the native decode gave against
    the wasm32 decode's.
- **Encoders:** libjxl 0.12.0's `cjxl` (effort 7, and 9 for lossless),
  libwebp 1.6.0's `cwebp`, libjpeg-turbo 3.2.0's `cjpeg`, libavif 1.4.2's
  `avifenc` (aom 3.15.1), KTX-Software 4.4.2's `ktx` (Basis Universal),
  all from MSYS2 (`cjxl` was MSYS2's 0.12.0-1 then installed; a fresh
  `pacman -S` may bring a newer one); and in Rust: oxipng 10.2.1 (over
  libdeflate's C), and in pure Rust jixel 0.5.14 (JPEG XL), zune-jpegxl
  0.5.3 (JPEG XL's fast lossless), block_compression 0.11.0 (BC1, BC7),
  `qoi` 0.4.1 and `image-webp` 0.2.4's encoder (the engine's lock; the
  crates the engine decodes with).
- **The learned codec and the upscalers** ran in Python 3.14.6 with
  PyTorch 2.15.0 (CUDA 13.2) on the GPU, by the scripts in
  [`coolchic/`](coolchic/) and [`upscale/`](upscale/); their pictures
  were scored by the tool's `score`.
- **The raw results:** [`results/`](results/), the tables and a row per
  picture and candidate. The reading behind every licence and published
  number, with its source and the day it was read, is in
  [`notes/`](notes/).

### Running it again

From this folder, with the encoders above on `PATH` (on Windows, MSYS2's:
`pacman -S mingw-w64-x86_64-{libjxl,libwebp,libjpeg-turbo,libavif,ktx-software}`):

```sh
cargo run --release --manifest-path tool/Cargo.toml --bin images -- set --fetch
cargo run --release --manifest-path tool/Cargo.toml --bin images -- measure
```

`measure` writes `target/images/out/tables.md` (the tables below) and
`pictures.tsv`. A picture made outside is scored with `images score
<name> <folder>`: `<folder>/<id>.png` against the set's picture, sized
by the file of the same name beside it.

## Smaller: bytes against the optimized PNG

The PNG baseline, oxipng at its strongest, is the set's 30 pictures in
19.1 MB: 54 KB of pixel art, 14.6 MB of paintings, 4.3 MB of portraits
and 130 KB of UI. Each cell is a candidate's bytes over the group's, as
a share of the PNG's.

### Lossless: the same pixels

| Candidate | Pixel art | Paintings | Portraits | UI | Whole set |
| --- | ---: | ---: | ---: | ---: | ---: |
| PNG as the `png` crate writes it | 210 % | 122 % | 116 % | 215 % | 122 % |
| QOI | 391 % | 142 % | 133 % | 282 % | 142 % |
| WebP lossless, libwebp (`cwebp -z 9 -exact`) | **95 %** | 84 % | 76 % | **69 %** | 82 % |
| WebP lossless, `image-webp` (pure Rust) | 354 % | 107 % | 93 % | 185 % | 105 % |
| JPEG XL lossless, `cjxl` effort 7 | 127 % | 82 % | 73 % | 90 % | 80 % |
| JPEG XL lossless, `cjxl` effort 9 | 117 % | **79 %** | **72 %** | 85 % | **78 %** |
| JPEG XL lossless, jixel (pure Rust) | 182 % | 94 % | 82 % | 157 % | 92 % |
| JPEG XL fast lossless, zune-jpegxl | 859 % | 101 % | 92 % | 282 % | 103 % |

- **Optimizing the PNG is the first win.** A PNG as a plain encoder
  writes it is 16 to 115 % bigger than oxipng's. oxipng is Rust (MIT),
  over libdeflate's C.
- **Lossless JPEG XL loses to the PNG on pixel art** (117 % at effort 9),
  and wins by 21 to 28 % on paintings and portraits, where most of a
  game's bytes are, and by 15 % on UI. It was smaller than lossless WebP on 14 of the 15
  paintings and portraits and on 4 of the 15 pixel-art and UI pictures.
- **Lossless WebP from libwebp is the best all-round lossless format**:
  the smallest on pixel art and UI, within 5 points of JPEG XL on
  paintings, and it decodes 10 to 20 times faster (below). The engine
  decodes it already (`webp`). Its pure-Rust encoder is far behind.
- **The pure-Rust JPEG XL encoders are behind libjxl**: jixel by 10 to 72
  points, zune-jpegxl's fast mode further. libjxl is C++, and its Rust
  bindings (`jpegxl-rs`) are GPL-3.0.

### Lossy: paintings and portraits

Lossy formats were measured on the paintings and portraits only, what
they are for: flat art with hard edges is what they compress worst.

| Candidate | Paintings: bytes | SSIMULACRA 2, median (lowest) | Portraits: bytes | SSIMULACRA 2, median (lowest) |
| --- | ---: | ---: | ---: | ---: |
| JPEG, libjpeg-turbo quality 90 | 16.3 % | 82.1 (79.9) | 17.8 %, the 5 opaque of 7 | 81.4 (77.9) |
| WebP, libwebp quality 90 | 12.7 % | 79.8 (77.5) | 15.6 % | 81.6 (65.7) |
| AVIF, libavif quality 80 | 12.0 % | 82.4 (80.1) | 14.0 % | 82.6 (81.1) |
| JPEG XL, `cjxl -d 1` | 12.8 % | **84.6** (80.8) | 15.9 % | **84.7** (77.8) |
| JPEG XL, `cjxl -d 2` | **6.3 %** | 74.7 (67.1) | **8.8 %** | 74.5 (63.3) |
| JPEG XL, jixel distance 1 | 8.0 % | 80.4 (76.4) | 10.3 % | 79.1 (75.1) |

- **A lossy file is 12 to 18 % of the PNG** at "high quality"
  (SSIMULACRA 2 above 80), whichever of these formats makes it. (The
  run's `results/tables.md` gives JPEG 16.2 % on portraits: the tool then
  divided the 5 opaque portraits' bytes by all 7 PNGs. It divides by the
  same pictures' now.)
- **JPEG XL is a little better than the others at equal size**: at the
  bytes of WebP 90, its picture scores 3 to 5 points higher; against
  JPEG 90 on the paintings, it is a fifth smaller and scores higher. AVIF is close to it. The
  published comparisons agree on that much and disagree on the rest
  (Cloudinary has JPEG XL ahead at visually lossless quality, Mozilla
  has AVIF ahead below it).
- **The engine reads JPEG, WebP and JPEG XL already**, behind a feature
  each. A game can ship lossy paintings today; nothing does it for it at
  bake time.

## Faster: decode time and memory

The engine's own decoders, the fastest of 5 decodes, in milliseconds a
megapixel (the medians over a group's pictures); the peak heap is in
bytes a pixel, the decoded RGBA's 4 included:

| Format | Paintings: native | Paintings: wasm32 | Pixel art: native | Pixel art: wasm32 | Peak heap |
| --- | ---: | ---: | ---: | ---: | ---: |
| QOI | 5.6 | 6.9 | 1.4 | 1.8 | 4.0 |
| PNG | 10.7 | 10.8 | 4.8 | 2.3 | 7.1–8.0 |
| JPEG | 6.4 | 12.4 | – | – | 4.2 |
| WebP lossless | 22.6 | 28.1 | 6.6 | 7.1 | 7.2–8.0 |
| WebP lossy | 34.0 | 64.4 | – | – | 7.0 |
| JPEG XL lossless | 294 | 311 | 92 | 131 | 16–20 |
| JPEG XL lossy (`-d 1`) | 123 | 207 | – | – | 36 |

- **JPEG XL is 11 to 59 times slower to decode than PNG**, in jxl-oxide
  0.12.6 (natively 11 to 27 times; in wasm32 up to 59 on pixel art), and
  holds 2 to 5 times the memory while it decodes. A 1920 ×
  1080 lossless painting takes about 0.6 s natively, where its PNG takes
  0.02 s. A game with a few dozen backdrops waits seconds for them.
- **Lossy JPEG XL costs about 50 ms more a picture natively than in
  wasm32.**
  Fitting the fastest of 9 decodes against size over the 15 pictures, a
  native decode is about 65 ms plus 71 ms a megapixel, and a wasm32
  decode 16 ms plus 156 ms a megapixel. The engine's 20 × 12 fixture
  takes 56 ms natively and 7 ms in wasm32, so a small lossy picture is
  slower on a desktop than in wasm32. Lossless JPEG XL has no such cost
  (from `pictures.tsv`'s medians: about 0 natively, 9 ms in wasm32). Why
  is not known yet (engine ticket 3809). The times are
  `results/lossy-jxl-fixed-*.tsv`.
- **Only QOI and JPEG decode faster than PNG**: QOI at 1.4 times the
  PNG's bytes, JPEG natively only (in wasm32 it is slower) and lossy and
  opaque. "Faster" from a learned codec is out of the question (below).

## The same pixels on every machine

Every lossless format, and JPEG and WebP lossy, decoded to the same
pixels natively (x64) and in wasm32. **Every lossy JPEG XL picture
decoded differently**, of all three lossy JPEG XL candidates (45 files).
For `cjxl -d 1`, 1,342 of 18.3 million pixels differed (0.007 %), each by
at most one level (`results/lossy-jxl-x64-vs-wasm32.tsv`). Nobody can see
it, but a hash of the decoded pixels (a replay's, a capture's, a golden
test's) differs between a player's machine and the web build. `docs/formats.md` warns that this
could happen; on this set it always did. ADR-0181 already keeps lossy
JPEG XL away from pictures whose pixels a game's rules read.

## Less GPU memory: block formats

Every picture the engine draws sits on the GPU as RGBA, 4 bytes a
pixel, whatever its file. GPU block formats hold 1 byte a pixel (BC7,
ASTC 4 × 4, ETC2 with alpha) or half a byte (BC1, ETC2 without), and the
GPU decodes them as it samples. Basis Universal stores a small file
(ETC1S, or UASTC with Zstandard) that is turned into whichever block
format the GPU has, as the picture loads.

On disk as a share of the PNG (BC1 and BC7 as raw blocks; Basis in
KTX2, ETC1S with its own compression and UASTC with Zstandard), and
SSIMULACRA 2's median (lowest) of what the GPU shows:

| Format | GPU bytes a pixel | Paintings | Portraits | Pixel art | UI |
| --- | ---: | --- | --- | --- | --- |
| RGBA, every file today | 4 | | | | |
| BC1 | 0.5 | 48 %, 77.0 (66.3) | 49 %, 79.4 (−410) | 540 %, 26.1 (−145) | 1,699 %, 69.5 (−87.5) |
| BC7 | 1 | 97 %, 91.8 (88.3) | 97 %, 92.0 (88.8) | 1,081 %, 90.1 (73.9) | 3,398 %, 94.6 (88.4) |
| Basis ETC1S | 0.5 | 8 %, 58.5 (34.4) | 10 %, 60.3 (46.0) | 168 %, 43.8 (−15.6) | 83 %, 74.0 (48.8) |
| Basis UASTC | 1 | 71 %, 91.5 (86.9) | 61 %, 91.7 (86.9) | 221 %, 86.4 (68.0) | 118 %, 93.0 (86.5) |

- **They save memory, not download.** BC7 and UASTC show a painting
  better than JPEG XL at `-d 1` does (SSIMULACRA 2 above 90, against 85),
  in a quarter of the GPU memory, but their files are 5 to 8 times a lossy
  JPEG XL's.
  ETC1S is as small as a lossy file and looks far worse (58.5).
- **They are worst on pixel art.** A 4 × 4 block holds at most four
  colours on one line (BC1), or a few such lines (BC7); a sprite's block
  often holds an outline, a fill, a highlight and transparency. Of the 15
  pixel-art and UI pictures, BC7 gave 3 back unchanged and UASTC 5, all
  of them flat-coloured (four of the engine's own, and Kenney's 1-bit
  sheet); BC1 and ETC1S gave none. BC1, whose alpha is one bit, wrecked
  the set's ten pictures with transparent pixels, two of them portraits
  (PSNR 6.5 to 13 dB). On disk the block formats are bigger than the pixel
  art's PNG, as a group (ETC1S 168 %, UASTC 221 %).
  Godot's documentation says block compression "should be avoided for 2D",
  and Unity's pixel-perfect setup and Defold's default leave it off.
- **The engine can't draw them** (below: miniquad has no compressed
  texture, its web `gl.js` lacks the call), and a web build would need two
  formats: Windows browsers expose BC1–BC7 (about 99.7 %) and almost never
  ETC2 or ASTC (about 3 %); phones the reverse (about 99.6 %). Basis
  solves that with a transcoder of about 1 MB of wasm.
- **Determinism:** the D3D11 and OpenGL specifications require BC7
  (BPTC) to decode bit-exactly; ETC2 is described as bit-exact and ASTC
  was designed to be (`notes/gpu-textures.md`, §6); BC1 to BC5 are not
  (NVIDIA, AMD and Intel interpolate differently).

A game's 2D pictures are rarely what fills a GPU: a 2048 × 2048 atlas
is 16 MiB as RGBA. Block formats are worth having for a game with large
painted backdrops on a small device, which is a renderer's ticket, not a
plugin's.

## Learned compression: Cool-chic

**Why Cool-chic.** Of the learned codecs read on the day (the list and
its sources are in the licence table below), it is the only one a game
could ship:

- **No model in the game.** Cool-chic fits a tiny decoder network to
  each picture (about 2,000 multiply-adds a pixel at its usual size) and
  stores it in the file. The codecs with one shared model (JPEG AI,
  CompressAI's, ELIC, MLIC++) carry 2.7 to hundreds of megabytes of
  weights and 7 to 250 times the work a pixel.
- **A Rust decoder exists**, Imazen's zencoolchic (BSD-3-Clause, safe
  Rust, `no_std`, no `wasm-bindgen`), and is built to give the same
  pixels on every machine: its entropy model is fixed-point, as Cool-chic
  5's reference is, and every SIMD tier runs the same sequence of fused
  multiply-adds. It is version 0.0.1, on GitHub only, and its CI had
  never run it on wasm32.
- **Its limits:** no transparency, no lossless mode, and its network is
  most of a small picture's file (about 80 % of a 64 × 64 one), so it is
  for paintings and portraits, never sprites or UI. Encoding fits the
  network by gradient descent on a GPU.

**What was measured.** Cool-chic 5.0.1 encoded five pictures (two
digital paintings, a print, and two portraits, one an oil sketch) at two
rates (`hi` and `mid`, λ 1e-4 and 5e-4, the `hop` decoder of about 2,000
multiply-adds a pixel), and zonked's foggy scene at a third. Time
allowed 5,000 fitting steps for four of the encodes (zonked's three,
Kutejnikov's `hi`) and 2,000, its minimum, for the rest, against the
10,000 it defaults to: the 2,000-step pictures understate it. zencoolchic (git revision `6df2675e`) decoded
every file, natively and in wasm32-wasip1 under wasmtime.

**Bytes at equal looks.** Per picture, against JPEG XL at the
SSIMULACRA 2 Cool-chic's `hi` file reached (JPEG XL's bytes interpolated
linearly between `-d 1` and `-d 2` where it fell between them;
interpolated in log bytes instead, Boucher's comes out at +17 % and
zonked's at +25 %):

| Picture | Cool-chic `hi` | Its SSIMULACRA 2 (PSNR) | JPEG XL at that score | Cool-chic against JPEG XL |
| --- | ---: | ---: | ---: | ---: |
| The Wesnoth portrait (0.95 MP) | 40 KB | 87.8 (49.7 dB) | about 82 KB | about −50 % |
| Hiroshige's print (0.91 MP) | 275 KB | 83.5 (40.7 dB) | above 306 KB (`-d 1` scores 82.8) | below −10 % |
| Kutejnikov's ruins (2.07 MP) | 34 KB | 82.6 (46.7 dB) | about 37 KB | about −8 % |
| Boucher's head (0.61 MP) | 110 KB | 77.9 (40.9 dB) | about 101 KB | about +9 % |
| zonked's foggy scene (2.07 MP) | 322 KB | 71.6 (40.4 dB) | about 278 KB | about +16 % |

By PSNR, what it is trained for, Cool-chic was smaller than JPEG XL on
all five; by SSIMULACRA 2, from half of JPEG XL to a sixth or a quarter
more. At
`mid` and `lo` it fell to SSIMULACRA 2 of 2 to 80, mostly below what a
game would ship. So the learned codec can win, on some pictures, by a
lot; on this set it is not reliably smaller than JPEG XL at equal looks.

**What it costs:**

- **Decoding:** 476 to 525 ms a megapixel natively (on up to 8 threads)
  and 1,521 to 1,679 ms in wasm32 (one thread): a 1920 × 1080 backdrop
  takes about a second natively and **about 3.4 s in wasm32**, against
  0.24 to 0.49 s for lossy JPEG XL and 0.02 s for PNG in wasm32.
- **Memory: about 0.53 GB to decode one 1920 × 1080 picture** (258 bytes
  a pixel), natively and in wasm32 alike. The web build's own budget is
  far below that.
- **Encoding:** about 3.5 GPU-minutes a megapixel at 2,000 steps and 8
  at 5,000, on an RTX 5090 Laptop GPU. A game with 50 megapixels of
  painted art would bake for 3 to 7 hours, again whenever its art
  changes. Without a GPU, a 512 × 512 picture takes about 18 minutes at
  the default 10,000 steps (zencoolchic's measure, on an M4 Pro).
- **The decoder is small:** it adds 138 KiB to a wasm build (61 KiB
  gzipped), a tenth of JPEG XL's 1,629 KiB.
- **The same pixels everywhere:** the native and wasm32 decodes of all
  11 files gave the same hashes, which lossy JPEG XL did not. The Python
  reference decoder differs from zencoolchic by one level on 7 to 103
  values a picture, so the Rust decoder would be the format's definition.
- **The setup:** PyTorch with CUDA (2.1 GB), and on Windows a launcher
  that turns off `torch.compile`, which Cool-chic calls and the Windows
  wheel can't run.

## Better looking: upscaling

**The question:** can a model make a picture crisp at a larger screen size
than it was drawn for? Two ways to use one: at bake time (ship the
bigger picture) or at run time (ship the small one, upscale on load or
in a shader).

### Painted art and portraits

Each of the 15 CC0 paintings and portraits was shrunk by 2 or 4 (a box
average), then upscaled back with each model and with two plain
filters, and the result scored against the real picture. Real-ESRGAN's
anime model (`x4plus_anime_6B`, 4.5 M parameters), its compact model
(`animevideov3`, 0.6 M) and Real-CUGAN (`up2x`, no denoise, 1.3 M) ran
in PyTorch on the GPU:

| Upscale | Paintings: PSNR, mean (dB) | Paintings: SSIMULACRA 2, mean | Portraits: PSNR, mean (dB) | Portraits: SSIMULACRA 2, mean | GPU time per output MP |
| --- | ---: | ---: | ---: | ---: | ---: |
| 2×, nearest | 37.71 | 75.4 | 30.97 | 65.6 | – |
| 2×, Lanczos | 39.41 | 75.2 | 32.90 | 65.4 | – |
| 2×, Real-CUGAN | 34.76 | 43.2 | 31.08 | 41.4 | 47–63 ms |
| 4×, nearest | 34.11 | 56.5 | 27.18 | 38.9 | – |
| 4×, Lanczos | 35.53 | 52.8 | 28.57 | 37.8 | – |
| 4×, Real-ESRGAN anime | 31.95 | 0.8 | 27.40 | 0.9 | 63–95 ms |
| 4×, Real-ESRGAN compact | 33.00 | 21.1 | 28.63 | 14.5 | 4–6 ms |

(The GPU was shared with the learned codec's run, so its times are a
range over two passes, in 32-bit floats; 16-bit halves them.)

**Every model scored below a plain Lanczos filter on SSIMULACRA 2, on
all 15 pictures**, the game-style digital paintings (zonked's,
Kutejnikov's, the Wesnoth portrait) included. On PSNR, Real-CUGAN lost
on all 15, and the two 4× models won on two and three portraits of the
15. The crops show why: the models are trained on anime, so they
look sharper but repaint the picture in that style. They smooth away
brushwork and a canvas's craquelure, flatten soft gradients into cel
shading, and redraw eyes. That is a new picture, not the artist's at a
larger size. A game whose art *is* anime might like it; it is a choice an
artist makes in their own tools, not something a game's build does to
every picture.

The models are fast on this GPU (a 1920 × 1080 output in 0.008 to 0.13
s), and the compact one runs on the CPU at 103 ms per output megapixel
(24 threads). Their output depends on where they run: CPU against GPU,
or 16-bit against 32-bit floats, differ by up to 3 levels, and
Real-CUGAN gave 222,822 different pixels across two identical GPU runs
(the two Real-ESRGAN models gave the same). A baked result would have to
be kept, never remade.

### Pixel art

On the engine's own art (Hello, Grid's tiles, its key-bindings screen,
the font atlas, the corner tool's shore sheet):

- **Nearest neighbour, EPX/Scale2x, Scale3x and MMPX** (EPX and Scale3x
  written fresh from [scale2x.it](https://www.scale2x.it/algorithm)'s
  rules, MMPX ported from its MIT code) keep the exact palette: no new
  colour. EPX and MMPX change 0.2 to 4.8 % of the pixels against
  nearest, rounding stair-steps and corners.
- **The three models** add 3,000 to 190,000 colours to pictures of 2 to
  9, change 26 to 100 % of the pixels, turn dithering into stripes or
  flat colour, and leave dark fringes on transparent edges.

![The shore sheet at 4×: nearest, EPX twice, Real-ESRGAN anime, Real-ESRGAN compact](figures/upscale-shore.png)

![The key-bindings screen at 4×, the same four](figures/upscale-options.png)

![Hello, Grid's tiles at 4×, the same four](figures/upscale-tiles.png)

The engine already scales pixel art the way pixel-art engines do: by
whole numbers, sampled nearest, with a letterbox. A style filter such as
MMPX could be an option of a skin one day; it needs no model.

## Code and model size

What each decoder adds to a game's web build, from the engine's
[`formats.md`](https://github.com/ibasho-corp/shuyi-engine/blob/c04c046461edfd974b450415f0b317655e255652/docs/formats.md#formats-behind-a-feature) (ticket 2203's measure), beside the decoders measured here:

| Decoder | Adds to a web build | Model in the game |
| --- | ---: | --- |
| QOI | 10 KiB | – |
| JPEG (`zune-jpeg`) | 141 KiB | – |
| WebP (`image-webp`) | 187 KiB | – |
| JPEG XL (`jxl-oxide`) | 1,629 KiB | – |
| Cool-chic (`zencoolchic`) | 138 KiB (61 KiB gzipped) | none: each file carries its own decoder, about 2,000 parameters |
| Basis Universal's transcoder | about 1 MB of wasm (upstream's build) | – |
| A neural upscaler at run time | an inference runtime, plus 2.5 to 18 MB of weights | yes |

The decoder counts against what it saves. On this set, lossless JPEG XL
at effort 9 saves 0.67 MB over lossless WebP on the eight paintings
(4.6 % of their PNG), and its decoder costs 1.4 MB more than WebP's: a
web game needs about 30 MB of paintings, as PNG, before lossless JPEG XL
is the smaller download. Lossy JPEG XL is about the size of lossy WebP
at 3 to 5 points more SSIMULACRA 2, with the same 1.4 MB against it.

## What a plugin from another repository can do today

ADR-0007 §6 says whatever wins ships as a `Format` plugin plus a
`shuyi bake` step. The registry and the bake have the hooks, with three
gaps:

- **A game can register a picture format** (`Formats::register`, as
  `docs/formats.md`'s `TxtImg` does), and `Formats::load::<Image>` reads
  it. **But `shuyi-app` doesn't draw it:** `render::pixels` decodes a
  PNG with macroquad and any other file with `Formats::standard()`, never
  the game's registry (`crates/app/src/render.rs`, `backend.rs`,
  `capture.rs`), and `frame-png` the same. A picture in a plugin's format
  is drawn as the magenta "no format reads it" rectangle.
- **The bake can re-encode pictures** in a format of its own:
  `Bake::under_as(dir, format)` keeps each file under `dir` in the
  format's bytes (`Encode`), and `Bake::check` proves each equal to its
  source. Equal means equal (`Encode`'s contract): it works for a
  **lossless** format, and refuses every lossy one. ADR-0007 §4 has a
  lossy format's equality use the tolerance its docs state; the bake has
  no place for one yet.
- **No compressed texture reaches the GPU.** miniquad 0.4.11 (and its
  master) has `RGB8`, `RGBA8`, `RGBA16F`, `Depth`, `Depth32` and `Alpha`
  textures only. `glCompressedTexImage2D` is bound natively, but the web
  build's `gl.js` lacks it (a missing import becomes a stub that only
  logs a warning) and never asks for a compressed-texture extension
  (miniquad issue
  [#650](https://github.com/not-fl3/miniquad/issues/650), open, no pull
  request). Every picture the engine draws is RGBA, 4 bytes a pixel, on
  the GPU, whatever its file.

Two things the engine already does well for pictures:

- **Pixel art is scaled by whole numbers.** The frame is drawn
  integer-scaled, centred, with a black letterbox, sampled nearest
  (`crates/app/src/render.rs`). That is what Godot's `integer` scale
  mode, Unity's Pixel Perfect Camera and NVIDIA's driver scaling do, so
  "crisp at a large screen size" already holds for pixel art.
- **JPEG XL decodes on every target** behind `shuyi-assets`' `jpeg-xl`
  feature (ticket 2203), adding 1,629 KiB to a web build
  ([`formats.md`](https://github.com/ibasho-corp/shuyi-engine/blob/c04c046461edfd974b450415f0b317655e255652/docs/formats.md#formats-behind-a-feature), *Formats behind a feature*).

## Licences

Each read from its source on 2026-12-02. "Allowed" is against ADR-0002 §8
for something a game ships; a tool that only runs at bake time is marked
so.

| Candidate | Licence and source | Allowed? |
| --- | --- | --- |
| jxl-oxide 0.12.6, the engine's JPEG XL decoder | MIT OR Apache-2.0 (ticket 2203) | yes, shipped today behind `jpeg-xl` |
| libjxl 0.12 (`cjxl`) | BSD-3-Clause with a royalty-free patent grant, [LICENSE](https://github.com/libjxl/libjxl/blob/main/LICENSE), [PATENTS](https://github.com/libjxl/libjxl/blob/main/PATENTS) | yes (a bake tool; C++) |
| jixel 0.5.14, a pure-Rust JPEG XL encoder | BSD-3-Clause OR Apache-2.0, [repository](https://github.com/awxkee/jixel) | yes |
| zune-jpegxl 0.5.3 (fast lossless only) | MIT OR Apache-2.0 OR Zlib, [repository](https://github.com/etemesi254/zune-image) | yes |
| jpegxl-rs / jpegxl-sys (bindings to libjxl) | GPL-3.0-or-later, [jpegxl-rs](https://github.com/inflation/jpegxl-rs) | **no** |
| jxl-encoder, zenjxl (Imazen) | AGPL-3.0 or commercial, [README](https://github.com/imazen/jxl-encoder) | **no** |
| oxipng 10.2.1 | MIT, [crate](https://crates.io/crates/oxipng) | yes |
| libwebp 1.6.0 (`cwebp`) | BSD-3-Clause, [COPYING](https://chromium.googlesource.com/webm/libwebp/+/refs/heads/main/COPYING) | yes (a bake tool) |
| libavif 1.4.2 with aom | BSD-2-Clause, [LICENSE](https://github.com/AOMediaCodec/libavif/blob/main/LICENSE); aom BSD-2-Clause plus the AOM patent licence | yes (a reference row; the engine decodes no AVIF) |
| Basis Universal, KTX-Software | Apache-2.0, [Basis](https://github.com/BinomialLLC/basis_universal/blob/master/LICENSE), [KTX-Software](https://github.com/KhronosGroup/KTX-Software/blob/main/LICENSE.md) | yes |
| block_compression 0.11.0 (BC1–BC7) | MIT, [crate](https://crates.io/crates/block_compression) | yes |
| ssimulacra2 0.5.1 (the score) | BSD-2-Clause, [crate](https://crates.io/crates/ssimulacra2) | yes (measuring only) |
| Cool-chic 5.0.1 (Orange), the learned codec | BSD-3-Clause, [LICENSE.txt](https://github.com/Orange-OpenSource/Cool-Chic/blob/main/LICENSE.txt); no shared weights, each file carries its own decoder | yes |
| zencoolchic (Imazen), its Rust decoder | BSD-3-Clause, [LICENSE](https://github.com/imazen/zencoolchic/blob/main/LICENSE); git only, not on crates.io | yes |
| C3 (Google DeepMind) | Apache-2.0, [LICENSE](https://github.com/google-deepmind/c3_neural_compression/blob/main/LICENSE); JAX, no CUDA on native Windows | yes, but not runnable here |
| JPEG AI reference software | BSD-3-Clause that grants no patent rights, [LICENSE](https://gitlab.com/wg1/jpeg-ai/jpeg-ai-reference-software/-/blob/main/LICENSE); its Rust port zenjpegai is AGPL | **no** in practice (patents unknown; 2.7–16.4 MB of weights) |
| CompressAI models | BSD-3-Clause-Clear (no patent licence), [LICENSE](https://github.com/InterDigitalInc/CompressAI/blob/master/LICENSE) | **no** (not on the list) |
| NVIDIA RTX Neural Texture Compression | NVIDIA RTX SDKs licence, [LICENSE.txt](https://github.com/NVIDIA-RTX/RTXNTC/blob/main/LICENSE.txt) | **no** |
| Real-ESRGAN (code and weights) | BSD-3-Clause, [LICENSE](https://github.com/xinntao/Real-ESRGAN/blob/master/LICENSE) | yes; trained partly on DIV2K, whose terms are research-only |
| Real-CUGAN (code and weights) | MIT, [LICENSE](https://github.com/bilibili/ailab/blob/main/Real-CUGAN/LICENSE) | yes; training set unpublished |
| waifu2x / nunif | MIT, [LICENSE](https://github.com/nagadomi/nunif/blob/master/LICENSE) | yes |
| spandrel 0.4.2 (loads the models) | MIT, [repository](https://github.com/chaiNNer-org/spandrel) | yes (a tool) |
| APISR | GPL-3.0 and "academic use only", [repository](https://github.com/Kiteretsu77/APISR) | **no** |
| The popular community art upscalers (AnimeSharp, AnimeJaNai, UltraSharp) | CC-BY-NC-SA-4.0 and CC-BY-NC-4.0, [OpenModelDB](https://openmodeldb.info/) | **no** |
| MMPX (pixel-art scaler) | MIT, its paper's [supplement](https://casual-effects.com/research/McGuire2021PixelArt/McGuire2021PixelArt-supplement.zip) | yes |
| EPX / Scale2x / Scale3x | the AdvanceMAME code is GPL-2.0 ([scale2x](https://github.com/amadvance/scale2x)); the rules on [scale2x.it](https://www.scale2x.it/algorithm) are enough to write it fresh | yes, written fresh |
| hqx, xBRZ, 2xSaI, SABR | LGPL-2.1, GPL-3.0, GPL, GPL-2.0-or-later | **no** |
| PyTorch 2.15 (the bake machine only) | BSD-3-Clause, with NVIDIA's proprietary CUDA libraries inside its Windows CUDA wheel | a tool only: nothing of it ships |

## The answer

Asked on 2026-12-02 whether to start the separate repository, with the
numbers above, Nick said:

> "sounds like the experiment was a failure so I say we record it as such
> and put the stuff in the research repo and only record the result here
> and what versions we tried"

So no repository and no plugin. This folder holds the materials; the
engine's
[`docs/research/2901-better-images.md`](https://github.com/ibasho-corp/shuyi-engine/blob/main/docs/research/2901-better-images.md)
holds the result and the versions, and its `docs/decisions.md` the
decision. The engine's follow-ups are its own tickets:

- 3808: a picture in a format a game registers is drawn, which any
  picture plugin would need first;
- 3809: the fixed cost of a lossy JPEG XL decode on a desktop;
- 3810: the bake shrinking a game's pictures with the same pixels
  (optimized PNG, lossless WebP), the ordinary win this research found.

**When to look again:** a learned decoder that shows a 1920 × 1080
picture in wasm32 in under 0.5 s (what lossy JPEG XL takes) and 50 MB,
from a file reliably a fifth smaller than JPEG XL's at equal SSIMULACRA
2, with transparency. Cool-chic today is about 3.4 s, 0.5 GB, between
−50 % and +16 % (or +25 % in log bytes), and opaque.

## Risks of the measurements

- **A small set.** 30 pictures, and the learned codec on 5 of them, at
  2,000 or 5,000 fitting steps where it defaults to 10,000. More steps
  would have helped Cool-chic somewhat; the decode time and memory, which
  decide the answer, don't depend on them.
- **Shared machine.** The upscalers and Cool-chic shared the GPU, and
  the measuring run shared the CPU with them. Times are the fastest of
  several decodes, which load affects least; the GPU times are ranges.
- **wasmtime, not a browser.** The wasm32 times are wasmtime 50's
  Cranelift, close to but not the same as a browser's JIT.
- **One metric for looks.** SSIMULACRA 2 and PSNR rank the candidates;
  nobody looked at every picture side by side.
- **Taste.** "Better looking" for an upscaler was scored as faithful to
  the artist's picture. A game that wants its art repainted in an anime
  style is free to; that is an artist's tool, not the engine's.
