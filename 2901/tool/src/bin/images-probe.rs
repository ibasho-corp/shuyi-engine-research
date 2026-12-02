//! Ticket 2901's decode probe, never shipped: `images-probe <runs> [--dump] <file>...`.
//!
//! Each file is decoded `<runs>` times by the engine's own picture formats
//! (`Formats::standard()` with the PNG, JPEG, WebP, QOI and JPEG XL
//! features), as a game's would be. One line per file on stdout:
//!
//! ```text
//! <file>\t<width>\t<height>\t<fastest ns>\t<median ns>\t<pixels' hash>\t<peak heap bytes>
//! ```
//!
//! or `<file>\terror\t<why>`.
//!
//! - **The hash** is FNV-1a 64 over the width, the height and the RGBA
//!   bytes, so two builds (x64, wasm32) that print the same hash decoded
//!   the same pixels.
//! - **The peak** is the most heap one more decode had live at once,
//!   beyond what was live before it, in bytes asked for
//!   (`shuyi-alloc-count`, ADR-0046 §9), the decoded pixels included.
//! - **`--dump`** also writes each decoded picture beside its file as
//!   `<file>.rgba`: its width and height (`u32`, little-endian), then its
//!   RGBA bytes.
//!
//! `images measure` builds it natively and for
//! `wasm32-wasip1`, and runs the second under wasmtime.

use std::process::ExitCode;
use std::time::Instant;

use shuyi_alloc_count::CountingAlloc;
use shuyi_assets::format::{AssetPath, DecodeCx, Formats};
use shuyi_assets::image::Image;

/// The heap counter, the same on every target.
#[global_allocator]
static HEAP: CountingAlloc<std::alloc::System> = CountingAlloc::new(std::alloc::System);

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some((runs, mut files)) = args.split_first() else {
        eprintln!("usage: images-probe <runs> [--dump] <file>...");
        return ExitCode::FAILURE;
    };
    let Ok(runs) = runs.parse::<usize>() else {
        eprintln!("images-probe: <runs> is a count, not {runs:?}");
        return ExitCode::FAILURE;
    };
    let dump = files.first().is_some_and(|f| f == "--dump");
    if dump {
        files = &files[1..];
    }
    let formats = Formats::standard();
    for file in files {
        let line = match probe(&formats, file, runs.max(1), dump) {
            Ok(line) => line,
            Err(why) => format!("{file}\terror\t{why}"),
        };
        println!("{line}");
    }
    ExitCode::SUCCESS
}

/// `file`'s picture, decoded by `formats`.
fn decode(formats: &Formats, file: &str, bytes: &[u8]) -> Result<Image, String> {
    formats
        .decode(&AssetPath::new(file), bytes, &DecodeCx::new())
        .map_err(|errors| {
            let messages: Vec<String> = errors.into_iter().map(|e| e.message).collect();
            messages.join("; ")
        })
}

/// `file` decoded `runs` times, then once more counted: its line of
/// output, or why it can't be.
fn probe(formats: &Formats, file: &str, runs: usize, dump: bool) -> Result<String, String> {
    let bytes = std::fs::read(file).map_err(|e| e.to_string())?;
    let mut times = Vec::with_capacity(runs);
    for _ in 0..runs {
        let start = Instant::now();
        let decoded = decode(formats, file, &bytes)?;
        times.push(start.elapsed().as_nanos());
        drop(decoded);
    }
    let before = HEAP.live_bytes();
    HEAP.reset_peak();
    let image = decode(formats, file, &bytes)?;
    let peak = HEAP.peak_bytes().saturating_sub(before);
    if dump {
        let mut raw = Vec::with_capacity(8 + image.rgba.len());
        raw.extend_from_slice(&image.width.to_le_bytes());
        raw.extend_from_slice(&image.height.to_le_bytes());
        raw.extend_from_slice(&image.rgba);
        std::fs::write(format!("{file}.rgba"), raw).map_err(|e| e.to_string())?;
    }
    times.sort_unstable();
    Ok(format!(
        "{file}\t{}\t{}\t{}\t{}\t{:016x}\t{peak}",
        image.width,
        image.height,
        times[0],
        times[times.len() / 2],
        hash(&image)
    ))
}

/// FNV-1a 64 over `image`'s width, height and RGBA bytes.
fn hash(image: &Image) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    let size = [image.width.to_le_bytes(), image.height.to_le_bytes()];
    for byte in size.iter().flatten().chain(&image.rgba) {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    hash
}
