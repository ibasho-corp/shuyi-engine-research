# Ticket 2901 research: upscaling (neural and pixel-art)

Every source below was read on **2026-12-02** (checked 2026-12-02). Claims cite a
reference `[Rn]`/`[Pn]`/`[Dn]`/`[Xn]`; the reference list at the end gives each URL
with "checked 2026-12-02". License facts come from the repository's own LICENSE file
or file header (read through the GitHub API or raw.githubusercontent.com), release
asset sizes from the GitHub releases API, wheel sizes from PyPI's JSON API or an HTTP
HEAD on the wheel URL. Nothing was installed or run; two zip files were listed in
memory (no disk) to see their contents. Numbers marked **(derived)** are my own
arithmetic from sources, not quoted figures; numbers marked **(assumption)** are not
sourced.

## 0. Short answer

* **Painted art, portraits, UI: bake time, not run time.** Real-ESRGAN (BSD-3-Clause),
  waifu2x/nunif (MIT) and Real-CUGAN (MIT) are allowed in code and weights, have
  anime/illustration models, and run offline on the RTX 5090 in seconds. Shipping the
  baked PNGs is deterministic in the bytes; a run-time upscaler in floats is not
  (section 4). APISR is out (GPL-3.0 plus "academic use only"); most popular community
  anime models (AnimeSharp, AnimeJaNai, UltraSharp, AniScale) are non-commercial.
* **A tiny model at run time is possible but not attractive.** SPAN/Compact-class nets
  (0.14 M to 0.6 M parameters, about that many multiply-adds per input pixel) could run
  once at load on a native CPU in roughly a second per portrait (derived + assumption),
  much slower on wasm32. An Anime4K-class shader net (MIT, about 2 K multiply-adds per
  pixel) runs in real time in a fragment shader but needs float render targets
  (WebGL2 + `EXT_color_buffer_float`) and gives GPU-dependent pixels.
