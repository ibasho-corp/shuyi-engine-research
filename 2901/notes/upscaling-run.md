# Ticket 2901: upscaling run (2026-12-02)

> Written during the run, in the engine's checkout (`<engine>`): its paths are that checkout's, `cargo xtask images` is now this folder's `tool/` (`images`), the figures are `figures/upscale-*.png`, and the work folder `<scratch>` is this folder's `coolchic/` and `upscale/`.

What was run, with which files, and what came out. Research and licences are in
`upscaling.md` next to this file. Scratch folder below = `<scratch>\upscale`;
ROOT = `<engine>`. No tracked file in
ROOT was edited; results are under `ROOT\target\images\upscale\`, weights, scripts,
reports and figures under the scratch folder. Nothing was installed into the venv.

## 1. Environment

| Item | Value |
|---|---|
| OS | Windows 11 Pro 10.0.26300 |
| Python | 3.14.6 (venv `%USERPROFILE%\shuyi-2901-venv`, prepared by the coordinator) |
| torch / torchvision | 2.15.0+cu132 / 0.29.2+cu132 (CUDA 13.2, cuDNN 9.26.0) |
| spandrel / Pillow / numpy | 0.4.2 / 13.0.0 / 2.5.4 |
| GPU | NVIDIA GeForce RTX 5090 Laptop GPU, compute capability 12.0, 23.9 GiB, driver 617.42 |
| CPU threads (torch) | 24 |
| Precision | fp32 for every written result. torch defaults left as they are: `cudnn.allow_tf32 = True` (so fp32 convolutions may use TF32 tensor cores), `cudnn.benchmark = False`. |

The GPU was shared: during the run another Python process (pid 44996, the base
`pythoncore-3.14-64\python.exe`, presumably the Cool-chic agent) had a CUDA context.
Timings below are therefore given as a range of two passes.

## 2. Weights

Downloaded with curl into `<scratch>\weights\` (after the coordinator relayed Nick's
approval):

```bash
cd "<scratch>/weights"
curl -sSL -o RealESRGAN_x4plus_anime_6B.pth https://github.com/xinntao/Real-ESRGAN/releases/download/v0.2.2.4/RealESRGAN_x4plus_anime_6B.pth
curl -sSL -o realesr-animevideov3.pth      https://github.com/xinntao/Real-ESRGAN/releases/download/v0.2.5.0/realesr-animevideov3.pth
curl -sSL -o realcugan-updated_weights.zip https://github.com/bilibili/ailab/releases/download/Real-CUGAN/updated_weights.zip
sha256sum *
# two up2x models taken out of the zip with Python's zipfile (no other files extracted)
python -I -c "import zipfile; z=zipfile.ZipFile('realcugan-updated_weights.zip'); [open(n.split('/')[-1],'wb').write(z.read(n)) for n in ['updated_weights/up2x-latest-no-denoise.pth','updated_weights/up2x-latest-conservative.pth']]"
```

| File | Bytes | SHA-256 | Used as |
|---|---:|---|---|
| RealESRGAN_x4plus_anime_6B.pth | 17,938,799 | `f872d837d3c90ed2e05227bed711af5671a6fd1c9f7d7e91c911a61f155e99da` | `realesrgan-anime6b`, x4, ESRGAN (RRDB, 6 blocks), 4,467,779 params |
| realesr-animevideov3.pth | 2,504,012 | `b8a8376811077954d82ca3fcf476f1ac3da3e8a68a4f4d71363008000a18b75d` | `realesr-animevideov3`, x4, Real-ESRGAN Compact (SRVGGNet), 621,424 params |
| realcugan-updated_weights.zip | 54,001,450 | `99a8ce2e4a6ce0548668879f148b3db3e143201d3df42c825a4143490396da53` | container (11 models) |
| up2x-latest-no-denoise.pth (from the zip) | 5,147,249 | `f491f9ecf6964ead9f3a36bf03e83527f32c6a341b683f7378ac6c1e2a5f0d16` | `realcugan-up2x-nodenoise`, x2, RealCUGAN, 1,284,598 params |
| up2x-latest-conservative.pth (from the zip) | 5,147,249 | `6cfe3b23687915d08ba96010f25198d9cfe8a683aa4131f1acf7eaa58ee1de93` | extracted, not used |

Why `no-denoise`: the inputs are box-averaged PNGs with no compression noise, so
denoising has nothing to remove. Total download 74,444,261 B (about 74.4 MB).
Parameter counts are from `sum(p.numel())` on the loaded models.

## 3. Quality outputs (CC0 painted 8 + portrait 7)

Ids: painted `zonked-foggy kutejnikov-ruins zonked-breeze zonked-canyon
codeinferno-halloween cole-oxbow hiroshige-shono duncanson-kashmir`; portrait
`zonked-portrait wesnoth-gwiti pauliuw-demon hyptosis-faces vermeer-study boucher-head
sharaku-oniji` (from `ROOT\docs\research\2901\README.md`).

Command (script `<scratch>\scripts\quality.py`, report `<scratch>\quality-report.json`,
log `<scratch>\quality-run.log`; whole run 35.5 s wall):

```bash
cd "<scratch>" && "$USERPROFILE/shuyi-2901-venv/Scripts/python.exe" -I scripts/quality.py > quality-run.log 2>&1
```

Steps for each picture and factor f:

1. Open `ROOT\target\images\set\<id>.png` as RGBA, crop to `(w // f * f, h // f * f)` from
   the top-left, `Image.reduce(f)` (box average, per channel, straight alpha). Results
   smaller than the set picture: at x4 `zonked-portrait` 625x900 -> 624x900,
   `wesnoth-gwiti` 880x1078 -> 880x1076, `pauliuw-demon` 742x972 -> 740x972,
   `vermeer-study` 843x946 -> 840x944, `boucher-head` 723x850 -> 720x848; at x2
   `zonked-portrait` -> 624x900, `vermeer-study` -> 842x946, `boucher-head` -> 722x850.
   All others keep their size; none is more than 3 pixels smaller.
2. Neural: RGB of the shrunk picture (alpha dropped, not composited) as a float tensor in
   [0, 1], `spandrel.ModelLoader().load_from_file(...)`, `.cuda().eval()`, run under
   `torch.inference_mode()`, clamp, `round(x * 255)`. spandrel pads to the model's size
   requirement itself. **Alpha: the shrunk alpha channel is upscaled separately with PIL
   Lanczos** and merged back. Only `pauliuw-demon` and `hyptosis-faces` have transparency.
3. Baselines on the same shrunk RGBA picture: `resize((w*f, h*f), Image.LANCZOS)` (Pillow
   premultiplies alpha itself for RGBA) and `Image.NEAREST`.
4. Written as 8-bit RGBA PNG to `ROOT\target\images\upscale\<method>-x<f>\<id>.png`.

| Directory (`ROOT\target\images\upscale\...`) | Method | Files | Size on disk |
|---|---|---:|---:|
| `realesrgan-anime6b-x4` | Real-ESRGAN anime_6B | 15 | 14 MB |
| `realesr-animevideov3-x4` | Real-ESRGAN Compact | 15 | 22 MB |
| `realcugan-up2x-nodenoise-x2` | Real-CUGAN up2x no-denoise | 15 | 19 MB |
| `lanczos-x4`, `nearest-x4` | baselines for the x4 models | 15 each | 12 MB, 2.2 MB |
| `lanczos-x2`, `nearest-x2` | baselines for Real-CUGAN | 15 each | 17 MB, 7.1 MB |

Scores: not computed here; `cargo xtask images score <name> <dir>` on each directory.

### 3.1 Timings (15 pictures, 18.30 MP of output per model)

GPU time is the forward pass only (`torch.cuda.synchronize()` before and after), input
already on the GPU, model loading and PNG I/O excluded.

* Pass A (`quality.py`): one warm-up on the first picture, then each picture once.
* Pass B (`<scratch>\scripts\timing.py`, `<scratch>\timing-report.json`): per picture a
  warm-up at that size, then best of 3. Pass B came out slower than pass A while the
  GPU was shared (section 1), so read the two as a range, not as a precise figure.

| Model | Params | fp32 ms per output MP (A / B) | fp16 ms per output MP (A / B) |
|---|---:|---:|---:|
| realesrgan-anime6b x4 | 4,467,779 | 63.2 / 94.7 | 30.4 / 44.8 |
| realesr-animevideov3 x4 | 621,424 | 4.0 / 5.8 | 2.4 / 3.6 |
| realcugan-up2x-nodenoise x2 | 1,284,598 | 46.6 / 62.7 | 23.2 / 35.0 |

Per picture in pass A, a 1920x1080 output took 0.12 to 0.13 s (anime_6B), 0.008 s
(Compact), 0.10 s (Real-CUGAN). One outlier: anime_6B took 0.107 s on the small
`hyptosis-faces` (96x48 input) in pass A, a first-time-at-this-size cost.

**CPU, Compact model** (`quality.py`, 24 threads, one warm-up per picture, fp32):

| Picture | Output | CPU time | ms per output MP |
|---|---|---:|---:|
| zonked-portrait | 624x900 (0.56 MP) | 0.058 s | 103.0 |
| hiroshige-shono | 1104x828 (0.91 MP) | 0.094 s | 102.9 |

### 3.2 Determinism checks (from the same runs)

| Check | Real-ESRGAN anime_6B | Compact | Real-CUGAN up2x |
|---|---|---|---|
| Two fp32 GPU runs, same input (pass B, all 15 pictures) | identical | identical | **222,822 output pixels differ, by at most 1 level** |
| fp16 vs fp32 on the GPU (pass A, 15 pictures) | 1,733,350 pixels differ, max 3 levels | 1,665,431 pixels, max 2 | 2,926,622 pixels, max 2 |
| CPU vs GPU fp32 (Compact, 2 pictures) | – | 18,543 and 54,939 pixels differ, max 1 level | – |

So the same model gives different bytes on CPU and GPU and between precisions, and
Real-CUGAN is not even run-to-run deterministic on this GPU with torch's defaults.
Baked files are reproducible only by keeping them.

## 4. Pixel art (engine's own art only)

Inputs: `tiles` = `examples/hello-grid/files/tiles.png` (192x24, 9 RGBA colours, binary
alpha), `shore` = `crates/cli/tests/fixtures/corners/shore.png` (192x160, 6 colours,
opaque), `options` = `examples/hello-grid/shots/options.png` (384x384, 8 colours,
opaque), `atlas` = `examples/hello-grid/files/font/atlas.png` (256x288, 2 RGBA colours,
binary alpha).

Commands (scripts `<scratch>\scripts\pixel.py` and `pixel_extra.py`; reports
`<scratch>\pixel-report.json`, `<scratch>\pixel-extra.json`):

```bash
cd "<scratch>" && "$USERPROFILE/shuyi-2901-venv/Scripts/python.exe" -I scripts/pixel.py > pixel-run.log 2>&1
"$USERPROFILE/shuyi-2901-venv/Scripts/python.exe" -I scripts/pixel_extra.py > pixel-extra.json
```

Methods (results in `ROOT\target\images\upscale\pixel\<method>\<name>.png`):

* `nearest-x2`, `nearest-x3`, `nearest-x4`: pixel repetition.
* `epx-x2`: EPX/Scale2x written fresh from the rules on https://www.scale2x.it/algorithm
  (if `B != H && D != F`: `E0 = D==B ? D : E`, `E1 = B==F ? F : E`, `E2 = D==H ? D : E`,
  `E3 = H==F ? F : E`), whole RGBA values compared, borders clamped. `epx-x4` = Scale2x
  applied twice.
* `scale3x-x3`: Scale3x from the same page's rules.
* `mmpx-x2`: MMPX, a line-by-line Python port of `runMMPX2X` from the paper's
  supplement (`code/js-demo.html`, "Copyright 2020 Morgan McGuire", MIT), including its
  alpha-weighted luma; only the MIT MMPX/EPX parts were used, none of the LGPL files.
* `realesrgan-anime6b-x4`, `realesr-animevideov3-x4`, and as an extra
  `realcugan-up2x-nodenoise-x2`: RGB through the model as in section 3; **alpha upscaled
  with nearest neighbour** here (to keep the hard mask), not Lanczos.

Colour counts. "New" = RGBA colours in the result that are not in the source;
"off-palette px" = share of pixels whose RGBA is not a source colour; "within 2" = share
of visible pixels (alpha > 0) whose RGB is within 2 levels (max over channels) of a source
colour; "vs nearest" = share of pixels that differ from `nearest` at the same factor.

| Method | Picture | RGBA colours | New | Off-palette px | Within 2 | Vs nearest |
|---|---|---:|---:|---:|---:|---:|
| nearest-x2/x3/x4 | tiles / shore / options / atlas | 9 / 6 / 8 / 2 | 0 | 0 % | 100 % | – |
| epx-x2 | tiles / shore / options / atlas | 9 / 6 / 8 / 2 | 0 | 0 % | 100 % | 0.29 / 3.59 / 0.22 / 1.29 % |
| scale3x-x3 | same | 9 / 6 / 8 / 2 | 0 | 0 % | 100 % | 0.28 / 4.79 / 0.21 / 1.19 % |
| epx-x4 | same | 9 / 6 / 8 / 2 | 0 | 0 % | 100 % | 0.78 / 4.85 / 0.35 / 2.13 % |
| mmpx-x2 | same | 9 / 6 / 8 / 2 | 0 | 0 % | 100 % | 0.23 / 1.43 / 0.15 / 1.03 % |
| realesrgan-anime6b-x4 | tiles | 5,533 | 5,529 | 40.15 % | 47.04 % | 40.15 % |
| | shore | 36,974 | 36,970 | 90.33 % | 35.09 % | 90.34 % |
| | options | 50,483 | 50,478 | 92.66 % | 66.62 % | 92.68 % |
| | atlas | 46,828 | 46,826 | 25.82 % | 51.35 % | 25.82 % |
| realesr-animevideov3-x4 | tiles | 10,731 | 10,727 | 43.39 % | 47.04 % | 43.39 % |
| | shore | 43,805 | 43,801 | 92.29 % | 22.90 % | 92.30 % |
| | options | 111,564 | 111,560 | 97.85 % | 80.92 % | 97.85 % |
| | atlas | 190,044 | 190,042 | 48.55 % | 11.98 % | 48.55 % |
| realcugan-up2x-nodenoise-x2 | tiles | 3,281 | 3,277 | 97.52 % | 39.70 % | 97.52 % |
| | shore | 12,010 | 12,009 | 99.96 % | 7.65 % | 99.96 % |
| | options | 40,825 | 40,823 | 97.59 % | 79.43 % | 97.59 % |
| | atlas | 93,461 | 93,459 | 87.53 % | 0.66 % | 87.53 % |

Furthest a visible neural pixel strays from any source colour: 96 to 154 levels
(anime_6B), 95 to 217 (Compact), 90 to 192 (Real-CUGAN). The atlas and tiles have black
RGB under their transparent pixels; the models blend it into glyph edges, which shows as
dark fringes once the hard alpha is put back. All classic filters keep the palette
exactly. Even Real-CUGAN shifts the flat areas (99.96 % of `shore` pixels change).
Python run time of the classic filters: under 0.02 s each (numpy), MMPX 0.01 to 0.27 s
(pure Python loop).

## 5. Figures (engine art only)

Folder `<scratch>\figures\`, built by `<scratch>\scripts\figures.py`:

```bash
cd "<scratch>" && "$USERPROFILE/shuyi-2901-venv/Scripts/python.exe" -I scripts/figures.py
```

Every figure is four panels left to right with 8-pixel black gaps, all at 4x the
source: **(1) nearest neighbour, (2) EPX x4 (Scale2x applied twice), (3) Real-ESRGAN
anime_6B, (4) realesr-animevideov3 (Compact).** Transparent pixels are composited over
flat grey (128, 128, 128). No text in the pictures.

| File | Bytes | Size | Crop of the source (x, y, w, h) | What it shows |
|---|---:|---|---|---|
| `2901-pixel-shore.png` | 148,160 | 1048x224 | `shore.png` (96, 40, 64, 56) | The coastline. EPX rounds the stair-steps of the white shore line and keeps the water stripes and grass dots. Both models erase the grass dither into flat green, turn the dithered water into smooth diagonal streaks, and draw the shore as a soft vector-like curve. |
| `2901-pixel-tiles.png` | 58,009 | 1560x96 | `tiles.png` (24, 0, 96, 24): dither tile, `[ ]`, `@`, `&` | anime_6B turns the checker dither into vertical stripes and over-saturates the yellow brackets; Compact blurs the dither. Both put dark fringes around `@` and `&` (black RGB under transparency). EPX keeps every tile but rounds glyph corners. |
| `2901-pixel-options.png` | 126,796 | 1560x176 | `options.png` (90, 78, 96, 44): the "Press ..." highlight, "Down", "Left" | UI text. EPX rounds the corners of the highlight box and of letters. The models smooth the 1-pixel font into anti-aliased strokes with slight ringing, and change the highlight's blue. |

## 6. Files

* Scripts: `<scratch>\scripts\quality.py`, `pixel.py`, `pixel_extra.py`, `timing.py`,
  `figures.py`.
* Reports: `<scratch>\quality-report.json`, `quality-run.log`, `timing-report.json`,
  `pixel-report.json`, `pixel-extra.json`, `pixel-run.log`.
* Weights: `<scratch>\weights\` (never in ROOT).
* Results: `ROOT\target\images\upscale\{realesrgan-anime6b-x4, realesr-animevideov3-x4,
  realcugan-up2x-nodenoise-x2, lanczos-x2, lanczos-x4, nearest-x2, nearest-x4}\<id>.png`
  and `ROOT\target\images\upscale\pixel\<method>\{tiles, shore, options, atlas}.png`.
