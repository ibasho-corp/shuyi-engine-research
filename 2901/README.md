# 2901: better game images with machine learning, measured against JPEG XL

Shuyi Engine ticket 2901 asked whether machine learning could make a
game's pictures smaller, faster or better looking, to ship as a separate
repository with a loader plugin. Measured on 2026-12-02: **it could
not**, and Nick recorded the experiment as a failure. The engine keeps
the result and the versions tried in
[`docs/research/2901-better-images.md`](https://github.com/ibasho-corp/shuyi-engine/blob/main/docs/research/2901-better-images.md);
this folder holds everything else.

| Path | What |
| --- | --- |
| [`report.md`](report.md) | The full report: the tables, each candidate, the licences, the answer |
| [`test-set.md`](test-set.md) | The 30 pictures, their credits and licences, and how each is made |
| [`tool/`](tool/) | The measuring tool (Rust): the set, every candidate, the engine's decoders timed natively and in wasm32, the scores |
| [`results/`](results/) | Its tables and a row per picture and candidate, as they ran; the learned codec's and the upscalers' scores |
| [`coolchic/`](coolchic/) | The learned codec's run: Cool-chic 5.0.1's encodes and decodes, and the zencoolchic harness |
| [`upscale/`](upscale/) | The upscalers' run: Real-ESRGAN, Real-CUGAN, and the pixel-art scalers |
| [`figures/`](figures/) | The before-and-after pictures, of the engine's own art only |
| [`notes/`](notes/) | The reading behind every licence and published number, with its source and the day it was read |

## Running it

Unlike the other studies here, this folder needs no engine checkout:
[`tool/`](tool/) depends on the engine by git at the commit the
measurements ran on (`c04c0464`), and fetches the test set itself.

1. **Rust 1.100.0** with the `wasm32-wasip1` target (the tool's
   `rust-toolchain.toml`), and wasmtime 50 on `PATH`. On Windows the GNU
   toolchain with MSYS2's mingw-w64, as the engine builds
   (`tool/.cargo/config.toml`).
2. **The encoders**, from MSYS2 on Windows:
   `pacman -S mingw-w64-x86_64-{libjxl,libwebp,libjpeg-turbo,libavif,ktx-software}`
   (`cjxl` 0.12.0, `cwebp` 1.6.0, `cjpeg` 3.2.0, `avifenc` 1.4.2, `ktx`
   4.4.2 when measured; a fresh `pacman -S` may bring newer ones), or the
   same programs on `PATH` elsewhere.
3. From this folder:

   ```sh
   cargo run --release --manifest-path tool/Cargo.toml --bin images -- set --fetch
   cargo run --release --manifest-path tool/Cargo.toml --bin images -- measure --runs 5
   ```

   `set --fetch` downloads 28 files, 23 of them CC0 (the 25 CC0
   pictures; some share a pack) and 5 of the engine's (about 57 MB, each
   checked by its SHA-256), into `target/images/sources/`, and makes the
   pictures. `measure` takes about an hour (BC7 and lossless WebP at
   their strongest are the slow ones) and writes
   `target/images/out/tables.md`. The tool's one `image-webp` (0.2.5 in
   its lock) both encodes and decodes; the measured run encoded with
   0.2.4 (the engine's lock) and decoded with 0.2.5.
4. **The learned codec and the upscalers** need Python 3.14 (not
   3.14.1) and PyTorch with CUDA (`torch 2.15.0+cu132` and
   `torchvision 0.29.2+cu132` from PyTorch's `cu132` index, about 2.1 GB),
   in a virtual environment outside this repository:
   - `coolchic/`: clone Cool-chic at tag `v5.0.1` into
     `coolchic/Cool-Chic/` and install its `requirements.txt` without
     touching torch. On Windows run its encoder through
     `run_nocompile.py`, which turns off `torch.compile` (the Windows
     wheel has no Triton, and `TORCH_COMPILE_DISABLE=1` makes Cool-chic
     fail). `prep_inputs.py`, `batch_encode.py`, `py_decode_all.py`,
     `publish_outputs.py` and `compare.py` run the steps in that order;
     `harness/` is the zencoolchic decoder's timing program (git revision
     `6df2675e`), built natively and for `wasm32-wasip1`;
   - `upscale/`: `pip install spandrel==0.4.2`, put the weights in
     `upscale/weights/` (`RealESRGAN_x4plus_anime_6B.pth` and
     `realesr-animevideov3.pth` from Real-ESRGAN's releases, and
     `up2x-latest-no-denoise.pth` from Real-CUGAN's
     `updated_weights.zip`), then `quality.py`, `timing.py`, `pixel.py`,
     `pixel_extra.py` and `figures.py`.
   - Score their pictures with the tool:
     `images score <name> target/images/coolchic/coolchic-hi` and the
     like.

The notes and results name the machine's folders as `<engine>` (the
engine checkout the run used, whose `target/images/` this folder's
`target/images/` replaces) and `<scratch>` (a work folder outside it,
whose `upscale/` and `coolchic/` are this folder's).