* **Pixel art: do not upscale it with a model.** Engines and drivers do integer
  nearest-neighbour scaling, with black bars or a "sharp bilinear" pass for the
  non-integer remainder (Godot `integer` scale mode, Unity Pixel Perfect Camera,
  NVIDIA's driver integer scaling). Optional style filters that are allowed and keep the
  palette: MMPX (MIT), ScaleFX (MIT), CleanEdge (MIT), and EPX/Scale2x/Scale3x/Eagle
  written fresh from their published rules. xBR and OmniScale (both MIT) blend new
  colours. hqx (LGPL-2.1), xBRZ (GPL-3.0), 2xSaI/Super Eagle (GPL), SABR (GPL-2+) and the
  AdvanceMAME Scale2x code (GPL-2.0) are denied as code.
* **Run recipe:** about **2.11 GB** to download for the Python + CUDA route (2.0 GB of it
  is the PyTorch CUDA wheel), or about **91.5 MB** for the no-Python route
  (two ncnn-vulkan portable zips that already contain the models). See section 5.

## 1. Neural upscalers

### 1.1 Table

Allowed = code and weights under the allowed licenses. "Weights license" = what the
repository says about the weight files; none of these repositories has a separate
weights license, so the weights fall under the repository's license unless stated.

| Name | Code license (URL) | Weights license | Size / cost | Allowed for us? | Notes |
|---|---|---|---|---|---|
| Real-ESRGAN `RealESRGAN_x4plus` | BSD-3-Clause, https://github.com/xinntao/Real-ESRGAN/blob/master/LICENSE [R1] | Same repo, GitHub release, no separate terms [R2] | 67,040,989 B fp32 = 16.7 M params (derived); about 17.9 G multiply-adds per input pixel at 4x (derived from the RRDBNet layer sizes) | Yes | General/photo model. Trained on DF2K (DIV2K + Flickr2K) + OST [R5]; DIV2K is "for academic research purpose only" [R37] (training-data caveat, not a license on the weights). |
| Real-ESRGAN `RealESRGAN_x4plus_anime_6B` | BSD-3-Clause [R1] | Same [R2] | 17,938,799 B = 4.47 M params (RRDB with 6 blocks; APISR lists RRDB-6 at 4.47 M [R19]); about 5.7 G multiply-adds per input pixel (derived) | Yes | "optimized for anime images with much smaller model size" [R3]. ncnn fp16 copy is 8,943,500 B [R7]. |
| Real-ESRGAN `realesr-animevideov3` (SRVGGNetCompact) | BSD-3-Clause [R1] | Same [R2] | 2,504,012 B = about 0.62 M params; about 0.62 M multiply-adds per input pixel (derived); V100: 10.0 fps at 1921x1080 input, 22.6 fps at 1280x720 (model time only) [R4] | Yes | Smallest official Real-ESRGAN model; 2x/3x/4x in the ncnn package (1,247,368 B each) [R7]. Candidate for a run-time experiment. |
| waifu2x (nunif, PyTorch) | MIT, https://github.com/nagadomi/nunif/blob/master/LICENSE [R8]; original waifu2x MIT [R11] | Same repo, release `0.0.0` assets [R9] | All PyTorch models zip 437,581,750 B (2025-05-02); new `swin_unet` art models zip 115,825,363 B (2026-08-17); ONNX models zip 701,149,862 B [R9] | Yes | nunif's only license note is that its *binary builds* may be GPL because the PyAV wheel bundles GPL ffmpeg [R8]; irrelevant for torch.hub use. In-browser version "unlimited:waifu2x" runs on onnxruntime-web and its own README says "It's very slow" [R10]. |
| waifu2x-ncnn-vulkan | MIT, https://github.com/nihui/waifu2x-ncnn-vulkan [R12] | Bundled models (cunet, upconv_7) | Windows zip 35,497,352 B (20250915) [R12]; GTX 1070: cunet 2x, 1000x1000 to 2000x2000 in 2.26 to 2.46 s total including I/O [R12] | Yes | Portable, no CUDA. |
| Real-CUGAN | MIT, https://github.com/bilibili/ailab/blob/main/Real-CUGAN/LICENSE [R13] | Same repo; weights in release `Real-CUGAN` as `updated_weights.zip` 54,001,450 B [R14] | `up2x-*.pth` 5,147,249 B each = about 1.29 M params (derived); V100: 3.4 fps at 1921x1080 [R4] | Yes | "trained in a million scale anime dataset, using the same architecture as Waifu2x-CUNet", 2x/3x/4x [R13]. Dataset not published. |
| realcugan-ncnn-vulkan | MIT [R15] | Bundled `models-se`, `models-pro`, `models-nose` (about 2.6 MB each, fp16) [R15] | Windows zip 45,977,449 B (20220728) [R15]; `-g -1` runs on the CPU [R15] | Yes | Zip contains a LICENSE file and `vcomp140.dll` (Microsoft OpenMP runtime) [R15]. |
| SwinIR | Apache-2.0, https://github.com/JingyunLiang/SwinIR [R16] | Same repo, release `v0.0` [R16] | Classical SwinIR-M x4: 67,869,037 B, 11.9 M params, 788.6 G FLOPs (input size not stated next to it), 0.539 s on an RTX 2080 Ti for a 256x256 LR image [R16]; lightweight SwinIR-S x4 file 17,225,941 B; real-world SwinIR-L x4 GAN 142,473,939 B [R16] | Yes | Transformer, slow. Real-world models trained on DIV2K, Flickr2K, OST, WED, FFHQ, Manga109, SCUT-CTW1500 [R16] (research-only datasets among them). Photo-oriented. |
| HAT | Apache-2.0, https://github.com/XPixelGroup/HAT [R17] | Same repo; weights only on Google Drive / Baidu [R17] | HAT 20.8 M params / 102.4 G multi-adds; HAT-S 9.6 M / 54.9 G (x4, table input size not stated) [R17]; file about 83 MB for HAT (derived, 4 B per param) | Yes | Has `Real_HAT_GAN_SRx4` and `_sharper` real-world GAN models [R17]. Heavy. |
| DAT | Apache-2.0, https://github.com/zhengchen1999/DAT [R18] | Same repo; Google Drive / Baidu [R18] | DAT 14.80 M / 275.75 G FLOPs (3x512x512 output); DAT-S 11.21 M; DAT-light 573 K / 49.69 G (1280x720 output) [R18] | Yes | Bicubic x4 on DF2K: photo-oriented. |
| APISR | **GPL-3.0**, https://github.com/Kiteretsu77/APISR [R19] | GPL-3.0 + "released for academic use only" disclaimer [R19] | 4x GRL 6,479,400 B (1.03 M params, 0.078 s for 256x256 on a 3090 Ti); 2x/4x RRDB about 18 MB (4.47 M); 4x DAT 87,038,898 B (10.89 M, 0.683 s) [R19] | **No** | Anime-specific and good, but denied. Its GRL/RRDB/DAT architectures can be loaded by spandrel, the weights are still APISR's. |
| SPAN | Apache-2.0, https://github.com/hongyuanyu/SPAN [R20] | Same repo; one Google Drive file [R20] | SPAN x4: 498 K params, 13.67 ms; SPAN-S x4 426 K, 12.22 ms (hardware not stated) [R21]; NTIRE 2024 entry 0.151 M params, 9.83 G FLOPs, 5.592 ms on an RTX 3090 [R21] | Yes (SPAN arch and weights) | Repo is built on BasicSR and carries BasicSR's `LICENSE/` folder, including the **NVIDIA Source Code License-NC** for StyleGAN2 code [R20][R23]: copy only the SPAN architecture (spandrel's copy is Apache-2.0 [R25]). DIV2K/LSDIR bicubic training: photo-oriented. |
| SPANV2 (NTIRE 2026 ESR winner, XiaomiMM) | Not released yet | Report says code and weights "will be available" in the organizers' repository [R22] | 0.139 M params, 9.11 G FLOPs (256x256 input), 5.256 ms [R22] | Unknown: **no** until released | Newest small model found (April 2026). Next two places are pruned/distilled SPAN-F variants, 0.142 M and 0.144 M [R22]. |
| AnimeSR (Tencent ARC) | "Apache License Version 2.0 except for the third-party components listed below" [R38] | Not checked | Not checked | Unclear (third-party parts) | Video model; listed for completeness. |
| Community models (OpenModelDB) | Each model's own declared license [R26] | Declared per model [R26] | 672 models: CC-BY-NC-SA-4.0 227, CC-BY-4.0 123, WTFPL 73, CC-BY-NC-4.0 53, Apache-2.0 51, CC0-1.0 45, none 27, GPL-3.0 27, MIT 22, CC-BY-SA-4.0 14, BSD-3-Clause 9, Unlicense 1 [R26] | Mostly **no** | The popular art models are non-commercial: 4x-AnimeSharp, 2x-AnimeSharpV2/V3/V4, all AnimeJaNai, 4x-UltraSharp(V2), 4x-IllustrationJaNai (CC-BY-NC-SA-4.0); AniScale, AniSD (CC-BY-NC-4.0); Nomos (CC-BY-4.0, not on our list) [R26]. Permissive small art models exist, e.g. 2x-ModernSpanimationV1 (MIT, SPAN, ONNX 1,465,817 B) [R26][R27], 4x-animerd-v1 (CC0-1.0, Compact, 5,004,681 B), 2x-smbss (Apache-2.0, Compact) [R26]. Licenses are author-declared, and training sets are often frames of other people's shows (2x-DigitalPokemon-s, "MIT", is trained on Pokemon dub screenshots [R26]). |
| Anime4K (GLSL shaders) | MIT, https://github.com/bloc97/Anime4K (header of every shader) [R28] | Weights are literal constants inside the MIT shaders [R28] | CNN x2 M: 9 passes of 4-channel 3x3 convolutions; 123 `mat4` multiply-adds per pixel in the file, about 2 K multiply-adds per input pixel (derived); "Each step in size for CNN shaders doubles the processing time" (S, M, L, VL, UL) [R28] | Yes | Real-time anime-video upscaler; mpv hook format (`//!HOOK`, `//!SAVE`), so it needs porting. Intermediate textures are float: mpv's FBO default is "16bit float (rgba16f, rgba16hf)" [R29]. Ports: Anime4K-rs MIT, Anime4K-WebGPU MIT, Anime4KCPP **GPL-3.0** [R36]. |
| AMD FSR 1 (EASU + RCAS), NVIDIA Image Scaling | MIT, https://github.com/GPUOpen-Effects/FidelityFX-FSR ; MIT, https://github.com/NVIDIAGameWorks/NVIDIAImageScaling [R35] | No learned weights (NIS has fixed coefficient tables in the SDK) | Single-pass spatial upscale + sharpen shaders | Yes | Not ML; listed as the non-ML run-time alternative for painted art at non-integer scale. |

### 1.2 Runners and loaders

| Name | License (URL) | Allowed? | Notes |
|---|---|---|---|
| spandrel 0.4.2 (PyPI, 2026-02-21) | MIT, https://github.com/chaiNNer-org/spandrel [R25] | Yes | Loads `.pth`/`.safetensors` for ESRGAN/Real-ESRGAN, Compact, SwinIR, HAT, DAT, SPAN, Real-CUGAN, PLKSR, MoSR, RCAN, etc. The `spandrel` package "only contains architectures with permissive and public domain licenses"; non-commercial ones live in `spandrel_extra_arches` [R25]. Each `__arch/` keeps its original license (ESRGAN Apache-2.0, RealCUGAN MIT, SPAN Apache-2.0) [R25]. Requires Python >= 3.10, deps torch, torchvision, safetensors, numpy, einops, typing_extensions [R25]. It restricts unpickling of `.pth` but "still doesn't fully solve" code execution; prefer `.safetensors` [R25]. |
| `realesrgan` 0.3.0 / `basicsr` 1.4.2 (PyPI) | BSD-3 / Apache-2.0, but basicsr bundles StyleGAN2 code under the **NVIDIA Source Code License-NC** and DFDNet code under **CC-BY-NC-SA-4.0** [R23] | **Avoid** | basicsr 1.4.2 (2022-08-30, sdist only) still has `from torchvision.transforms.functional_tensor import rgb_to_grayscale` (line 8 of `basicsr/data/degradations.py`), which torchvision 0.17+ removed [R24]; fixed on BasicSR's master, never released [R24]. Use spandrel instead. |
| ncnn | BSD-3-Clause, plus zlib (neon/sse/avx_mathfun) and BSD-2 (squeezenet, caffe.proto) parts, https://github.com/Tencent/ncnn/blob/master/LICENSE.txt [R31] | Yes | Vulkan GPU or CPU; used by all `*-ncnn-vulkan` tools. |
| ONNX Runtime (`onnxruntime-gpu` 1.32.0) | MIT (PyPI metadata) [R34] | Yes | cp314 Windows wheel 158,530,311 B [R34]. |
| tract | MIT OR Apache-2.0, https://github.com/sonos/tract [R32] | Yes | Pure-Rust ONNX/NNEF runner, "runs them anywhere", lists WebAssembly as a target and has a `wasm-model-bench` example [R32]. The natural choice for a load-time CPU experiment in the engine. |
| burn / candle / ort | Apache-2.0 (GitHub's detected license) [R33] | Yes | burn imports ONNX as Rust code (burn-onnx); its wasm path is WebGPU or ndarray, not WebGL [R33]. |
| chaiNNer, upscayl, Anime4KCPP | GPL-3.0, AGPL-3.0, GPL-3.0 [R36] | **No** | Popular GUIs; denied even as tools under our rule. |

### 1.3 Could a tiny model run in the game?

* **Cost model.** For networks that run entirely at input resolution (SRVGGNetCompact,
  SPAN), multiply-adds per input pixel are about equal to the parameter count. Check:
  SPAN's NTIRE entry has 0.151 M params and 9.83 G FLOPs on a 256x256 input [R21][R22],
  and 9.83e9 / 65,536 = 150 K per pixel (derived). So per input megapixel (derived):
  SPAN-class 0.15 T multiply-adds; realesr-animevideov3 0.62 T; Real-CUGAN up2x unknown
  (U-Net; V100 3.4 fps at 1080p vs 10 fps for animevideov3 [R4]); RealESRGAN anime_6B
  about 5.7 T; RealESRGAN_x4plus about 17.9 T; Anime4K CNN x2 M about 0.002 T.
* **CPU at load (native).** At an assumed 100 to 300 G multiply-adds per second for a
  multi-threaded SIMD runtime such as tract on a desktop CPU **(assumption)**, a
  512x512 portrait (0.26 MP) takes about 0.1 to 0.4 s with a SPAN-class model, 0.5 to
  1.6 s with animevideov3, 5 to 15 s with anime_6B (derived). Only SPAN/Compact-class
  models are plausible at load time.
* **wasm32.** Single-threaded wasm SIMD is several times slower than native **(assumption)**;
  the waifu2x author calls his onnxruntime-web build "very slow" [R10]. Load-time
  upscaling on the web would need caching between runs or a GPU path.
* **WebGL fragment shader.** Anime4K shows a small CNN (about 2 K multiply-adds per pixel)
  runs in real time as shader passes [R28]. Requirements: one pass per layer, signed
  intermediate values in float textures (mpv uses rgba16f [R29]); in WebGL that means
  WebGL2 + `EXT_color_buffer_float` ("available to WebGL 2 contexts only", Baseline since
  September 2021) or the half-float extensions on WebGL1 [R30]. miniquad can create
  either a `webgl` or a `webgl2` context [D6]. A SPAN-class net run *once* at load as
  shader passes is also conceivable (0.26 MP x 0.15 M = 39 G multiply-adds, derived),
  but it is a sizable port and its output differs per GPU (section 4).
* **Licences for a run-time path.** Anime4K (MIT), Real-ESRGAN Compact (BSD-3), SPAN
  (Apache-2.0), tract (MIT/Apache) are all shippable; MIT/BSD/Apache need their notices
  in the game.

## 2. Pixel-art scalers

### 2.1 Table

The libretro `slang-shaders` repository has no repository-wide license; every file
carries its own header [P1]. "Palette" = whether the output contains only colours of the
input.

| Name | Code license (URL) | Weights license | Size / cost | Allowed for us? | Notes |
|---|---|---|---|---|---|
| Nearest-neighbour, integer factor | Trivial; no code needed | n/a | 1 texel fetch per output pixel | Yes | Keeps palette. What engines and drivers do for pixel art (section 3). |
| sharp-bilinear (Themaister) | **Public domain**, https://github.com/libretro/slang-shaders/blob/master/pixel-art-scaling/shaders/sharp-bilinear.slang [P13]; `sharp-bilinear-simple` (rsn8887) also public domain [P13] | n/a | 1 bilinear fetch per pixel | Yes | "Does a bilinear stretch, with a preapplied Nx nearest-neighbor scale" [P13]: crisp interiors, blended 1-pixel seams, for non-integer factors. `bandlimit-pixel` (Themaister) is MIT [P13]. |
| EPX / Scale2x / AdvMAME2x | AdvanceMAME code **GPL-2.0**, https://github.com/amadvance/scale2x [P6]; libretro `scale2x.slang` says "License: GNU-GPL" [P6]; `epx.slang` says "license GPL, I think" [P7] | n/a | 4 neighbours, a few compares per output pixel | Yes if written fresh; GPL code no | Full rules are on https://www.scale2x.it/algorithm (e.g. `E0 = D == B && B != F && D != H ? D : E`) [P6] and Wikipedia [P14]; MMPX's supplement ships its own **MIT** EPX implementation [P8]; SameBoy's MIT `Scale2x.fsh` is "adapted from" a gist [P4]. Keeps palette [P14]. |
| Scale3x / AdvMAME3x | Same GPL code [P6] | n/a | 9 outputs per input from a 3x3 neighbourhood | Yes if written fresh | Rules on scale2x.it [P6]; keeps palette [P14]. |
| Eagle | No reference code checked | n/a | 3x3 neighbourhood | Yes if written fresh | Full rules on Wikipedia [P14]; keeps palette [P14]. |
| 2xSaI / Super 2xSaI / Super Eagle (Kreed) | **GPL**: libretro files say "Copyright (c) 1999-2001 by Derek Liauw Kie Fa, License: GNU-GPL" and "Copied from the Dosbox source code ... License: GNU-GPL" [P9]; Wikipedia: Kreed released the source under the GPL [P14] | n/a | 4x4 neighbourhood | **No** | Blends colours [P14]. Wikipedia gives only partial logic [P14]; writing it fresh would mean re-deriving the decision rules from GPL code. Not worth it. |
| hq2x/hq3x/hq4x (Maxim Stepin) | **LGPL-2.1**: https://github.com/grom358/hqx, https://github.com/CrossVR/hqx-shader, libretro `hq2x.slang` [P5] | Lookup table is part of the code | 3x3 neighbourhood + YUV thresholds + LUT texture | **No** (as code) | Blends colours [P14]. Allowed alternative: Lior Halphon's own HQ2x, **MIT** (libretro `hq2x-halphon.slang`, SameBoy `Shaders/HQ2x.fsh`), "Based on" the pkh.me article "butchering hqx scaling filters" [P4][P5]. Wikipedia also says a bsnes author released an hq2x implementation to the public domain [P14] (not checked at its source). |
| xBR (Hyllian), lv1/lv2/lv3, Super-xBR | **MIT** in libretro: `xbr-lv2-standalone.slang` "Copyright (C) 2011-2022 Hyllian" with the MIT text; `super-xbr-pass0.slang` MIT [P2]. xBRjs (JS) MIT [P16] | n/a | lv2: single pass, 21 texture fetches per output pixel, 11 `mix()` calls in the file [P2] | Yes | Blends colours (the `mix()` calls). Note: in 2020 the MMPX authors used an older xBR GLSL under LGPL [P8]; the current libretro files are MIT. |
| xBRZ (Zenju) | **GPL-3.0**, https://sourceforge.net/projects/xbrz/ (last update 2026-02-23) [P10]; libretro `2xbrz.slang` quotes the HqMAME GPL-3 notice [P10] | n/a | CPU filter, 2x to 6x | **No** | Blends colours. |
| SABR | **GPL-2.0-or-later**, libretro `sabr-v3.0.slang` [P11] | n/a | Single pass | **No** | |
| ScaleFX (Sp00kyFox) | **MIT**, "Copyright (c) 2016 Sp00kyFox", https://github.com/libretro/slang-shaders/blob/master/edge-smoothing/scalefx/shaders/scalefx-pass0.slang [P3] | n/a | 5 passes (4 at 1x, last at 3x) after a stock pass; 3x only [P3] | Yes | "The filtered picture will only consist of colours present in the original" [P3]. Started as an improvement on Scale3x [P3]. |
| OmniScale (Lior Halphon) | **MIT** (libretro `omniscale.slang`; SameBoy is Expat except its iOS/HexFiend folders) [P4] | n/a | Single pass, 16 texture fetches, any factor [P4] | Yes | "derived from the pattern based design of HQnx" but redesigned "as resolution independent graphic generator" [P4]. Blends (39 `mix()` calls) [P4]. |
| MMPX (McGuire & Gagiu, JCGT 2021) | **MIT**: "All other source files, including the Nearest, Bilinear, EPX, and MMPX implementations are provided under the MIT license", in the supplement's `code/README.md` [P8]; libretro `mmpx.slang` "License: MIT" [P8] | n/a | "less than 0.5 ms" for a 64 K-pixel screen "on a GPU or CPU" [P20]; 2x only | Yes | "preserving the palette, transparency, and single-pixel features" [P20]. Do not copy the supplement's HQX/XBR C++ and GLSL files: they are LGPL [P8]. The paper itself is enough to write it fresh; the reference code is short C++/JS/GLSL. |
| CleanEdge (torcado) | **MIT**, "Copyright (c) 2022 torcado", gist https://gist.github.com/torcado194/e2794f5a4b22049ac0a41f972d14c329 [P12]; libretro port `include/cleanEdge.inc` keeps the MIT text [P12] | n/a | Single shader, any scale, rotation, a 5x5 neighbourhood | Yes | The page says it is "designed for rotating sprites" and "MIT licensed" [P12]. The shader has no `mix()`: it returns one of the sampled source colours (by inspection) [P12], so it keeps the palette when the source is sampled nearest. |
| RotSprite (Xenowhirl) | No reference implementation checked | n/a | 8x upscale (modified Scale2x three times), rotate with nearest, downsample [P14] | Yes if written fresh | "does not introduce new colors" [P14]. Wikipedia gives the steps, not full rules [P14]. Rotation, not magnification. |
| Kopf–Lischinski "Depixelizing Pixel Art" (SIGGRAPH 2011) | Paper only from the authors [P15]; implementations: jerith/depixel **MIT** (Python), falichs/Depixelizing-Pixel-Art-on-GPUs **MIT** (Kreuzer, Kopf, Wimmer 2015 GPU version), libdepixelize (Inkscape) GPL-2/3, LGPL-2.1/3 per Launchpad [P15] | n/a | Offline: similarity graph, crossing resolution, spline fitting; the GPU version is real time [P15] | Yes (paper or MIT code) | Output is a vector image, not pixels; whether new colours appear depends on how it is rasterised (not checked). The jerith README says "As far as I know, the algorithm is not covered by any patents" [P15]; I found no patent in one search (not a legal check). |
| Neural models on pixel art | OpenModelDB: 53 models tagged `pixel-art`: 25 CC-BY-NC-SA, 20 CC-BY-NC, 3 GPL-3.0, 2 WTFPL, 2 CC0, 1 none [R26] | Per model | ESRGAN-size (67 MB) [R26] | Mostly no | Invent detail and colours; not style-preserving. |

## 3. What pixel-art games and engines do at large screen sizes

* **Godot 4** (docs labelled 4.7): for pixel art, stretch mode `viewport`, aspect `keep`
  "(with black bars)", and since Godot 4.2 a **Stretch Scale Mode** `integer` that rounds
  the scale down to a whole number; `fractional` scaling "will lead to uneven pixel
  scaling which results in incorrect appearance of pixel art". A 640x360 base "scales to
  1280x720, 1920x1080, 2560x1440, and 3840x2160 without any black bars when using integer
  scaling" [P17].
* **Unity URP Pixel Perfect Camera:** "Upscale Render Texture" renders at the reference
  resolution and "then upscales the temporary texture to the viewport size"; Crop Frame
  pillarbox/letterbox/windowbox use black bars; "Stretch Fill" with filter **Point** "keeps
  pixels sharp but can result in shimmering", or **Retro AA** "using bilinear filtering,
  which can make the edges of pixels blurrier but reduces shimmer" [P18].
* **GPU drivers:** NVIDIA added "Integer Scaling" in driver 436.02 (gamescom 2019)
  because "many pixel art games have to scale to fit the display, resulting in a blurry
  image" [P19].
* **Emulators:** libretro ships integer-friendly helpers: sharp-bilinear for non-integer
  factors [P13], and the edge-smoothing filters as user options [P1].
* **MMPX authors' advice:** no single filter wins; "We recommend EPX and base XBR for
  content with exclusively rounded corners, and HQX and antialiased XBR for content with
  large palettes, gradients, and antialiasing" [P20].
* **Honest answer:** the standard is integer nearest-neighbour plus black bars or a
  sharp-bilinear remainder. Smoothing filters are a style choice offered as an option.
  Neural upscalers are not used on pixel art by the engines above; they add colours and
  invent detail, and the models trained for it are almost all non-commercial [R26].

## 4. Determinism

* **Shaders (run time).** GLSL ES 3.00 §4.5.1 [D1]: highp `a+b`, `a-b`, `a*b` are
  correctly rounded, but `a/b` is only "2.5 ULP", `exp`/`exp2` "(3 + 2 * |x|) ULP",
  `log` "3 ULP" outside [0.5, 2.0]; `a*b+c` may be a fused or a two-step operation;
  subnormals "can be flushed to 0"; "The rounding mode is not defined"; trigonometric
  functions "have undefined precision"; mediump only guarantees relative precision
  2^-10; and "an implementation is allowed to vary the representation of numeric values,
  both within a shader and between different shaders" [D1]. On WebGL1 (GLSL ES 1.00),
  "Highp in fragment shaders is an optional part of the OpenGL ES 2.0 spec" [D2]. So a
  CNN or edge filter in floats gives slightly different pixels on different GPUs and
  drivers; for a CNN the last bits rarely matter visually, for threshold-based edge
  filters (xBR, OmniScale, hqx YUV thresholds) a near-threshold pixel can flip.
* **CPU (load time).** Bit-identical float results across machines are possible only
  with the same compiler, architecture and care ("yes, if...") [D5]. SIMD runtimes
  (tract, ONNX Runtime) use per-architecture kernels, so x86_64 and wasm32 results can
  differ in the last bits (derived). EPX/Scale2x/Eagle/MMPX decide by comparing source
  colours, so an integer implementation is bit-exact everywhere (derived).
* **Bake time.** The shipped PNG bytes are fixed, so every platform shows the same
  pixels. Re-running the bake is not guaranteed to reproduce them: "Completely
  reproducible results are not guaranteed across PyTorch releases, individual commits, or
  different platforms", and cuDNN "can be a source of nondeterminism" unless
  `torch.use_deterministic_algorithms(True)` or `cudnn.deterministic = True` [D3]. The
  ncnn tools tile the image, which "may introduce block inconsistency (and also generate
  slightly different results from the PyTorch implementation)" [R3]. Treat the baked
  files as source assets (keep them, record tool, model hash and settings), not as a
  build step expected to reproduce bit-for-bit.
* **Engine fit.** The engine's float ban is for simulations; graphics are a skin. Golden
  image tests of a look stay stable with baked assets or integer CPU filters; a float
  shader upscaler would need tolerant comparisons per GPU (derived).

## 5. Run recipe (Windows 11, Python 3.14, RTX 5090 Laptop, about 10 images)

Nothing below was run. Do it in a folder outside the engine repository; the outputs are
game art and belong to the game, not the engine.

### 5.1 Facts the recipe rests on

* PyTorch on PyPI is 2.15.0 (2026-10-28), requires Python >= 3.11; its Windows wheels
  on PyPI are CPU builds (126,735,321 B for cp314) [X2]. CUDA builds come from
  `download.pytorch.org`: torch 2.15.0 has cp314 Windows wheels for **cu132** and
  **cu134**; torch 2.14.1 for cu126, cu130, cu132 [X1].
* torchvision 0.30 (the usual partner of torch 2.15) does not exist on either index;
  the newest CUDA torchvision for cp314 Windows is 0.29.1+cu132 [X1][X3]. Use the matched
  pair **torch 2.14.1 + torchvision 0.29.1**.
* torchvision requires Python `>=3.10,!=3.14.1` [X3]: Python 3.14.1 had a regression
  that breaks torchvision ("This was fixed in 3.14.2") [X3]. Use 3.14.2 or later; the
  python.org FTP has 3.14.10, installer 33,498,520 B [X7].
* Blackwell (sm_120) is supported by official wheels "since its 2.7.0 release ... via its
  CUDA 12.8 builds" (PyTorch staff on the forum) [X4]; cu132 is newer.
* CUDA 13.2 is the R595 driver branch; CUDA 13.x runs on drivers >= 580 under minor
  version compatibility [X5]. Update the NVIDIA driver first.
* The Windows CUDA wheel carries NVIDIA's CUDA libraries inside it (no `nvidia-*`
  dependencies in its metadata [X1]); those libraries are proprietary (the same
  libraries on PyPI are `LicenseRef-NVIDIA-Proprietary` [X6]).
