//! The test set of ticket 2901: its table in `test-set.md`, and the
//! pictures made from it in `target/images/set/`.
//!
//! The table is the set's one list and its credits. Each row is a picture:
//!
//! ```text
//! | Id | Group | Picture | Author | Licence | Source | SHA-256 | Made by |
//! ```
//!
//! - **Source**: a file of the `2901/` folder in backticks, or `<url>` of a
//!   file to fetch, followed by the path of a picture inside it in
//!   backticks when it is a zip;
//! - **SHA-256**: the fetched file's, in backticks (`–` for a file of the
//!   repository);
//! - **Made by**: `as is`, or steps separated by commas, done in order: `crop <x> <y> <w>
//!   <h>` or `shrink <n>` (each `n × n` square becomes its average).
//!
//! The files are fetched into `target/images/sources/`, never committed.

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use sha2::{Digest as _, Sha256};

use crate::metrics::Picture;
use crate::{read_picture, write_png};

/// The table's home, from the repository's root.
pub const TABLE: &str = "test-set.md";

/// Where the set's pictures are made, from the repository's root.
pub const SET_DIR: &str = "target/images/set";

/// Where fetched files are kept, by their SHA-256.
const SOURCES_DIR: &str = "target/images/sources";

/// The four kinds of picture the set holds.
pub const GROUPS: [&str; 4] = ["pixel", "painted", "portrait", "ui"];

/// One row of the table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    /// Its id: the file name of its picture, without `.png`.
    pub id: String,
    /// One of [`GROUPS`].
    pub group: String,
    /// Where its file comes from.
    pub source: Source,
    /// The fetched file's SHA-256, in lowercase hex.
    pub sha256: Option<String>,
    /// The steps from the file to the picture.
    pub steps: Vec<Step>,
}

/// Where a row's file comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Source {
    /// A file of this repository.
    Repo(String),
    /// A file to fetch, and the picture's path inside it when it is a zip.
    Url(String, Option<String>),
}

/// One step from a file to its picture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// Keep the rectangle `x, y, w, h`.
    Crop(u32, u32, u32, u32),
    /// Each `n × n` square becomes one pixel, its average.
    Shrink(u32),
}

/// The rows of the table in `text`, or every problem with it.
pub fn parse(text: &str) -> Result<Vec<Row>, Vec<String>> {
    let mut rows = Vec::new();
    let mut errors = Vec::new();
    let mut in_table = false;
    for (n, line) in text.lines().enumerate() {
        let line = line.trim();
        if !line.starts_with('|') {
            in_table = false;
            continue;
        }
        let cells: Vec<&str> = line.trim_matches('|').split('|').map(str::trim).collect();
        if cells.first() == Some(&"Id") && cells.get(1) == Some(&"Group") {
            in_table = true;
            continue;
        }
        if !in_table || cells.iter().all(|c| c.chars().all(|ch| "-: ".contains(ch))) {
            continue;
        }
        match row(&cells) {
            Ok(row) => rows.push(row),
            Err(e) => errors.push(format!("{TABLE}:{}: {e}", n + 1)),
        }
    }
    if rows.is_empty() && errors.is_empty() {
        errors.push(format!("{TABLE}: no table headed `| Id | Group |`"));
    }
    if errors.is_empty() {
        Ok(rows)
    } else {
        Err(errors)
    }
}

/// The text between the first pair of backticks in `cell`.
fn ticked(cell: &str) -> Option<&str> {
    let start = cell.find('`')? + 1;
    let len = cell[start..].find('`')?;
    Some(&cell[start..start + len])
}

