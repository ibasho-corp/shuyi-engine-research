//! The decode probe (this package's `images-probe`): built natively and for
//! wasm32-wasip1, run on the files `measure` wrote, its lines read back.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::metrics::Picture;

/// This package's manifest, which builds the probe and the helper.
const MANIFEST: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml");
/// Its build folder, from the repository's root.
const TARGET_DIR: &str = "target/images/probe";
/// The WASI target it builds for, to time the web build's decoders.
const WASM_TARGET: &str = "wasm32-wasip1";

/// What the probe said of one file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Probed {
    /// The fastest decode, in nanoseconds.
    pub fastest_ns: u128,
    /// The median decode, in nanoseconds.
    pub median_ns: u128,
    /// FNV-1a 64 of the decoded size and pixels.
    pub hash: u64,
    /// The most heap one decode had live at once, its pixels included.
    pub peak_bytes: u64,
}

/// Build the probe for `wasm` or natively, and give its program's path.
pub fn build(root: &Path, wasm: bool) -> Result<PathBuf, String> {
    let mut cargo = Command::new("cargo");
    cargo
        .current_dir(root)
        .args([
            "build",
            "--quiet",
            "--release",
            "--bin",
            "images-probe",
            "--manifest-path",
            MANIFEST,
        ])
        .args(["--target-dir", TARGET_DIR]);
    if wasm {
        cargo.args(["--target", WASM_TARGET]);
    }
    let status = cargo.status().map_err(|e| format!("cargo: {e}"))?;
    if !status.success() {
        return Err(format!("building the probe failed: {status}"));
    }
    let program = if wasm {
        format!("{TARGET_DIR}/{WASM_TARGET}/release/images-probe.wasm")
    } else {
        format!(
            "{TARGET_DIR}/release/images-probe{}",
            std::env::consts::EXE_SUFFIX
        )
    };
    Ok(root.join(program))
}

/// Build the encode helper (`images-encode`, this package's `encode`
/// feature), natively, and give its program's path.
pub fn build_helper(root: &Path) -> Result<PathBuf, String> {
    let status = Command::new("cargo")
        .current_dir(root)
        .args(["build", "--quiet", "--release", "--manifest-path", MANIFEST])
        .args([
            "--target-dir",
            TARGET_DIR,
            "--features",
            "encode",
            "--bin",
            "images-encode",
        ])
        .status()
        .map_err(|e| format!("cargo: {e}"))?;
    if !status.success() {
        return Err(format!("building the encode helper failed: {status}"));
    }
    let program = format!(
        "{TARGET_DIR}/release/images-encode{}",
        std::env::consts::EXE_SUFFIX
    );
    Ok(root.join(program))
}

/// Run the probe at `program` on `files` (`runs` decodes each), under
/// wasmtime when it is wasm (the files then under `root`), dumping each
/// decoded picture when `dump`. Gives each file's answer by its path, or
/// the error it printed for it.
pub fn run(
    root: &Path,
    program: &Path,
    files: &[PathBuf],
    runs: usize,
    dump: bool,
) -> Result<BTreeMap<PathBuf, Result<Probed, String>>, String> {
    let wasm = program.extension().is_some_and(|e| e == "wasm");
    // wasmtime sees `root` as `/r`; the probe prints the paths it was given.
    let shown = |file: &Path| -> String {
        if wasm {
            let inside = file.strip_prefix(root).unwrap_or(file);
            format!("/r/{}", inside.to_string_lossy().replace('\\', "/"))
        } else {
            file.to_string_lossy().into_owned()
        }
    };
    let mut answers = BTreeMap::new();
    // A few hundred paths a call keeps under Windows' command-line limit.
    for chunk in files.chunks(200) {
        let mut command = if wasm {
            let mut c = Command::new("wasmtime");
            c.arg("run")
                .arg(format!("--dir={}::/r", root.display()))
                .arg(program);
            c
        } else {
            Command::new(program)
        };
        command.arg(runs.to_string());
        if dump {
            command.arg("--dump");
        }
        command.args(chunk.iter().map(|f| shown(f)));
        let output = command
            .output()
            .map_err(|e| format!("{}: {e}", program.display()))?;
        if !output.status.success() {
            return Err(format!(
                "{}: {}\n{}",
                program.display(),
                output.status,
                String::from_utf8_lossy(&output.stderr)
            ));
        }
        let text = String::from_utf8_lossy(&output.stdout);
        for (file, line) in chunk.iter().zip(text.lines()) {
            answers.insert(file.clone(), parse(line));
        }
    }
    Ok(answers)
}

/// One line of the probe's output.
pub(super) fn parse(line: &str) -> Result<Probed, String> {
    let fields: Vec<&str> = line.split('\t').collect();
    match fields.as_slice() {
        [_, "error", why] => Err((*why).to_owned()),
        [_, _, _, fastest, median, hash, peak] => Ok(Probed {
            peak_bytes: peak.parse().map_err(|_| format!("bad peak in {line:?}"))?,
            fastest_ns: fastest
                .parse()
                .map_err(|_| format!("bad time in {line:?}"))?,
            median_ns: median
                .parse()
                .map_err(|_| format!("bad time in {line:?}"))?,
            hash: u64::from_str_radix(hash, 16).map_err(|_| format!("bad hash in {line:?}"))?,
        }),
        _ => Err(format!("the probe printed {line:?}")),
    }
}

/// The picture the probe dumped beside `file` (`<file>.rgba`).
pub fn dumped(file: &Path) -> Result<Picture, String> {
    let mut path = file.as_os_str().to_owned();
    path.push(".rgba");
    let bytes = std::fs::read(&path).map_err(|e| format!("{}: {e}", file.display()))?;
    let side = |at: usize| -> Result<u32, String> {
        let four = bytes
            .get(at..at + 4)
            .ok_or("a dump shorter than its header")?;
        Ok(u32::from_le_bytes([four[0], four[1], four[2], four[3]]))
    };
    Picture::new(
        side(0)?,
        side(4)?,
        bytes.get(8..).unwrap_or_default().to_vec(),
    )
}
