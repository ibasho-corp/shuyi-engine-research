//! `images measure` and `images score`: every candidate on every picture of
//! the set, and the Markdown tables of the report.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

use crate::candidates::{self, Candidate};
use crate::metrics::{self, Picture, Quality, float};
use crate::probe::{self, Probed};
use crate::set::{self, GROUPS, Row};
use crate::{OUT_DIR, read_picture, write_png};

/// One candidate's result on one picture.
#[derive(Debug, Clone)]
pub struct Measured {
    /// The picture's id.
    pub id: String,
    /// Its group.
    pub group: String,
    /// Its pixels.
    pub pixels: u64,
    /// The file's bytes.
    pub bytes: u64,
    /// The bytes the GPU holds for it.
    pub gpu_bytes: u64,
    /// How long encoding took, in milliseconds.
    pub encode_ms: f64,
    /// What it keeps of the source, or why it couldn't be read back.
    pub quality: Result<Quality, String>,
    /// Its SSIMULACRA 2 score (100 is the same; above 90 is visually
    /// lossless, 70 high quality, 50 medium), or why there is none.
    pub ssimulacra2: Result<f64, String>,
    /// The native decode, when the engine decodes the format.
    pub native: Option<Result<Probed, String>>,
    /// The wasm32 decode, when measured.
    pub wasm: Option<Result<Probed, String>>,
}

/// The set's rows and pictures, or the errors.
fn load_set(root: &Path) -> Result<Vec<(Row, Picture)>, Vec<String>> {
    let text = fs::read_to_string(root.join(set::TABLE)).map_err(|e| vec![e.to_string()])?;
    let rows = set::parse(&text)?;
    let mut errors = Vec::new();
    let mut loaded = Vec::new();
    for row in rows {
        let path = root.join(set::SET_DIR).join(format!("{}.png", row.id));
        match fs::read(&path)
            .map_err(|e| format!("{}: {e} (run `images set`)", path.display()))
            .and_then(|bytes| read_picture(&row.id, &bytes))
        {
            Ok(picture) => loaded.push((row, picture)),
            Err(e) => errors.push(e),
        }
    }
    if errors.is_empty() {
        Ok(loaded)
    } else {
        Err(errors)
    }
}

/// `images measure`: the errors, after writing and printing the tables.
pub fn measure(root: &Path, runs: usize, wasm: bool) -> Vec<String> {
    let set = match load_set(root) {
        Ok(set) => set,
        Err(errors) => return errors,
    };
    let helper = match probe::build_helper(root) {
        Ok(helper) => helper,
        Err(e) => return vec![e],
    };
    match measure_set(root, &set, &candidates::all(), &helper, runs, wasm) {
        Ok(results) => write_tables(root, "", &results),
        Err(e) => vec![e],
    }
}

/// Write `results`' tables and rows to `target/images/out/<prefix>tables.md`
/// and `…pictures.tsv`, and print the tables.
fn write_tables(
    root: &Path,
    prefix: &str,
    results: &BTreeMap<String, Vec<Measured>>,
) -> Vec<String> {
    let text = tables(results);
    let out = root.join(OUT_DIR);
    let md = out.join(format!("{prefix}tables.md"));
    let tsv = out.join(format!("{prefix}pictures.tsv"));
    let written = fs::create_dir_all(&out)
        .and_then(|()| fs::write(&md, &text))
        .and_then(|()| fs::write(&tsv, rows_tsv(results)));
    if let Err(e) = written {
        return vec![format!("{}: {e}", out.display())];
    }
    eprintln!("{text}\nwritten: {} and {}", md.display(), tsv.display());
    Vec::new()
}