/// One row from its eight cells.
fn row(cells: &[&str]) -> Result<Row, String> {
    let [id, group, _, _, _, source, sha, made] = cells else {
        return Err(format!("{} cells, not 8", cells.len()));
    };
    if !GROUPS.contains(group) {
        return Err(format!("group {group:?} is none of {GROUPS:?}"));
    }
    let source = if let Some(url) = source.strip_prefix('<') {
        let (url, rest) = url.split_once('>').ok_or("a `<url>` without its `>`")?;
        Source::Url(url.to_owned(), ticked(rest).map(str::to_owned))
    } else {
        Source::Repo(
            ticked(source)
                .ok_or("a source neither `<url>` nor `path`")?
                .to_owned(),
        )
    };
    let sha256 = ticked(sha).map(str::to_owned);
    if matches!(source, Source::Url(..)) && sha256.is_none() {
        return Err("a fetched file needs its SHA-256".to_owned());
    }
    Ok(Row {
        id: (*id).to_owned(),
        group: (*group).to_owned(),
        source,
        sha256,
        steps: steps(made)?,
    })
}

/// The steps of a **Made by** cell.
fn steps(cell: &str) -> Result<Vec<Step>, String> {
    if cell == "as is" {
        return Ok(Vec::new());
    }
    cell.split(',')
        .map(|step| {
            let words: Vec<&str> = step.split_whitespace().collect();
            let numbers: Result<Vec<u32>, _> = words.iter().skip(1).map(|w| w.parse()).collect();
            let numbers = numbers.map_err(|_| format!("{step:?}: not whole numbers"))?;
            match (words.first(), numbers.as_slice()) {
                (Some(&"crop"), &[x, y, w, h]) if w > 0 && h > 0 => Ok(Step::Crop(x, y, w, h)),
                (Some(&"shrink"), &[n]) if n > 0 => Ok(Step::Shrink(n)),
                _ => Err(format!("{step:?} is neither `crop x y w h` nor `shrink n`")),
            }
        })
        .collect()
}

/// `picture` after `steps`, or why a step doesn't fit it.
pub fn apply(mut picture: Picture, steps: &[Step]) -> Result<Picture, String> {
    for step in steps {
        picture = match *step {
            Step::Crop(x, y, w, h) => crop(&picture, x, y, w, h)?,
            Step::Shrink(n) => shrink(&picture, n)?,
        };
    }
    Ok(picture)
}

/// The rectangle `x, y, w, h` of `picture`.
fn crop(picture: &Picture, x: u32, y: u32, w: u32, h: u32) -> Result<Picture, String> {
    if x + w > picture.width || y + h > picture.height {
        return Err(format!(
            "crop {x} {y} {w} {h} is outside {} × {}",
            picture.width, picture.height
        ));
    }
    let mut rgba = Vec::with_capacity((w * h * 4) as usize);
    for row in y..y + h {
        let start = ((row * picture.width + x) * 4) as usize;
        rgba.extend_from_slice(&picture.rgba[start..start + (w * 4) as usize]);
    }
    Picture::new(w, h, rgba)
}

/// Each `n × n` square of `picture` as its average, rounded, colours
/// weighted by alpha; the edges past the last whole square are dropped.
fn shrink(picture: &Picture, n: u32) -> Result<Picture, String> {
    let (width, height) = (picture.width / n, picture.height / n);
    let mut rgba = Vec::with_capacity((width * height * 4) as usize);
    for row in 0..height {
        for column in 0..width {
            // Each colour times its alpha, then the alphas.
            let mut sum = [0_u64; 4];
            for dy in 0..n {
                for dx in 0..n {
                    let at = (((row * n + dy) * picture.width + column * n + dx) * 4) as usize;
                    let alpha = u64::from(picture.rgba[at + 3]);
                    for (total, &channel) in sum.iter_mut().zip(&picture.rgba[at..at + 3]) {
                        *total += u64::from(channel) * alpha;
                    }
                    sum[3] += alpha;
                }
            }
            let count = u64::from(n * n);
            for total in &sum[..3] {
                let colour = (total + sum[3] / 2).checked_div(sum[3]).unwrap_or(0);
                rgba.push(u8::try_from(colour).unwrap_or(u8::MAX));
            }
            rgba.push(u8::try_from((sum[3] + count / 2) / count).unwrap_or(u8::MAX));
        }
    }
    Picture::new(width, height, rgba)
}

