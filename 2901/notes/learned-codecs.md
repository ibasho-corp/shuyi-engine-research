# Learned (neural) image codecs for a game's shipped images — ticket 2901 research

All facts checked on 2026-12-02 from the primary source named next to each one
(repository files read raw through GitHub/GitLab APIs, PyPI/crates.io JSON APIs,
arXiv pages, HEAD requests for download sizes). Nothing was installed or run.
Where a figure is my inference rather than a source's statement, it says so.

Baseline: JPEG XL decoded by `jxl-oxide` 0.12.6 (already in the engine).

## Verdict in one paragraph

The only learned codec that can meet all four runtime constraints today is
**Cool-chic 5.0.1** (Orange, BSD-3-Clause), decoded by **zencoolchic**
(Imazen's safe-Rust port, BSD-3-Clause, `no_std` + `alloc`, no weights shipped
because every file carries its own ~2 k-parameter decoder). Its entropy stage is
integer (fixed-point auto-regressive model), and zencoolchic makes the
float32 synthesis bit-identical across its SIMD tiers by using the same FMA
sequence everywhere (scalar tier: `libm::fmaf`). It has never been *run* on
wasm32 (its CI only `cargo check`s that target) and it is not on crates.io
(v0.0.1, `publish = false`). Whether it beats JPEG XL on painted game art is
**unproven**: nobody has published Cool-chic (or C3) against JPEG XL; the chain
of published results makes a win plausible at low-to-medium rates in PSNR, and
doubtful at the near-lossless fidelity games usually ship. It has no alpha,
no lossless mode, a per-image network overhead that dominates small sprites,
~0.45 s/MP single-thread decode (native, M4 Pro), and ~10 GPU-minutes of
encoding per image. Shared-model autoencoders (JPEG AI, CompressAI models,
ELIC, MLIC++, TCM, HiFiC) fail the runtime constraints on size, cost,
determinism or licence. Nothing learned was found that beats lossless codecs
on pixel art or UI.

## Summary table