/// Each candidate's results on `set`, by candidate name.
pub fn measure_set(
    root: &Path,
    set: &[(Row, Picture)],
    candidates: &[Candidate],
    helper: &Path,
    runs: usize,
    wasm: bool,
) -> Result<BTreeMap<String, Vec<Measured>>, String> {
    let out = root.join(OUT_DIR);
    let mut results: BTreeMap<String, Vec<Measured>> = BTreeMap::new();
    let mut decodable: Vec<PathBuf> = Vec::new();
    // Each result's file, and the picture it shows when not the engine's to
    // decode (written as `<file>.shown.png` for the perceptual score).
    let mut files: BTreeMap<(String, String), PathBuf> = BTreeMap::new();
    for candidate in candidates {
        let dir = out.join(candidate.name);
        fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        for (row, picture) in set {
            if !candidate.fits(&row.group, picture) {
                continue;
            }
            let file = dir.join(format!("{}.{}", row.id, candidate.ext));
            let start = Instant::now();
            let encoded = candidate.encode(picture, &file, helper);
            let encode_ms = start.elapsed().as_secs_f64() * 1000.0;
            let pixels = u64::from(picture.width) * u64::from(picture.height);
            let (bytes, quality) = match encoded {
                Ok(shown) => {
                    let len = fs::metadata(&file).map_err(|e| e.to_string())?.len();
                    let quality = if let Some(shown) = shown {
                        write_png(&shown_png(&file), &shown)?;
                        metrics::compare(picture, &shown)
                    } else {
                        decodable.push(file.clone());
                        Err("not decoded yet".to_owned())
                    };
                    (len, quality)
                }
                Err(e) => (0, Err(format!("encoding: {e}"))),
            };
            files.insert((candidate.name.to_owned(), row.id.clone()), file);
            results
                .entry(candidate.name.to_owned())
                .or_default()
                .push(Measured {
                    id: row.id.clone(),
                    group: row.group.clone(),
                    pixels,
                    bytes,
                    gpu_bytes: pixels * u64::from(candidate.gpu_centibytes) / 100,
                    encode_ms,
                    quality,
                    ssimulacra2: Err("not scored".to_owned()),
                    native: None,
                    wasm: None,
                });
        }
        eprintln!("images: encoded {}", candidate.name);
    }
    let native = probe::run(root, &probe::build(root, false)?, &decodable, runs, true)?;
    let wasm = wasm
        .then(|| {
            probe::build(root, true).and_then(|p| probe::run(root, &p, &decodable, runs, false))
        })
        .transpose()?;
    let sources: BTreeMap<&str, &Picture> =
        set.iter().map(|(row, p)| (row.id.as_str(), p)).collect();
    let mut pairs = Vec::new();
    for (name, measured) in &mut results {
        for (i, m) in measured.iter_mut().enumerate() {
            let file = &files[&(name.clone(), m.id.clone())];
            let source = root.join(set::SET_DIR).join(format!("{}.png", m.id));
            if let Some(answer) = native.get(file) {
                m.native = Some(answer.clone());
                m.quality = match answer {
                    Ok(_) => probe::dumped(file)
                        .and_then(|decoded| metrics::compare(sources[m.id.as_str()], &decoded)),
                    Err(e) => Err(format!("the engine didn't decode it: {e}")),
                };
                if answer.is_ok() {
                    pairs.push((
                        name.clone(),
                        i,
                        source,
                        PathBuf::from(format!("{}.rgba", file.display())),
                    ));
                }
            } else if shown_png(file).exists() {
                pairs.push((name.clone(), i, source, shown_png(file)));
            }
            if let Some(wasm) = &wasm {
                m.wasm = wasm.get(file).cloned();
            }
        }
    }
    let scores = ssimulacra2(root, helper, "measure", &pairs)?;
    for ((name, i, _, shown), score) in pairs.iter().zip(scores) {
        if let Some(m) = results.get_mut(name).and_then(|m| m.get_mut(*i)) {
            m.ssimulacra2 = score;
        }
        if shown.extension().is_some_and(|e| e == "rgba") {
            let _ = fs::remove_file(shown);
        }
    }
    Ok(results)
}

/// Where the picture a file shows is written when the engine can't decode it.
fn shown_png(file: &Path) -> PathBuf {
    PathBuf::from(format!("{}.shown.png", file.display()))
}