* Avoid the `realesrgan`/`basicsr` pip packages (broken import, NC code) [R23][R24];
  load the weights with spandrel [R25].

### 5.2 Steps (PowerShell)

```powershell
# 1. Python 3.14.x (not 3.14.1) from python.org, then a venv outside the repo
py -3.14 -m venv "$env:USERPROFILE\upscale-venv"
& "$env:USERPROFILE\upscale-venv\Scripts\Activate.ps1"
python -m pip install --upgrade pip

# 2. PyTorch with CUDA 13.2 (matched pair)
pip install torch==2.14.1 torchvision==0.29.1 --index-url https://download.pytorch.org/whl/cu132

# 3. Loader and image I/O from PyPI
pip install spandrel==0.4.2 pillow numpy

# 4. Check the GPU is seen
python -c "import torch; print(torch.__version__, torch.cuda.is_available(), torch.cuda.get_device_name(0), torch.cuda.get_arch_list())"

# 5. Weights (GitHub releases)
mkdir weights
curl.exe -L -o weights\RealESRGAN_x4plus_anime_6B.pth https://github.com/xinntao/Real-ESRGAN/releases/download/v0.2.2.4/RealESRGAN_x4plus_anime_6B.pth
curl.exe -L -o weights\realcugan.zip https://github.com/bilibili/ailab/releases/download/Real-CUGAN/updated_weights.zip
Expand-Archive weights\realcugan.zip -DestinationPath weights
# optional, 2.5 MB: the Compact model, the run-time candidate
curl.exe -L -o weights\realesr-animevideov3.pth https://github.com/xinntao/Real-ESRGAN/releases/download/v0.2.5.0/realesr-animevideov3.pth
```

