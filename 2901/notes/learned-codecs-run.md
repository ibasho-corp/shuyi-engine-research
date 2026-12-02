# Cool-chic 5.0.1 + zencoolchic: the run (ticket 2901)

> Written during the run, in the engine's checkout (`<engine>`): its paths are that checkout's, `cargo xtask images` is now this folder's `tool/` (`images`), the figures are `figures/upscale-*.png`, and the work folder `<scratch>` is this folder's `coolchic/` and `upscale/`.

Run on 2026-12-02 on Nick's laptop. Companion to `learned-codecs.md` (the
desk research). Scratch folder: `S` =
`<scratch>\coolchic`.
ROOT = `<engine>`
(nothing tracked was edited; outputs only under `ROOT\target\images\coolchic\`).

## Results in brief

- **Determinism: yes, on everything tried.** zencoolchic's RGB8 output has the
  same FNV-1a 64 hash natively (x86_64-pc-windows-gnu, AVX2+FMA tier, up to 8
  threads) and on wasm32-wasip1 under wasmtime (scalar tier, one thread) for
  all 11 published streams, plus upstream's sample `kodim14.cool` and one
  calibration stream (13/13).
- **zencoolchic ≠ Cool-chic's Python decoder**, by one step on a handful of
  samples: 7–103 samples of 1.8–6.2 million differ, never by more than 1
  (float accumulation order; zencoolchic documents this bound). A game would
  bake and check with zencoolchic only.
- **Decode speed** (median, idle machine): native 476–525 ms per megapixel
  (multithreaded); wasm32 1 521–1 679 ms per megapixel (single thread). A
  1920×1080 painting takes ~1.0 s native and ~3.4 s in wasm32.
- **Decoder peak memory: ~0.53 GB** native working set and ~549 MB of wasm
  linear memory for a 1920×1080 picture (~258 bytes per pixel).
- **Decoder code size in a web build: +141.6 KB** wasm (opt-level 3, fat LTO,
  stripped; +62.9 KB gzipped), +120.2 KB at opt-level "s" (+56.8 KB gzipped).
- **Encoding is the problem:** with the GPU saturated, ~8 GPU-minutes per
  megapixel at 5 000 iterations and ~3.5–5 at 2 000 iterations, eager PyTorch
  (no Triton) on the RTX 5090 Laptop GPU.
- Scope (cut by the coordinator at 01:47): 5 pictures × {hi, mid}, plus `lo`
  for zonked-foggy only (it was already running). **cole-oxbow was dropped**
  to fit the time. pauliuw-demon and hyptosis-faces were never in scope
  (real transparency; Cool-chic has no alpha).

## Rate knobs and preset

- Decoder preset **`hop`** (`cfg/dec/intra/hop.cfg`, ~2 000 MAC/pixel,
  the configuration all of Cool-chic 5's published BD-rates use). Others:
  `lop` 500, `mop` 1 000, `vhop` 3 000 MAC/pixel.
- Rate knob: `--lmbda` only (no target-bpp option). **hi = 1e-4,
  mid = 5e-4, lo = 2.5e-3.** Chosen from a calibration on hiroshige-shono
  (hardest picture, 2 000 iterations): λ 1e-4 → 2.41 bpp / 39.5 dB,
  3e-4 → 1.57 / 35.6, 1e-3 → 0.67 / 31.3, 4e-3 → 0.26 / 28.2.
- Iterations (`--n_itr`): **mixed, because of the time cut.** 5 000 for
  zonked-foggy (hi, mid, lo) and kutejnikov-ruins hi; 2 000 (Cool-chic's
  minimum for the intra preset) for every other encode, **including
  kutejnikov-ruins mid**. Default is 10 000; the paper's full schedule is
  100 000 and it tested 5 000 to 100 000. 5 000 is roughly where the paper
  says Cool-chic 5 passes VVC (on an RTX 4090 with `torch.compile`); 2 000 is
  below that, so the 2 000-iteration pictures understate what Cool-chic can do.
- Everything else at `cc_encode.py` defaults (`--tune mse`, `--start_lr 0.01`).

## Per picture

bpp and PSNR are Cool-chic's own numbers (its encoder decodes the stream and
compares with the input; RGB). MAC/pixel is Cool-chic's per-picture count
(`mac_decoded_pixel` in `0000-results_encoder.tsv`, an fvcore count of the
decoder the header describes; zencoolchic has no counter of its own).
Encode wall time: one `cc_encode.py` run from start to the bitstream, **with
4–5 encodes sharing the GPU** (see "Encode time" for what that means per
picture). Decode times: median of 7 native runs, median of 3 wasm32 runs.

| rate | id | λ | n_itr | bytes | bpp | PSNR (dB) | MAC/px | encode wall (s) | native ms | wasm32 ms | native ms/MP | wasm32 ms/MP | native = wasm32 | Python vs Rust: samples off by 1 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| hi | zonked-foggy | 1e-4 | 5000 | 321 979 | 1.242 | 39.15 | 2006 | 4070 | 1041 | 3423 | 502 | 1651 | yes | 50 |
| hi | kutejnikov-ruins | 1e-4 | 5000 | 33 713 | 0.130 | 45.43 | 2006 | 4059 | 1004 | 3418 | 484 | 1648 | yes | 76 |
| hi | hiroshige-shono | 1e-4 | 2000 | 274 696 | 2.404 | 39.45 | 1943 | 1111 | 462 | 1480 | 505 | 1619 | yes | 15 |
| hi | wesnoth-gwiti | 1e-4 | 2000 | 40 186 | 0.339 | 48.43 | 1943 | 1123 | 471 | 1443 | 497 | 1521 | yes | 7 |
| hi | boucher-head | 1e-4 | 2000 | 109 698 | 1.428 | 39.65 | 1944 | 1273 | 309 | 977 | 502 | 1590 | yes | 11 |
| mid | zonked-foggy | 5e-4 | 5000 | 110 646 | 0.427 | 34.52 | 2006 | 4071 | 1010 | 3408 | 487 | 1644 | yes | 84 |
| mid | kutejnikov-ruins | 5e-4 | 2000 | 16 038 | 0.062 | 43.75 | 2006 | 1215 | 1012 | 3411 | 488 | 1645 | yes | 103 |
| mid | hiroshige-shono | 5e-4 | 2000 | 128 863 | 1.128 | 33.43 | 1943 | 1118 | 449 | 1420 | 492 | 1553 | yes | 14 |
| mid | wesnoth-gwiti | 5e-4 | 2000 | 25 247 | 0.213 | 43.79 | 1943 | 1125 | 463 | 1484 | 488 | 1564 | yes | 8 |
| mid | boucher-head | 5e-4 | 2000 | 24 579 | 0.320 | 34.66 | 1944 | 900 | 293 | 961 | 476 | 1564 | yes | 11 |
| lo | zonked-foggy | 2.5e-3 | 5000 | 30 183 | 0.116 | 31.67 | 2006 | 4075 | 1088 | 3481 | 525 | 1679 | yes | 71 |

Max Python-vs-Rust difference is 1 everywhere. Middle rate is ≤ 1 bpp on
every painting except hiroshige-shono (1.13 bpp; rain streaks and paper
grain). Hashes (native, equal to wasm32): hi — boucher `0a746cbafd44dfe9`,
hiroshige `677c5c8ea2d8773c`, kutejnikov `5b5795a9b9b0a9d7`, wesnoth
`7854f1d8735136d1`, zonked-foggy `eb8572cf1805dfea`; mid — boucher
`daae013234e434bf`, hiroshige `7992942d296ad4bc`, kutejnikov
`f4127db91c9d787f`, wesnoth `643ef771a20b344d`, zonked-foggy
`a9651b3987825b51`; lo — zonked-foggy `eff74398758e7ed6`. Also equal:
upstream `samples/bitstreams/kodim14.cool` `34d9f2226ffa184f` and the
calibration stream `aab0d13d34ced737`. Full per-file tables:
`S\run\summary-coolchic-{hi,mid,lo}.tsv`, `S\run\encodes.tsv`,
`S\run\timing\{native,wasm}-*.tsv`.

Published: `ROOT\target\images\coolchic\coolchic-hi\` (5 pairs),
`coolchic-mid\` (5 pairs), `coolchic-lo\` (zonked-foggy only). Each
`<id>.png` is zencoolchic's native decode as RGBA8 with alpha 255, size
checked equal to `target\images\set\<id>.png`; `<id>.cool` is the bitstream.

## Encode time (a finding in itself)

- GPU: NVIDIA GeForce RTX 5090 Laptop GPU (24 GB). Eager PyTorch, no
  `torch.compile` (no Triton on Windows; see Commands). GPU utilisation stayed
  at 95–99 % with 4 processes; peak allocated 1.1 GB (0.6 MP) to 3.8 GB
  (2.1 MP) per process.
- Alone on the GPU: hiroshige-shono (0.91 MP), 2 000 iterations: 280 s wall
  (training 201 s, ~63 ms per iteration; warm-up 31 s, quantization 16 s,
  RDOQ 49 s, Cool-chic's own check decode 9 s).
- Four 1920×1080 encodes at 5 000 iterations sharing the GPU: 4 059–4 075 s
  each. That is ~1 020 GPU-seconds per 2.07 MP picture, **≈ 8 GPU-minutes per
  megapixel at 5 000 iterations** (≈ 16 at the default 10 000, by
  proportion; not measured).
- Five 2 000-iteration encodes sharing the GPU (5.8 MP in total): all done in
  1 215 s, **≈ 3.5 GPU-minutes per megapixel at 2 000 iterations**.
- Running several processes does not raise throughput for 2 MP pictures (the
  GPU is already busy). It helps small pictures a little, by overlapping the
  CPU-bound quantization and RDOQ: 4 calibration encodes of 0.91 MP took 876 s
  together against 280 s for one alone, a 1.28× gain.
- For a bake step: a game with 50 MP of painted art would need about 7 hours
  at 5 000 iterations on this laptop, or about 3 hours at 2 000, plus re-baking
  whenever the art changes. With Triton (`torch.compile`) it might be 2–3×
  faster (Cool-chic's claim for 3.4.1; untested here).

## Decoder size, memory, threads

| build | with zencoolchic | empty harness | decoder's cost |
|---|---|---|---|
| wasm32-wasip1, opt-level 3, fat LTO, stripped | 225 197 B | 83 605 B | **141 592 B** |
| same, gzip -9 | 96 071 B | 33 149 B | 62 922 B |
| wasm32-wasip1, opt-level "s" | 199 129 B | 78 901 B | 120 228 B |
| same, gzip -9 | 88 509 B | 31 683 B | 56 826 B |
| x86_64-pc-windows-gnu .exe, opt-level 3 | 482 304 B | 285 696 B | 196 608 B |

- No model weights ship: each `.cool` carries its own decoder.
- Peak memory, from the harness (`K32GetProcessMemoryInfo` natively,
  `memory.size` in wasm): 534 MB working set / 532 MB private native, and
  549 MB of wasm32 linear memory, when the largest picture is 1920×1080. That
  is ~258 bytes per pixel. My guess at the cause (not verified in the code):
  float32 latents upsampled to full resolution, times the synthesis channels.
- Threads: natively zencoolchic runs the ARM's wavefront on up to 8 threads
  (`available_parallelism().min(8)`) once a grid is ~320² or larger;
  wasm32-wasip1 has no `available_parallelism`, so it is serial. The
  native/wasm32 speed gap (~3.2×) mixes threads, SIMD (AVX2+FMA natively,
  scalar `libm::fmaf` in wasm32) and wasmtime overhead; a single-thread native
  figure was not measured.
- Native and wasm32 builds both needed nothing beyond the git dependency (no
  C, no wasm-bindgen); `x86_64-pc-windows-gnu` built with the MSYS2 linker
  without problems (zencoolchic's own CI covers only MSVC).

## Python decoder

`cc_decode.py` (eager PyTorch, CPU) took 5.3–10.4 s per picture, wall time
including starting Python and importing torch (`S\run\pydec.log`); upstream's
kodim14 sample decoded in 1.40 s by its own timer. Not a runtime option.

## Problems met

1. `TORCH_COMPILE_DISABLE=1` breaks Cool-chic's encoder on Windows
   (`fullgraph=True` → "found no compiled frames"). Worked around with the
   launcher that replaces `torch.compile`, without editing Cool-chic.
2. `cc_encode.py` `chdir`s into `--workdir` and needs it to exist: relative
   `--input`/`--output` paths break; absolute paths used.
3. Cool-chic's bitstream writer appends on Windows (`rm -f` through
   `cmd.exe`), so every output was deleted before encoding.
4. Python 3.14 prints `SyntaxWarning: invalid escape sequence` for several
   Cool-chic docstrings: harmless; `-W ignore` used.
5. Encoding throughput forced the scope cut and the mixed 5 000 / 2 000
   iteration counts above; the two killed batch parents (01:47, 02:11) left
   their running encoders to finish. Wall times for the four 5 000-iteration
   jobs and boucher-head mid therefore come from file times (log created →
   bitstream written), not from the batch script.
6. Calibration runs are in `S\calib*` and are not published.


## Machine and versions

| item | value |
|---|---|
| GPU | NVIDIA GeForce RTX 5090 Laptop GPU, 24 GB, compute capability (12, 0), driver 617.42 |
| CPU / RAM | Intel Core Ultra 9 275HX (24 cores), 63.4 GB |
| OS | Windows 11 Pro 10.0.26300 |
| Python | 3.14.6 (venv `%USERPROFILE%\shuyi-2901-venv`, shared with the upscaling agent) |
| PyTorch | torch 2.15.0+cu132, torchvision 0.29.2+cu132 (already installed; **not changed**), no Triton |
| Cool-chic | tag `v5.0.1` = commit `8c01639f9dc3be872f1df6f0e74e62c15336b492` (2026-07-01), BSD-3-Clause, https://github.com/Orange-OpenSource/Cool-Chic/blob/v5.0.1/LICENSE.txt |
| Cool-chic deps added to the venv | `pip install matplotlib einops fvcore ConfigArgParse pytest pytest-order scipy "constriction==0.4.2"` (explicit list, so `torch>=2.11.0` from `requirements.txt` was not touched). Installed: ConfigArgParse 1.10.2, constriction 0.4.2, contourpy 1.4.0, fonttools 4.69.1, fvcore 0.1.5.post20221221 (built from sdist), iopath 0.1.10 (sdist), matplotlib 3.11.2, scipy 1.18.1, pytest 9.2.0, pytest-order 1.5.0, pyyaml 6.0.4, tqdm 4.70.1 and small deps |
| zencoolchic | git rev `6df2675ebe6be117669f77eb715ac2aa98ef9749` (2026-11-23, crate 0.0.1), BSD-3-Clause, https://github.com/imazen/zencoolchic/blob/6df2675ebe6be117669f77eb715ac2aa98ef9749/LICENSE ; deps archmage 0.9.33, magetypes 0.9.33 (MIT OR Apache-2.0), libm 0.2.16 (MIT), safe_unaligned_simd 0.2.5, winarm-cpufeatures 0.1.2 |
| Rust | 1.100.0 (`cargo +1.100.0`, the engine's pin), targets `x86_64-pc-windows-gnu` (linker `C:/msys64/mingw64/bin/gcc.exe`) and `wasm32-wasip1` |
| wasmtime | 50.0.0 |

Note: zencoolchic's notes target upstream `main` at `a6fe38a` (2026-07-17,
"v5.0.1"); the `v5.0.1` tag is `8c01639` (2026-07-01). Streams from the tag
decode in zencoolchic without error (below).

## Commands

Clone (scratchpad, not ROOT):

```
cd S
git clone --depth 1 --branch v5.0.1 https://github.com/Orange-OpenSource/Cool-Chic.git
```

Inputs: `S\prep_inputs.py` writes `S\inputs\<id>.png` as RGB
(`Image.open(set\<id>.png).convert("RGB")`); every picture used has alpha 255
everywhere (checked with numpy; zonked-breeze also read 255–255 here).

Encoder launcher `S\run_nocompile.py`: runs a Cool-chic script with
`torch.compile` replaced by the identity. Reason: with CUDA, torch ≥ 2.5 and
> 1000 iterations, Cool-chic calls
`torch.compile(fullgraph=True, mode="reduce-overhead")`; the Windows torch
wheel has no Triton, and `TORCH_COMPILE_DISABLE=1` makes that call raise
`RuntimeError: torch.compile with fullgraph=True found no compiled frames`
(first calibration attempt). Installing `triton-windows` would likely make
encoding faster (Cool-chic 3.4.1 claims up to 3× from `torch.compile`) but was
not an approved download, so the encoder ran eagerly. No Cool-chic file was
modified.

One encode (what `S\batch_encode.py` runs per job, with absolute paths, a
fresh work folder, and the output deleted first because Cool-chic's writer
appends on Windows, see `learned-codecs.md`):

```
cd S\Cool-Chic
python -W ignore ..\run_nocompile.py cc_encode.py --input=S\inputs\<id>.png --output=S\run\<rate>\<id>.cool --workdir=S\run\work\<rate>\<id> --dec_cfg_residue=cfg/dec/intra/hop.cfg --n_itr=<N> --lmbda=<lambda>
```

Batches: `python batch_encode.py S\run <parallel> <n_itr> hop <id>:<rate>:<lambda> ...`.

Python decode (`S\py_decode_all.py`):
`python ..\run_nocompile.py cc_decode.py -i <id>.cool -o S\run\pydec\<rate>\<id>.png`.

zencoolchic harness `S\harness` (own `[workspace]`, `zencoolchic = { git, rev = "6df2675…", features = ["std"] }`,
release profile `opt-level = 3`, `lto = "fat"`, `codegen-units = 1`, `strip = true`):

```
cd S\harness
cargo +1.100.0 build --release --target x86_64-pc-windows-gnu --config 'target.x86_64-pc-windows-gnu.linker="C:/msys64/mingw64/bin/gcc.exe"'
cargo +1.100.0 build --release --target wasm32-wasip1
cargo +1.100.0 build --release --target wasm32-wasip1 --no-default-features --target-dir target-empty   # empty harness
# same two wasm builds with --config 'profile.release.opt-level="s"' into target-s / target-s-empty
```

Decode runs (`S\decode_all.sh`, Git Bash, `MSYS_NO_PATHCONV=1`):

```
zcc-harness.exe --repeat N --out run\rsdec\<rate> run\<rate>\*.cool
wasmtime run --dir "<S as Windows path>::/d" zcc-harness.wasm --repeat M /d/run/<rate>/<id>.cool ...
```

The harness prints width, height, fastest and median ns, and FNV-1a 64 of the
RGB8 bytes (alpha is not part of the hash: zencoolchic returns RGB; the
published PNG adds alpha 255). `S\compare.py` counts samples where the Python
decode differs from zencoolchic's. `S\publish_outputs.py` writes
`ROOT\target\images\coolchic\<rate>\<id>.png` (zencoolchic native decode,
RGBA8, alpha 255, size checked against the set) and copies `<id>.cool`.