/// The SSIMULACRA 2 score of each `(…, source, decoded)` pair, by the
/// helper, through a list named after `run` (so two runs don't share one).
fn ssimulacra2(
    root: &Path,
    helper: &Path,
    run: &str,
    pairs: &[(String, usize, PathBuf, PathBuf)],
) -> Result<Vec<Result<f64, String>>, String> {
    let list = root.join(OUT_DIR).join(format!("ssimulacra2-{run}.tsv"));
    let text = pairs
        .iter()
        .fold(String::new(), |mut text, (_, _, source, decoded)| {
            let _ = writeln!(text, "{}\t{}", source.display(), decoded.display());
            text
        });
    fs::write(&list, text).map_err(|e| format!("{}: {e}", list.display()))?;
    let output = Command::new(helper)
        .arg("ssimulacra2")
        .arg(&list)
        .output()
        .map_err(|e| format!("{}: {e}", helper.display()))?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).into_owned());
    }
    let text = String::from_utf8_lossy(&output.stdout);
    let mut scores: Vec<Result<f64, String>> = text
        .lines()
        .map(|line| match line.split_once('\t') {
            Some((_, why)) => Err(why.to_owned()),
            None => line
                .parse()
                .map_err(|_| format!("the helper printed {line:?}")),
        })
        .collect();
    scores.resize(pairs.len(), Err("no score".to_owned()));
    Ok(scores)
}

/// `images score <name> <dir>`: each `<dir>/<id>.png` against the set's,
/// the set's cut to its size when it is up to 3 pixels smaller (an upscale
/// of a picture whose sides didn't divide).
pub fn score(root: &Path, name: &str, dir: &Path) -> Vec<String> {
    let set = match load_set(root) {
        Ok(set) => set,
        Err(errors) => return errors,
    };
    let helper = match probe::build_helper(root) {
        Ok(helper) => helper,
        Err(e) => return vec![e],
    };
    let mut measured = Vec::new();
    let mut pairs = Vec::new();
    let mut errors = Vec::new();
    let cut_dir = root.join(OUT_DIR).join("score-sources").join(name);
    for (row, source) in &set {
        let png = dir.join(format!("{}.png", row.id));
        let Ok(bytes) = fs::read(&png) else { continue };
        let decoded = match read_picture(&row.id, &bytes) {
            Ok(decoded) => decoded,
            Err(e) => {
                errors.push(format!("{}: {e}", png.display()));
                continue;
            }
        };
        let (dw, dh) = (decoded.width, decoded.height);
        let fits = dw <= source.width && dh <= source.height;
        let source = if fits && source.width - dw <= 3 && source.height - dh <= 3 {
            set::apply(source.clone(), &[set::Step::Crop(0, 0, dw, dh)])
                .unwrap_or_else(|_| source.clone())
        } else {
            source.clone()
        };
        let cut = cut_dir.join(format!("{}.png", row.id));
        if let Err(e) = write_png(&cut, &source) {
            errors.push(e);
            continue;
        }
        let size = other_file(dir, &row.id).map_or(Ok(bytes.len() as u64), |f| {
            fs::metadata(&f).map(|m| m.len()).map_err(|e| e.to_string())
        });
        let pixels = u64::from(source.width) * u64::from(source.height);
        match size {
            Ok(bytes) => {
                pairs.push((name.to_owned(), measured.len(), cut, png.clone()));
                measured.push(Measured {
                    id: row.id.clone(),
                    group: row.group.clone(),
                    pixels,
                    bytes,
                    gpu_bytes: pixels * 4,
                    encode_ms: 0.0,
                    quality: metrics::compare(&source, &decoded),
                    ssimulacra2: Err("not scored".to_owned()),
                    native: None,
                    wasm: None,
                });
            }
            Err(e) => errors.push(format!("{}: {e}", row.id)),
        }
    }
    if measured.is_empty() {
        errors.push(format!("no <id>.png of the set in {}", dir.display()));
        return errors;
    }
    match ssimulacra2(root, &helper, name, &pairs) {
        Ok(scores) => {
            for (m, score) in measured.iter_mut().zip(scores) {
                m.ssimulacra2 = score;
            }
        }
        Err(e) => errors.push(e),
    }
    let mut results = BTreeMap::new();
    results.insert(name.to_owned(), measured);
    errors.extend(write_tables(root, &format!("score-{name}-"), &results));
    errors
}