A script of about 20 lines (`upscale.py <weights.pth> <in_dir> <out_dir>`): load with
`spandrel.ModelLoader().load_from_file(path)`, assert `ImageModelDescriptor`,
`.cuda().eval()`; per PNG: convert to float RGB in [0, 1], tensor `1x3xHxW`, run under
`torch.no_grad()`, clamp, save. The models are RGB-only: upscale the alpha channel
separately (run it as a grey image through the same model, or resize it with Lanczos)
and recombine; check edges of transparent sprites for halos. spandrel has no tiling
("does not yet have easy inference code" [R25]); 10 portraits fit in the laptop GPU's
memory without it (assumption). Real-CUGAN weights to use:
`updated_weights/up2x-latest-conservative.pth` (5,147,249 B) or `up4x-latest-*.pth` [R14].

### 5.3 Download size (Python route)

| Item | Bytes | Source |
|---|---:|---|
| torch-2.14.1+cu132-cp314-cp314-win_amd64.whl | 2,001,146,779 | HEAD on download-r2.pytorch.org [X1] |
| torchvision-0.29.1+cu132-cp314-cp314-win_amd64.whl | 6,589,743 | [X1] |
| numpy 2.5.5 cp314 win_amd64 | 12,710,543 | PyPI [X8] |
| pillow 13.0.0 cp314 win_amd64 | 7,281,830 | PyPI [X8] |
| sympy 1.14.0, mpmath 1.4.1, networkx 3.7, jinja2 3.1.6, markupsafe 3.0.4, filelock 4.3.2, fsspec 2026.9.0, typing_extensions 4.16.0, setuptools 84.2.1 | 10,547,222 | PyPI [X8] |
| spandrel 0.4.2, safetensors 0.8.0 (abi3 win_amd64), einops 0.8.2 | 741,989 | PyPI [X8] |
| **Packages subtotal** | **2,039,018,106** | |
| RealESRGAN_x4plus_anime_6B.pth | 17,938,799 | [R2] |
| Real-CUGAN updated_weights.zip (11 models) | 54,001,450 | [R14] |
| **Total** | **2,110,958,355 (about 2.11 GB)** | |
| optional realesr-animevideov3.pth | 2,504,012 | [R2] |
| optional Python 3.14.10 installer | 33,498,520 | [X7] |