| candidate | licence (URL) | decoder MAC/pixel | reported rate vs JPEG XL / AVIF (and VVC) | encode cost | deterministic decode? | Rust / wasm decoder? | verdict for a game runtime |
|---|---|---|---|---|---|---|---|
| **Cool-chic 5.0.1** (Orange) | BSD-3-Clause, [LICENSE.txt](https://github.com/Orange-OpenSource/Cool-Chic/blob/main/LICENSE.txt); no shared weights (decoder is in each file) | 500 / 1000 / 2000 / 3000 (lop / mop / hop / vhop) | No JPEG XL or AVIF figure published. PSNR BD-rate vs VVC (VTM 28.3): −3.9 % Kodak, −11.6 % CLIC20-pro, −4.0 % JVET A, +6.6 % JVET B (hop) | GPU: ~1 min per 1 000 iterations for a CLIC image on an RTX 4090; default 10 000 iterations, paper uses 100 000. CPU: 1 065 s for one 512×512 image at 10 000 iterations (torch CPU, M4 Pro, measured by zencoolchic) | Partly. ARM/IFCE fixed-point (int64), latents bit-exact; Laplace CDF uses f64 `exp`; upsampling + synthesis float32 in the reference | Reference decoder is Python/PyTorch only (the C++ decoder of 3.x–4.x was removed in 5.0) | **Best candidate, through zencoolchic** — could meet all constraints; must be measured |
| **zencoolchic** (Imazen port of Cool-chic 5) | BSD-3-Clause, [LICENSE](https://github.com/imazen/zencoolchic/blob/main/LICENSE); deps `archmage`/`magetypes` MIT OR Apache-2.0, `libm` MIT | same streams | same streams | Rust CPU encoder (`encoder` feature): 507 s for 512×512 at 10 000 iterations (M4 Pro) vs 1 065 s upstream torch CPU | Designed for it: every SIMD tier uses the same FMA sequence; scalar uses `libm::fmaf`; `libm::exp` audited against platform libm over 10.7 billion cases with no cumulative changed; CI runs frozen comparisons on Linux x64/ARM64, Windows x64/ARM64, macOS ARM64, i686 | Yes: safe Rust, `#![no_std]` + `alloc`, `cargo check --target wasm32-unknown-unknown` in CI, no wasm-bindgen; **not run on wasm32**, not published to crates.io | **Could** — the one realistic runtime decoder; pin by git rev; add our own wasm32 golden test |
| C3 (Google DeepMind) | Apache-2.0 code, CC-BY 4.0 other material, [LICENSE](https://github.com/google-deepmind/c3_neural_compression/blob/main/LICENSE) | < 3 000 | No JPEG XL/AVIF. vs VTM on CLIC2020: +1.4 % (single setting), −2.0 % (per-image adaptive); slightly worse than VTM on Kodak | V100: 22–48 s per 1 000 iterations on the largest CLIC image; up to 110 000 iterations | No: real-valued Laplace entropy model, `range-coder` PyPI package; no reproducibility discussion | None. JAX 0.4.24 / TF 2.17 pinned; JAX has no CUDA on native Windows | **Can't** (as is) — superseded by Cool-chic 5, which compares favourably to it |
| COIN / COIN++ | MIT, [coin](https://github.com/EmilienDupont/coin/blob/main/LICENSE), [coinpp](https://github.com/EmilienDupont/coinpp/blob/main/LICENSE) | not checked | COIN beats JPEG only at low bit-rates; "not yet competitive" (authors) | GPU fitting | No (float MLPs) | None | **Can't** — obsolete (repos untouched since 2021/2022) |
| 2025–26 overfitted successors (LotteryCodec, MoRIC, HyperCool, LANCE, MIRC, LC3EM) and FNLIC (lossless) | LotteryCodec and FNLIC repos have **no licence** (= unknown, denied); others no code found | 606–2 900 where stated | MIRC −10.5 % vs VTM 22 (CLIC); LANCE −1.4…−3.0 % vs Cool-chic 4.0; FNLIC (lossless) beats JPEG XL `-e 9` on CLIC2024/DIV2K, slightly worse on Kodak | GPU | not stated | None | **Can't** today — watch list only |
| Image-GS (2-D Gaussians) | MIT, [LICENSE](https://github.com/NYU-ICL/image-gs/blob/main/LICENSE) | ~300 | Compared only to JPEG (wins below 0.244 bpp) and BC1/BC7/ASTC (≈ ASTC) | 18.7–26.3 s per 1 000 steps at 2K×2K on an A6000; 5 000 steps | No (float GPU rasteriser) | None | **Can't** as a codec win (no JPEG XL comparison); relevant to the GPU-memory angle |
| JPEG AI, ISO/IEC 6048-1:2025 | Reference software BSD-3-Clause © ITU/ISO/IEC, [LICENSE](https://gitlab.com/wg1/jpeg-ai/jpeg-ai-reference-software/-/blob/main/LICENSE), which says **no patent rights are granted**; weights (`models/*.pth`) in the same repo | 14 / 28 / 215 **k**MAC (decoderID 0 / 1 / 2) | No JPEG XL. vs VVC Intra, average of 7 metrics: −16.0 … −27.0 %; PSNR-HVS only +2.9 … −8.8 %; authors: "not consistent in synthetic content" | reference encoder on GPU | Entropy decoding bit-exact (integer hyper-scale decoder, specified tANS tables); synthesis float (not bit-exact) | zenjpegai (Rust + wasm) exists but is **AGPL-3.0 / commercial** (denied) | **Can't** — 2.7–16.4 MB of fp32 weights per rate point, 14 k+ MAC/px, patent status unknown |
| CompressAI zoo (Ballé, Minnen, Cheng2020 …) | BSD-3-Clause-**Clear**, [LICENSE](https://github.com/InterDigitalInc/CompressAI/blob/master/LICENSE) — not on the allowed list as written (BSD-3 plus an explicit no-patent-licence clause) | Cheng2020: 260 k – 583 k | — | — | **No**: docs state float-only, "encoding/decoding on different devices is not supported" | `kompressor` (MIT) ports only the rANS coder | **Can't** |
| ELIC / MLIC++ / TCM | Apache-2.0 ([ELIC](https://github.com/JiangWeibeta/ELIC), unofficial) / Apache-2.0 ([MLIC](https://github.com/JiangWeibeta/MLIC)) / MIT ([TCM](https://github.com/jmliu206/LIC_TCM)); weights on Google Drive with no separate licence | MLIC 447 k, MLIC+ 555 k; MLIC++ 83.5 M parameters | Cool-chic 5.0.1 vs ELIC +0.1 % Kodak / −9.5 % CLIC; vs MLIC++ +10.2 % / +0.5 % | — | No (float) | None | **Can't** — hundreds of MB of weights, ~250× Cool-chic's decode cost |
| HiFiC (generative) | Apache-2.0, [tensorflow/compression](https://github.com/tensorflow/compression) | not checked (C3+Wasserstein claims < 1 % of its MACs) | perceptual only | — | No | None | **Can't** |
| DCVC-UF-Intra (Microsoft) | MIT, [LICENSE.txt](https://github.com/microsoft/DCVC/blob/main/LICENSE.txt) | not given | Kodak −10.6 % vs VTM | GPU (A100: 81.5 / 95 fps at 1080p) | No (GPU float) | None | **Can't** |
| NVIDIA RTX Neural Texture Compression | NVIDIA RTX SDKs License (proprietary), [LICENSE.txt](https://github.com/NVIDIA-RTX/RTXNTC/blob/main/LICENSE.txt) | — | — | — | — | — | **Denied** (licence) |

## 1. Overfitted per-image codecs

### 1.1 Cool-chic (Orange)

- **Licence**: BSD-3-Clause, "Copyright 2023-2026 Orange"
  (https://github.com/Orange-OpenSource/Cool-Chic/blob/main/LICENSE.txt; GitHub API reports
  `spdx_id: BSD-3-Clause`). There are no shared weights: the decoder networks
  are fitted per image and written into the `.cool` file. BSD-3 grants no
  patent licence; no patent statement was found.
- **Releases** (GitHub releases API,
  https://api.github.com/repos/Orange-OpenSource/Cool-Chic/releases): v5.0.1
  2026-06-26 (encoder-only update, "Bitstreams encoded with Cool-chic 5.0.0
  remains compatible"), v5.0.0 2026-05-05, v4.2.1 2025-10-14, v4.1.0 / v4.0.0
  2025-09-19, v3.4.1 2025-01-06. Last push to `main` 2026-07-17.
- **Paper**: "Cool-chic 5.0: Faster Encoding and Inter-Feature Entropy Modeling
  for Overfitted Image Compression", Ladune et al., arXiv 2605.02726, v1
  2026-05-04, v2 2026-07-31 (https://arxiv.org/abs/2605.02726). Abstract: about
  −11 % rate vs H.266/VVC, competitive with MLIC++ at ~250× lower decoding
  complexity.
- **Decoder complexity**: presets `lop` 500, `mop` 1000, `hop` 2000, `vhop`
  3000 multiplications per decoded pixel
  (https://github.com/Orange-OpenSource/Cool-Chic/blob/main/docs/source/image_compression/architecture.rst);
  the paper's Table III gives hop as 1 991 MAC/pixel and 1.9 k parameters
  (https://arxiv.org/html/2605.02726).
- **Compression** (BD-rate of 5.0.1, PSNR, hop, from
  https://github.com/Orange-OpenSource/Cool-Chic/blob/main/docs/source/results/image.rst
  and the v5.0.1 release notes): vs VVC (VTM 28.3) −3.9 % Kodak, −11.6 %
  CLIC20-pro-valid, −4.0 % JVET A, **+6.6 %** JVET B (YUV 4:2:0); vs ELIC
  +0.1 % / −9.5 %; vs MLIC++ +10.2 % / +0.5 %; vs Cheng2020 −10.4 % / −21.3 %.
  No comparison with JPEG XL, AVIF, JPEG AI or ECM in the repo or paper
  (https://arxiv.org/html/2605.02726). Cool-chic 4.0 was compared with C3:
  −4.3 % Kodak, −1.3 % CLIC (v4.0.0 release notes).
- **Decode speed**: 5.0 reports none. The 4.0 release (C++ AVX2 decoder) gave
  74 ms for Kodak (768×512) and 354 ms for CLIC20-pro on CPU at ~1 300 MAC/px
  (v4.0.0 release notes, https://github.com/Orange-OpenSource/Cool-Chic/releases/tag/v4.0.0).
  The 5.x decoder is Python/PyTorch (`cc_decode.py`); the `coolchic/cpp/`
  folder present at v4.2.1 (https://github.com/Orange-OpenSource/Cool-Chic/tree/v4.2.1/coolchic/cpp)
  is gone from `main`. zencoolchic measured upstream 5.0.1 at 0.46 s for
  kodim14 on an M4 Pro (torch CPU) (https://github.com/imazen/zencoolchic/blob/main/PORTING.md).
- **Encode cost**: "For a CLIC image, performing 1 000 training iterations
  requires around 1 minute on a RTX4090 GPU"; "after 5 minutes of encoding,
  Cool-chic 5.0 already outperforms VVC"; 10 000 iterations reach −6.5 % vs VVC;
  the paper's full schedule is 100 000 iterations (https://arxiv.org/html/2605.02726).
  `cc_encode.py` defaults to `--n_itr 10000`, `--lmbda 1e-3`
  (https://github.com/Orange-OpenSource/Cool-Chic/blob/main/cc_encode.py).
  Device is chosen automatically: `cuda:0` if available, else CPU (same file).
  CPU-only: 1 065 s for a 512×512 image at 10 000 iterations, hop, torch 2.14.1
  CPU on an Apple M4 Pro (zencoolchic `PORTING.md`). My extrapolation (not
  measured): roughly 70 CPU-minutes per megapixel at default settings, versus
  roughly 4–10 GPU-minutes per megapixel on an RTX 4090-class GPU.
- **Requirements** (https://github.com/Orange-OpenSource/Cool-Chic/blob/main/requirements.txt):
  `torch>=2.11.0`, `torchvision`, `matplotlib`, `einops`, `fvcore`,
  `ConfigArgParse`, `pytest`, `pytest-order`, `scipy`, `constriction==0.4.2`.
  Docs: "The setup requires python >= 3.10 … should work with more recent
  versions" (https://github.com/Orange-OpenSource/Cool-Chic/blob/main/docs/source/getting_started/quickstart.rst).
  CI tests only Python 3.10 on `ubuntu-latest`
  (https://github.com/Orange-OpenSource/Cool-Chic/blob/main/.github/workflows/sanity-check.yml).
  No `pyproject.toml`/`setup.py` in 5.x: run from the checkout.
- **Windows**: not documented (instructions use `apt` and `source`). Read the
  code for these Windows problems:
  1. `coolchic/bitstream/encode.py` deletes the old output with
     `subprocess.call(f"rm -f {bitstream_path}", shell=True)` and then opens it
     with `open(bitstream_path, "ab")` — on Windows `cmd.exe` has no `rm`, the
     call fails silently, and **re-encoding to an existing path appends to the
     old file** (https://github.com/Orange-OpenSource/Cool-Chic/blob/main/coolchic/bitstream/encode.py).
     Always write to a new path or delete it first.
  2. `test/sanity_check.py` shells out `mkdir -p`, `rm -f` and `python3`, so the
     documented sanity check will misbehave under `cmd.exe`
     (https://github.com/Orange-OpenSource/Cool-Chic/blob/main/test/sanity_check.py).
  3. With CUDA, torch ≥ 2.5 and more than 1 000 iterations, the encoder calls
     `torch.compile(..., mode="reduce-overhead")`
     (https://github.com/Orange-OpenSource/Cool-Chic/blob/main/coolchic/component/video.py).
     The Windows CUDA torch wheel does not depend on Triton (its metadata lists
     only filelock, typing-extensions, setuptools, sympy, networkx, jinja2,
     fsspec: https://download.pytorch.org/whl/cu132/torch-2.15.0%2Bcu132-cp314-cp314-win_amd64.whl.metadata),
     so either install `triton-windows` (below) or set
     `TORCH_COMPILE_DISABLE=1` (torch 2.15 reads that variable:
     https://github.com/pytorch/pytorch/blob/v2.15.0/torch/_dynamo/config.py#L286).
     Cool-chic 3.4.1 credits `torch.compile` with up to 3× faster GPU encoding
     (v3.4.1 release notes).
  4. PNG input is read with `to_tensor(Image.open(...))` and cut to
     `data[:, :3]` — **alpha is dropped**, and palette (`P`) or grey (`L`) PNGs
     give one channel (https://github.com/Orange-OpenSource/Cool-Chic/blob/main/coolchic/io/format/png.py).
     Convert to RGB first; code alpha separately (e.g. JPEG XL lossless).
- **RTX 50 (Blackwell, sm_120)**: PyTorch 2.15 Windows CUDA wheels are built
  for `7.5;8.0;8.6;9.0;10.0;12.0`
  (https://github.com/pytorch/pytorch/blob/v2.15.0/.ci/wheel/windows/build_env_setup.py);
  CUDA 13 wheels need NVIDIA driver 580 or newer and a Turing-or-newer GPU
  (PyTorch 2.15.0 release notes, https://github.com/pytorch/pytorch/releases/tag/v2.15.0).
  NVIDIA lists the desktop RTX 5090 at compute capability 12.0; the Laptop
  part is not listed (https://developer.nvidia.com/cuda-gpus) — check with
  `torch.cuda.get_device_capability()`.
- **Determinism** (the point the ticket recalled — verified):
  `coolchic/bitstream/component/armint.py` is a "Fixed point implementation of
  the ARM to avoid floating point drift" (int64, weights shifted by 2^16,
  activations X.8) (https://github.com/Orange-OpenSource/Cool-Chic/blob/main/coolchic/bitstream/component/armint.py,
  constants in `constants.py`). The paper picks a nearest-neighbour latent
  upsampler because it "requires no multiplication, offering easy integer
  arithmetic implementation, a requirement for cross-platform operability"
  (https://arxiv.org/html/2605.02726). But: the range coder is constriction's
  `QuantizedLaplace` fed float32 mu/scale from a table (`mu_scale.npy`), whose
  CDF is computed with f64 `exp` before being rounded to fixed point
  (https://github.com/Orange-OpenSource/Cool-Chic/blob/main/coolchic/bitstream/component/rangecoder.py;
  constriction docs: https://github.com/bamler-lab/constriction/blob/main/src/stream/model/quantize.rs),
  and the upsampling + synthesis + final bicubic run in float32 PyTorch
  (`coolchic/bitstream/component/coolchic.py`). So the reference decoder's
  latents are bit-exact, its pixels are not guaranteed to be.
- **Non-Python decoders**: none upstream in 5.x. Rust: zencoolchic (§1.2).
- **constriction** (the entropy coder): Rust crate, MIT OR Apache-2.0 OR
  BSL-1.0, `no-std` category, `default = ["std"]`
  (https://github.com/bamler-lab/constriction/blob/main/Cargo.toml; crates.io
  0.5.0, 2026-07-17). PyPI 0.4.2 has a `cp314-win_amd64` wheel (301 KB)
  (https://pypi.org/pypi/constriction/0.4.2/json).

### 1.2 zencoolchic — a Rust Cool-chic 5 decoder (and encoder)

Source: https://github.com/imazen/zencoolchic (created 2026-10-17, last push
2026-11-23, v0.0.1, `publish = false`, 0 stars). Licence BSD-3-Clause
"Copyright (c) 2026 Imazen", with Orange's notice in `upstream-notices/`.

- **What it does** (README, https://github.com/imazen/zencoolchic/blob/main/README.md):
  safe-Rust port of Cool-chic 5 — still and video decoder, experimental
  encoder; `#![no_std]` + `alloc`, `#![forbid(unsafe_code)]`. "The decoder's
  integer latents match upstream on 12 oracle streams; floating-point
  reconstruction differs by at most one output step" from upstream's Python.
- **Dependencies** (https://github.com/imazen/zencoolchic/blob/main/Cargo.toml):
  decoder needs only `archmage` + `magetypes` 0.9.33 (MIT OR Apache-2.0,
  crates.io) and `libm` 0.2.16 (MIT, crates.io). Rust 1.89, edition 2024. No
  C code, no wasm-bindgen.
- **Determinism design**: "Every tier computes each output element with the
  same sequence of fused multiply-adds, so all tiers give bit-identical
  results: v3 (AVX2 + FMA) and NEON use magetypes' fused `mul_add`; the
  scalar tier (and the tails) use `libm::fmaf`, which is exact", with a test
  `dispatched_tier_matches_fused_scalar_bit_for_bit`
  (https://github.com/imazen/zencoolchic/blob/main/src/simd.rs). The Laplace
  CDF uses `libm::exp`; an exhaustive audit over all 10 741 612 544
  (mu, scale, boundary) cases found `libm::exp` differing from Apple libm,
  glibc, Windows x64 and Windows arm64 `exp` in ~8 % of cases, but **in none
  does the leaky cumulative change**, so streams from any of those platforms
  decode identically (PORTING.md "Bit-exactness risks";
  workflow https://github.com/imazen/zencoolchic/blob/main/.github/workflows/exp-audit.yml).
  The scale table is embedded from upstream's `mu_scale.npy` because 23 of
  2 561 entries cannot be recomputed bit-exactly.
- **CI** (https://github.com/imazen/zencoolchic/blob/main/.github/workflows/ci.yml):
  tests on Linux x64/ARM64, Windows x64/ARM64 (`windows-latest`, i.e. MSVC
  target), macOS ARM64, i686 via `cross`; wasm32 only
  `cargo check --no-default-features --target wasm32-unknown-unknown`.
  Not tested: `x86_64-pc-windows-gnu` (pure Rust, so it should build — unverified),
  and decode *execution* on wasm32.
- **Speed** (PORTING.md): kodim14 768×512, single thread, M4 Pro: 178 ms (vs
  0.46 s for upstream Python). 512² with up to 8 threads: 124 ms. My
  arithmetic: ~0.45 s per megapixel single-thread native. On wasm32 there is
  no SIMD tier, so it would run the scalar `libm::fmaf` path — expect slower;
  not measured.
- **Encoder** (README, `--features encoder`, needs `std` + rayon): CPU only;
  CID22 512×512, λ 1e-3, 10 000 iterations, hop: 10 692 bytes / 37.988 dB in
  507 s vs upstream 10 769 bytes / 38.157 dB in 1 065 s (same M4 Pro). Input
  is binary P6 PPM RGB8. "This is still not a cross-platform training
  determinism guarantee" (https://github.com/imazen/zencoolchic/blob/main/docs/ENCODER.md)
  — fine for us: only decode must be deterministic.
- **Code size**: `src/` is 612 KB of Rust, ~224 KB of it outside the
  encoder/trait-bridge modules (GitHub tree API sizes). Compiled size not
  measured. Shipped weights: none.
- **Risks**: v0.0.1 from one company, written with heavy AI assistance (the
  sibling zenjpegai README says so), not on crates.io; Cool-chic's bitstream
  changed between major versions (5.0.1 is compatible with 5.0.0 only), so a
  game would pin one revision and re-bake on upgrade.

### 1.3 C3 (Google DeepMind)

- Repo https://github.com/google-deepmind/c3_neural_compression, Apache-2.0
  for software, CC-BY 4.0 for "all other materials" (README); no releases;
  last code-relevant commit is a Dependabot torch bump (2025-09-18).
- Paper arXiv 2312.02753 (v1 2023-12-05): matches VTM on CLIC2020 with
  < 3 k MAC/pixel; BD-rate vs VTM +1.4 % (single setting), −2.0 % (adaptive);
  slightly worse than VTM on Kodak; V100 encode 22–48 s per 1 000 iterations on
  the largest CLIC image, up to 110 k iterations; CPU decode of 768×512 under
  100 ms excluding range decoding ("unoptimized research code"); range coding
  with the `range-coder` PyPI package; Laplace parameters in real arithmetic, no
  determinism discussion (https://arxiv.org/html/2312.02753).
- Stack: `jaxlib==0.4.24`, `jax[cuda12]==0.4.24`, `tensorflow[and-cuda]==2.17.1`,
  `numpy==1.25.2` (https://github.com/google-deepmind/c3_neural_compression/blob/main/requirements.txt)
  — no Python 3.14 wheels for those pins, and JAX has no NVIDIA GPU support on
  native Windows ("no"; WSL2 "experimental") (https://docs.jax.dev/en/latest/installation.html).
- Follow-up "Good, Cheap, and Fast: Overfitted Image Compression with
  Wasserstein Distortion" (Ballé et al., CVPR 2025, arXiv 2412.00505): C3
  tuned for Wasserstein distortion reaches a HiFiC-like trade-off with < 1 % of
  the decoder MACs (https://arxiv.org/abs/2412.00505). Cool-chic 4.2+ implements
  it as `--tune=wasserstein` (adds decoder-side "common randomness" grain —
  likely wrong for crisp painted art; my judgement).

### 1.4 COIN and COIN++

- COIN (arXiv 2103.03123, 2021): MLP weights as the code; beats JPEG at low
  bit-rates, not competitive with state of the art (https://arxiv.org/abs/2103.03123).
  MIT (https://github.com/EmilienDupont/coin/blob/main/LICENSE), last push 2021-04-11.
- COIN++ (arXiv 2201.12904, TMLR 2022): meta-learned base network +
  modulations (https://arxiv.org/abs/2201.12904). MIT
  (https://github.com/EmilienDupont/coinpp/blob/main/LICENSE), last push 2022-07-13.
- Verdict: superseded by Cool-chic/C3 by a wide margin.

### 1.5 2025–2026 successors (none usable now)

- LotteryCodec (ICML 2025, arXiv 2507.01204): repo
  https://github.com/eedavidwu/LotteryCodec has **no licence** (GitHub API
  `license: null`) → unknown, denied.
- MoRIC (NeurIPS 2025, https://neurips.cc/virtual/2025/poster/118832): no code
  repository found.
- HyperCool (arXiv 2509.18748): hypernetwork; HEVC-level compression at 60.4 %
  of fully overfitted Cool-chic's encoding cost; no code URL in the paper page
  (https://arxiv.org/abs/2509.18748).
- LANCE (arXiv 2605.20672, 2026): −1.4…−3.0 % vs Cool-chic 4.0 at
  606–1 483 MAC/px; no code (https://arxiv.org/abs/2605.20672).
- MIRC (arXiv 2609.04274, 2026-09): −10.5 % vs VTM 22 on CLIC2020 at
  1.2–2.9 kMAC/px; no code (https://arxiv.org/abs/2609.04274).
- FNLIC, lossless overfitted (CVPR 2025): beats JPEG XL (libjxl 0.9.0
  `-e 9`) on CLIC2024, DIV2K and out-of-domain sets, slightly worse on Kodak
  (https://openaccess.thecvf.com/content/CVPR2025/html/Zhang_Fitted_Neural_Lossless_Image_Compression_CVPR_2025_paper.html);
  repo https://github.com/ZZ022/FNLIC has **no licence** → denied.

### 1.6 Gaussian-splat image representations

- Image-GS (SIGGRAPH 2025, arXiv 2407.01866): MIT
  (https://github.com/NYU-ICL/image-gs/blob/main/LICENSE); ~0.3 k MAC per
  decoded pixel with random access; aimed at "stylized images frequently seen
  in graphics workflows"; compared only with JPEG (beats it below 0.244 bpp)
  and BC1/BC7/ASTC textures (beats BC1/BC7, comparable to ASTC); 18.7 s (10 k
  Gaussians) / 26.3 s (50 k) per 1 000 steps at 2K×2K on an A6000, 5 000 steps
  (https://arxiv.org/html/2407.01866). Setup needs conda + a CUDA build of
  `gsplat` (README). No Rust decoder. Interesting for the GPU-memory question
  (a different research thread), not a demonstrated win over JPEG XL.
- GaussianImage (ECCV 2024): MIT (https://github.com/Xinjie-Q/GaussianImage).

## 2. Shared-model autoencoder codecs

### 2.1 The determinism problem

Learned autoencoders compute the entropy model's probabilities with a neural
network; if encoder and decoder machines round one float differently, the
arithmetic decoder desynchronises and the rest of the image is garbage.
CompressAI's documentation states it plainly: "All the models are currently
implemented using floating point operations only. As such operations are not
reproducible and encoding/decoding on different devices is not supported",
pointing to Ballé et al., "Integer Networks for Data Compression with
Latent-Variable Models" (ICLR 2019, https://openreview.net/forum?id=S1zz2i0cY7)
(https://github.com/InterDigitalInc/CompressAI/blob/master/docs/source/zoo.rst).
Codecs that specify integer entropy-side decoding: **JPEG AI** (integer
hyper-scale decoder) and **Cool-chic** (fixed-point ARM). Tomoz, a 2026 Rust
lossless medical codec, shows the fully-integer approach works on wasm too:
"small integer neural network … produces the same bytes on every platform",
SIMD on x86-64, AArch64 and WebAssembly; Apache-2.0; on 2-D radiographs "on
par with JPEG-XL (±1 %)" (https://github.com/ZeroXShot/tomoz, crate
`tomoz-codec` 0.2.0) — an existence proof, not a game-art codec.

### 2.2 JPEG AI (ISO/IEC 6048-1:2025 | ITU-T T.840.1)

- Status: Part 1 "was published as ITU-T T.840.1 / ISO/IEC 6048-1:2025 in
  2025"; "designed to support a royalty-free licensing baseline"
  (https://jpeg.org/jpegai/). No patent declarations found.
- Reference software https://gitlab.com/wg1/jpeg-ai/jpeg-ai-reference-software:
  BSD-3-Clause © ITU/ISO/IEC, "This software may be subject to other third
  party and contributor rights, including patent rights, and no such rights
  are granted under this license" (LICENSE). Requires Ubuntu + CUDA (README).
  Weights are git-LFS `.pth` files in `models/`; decoder weight sizes (HEAD
  requests on the raw files): SOP 1.85 MB (Y) + 0.84 MB (UV) per rate point,
  BOP 2.27 + 1.59 MB, HOP 13.39 + 3.04 MB; four rate points each, fp32;
  `VM_common*` hyper networks not measured.
- Determinism: "The scale decoder is the one network that must be bit-exact
  across implementations … Hence the integer path" (`conv1x1i`/`conv3x3i`);
  synthesis activations are clipped so "a fixed-point implementation can
  reproduce the float result", i.e. synthesis is float by default
  (https://gitlab.com/wg1/jpeg-ai/jpeg-ai-reference-software/-/blob/main/docs/architecture/08-neural-network-components.md).
- Performance (Esenlik et al., "An Overview of the JPEG AI Learning-Based Image
  Coding Standard", arXiv 2510.13867, Tables III–VI,
  https://arxiv.org/abs/2510.13867): decoderID 0/1/2 = 14/28/215 kMAC/px
  (13/28/215 in the text); decode 246–332 ms per megapixel **on a V100 GPU**;
  average BD-rate over seven metrics vs VVC Intra −16.0/−20.2/−22.1 %, but
  PSNR-HVS only +2.9/−1.9/−2.5 % (encoderID 0); Kodak −7.5…−21.1 % average.
  Authors: "One limitation of JPEG AI is that its performance is not
  consistent in synthetic content … screen captured images comprising
  letters … lower than VVC". The CTC includes a 36-image synthetic set with
  "animation, screen, and game content".
- Rust: zenjpegai (https://github.com/imazen/zenjpegai) ports the reference
  decoder to safe Rust with a wasm build — **AGPL-3.0 or commercial** (README
  "License"), so denied. Its own measurement: entropy stage bit-exact,
  reconstruction differs from the reference in ~0.005 % of samples by one step.
- Verdict: can't — megabytes of weights per rate point, 7–100× Cool-chic's
  decode cost, PSNR barely ahead of VVC, weak on synthetic content, patent
  status unknown.

### 2.3 CompressAI, ELIC, MLIC++, TCM, HiFiC, DCVC

- CompressAI 1.2.8 (PyPI), licence BSD-3-Clause-Clear
  (https://github.com/InterDigitalInc/CompressAI/blob/master/LICENSE) — not in
  the allowed list as written; float-only, not cross-device (above).
  Cheng2020 decode 260 286–583 058 MAC/px (C3's baseline table,
  https://github.com/google-deepmind/c3_neural_compression/blob/main/baselines/clic2020.py).
- MLIC/MLIC+: 446 750 / 555 340 MAC/px (same table); MLIC++ 83.5 M parameters
  (https://github.com/JiangWeibeta/MLIC, Apache-2.0); weights on Google Drive /
  PKU disk, no separate licence.
- TCM (CVPR 2023): MIT (https://github.com/jmliu206/LIC_TCM); weights on Google
  Drive.
- ELIC: only an unofficial Apache-2.0 implementation (https://github.com/JiangWeibeta/ELIC).
- HiFiC: Apache-2.0 in https://github.com/tensorflow/compression; generative,
  float.
- DCVC-UF-Intra (Microsoft, MIT, https://github.com/microsoft/DCVC): Kodak
  −10.6 % vs VTM; 81.5/95 fps encode/decode at 1080p on an A100 (README).
- All: float networks of tens of millions of parameters; none has a Rust
  decoder (only `kompressor`, an MIT Rust port of CompressAI's rANS coder,
  https://github.com/npow/kompressor). Can't be in a game runtime.

## 3. Pixel art, sprites, UI

- No study was found where a learned codec beats lossless codecs on pixel
  art, sprites or UI. Learned screen-content work (FD-LSCIC, arXiv
  2502.15174; Dogaroglu et al., arXiv 2402.17544) is lossy and compares with
  VVC-SCC, not lossless JPEG XL.
- JPEG AI's authors concede weaker synthetic/screen content (§2.2).
- Cool-chic has no lossless mode (MSE + λ·rate objective, docs), drops alpha
  (§1.1), and its per-image network costs a fixed overhead: on a 64×64 image
  "network parameters are ~80% of the stream" (zencoolchic PORTING.md). Small
  sprites lose; only large images or atlases can amortise it.
- Lossless learned: FNLIC beats JPEG XL `-e 9` on photographic sets but has no
  licence; Tomoz is "on par with JPEG-XL (±1 %)" on 2-D medical images.
- The JPEG XL overview paper says JPEG XL "includes coding tools specifically
  aimed at non-photographic images" and improves on PNG "regardless of the type
  of image content" (https://arxiv.org/html/2506.05987v2).
- Conclusion: keep JPEG XL lossless (or PNG) for pixel art and UI.

## 4. Rust / WebAssembly decoders that exist today

| decoder | codec | licence | wasm32 | notes |
|---|---|---|---|---|
| zencoolchic (git only) | Cool-chic 5.x | BSD-3-Clause | `cargo check` in CI, no wasm-bindgen | the candidate |
| zenjpegai (git only) | JPEG AI | AGPL-3.0 / commercial | yes (browser demo) | denied |
| constriction 0.5.0 (crates.io) | entropy coders only | MIT OR Apache-2.0 OR BSL-1.0 | no_std | used by Cool-chic |
| kompressor 0.1.0 (crates.io) | CompressAI rANS only | MIT | — | not a codec |
| tomoz-codec 0.2.0 (crates.io) | learned lossless, medical volumes | Apache-2.0 | yes | not game art |

crates.io searches for coolchic / cool-chic / jpegai / jpeg-ai / compressai /
"neural image" / "learned image compression" (crates.io API, 2026-12-02)
found nothing else relevant. GitHub repository searches ("coolchic",
"cool-chic", "cool chic decoder", "overfitted neural codec rust", "c3 neural
compression decoder", "neural image codec wasm") found no other Cool-chic, C3
or COIN decoder in Rust, C or JS; upstream Cool-chic's own C++ decoder lived in
`coolchic/cpp/` up to v4.2.1 (AVX2 float, BSD-3-Clause) and was dropped in 5.0.

## 5. Can it beat JPEG XL on painted game art at equal quality?

Evidence, none of it a direct measurement:

1. Cool-chic 5.0.1 beats VVC (VTM 28.3) in PSNR by 3.9 % (Kodak) to 11.6 %
   (CLIC20) on photographs, loses 6.6 % on JVET B (§1.1).
2. The JPEG XL overview (Section 10, CID22 subjective study): for
   illustrations "AVIF outperforms JPEG XL and WebP … by about 20-30%"; on
   objective metrics JPEG XL is "similar or worse" than AVIF at low quality,
   10–15 % better at "web quality" and 25–40 % better at "camera quality"
   (https://arxiv.org/html/2506.05987v2).
3. No published comparison of Cool-chic, C3 or VVC against JPEG XL in PSNR was
   found (several searches; LIC papers anchor on VTM).

Inference (mine): painted art behaves like "illustrations", where AVIF beats
JPEG XL; VVC intra is usually at least as good as AVIF (unverified here);
Cool-chic beats VVC. So at low-to-medium rates Cool-chic **plausibly** beats
JPEG XL on painted art by tens of percent in PSNR. At the near-lossless quality
games usually ship, JPEG XL's lead over AVIF grows and Cool-chic has no
published high-rate results — a win there is doubtful. MSE tuning blurs fine
texture at low rates; Wasserstein tuning adds synthetic grain. Only a bake-off
on the game's own art (Cool-chic `lmbda` sweep vs `cjxl -d` sweep, compared at
equal SSIMULACRA2/Butteraugli and PSNR, with alpha coded separately and
decode time measured through zencoolchic on x64 and wasm32) can settle it.

## 6. Recipe: Cool-chic 5.0.1 on Windows 11, Python 3.14, RTX 5090 Laptop GPU

Not run. Every command below is derived from the sources cited; the
Windows-specific parts are untested by Orange (their CI is Python 3.10 on
Ubuntu).

### Sources

- Code: https://github.com/Orange-OpenSource/Cool-Chic (tag `v5.0.1`). No PyPI
  package.
- PyTorch CUDA wheels: https://download.pytorch.org/whl/cu132 (torch 2.15.0,
  torchvision 0.29.2; torchvision 0.29.2 requires `torch>=2.14.0`).
- Everything else: PyPI.
- Optional `triton-windows` 3.9.0.post30 (MIT, PyPI; homepage
  https://github.com/triton-lang/triton-windows): the Triton line for
  PyTorch 2.15 is 3.9; Blackwell sm_120 supported; "Since triton-windows
  post11, a minimal CUDA toolchain is bundled"; "Since triton-windows post13,
  TinyCC is bundled" — no MSVC needed for GPU `torch.compile`; beware long
  temp-path errors (README, https://github.com/triton-lang/triton-windows/blob/readme/README.md).

### Prerequisites

Git, Python 3.14 (64-bit), NVIDIA driver 580 or newer (CUDA 13.x wheels).

### Steps (PowerShell)

```powershell
# 1. Source, shallow (GitHub reports the full repository at ~304 MB with history;
#    the v5.0.1 tree itself is 158 files, 6.6 MB)
git clone --depth 1 --branch v5.0.1 https://github.com/Orange-OpenSource/Cool-Chic.git
Set-Location Cool-Chic

# 2. Virtual environment on Python 3.14
py -3.14 -m venv .venv
& .\.venv\Scripts\Activate.ps1
python -m pip install --upgrade pip

# 3. CUDA PyTorch FIRST (PyPI's Windows torch wheel is CPU-only)
pip install torch==2.15.0 torchvision==0.29.2 --index-url https://download.pytorch.org/whl/cu132

# 4. The rest (torch>=2.11 is already satisfied)
pip install -r requirements.txt

# 5a. Either enable torch.compile on Windows ...
pip install "triton-windows>=3.9,<3.10"
# 5b. ... or switch it off (slower encode, no Triton needed)
# $env:TORCH_COMPILE_DISABLE = "1"

# 6. Check the GPU is seen (expect True and (12, 0))
python -c "import torch; print(torch.cuda.is_available(), torch.cuda.get_device_capability())"
```

Skip `python -m test.sanity_check` on Windows (it shells out `mkdir -p`,
`rm -f`, `python3`), or run it under WSL2.

### Encode one PNG, decode it back

Cool-chic has no target-bpp switch: the rate is set by `--lmbda` ("Typical
range is 1e-2 (low rate) to 1e-4 (high rate)"); to hit a target size, bisect
`--lmbda` and read the `.cool` file size. Use a fresh `--workdir` per image (a
`0000-frame_encoder.pt` left there is reloaded) and a new output path (see the
append bug above).

```powershell
# RGB only: strip alpha / expand palette first
python -c "from PIL import Image; Image.open('art.png').convert('RGB').save('art_rgb.png')"

Remove-Item -ErrorAction SilentlyContinue art.cool
python cc_encode.py `
    --input=art_rgb.png `
    --output=art.cool `
    --workdir=.\work_art\ `
    --dec_cfg_residue=cfg/dec/intra/hop.cfg `
    --n_itr=10000 `
    --lmbda=0.001

python cc_decode.py -i art.cool -o art_decoded.png
```

(Arguments as in https://github.com/Orange-OpenSource/Cool-Chic/blob/main/docs/source/getting_started/example.rst
and `image_compression/overview.rst`.)

### Download size

| item | bytes (source) |
|---|---|
| `torch-2.15.0+cu132-cp314-cp314-win_amd64.whl` | 2 115 653 661 (HEAD, download.pytorch.org; self-contained: no `nvidia-*` wheels on Windows) |
| `torchvision-0.29.2+cu132-py3-none-win_amd64.whl` | 6 603 299 (HEAD) |
| numpy 2.5.5 12.7 MB, scipy 1.18.1 37.4 MB, matplotlib 3.11.2 9.5 MB, fonttools 3.0 MB, pillow 13.0.0 7.3 MB, sympy 6.3 MB, networkx 2.1 MB, constriction 0.3 MB, fvcore/iopath/yacs/einops/ConfigArgParse/pytest/… < 3 MB | ≈ 84 MB (PyPI JSON, cp314 win_amd64 or pure wheels) |
| optional `triton-windows` 3.9.0.post30 (cp312-abi3) | 73.2 MB (PyPI) |
| Cool-chic source, shallow clone | ≈ 7 MB (tree size) |

**Total ≈ 2.2 GB download (≈ 2.28 GB with Triton)**; installed size is larger
(the wheel is compressed) — not measured.

**CPU-only path**: `pip install torch==2.15.0 torchvision==0.29.2 --index-url
https://download.pytorch.org/whl/cpu` — torch CPU wheel 128 631 133 bytes
(HEAD) — **total ≈ 0.22 GB**. Speed: ~18 minutes for a 512×512 image at the
default 10 000 iterations (upstream torch CPU on an M4 Pro, from zencoolchic's
benchmark); my extrapolation is about 70 minutes per megapixel. A Windows
laptop CPU will differ; not measured. No `torch.compile` on CPU (Cool-chic
compiles only with CUDA), so no MSVC is needed.

**Rust-only alternative (no Python at all)**: zencoolchic's encoder,
`cargo run --release --example encode --features encoder -- input.ppm
output.cool 10000 0.001 1` (args: iterations ≥ 2000, λ, arch 0 vhop / 1 hop /
2 mop / 3 lop; input binary P6 PPM RGB8), about half upstream's CPU time
(README). Same `.cool` format; decodes with `--example decode --features std`.

## 7. Open questions for the bake-off

- Cool-chic vs `cjxl` on the game's painted art at the fidelity actually
  shipped (PSNR plus SSIMULACRA2/Butteraugli), including the separate alpha cost.
- zencoolchic decode time and bit-identity on `wasm32-unknown-unknown` (run
  under wasmtime, as the engine's other golden tables are) and on
  `x86_64-pc-windows-gnu`; compiled code size of the decoder.
- Encode time on the RTX 5090 Laptop GPU with and without `torch.compile`.
- Whether atlases amortise the per-image network overhead enough for sprites.