/// The SHA-256 of `bytes`, in lowercase hex.
pub fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .fold(String::new(), |mut hex, b| {
            let _ = write!(hex, "{b:02x}");
            hex
        })
}

/// Make every picture of the table in [`SET_DIR`], fetching what isn't in
/// [`SOURCES_DIR`] yet when `fetch` (with `curl`). Returns the errors.
pub fn make(root: &Path, fetch: bool) -> Vec<String> {
    let text = match fs::read_to_string(root.join(TABLE)) {
        Ok(text) => text,
        Err(e) => return vec![format!("{TABLE}: {e}")],
    };
    let rows = match parse(&text) {
        Ok(rows) => rows,
        Err(errors) => return errors,
    };
    let out = root.join(SET_DIR);
    if let Err(e) = fs::create_dir_all(&out) {
        return vec![format!("{}: {e}", out.display())];
    }
    let mut errors = Vec::new();
    for row in &rows {
        let made = file_of(root, row, fetch)
            .and_then(|(name, bytes)| read_picture(&name, &bytes))
            .and_then(|picture| apply(picture, &row.steps))
            .and_then(|picture| write_png(&out.join(format!("{}.png", row.id)), &picture));
        if let Err(e) = made {
            errors.push(format!("{}: {e}", row.id));
        }
    }
    errors
}

/// The bytes of `row`'s picture file, and its name.
fn file_of(root: &Path, row: &Row, fetch: bool) -> Result<(String, Vec<u8>), String> {
    let (url, inner) = match &row.source {
        Source::Repo(path) => {
            let bytes = fs::read(root.join(path)).map_err(|e| format!("{path}: {e}"))?;
            return Ok((path.clone(), bytes));
        }
        Source::Url(url, inner) => (url, inner),
    };
    let want = row.sha256.as_deref().unwrap_or_default();
    let kept = root.join(SOURCES_DIR).join(want);
    if !kept.exists() {
        if !fetch {
            return Err(format!("{url} isn't fetched: run with --fetch"));
        }
        download(url, &kept)?;
    }
    let bytes = fs::read(&kept).map_err(|e| format!("{}: {e}", kept.display()))?;
    let got = sha256(&bytes);
    if got != want {
        return Err(format!(
            "{url}: its SHA-256 is {got}, the table says {want}"
        ));
    }
    match inner {
        None => Ok((url.clone(), bytes)),
        Some(inner) => Ok((inner.clone(), unzip(&kept, inner)?)),
    }
}

/// Fetch `url` into `to` with `curl`.
fn download(url: &str, to: &PathBuf) -> Result<(), String> {
    if let Some(dir) = to.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    let status = Command::new("curl")
        .args([
            "--fail",
            "--silent",
            "--show-error",
            "--location",
            "--output",
        ])
        .arg(to)
        .arg(url)
        .status()
        .map_err(|e| format!("curl: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        let _ = fs::remove_file(to);
        Err(format!("curl {url}: {status}"))
    }
}

/// The file at `inner` in the zip `zip`, read with `tar` (bsdtar reads zips:
/// Windows' own, and libarchive's on Linux and macOS) or else `unzip`.
fn unzip(zip: &Path, inner: &str) -> Result<Vec<u8>, String> {
    let tars: &[&str] = if cfg!(windows) {
        &["C:/Windows/System32/tar.exe", "bsdtar"]
    } else {
        &["bsdtar", "tar"]
    };
    for tar in tars {
        let output = Command::new(tar).arg("-xOf").arg(zip).arg(inner).output();
        if let Ok(output) = output
            && output.status.success()
            && !output.stdout.is_empty()
        {
            return Ok(output.stdout);
        }
    }
    let output = Command::new("unzip")
        .arg("-p")
        .arg(zip)
        .arg(inner)
        .output()
        .map_err(|e| format!("unzip: {e}"))?;
    if output.status.success() && !output.stdout.is_empty() {
        Ok(output.stdout)
    } else {
        Err(format!("{inner} isn't in {}", zip.display()))
    }
}