pip may pull the torch dependencies from the PyTorch index instead of PyPI, with
slightly different versions and sizes; the unpacked install is larger than the download.

### 5.4 Without Python: ncnn-vulkan portable binaries

* Real-ESRGAN: `realesrgan-ncnn-vulkan-20220424-windows.zip`, **45,474,481 B**,
  https://github.com/xinntao/Real-ESRGAN/releases/download/v0.2.5.0/realesrgan-ncnn-vulkan-20220424-windows.zip
  [R2]. "includes all the binaries and models required. No CUDA or PyTorch environment
  is needed" [R3]. Contents: `realesrgan-ncnn-vulkan.exe` (6.2 MB), models
  `realesrgan-x4plus` (33.4 MB fp16), `realesrgan-x4plus-anime` (8.9 MB),
  `realesr-animevideov3-x2/x3/x4` (1.25 MB each), `vcomp140.dll`, `vcomp140d.dll`, sample
  JPEGs and `onepiece_demo.mp4`; no LICENSE file [R7]. Source license MIT [R6].
* Real-CUGAN: `realcugan-ncnn-vulkan-20220728-windows.zip`, **45,977,449 B**,
  https://github.com/nihui/realcugan-ncnn-vulkan/releases/download/20220728/realcugan-ncnn-vulkan-20220728-windows.zip
  [R15]; MIT, LICENSE included, models-se/pro/nose, `vcomp140.dll` [R15].