/// The file `<dir>/<id>.<ext>` that isn't the PNG, if one is there.
fn other_file(dir: &Path, id: &str) -> Option<PathBuf> {
    fs::read_dir(dir)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .find(|p| {
            p.file_stem().is_some_and(|s| s == id) && p.extension().is_some_and(|e| e != "png")
        })
}

/// Milliseconds a megapixel of a decode `ns` long of `pixels`.
fn ms_per_mp(ns: u128, pixels: u64) -> f64 {
    float(u64::try_from(ns).unwrap_or(u64::MAX)) / 1e6 / (float(pixels) / 1e6)
}

/// The median of `values`: the upper middle one when their count is even.
/// `None` when empty.
fn median(mut values: Vec<f64>) -> Option<f64> {
    values.sort_by(f64::total_cmp);
    values.get(values.len() / 2).copied()
}

/// `value` with `digits` decimals, `∞` for infinity, `–` for none.
fn shown(value: Option<f64>, digits: usize) -> String {
    match value {
        None => "–".to_owned(),
        Some(v) if v.is_infinite() => "∞".to_owned(),
        Some(v) => format!("{v:.digits$}"),
    }
}

/// The report's tables: one a group, a row a candidate.
pub fn tables(results: &BTreeMap<String, Vec<Measured>>) -> String {
    let mut text = String::new();
    for group in GROUPS {
        // The PNG's bytes of each picture, so a candidate that skips some
        // (JPEG skips transparent ones) is held against the same pictures.
        let base: BTreeMap<&str, u64> = results
            .get(candidates::BASELINE)
            .map_or_else(BTreeMap::new, |m| {
                m.iter().map(|m| (m.id.as_str(), m.bytes)).collect()
            });
        let rows: Vec<String> = results
            .iter()
            .filter_map(|(name, measured)| {
                let in_group: Vec<&Measured> =
                    measured.iter().filter(|m| m.group == group).collect();
                (!in_group.is_empty()).then(|| row(name, &in_group, &base))
            })
            .collect();
        if rows.is_empty() {
            continue;
        }
        let _ = writeln!(
            text,
            "\n### {group}\n\n| Candidate | Pictures | Bytes | Of the PNG | GPU bytes | Identical | PSNR, lowest (dB) | SSIM, lowest | SSIMULACRA 2, median (lowest) | Native, fastest (ms/MP) | wasm32, fastest (ms/MP) | Peak heap (B/px) | x64 = wasm32 |\n| --- | ---: | ---: | ---: | ---: | :---: | ---: | ---: | ---: | ---: | ---: | ---: | :---: |\n{}",
            rows.join("\n")
        );
    }
    text
}

