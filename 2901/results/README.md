# 2901's results, as they ran on 2026-12-02

- **`tables.md`, `pictures.tsv`:** `images measure --runs 5` on the 30
  pictures, every candidate. `pictures.tsv` has a row a picture and
  candidate; its `native_ns` and `wasm_ns` are the median of the 5
  decodes, while `tables.md`'s times are the fastest. A group's "median"
  in `tables.md` is the upper middle one when the count is even. One
  number in `tables.md` is wrong: JPEG on the portraits shows 16.2 % of
  the PNG, because the tool then divided the 5 opaque portraits' bytes by
  all 7 portraits' PNG bytes; held against the same 5, it is 17.8 %. The
  tool divides by the same pictures' bytes now.
- **`score-coolchic-{hi,mid,lo}-*`:** the learned codec's pictures, decoded
  by zencoolchic, scored by `images score` against the set (`coolchic/`).
- **`score-up-*`:** the upscalers' and the plain filters' pictures, scored
  the same way (`upscale/`).
- **`lossy-jxl-fixed-{native,wasm}.tsv`:** the decode probe
  (`images-probe 9 <files>`, the fastest and median of 9 decodes) on the
  engine's 20 × 12 fixture `picture.jxl` and the 15 `cjxl -d 1` files,
  natively and in wasm32-wasip1 under wasmtime 50: the data of the
  report's fixed-cost fit.
- **`lossy-jxl-x64-vs-wasm32.tsv`:** the same 15 files decoded by both
  builds with `--dump`, compared pixel by pixel: how many pixels differ,
  and by how many levels at most.