* Optional waifu2x: `waifu2x-ncnn-vulkan-20250915-windows.zip`, 35,497,352 B, MIT [R12].
* **Total: 91,451,930 B (about 91.5 MB)**, or about 127 MB with waifu2x.

```powershell
.\realesrgan-ncnn-vulkan.exe -i in -o out_esrgan -n realesrgan-x4plus-anime -s 4 -f png
.\realcugan-ncnn-vulkan.exe  -i in -o out_cugan  -s 2 -n -1 -m models-se -f png
```

Flags as documented [R3][R15] (`-n` is the denoise level for Real-CUGAN, -1 = none;
`-t` tile size; `-g -1` = CPU for Real-CUGAN). Needs only the GPU driver's Vulkan.

### 5.5 License flags on the tools themselves (not shipped)

* Python is under the "PSF License Version 2" (plus Zero-Clause BSD for its docs
  examples) [X9] and `typing_extensions` is PSF-2.0 [X8]; NVIDIA's CUDA libraries in the torch
  wheel are proprietary [X6]; the ncnn zips include Microsoft's `vcomp140.dll`
  (`vcomp140d.dll` is a debug build) [R7][R15]. None of these are on the allowed list.
  They run on the bake machine only and nothing of them ships, but if "used" includes
  bake tools, the ncnn route avoids Python and CUDA (it still carries the Microsoft
  OpenMP DLL). Decide this explicitly.
* The Real-ESRGAN zip carries a clip of a commercial anime (`onepiece_demo.mp4`) [R7]:
  never copy the unpacked folder into a repository.

## 6. Open points

* Training-data rights: the permissive weights were trained on research-only sets
  (DIV2K [R37], Manga109) or undisclosed anime sets (Real-CUGAN [R13]); the licenses
  cover the weights as published, not the data. A legal view is outside this research.
* Real-CUGAN's ncnn `models-pro` vs `models-se`, and waifu2x's 2026 `swin_unet` art
  models [R9], are worth comparing on the game's own portraits.
* Measure, not assume: CPU time of a SPAN/Compact model in tract (native and wasm32),
  and PNG size growth of 2x and 4x outputs on real art.

## References (all checked 2026-12-02)