/// One candidate's row of a group's table.
fn row(name: &str, in_group: &[&Measured], baseline: &BTreeMap<&str, u64>) -> String {
    let bytes: u64 = in_group.iter().map(|m| m.bytes).sum();
    let base: u64 = in_group
        .iter()
        .map(|m| baseline.get(m.id.as_str()).copied().unwrap_or(0))
        .sum();
    let gpu: u64 = in_group.iter().map(|m| m.gpu_bytes).sum();
    let qualities: Vec<&Quality> = in_group
        .iter()
        .filter_map(|m| m.quality.as_ref().ok())
        .collect();
    let identical = if qualities.len() < in_group.len() {
        "?"
    } else if qualities.iter().all(|q| q.identical) {
        "yes"
    } else {
        "no"
    };
    let lowest = |f: fn(&Quality) -> f64, digits| {
        shown(
            qualities.iter().map(|q| f(q)).min_by(f64::total_cmp),
            digits,
        )
    };
    let s2: Vec<f64> = in_group
        .iter()
        .filter_map(|m| m.ssimulacra2.as_ref().ok().copied())
        .collect();
    let s2_text = format!(
        "{} ({})",
        shown(median(s2.clone()), 1),
        shown(s2.iter().copied().min_by(f64::total_cmp), 1)
    );
    let time = |pick: fn(&Measured) -> Option<&Result<Probed, String>>| {
        let times: Vec<f64> = in_group
            .iter()
            .filter_map(|m| {
                pick(m)?
                    .as_ref()
                    .ok()
                    .map(|p| ms_per_mp(p.fastest_ns, m.pixels))
            })
            .collect();
        shown(median(times), 1)
    };
    let peaks: Vec<f64> = in_group
        .iter()
        .filter_map(|m| {
            let p = m.native.as_ref()?.as_ref().ok()?;
            Some(float(p.peak_bytes) / float(m.pixels))
        })
        .collect();
    let same = in_group
        .iter()
        .map(|m| match (&m.native, &m.wasm) {
            (Some(Ok(a)), Some(Ok(b))) => Some(a.hash == b.hash),
            _ => None,
        })
        .collect::<Option<Vec<bool>>>()
        .map_or("–", |s| if s.iter().all(|&b| b) { "yes" } else { "no" });
    let share = if base == 0 {
        "–".to_owned()
    } else {
        format!("{:.1} %", float(bytes) * 100.0 / float(base))
    };
    format!(
        "| {name} | {} | {bytes} | {share} | {gpu} | {identical} | {} | {} | {s2_text} | {} | {} | {} | {same} |",
        in_group.len(),
        lowest(|q| q.psnr, 2),
        lowest(|q| q.ssim, 4),
        time(|m| m.native.as_ref()),
        time(|m| m.wasm.as_ref()),
        shown(median(peaks), 1),
    )
}

/// One line a candidate and picture, tab-separated, with a header.
pub fn rows_tsv(results: &BTreeMap<String, Vec<Measured>>) -> String {
    let mut text = String::from(
        "candidate\tid\tgroup\tpixels\tbytes\tgpu_bytes\tencode_ms\tidentical\tpsnr\tssim\tssimulacra2\tnative_ns\twasm_ns\tpeak_bytes\tnative_hash\twasm_hash\tnote\n",
    );
    for (name, measured) in results {
        for m in measured {
            let mut note = String::new();
            let (identical, psnr, ssim) = match &m.quality {
                Ok(q) => (
                    q.identical.to_string(),
                    format!("{:.3}", q.psnr),
                    format!("{:.5}", q.ssim),
                ),
                Err(e) => {
                    note.push_str(e);
                    (String::new(), String::new(), String::new())
                }
            };
            let s2 = m
                .ssimulacra2
                .as_ref()
                .map_or(String::new(), |s| format!("{s:.3}"));
            let probed = |p: &Option<Result<Probed, String>>, note: &mut String| match p {
                Some(Ok(p)) => (
                    p.median_ns.to_string(),
                    format!("{:016x}", p.hash),
                    p.peak_bytes.to_string(),
                ),
                Some(Err(e)) => {
                    note.push_str(e);
                    (String::new(), String::new(), String::new())
                }
                None => (String::new(), String::new(), String::new()),
            };
            let (native_ns, native_hash, peak) = probed(&m.native, &mut note);
            let (wasm_ns, wasm_hash, _) = probed(&m.wasm, &mut note);
            let _ = writeln!(
                text,
                "{name}\t{}\t{}\t{}\t{}\t{}\t{:.1}\t{identical}\t{psnr}\t{ssim}\t{s2}\t{native_ns}\t{wasm_ns}\t{peak}\t{native_hash}\t{wasm_hash}\t{}",
                m.id,
                m.group,
                m.pixels,
                m.bytes,
                m.gpu_bytes,
                m.encode_ms,
                note.replace(['\t', '\n'], " "),
            );
        }
    }
    text
}