* [R1] https://github.com/xinntao/Real-ESRGAN/blob/master/LICENSE (BSD-3-Clause, "Copyright (c) 2021, Xintao Wang") - checked 2026-12-02
* [R2] https://github.com/xinntao/Real-ESRGAN/releases (asset names and byte sizes via `api.github.com/repos/xinntao/Real-ESRGAN/releases`) - checked 2026-12-02
* [R3] https://github.com/xinntao/Real-ESRGAN/blob/master/README.md (portable executables, model list, tiling note) and https://github.com/xinntao/Real-ESRGAN/blob/master/docs/anime_model.md - checked 2026-12-02
* [R4] https://github.com/xinntao/Real-ESRGAN/blob/master/docs/anime_comparisons.md (V100 speed table) - checked 2026-12-02
* [R5] https://github.com/xinntao/Real-ESRGAN/blob/master/docs/Training.md ("We use DF2K (DIV2K and Flickr2K) + OST") - checked 2026-12-02
* [R6] https://github.com/xinntao/Real-ESRGAN-ncnn-vulkan/blob/master/LICENSE (MIT) and its releases (v0.2.0 Windows zip 2,159,606 B) - checked 2026-12-02
* [R7] Contents of https://github.com/xinntao/Real-ESRGAN/releases/download/v0.2.5.0/realesrgan-ncnn-vulkan-20220424-windows.zip (listed in memory) - checked 2026-12-02
* [R8] https://github.com/nagadomi/nunif/blob/master/LICENSE (MIT) and https://github.com/nagadomi/nunif/blob/master/README.md ("License Notes") - checked 2026-12-02
* [R9] https://github.com/nagadomi/nunif/releases/tag/0.0.0 (waifu2x model zips and sizes) and https://github.com/nagadomi/nunif/blob/master/waifu2x/download_models.py - checked 2026-12-02
* [R10] https://github.com/nagadomi/nunif/blob/master/waifu2x/unlimited_waifu2x/README.md - checked 2026-12-02
* [R11] https://github.com/nagadomi/waifu2x (MIT per GitHub license API) - checked 2026-12-02
* [R12] https://github.com/nihui/waifu2x-ncnn-vulkan (MIT, speed comparison on GTX 1070) and its releases - checked 2026-12-02
* [R13] https://github.com/bilibili/ailab/blob/main/Real-CUGAN/LICENSE (MIT, "Copyright (c) 2022 bilibili") and https://github.com/bilibili/ailab/blob/main/Real-CUGAN/README_EN.md - checked 2026-12-02
* [R14] https://github.com/bilibili/ailab/releases/tag/Real-CUGAN (`updated_weights.zip`, contents listed in memory) - checked 2026-12-02
* [R15] https://github.com/nihui/realcugan-ncnn-vulkan (MIT, usage) and https://github.com/nihui/realcugan-ncnn-vulkan/releases/download/20220728/realcugan-ncnn-vulkan-20220728-windows.zip (contents listed in memory) - checked 2026-12-02
* [R16] https://github.com/JingyunLiang/SwinIR (Apache-2.0 statement, RCAN/SwinIR table, training sets) and https://github.com/JingyunLiang/SwinIR/releases/tag/v0.0 - checked 2026-12-02
* [R17] https://github.com/XPixelGroup/HAT (Apache-2.0, params table, Google Drive/Baidu weights) - checked 2026-12-02
* [R18] https://github.com/zhengchen1999/DAT (Apache-2.0, params/FLOPs table) - checked 2026-12-02
* [R19] https://github.com/Kiteretsu77/APISR (GPL-3.0, "released for academic use only") and https://github.com/Kiteretsu77/APISR/blob/main/docs/model_zoo.md; releases v0.1.0 to v0.3.0 - checked 2026-12-02
* [R20] https://github.com/hongyuanyu/SPAN (Apache-2.0, Google Drive checkpoints, NTIRE results) and https://github.com/hongyuanyu/SPAN/tree/main/LICENSE (includes LICENSE-NVIDIA "Nvidia Source Code License-NC") - checked 2026-12-02
* [R21] https://arxiv.org/html/2311.12770v3 (SPAN paper: Table 1, NTIRE 2024 Table 6) - checked 2026-12-02
* [R22] https://arxiv.org/html/2604.03198v1 (NTIRE 2026 Efficient SR Challenge Report) - checked 2026-12-02
* [R23] https://github.com/XPixelGroup/BasicSR/blob/master/LICENSE/README.md (StyleGAN2: NVIDIA license; DFDNet: CC-BY-NC-SA-4.0) - checked 2026-12-02
* [R24] https://pypi.org/project/basicsr/1.4.2/ (sdist read in memory: `degradations.py` line 8) and https://github.com/XPixelGroup/BasicSR/pull/650, https://github.com/XPixelGroup/BasicSR/pull/748 - checked 2026-12-02
* [R25] https://github.com/chaiNNer-org/spandrel (README, MIT, per-arch `__arch/LICENSE`) and https://pypi.org/project/spandrel/0.4.2/ - checked 2026-12-02
* [R26] https://openmodeldb.info/api/v1/models.json (672 models, licenses, tags, sizes) and https://github.com/OpenModelDB/open-model-database - checked 2026-12-02
* [R27] https://github.com/TNTwise/Models/releases/tag/2x_ModernSpanimationV1 ("License: MIT", SPAN) - checked 2026-12-02
* [R28] https://github.com/bloc97/Anime4K (MIT), https://github.com/bloc97/Anime4K/blob/master/md/GLSL_Instructions_Advanced.md, https://github.com/bloc97/Anime4K/blob/master/glsl/Upscale/Anime4K_Upscale_CNN_x2_M.glsl - checked 2026-12-02
* [R29] https://github.com/mpv-player/mpv/blob/master/DOCS/man/options.rst (`--fbo-format`) - checked 2026-12-02
* [R30] https://developer.mozilla.org/en-US/docs/Web/API/EXT_color_buffer_float - checked 2026-12-02
* [R31] https://github.com/Tencent/ncnn/blob/master/LICENSE.txt - checked 2026-12-02
* [R32] https://github.com/sonos/tract (LICENSE: MIT or Apache-2.0; README) - checked 2026-12-02
* [R33] https://github.com/tracel-ai/burn, https://github.com/huggingface/candle, https://github.com/pykeio/ort - checked 2026-12-02
* [R34] https://pypi.org/project/onnxruntime-gpu/1.32.0/ - checked 2026-12-02
* [R35] https://github.com/GPUOpen-Effects/FidelityFX-FSR (MIT), https://github.com/NVIDIAGameWorks/NVIDIAImageScaling (MIT) - checked 2026-12-02
* [R36] https://github.com/chaiNNer-org/chaiNNer (GPL-3.0), https://github.com/upscayl/upscayl (AGPL-3.0), https://github.com/TianZerL/Anime4KCPP (GPL-3.0), https://github.com/andraantariksa/Anime4K-rs (MIT), https://github.com/Anime4KWebBoost/Anime4K-WebGPU (MIT) - checked 2026-12-02
* [R37] https://data.vision.ee.ethz.ch/cvl/DIV2K/ ("made available for academic research purpose only") - checked 2026-12-02
* [R38] https://github.com/TencentARC/AnimeSR/blob/main/LICENSE - checked 2026-12-02
* [P1] https://github.com/libretro/slang-shaders (no repository license per the GitHub API; per-file headers) - checked 2026-12-02
* [P2] https://github.com/libretro/slang-shaders/blob/master/edge-smoothing/xbr/shaders/xbr-lv2-standalone.slang and .../xbr/shaders/super-xbr/super-xbr-pass0.slang (MIT, Hyllian) - checked 2026-12-02
* [P3] https://github.com/libretro/slang-shaders/blob/master/edge-smoothing/scalefx/shaders/scalefx-pass0.slang (MIT, Sp00kyFox) and .../edge-smoothing/scalefx/scalefx.slangp - checked 2026-12-02
* [P4] https://github.com/libretro/slang-shaders/blob/master/edge-smoothing/omniscale/shaders/omniscale.slang, .../hqx/shaders/hq2x-halphon.slang (MIT, Lior Halphon); https://github.com/LIJI32/SameBoy/blob/master/LICENSE (Expat); https://github.com/LIJI32/SameBoy/blob/master/Shaders/OmniScale.fsh, .../Shaders/Scale2x.fsh - checked 2026-12-02
* [P5] https://github.com/libretro/slang-shaders/blob/master/edge-smoothing/hqx/shaders/hq2x.slang (LGPL-2.1+), https://github.com/grom358/hqx (LGPL-2.1), https://github.com/CrossVR/hqx-shader (LGPL-2.1), http://blog.pkh.me/p/19-butchering-hqx-scaling-filters.html (cited in hq2x-halphon) - checked 2026-12-02
* [P6] https://www.scale2x.it/algorithm, https://github.com/amadvance/scale2x (GPL-2.0), https://github.com/libretro/slang-shaders/blob/master/edge-smoothing/scalenx/shaders/scale2x.slang ("License: GNU-GPL") - checked 2026-12-02
* [P7] https://github.com/libretro/slang-shaders/blob/master/edge-smoothing/scalenx/shaders/epx.slang - checked 2026-12-02
* [P8] https://casual-effects.com/research/McGuire2021PixelArt/McGuire2021PixelArt-supplement.zip (`code/README.md`, `code/js-demo.html`, file headers; listed in memory) and https://github.com/libretro/slang-shaders/blob/master/edge-smoothing/scalenx/shaders/mmpx.slang - checked 2026-12-02
* [P9] https://github.com/libretro/slang-shaders/blob/master/edge-smoothing/eagle/shaders/2xsai.slang and .../eagle/shaders/supereagle.slang - checked 2026-12-02
* [P10] https://sourceforge.net/projects/xbrz/ (GPLv3) and https://github.com/libretro/slang-shaders/blob/master/edge-smoothing/xbrz/shaders/2xbrz.slang - checked 2026-12-02
* [P11] https://github.com/libretro/slang-shaders/blob/master/edge-smoothing/sabr/shaders/sabr-v3.0.slang - checked 2026-12-02
* [P12] https://gist.github.com/torcado194/e2794f5a4b22049ac0a41f972d14c329, https://torcado.com/cleanEdge/, https://github.com/libretro/slang-shaders/blob/master/include/cleanEdge.inc - checked 2026-12-02
* [P13] https://github.com/libretro/slang-shaders/blob/master/pixel-art-scaling/shaders/sharp-bilinear.slang, .../sharp-bilinear-simple.slang, .../bandlimit-pixel.slang - checked 2026-12-02
* [P14] https://en.wikipedia.org/wiki/Pixel-art_scaling_algorithms - checked 2026-12-02
* [P15] https://johanneskopf.de/publications/pixelart/, https://github.com/jerith/depixel (MIT, patent remark), https://github.com/falichs/Depixelizing-Pixel-Art-on-GPUs (MIT), https://launchpad.net/libdepixelize (licenses GPL v2, GPL v3, LGPL v2.1, LGPL v3) - checked 2026-12-02
* [P16] https://github.com/joseprio/xBRjs (MIT) - checked 2026-12-02
* [P17] https://docs.godotengine.org/en/stable/tutorials/rendering/multiple_resolutions.html - checked 2026-12-02
* [P18] https://docs.unity.com/en-us/engine/6000.0/manual/unity2d/2d-urp/2d-pixelperfect/ref - checked 2026-12-02
* [P19] https://www.nvidia.com/en-gb/geforce/news/gamescom-2019-game-ready-driver (via search result quotes) - checked 2026-12-02
* [P20] https://casual-effects.com/research/McGuire2021PixelArt/paper.js (abstract) and https://casual-effects.com/research/McGuire2021PixelArt/McGuire2021PixelArt.pdf (JCGT vol. 10 no. 2, 2021) - checked 2026-12-02
* [D1] https://registry.khronos.org/OpenGL/specs/es/3.0/GLSL_ES_Specification_3.00.pdf, §4.5.1 "Range and Precision" (spec pages 52-53) - checked 2026-12-02
* [D2] https://developer.chrome.com/blog/use-mediump-precision-in-webgl-when-possible - checked 2026-12-02
* [D3] https://docs.pytorch.org/docs/2.15/notes/randomness.html - checked 2026-12-02
* [D5] https://gafferongames.com/post/floating_point_determinism/ (2010) - checked 2026-12-02
* [D6] https://github.com/not-fl3/miniquad/blob/master/js/gl.js (`getContext("webgl")` for version 1, `getContext("webgl2")` otherwise) - checked 2026-12-02
* [X1] https://download.pytorch.org/whl/torch/ and https://download.pytorch.org/whl/torchvision/ (file lists); sizes by HTTP HEAD on https://download-r2.pytorch.org/whl/cu132/torch-2.14.1%2Bcu132-cp314-cp314-win_amd64.whl (2,001,146,779 B), .../torch-2.15.0%2Bcu132-... (2,115,653,661 B), .../cu134/torch-2.15.0%2Bcu134-... (2,169,755,978 B), .../torchvision-0.29.1%2Bcu132-... (6,589,743 B); wheel metadata via `.metadata` files - checked 2026-12-02
* [X2] https://pypi.org/project/torch/2.15.0/ - checked 2026-12-02
* [X3] https://pypi.org/project/torchvision/0.29.2/ (`!=3.14.1,>=3.10`, `torch>=2.14.0`) and https://github.com/pytorch/vision/issues/9307 - checked 2026-12-02
* [X4] https://discuss.pytorch.org/t/pytorch-support-for-sm120/216099 - checked 2026-12-02
* [X5] https://docs.nvidia.com/cuda/cuda-toolkit-release-notes/index.html (Tables 2 and 3) - checked 2026-12-02
* [X6] https://pypi.org/project/nvidia-cuda-runtime/ (`LicenseRef-NVIDIA-Proprietary`) - checked 2026-12-02
* [X7] https://www.python.org/ftp/python/ (3.14.10) and HEAD on https://www.python.org/ftp/python/3.14.10/python-3.14.10-amd64.exe - checked 2026-12-02
* [X8] PyPI JSON: https://pypi.org/pypi/numpy/json, .../pillow/json, .../sympy/json, .../mpmath/json, .../networkx/json, .../jinja2/json, .../markupsafe/json, .../filelock/json, .../fsspec/json, .../typing-extensions/json (PSF-2.0), .../setuptools/json, .../spandrel/json, .../safetensors/json, .../einops/json - checked 2026-12-02
* [X9] https://docs.python.org/3/license.html - checked 2026-12-02
