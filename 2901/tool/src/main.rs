//! `images …`: Shuyi Engine ticket 2901's measurements of ways to ship a
//! game's pictures. The report is `../report.md`; its test set is the
//! table in `../test-set.md` ([`set`]). Every path is from the `2901/`
//! folder, this package's parent, wherever it runs from.
//!
//! - `images set [--fetch]` makes the set's pictures in `target/images/set/`.
//! - `images measure [--runs <n>] [--no-wasm]` writes each picture in each
//!   candidate format ([`candidates`]) to `target/images/out/<candidate>/`,
//!   decodes every file with the engine's own decoders (the probe, this
//!   package's `images-probe`, built natively and for wasm32-wasip1 and run
//!   under wasmtime), and prints the tables: bytes against the
//!   optimized PNG, decode times, quality, and whether x64 and wasm32
//!   decoded the same pixels.
//! - `images score <name> <dir>` scores pictures made outside (a learned
//!   codec, an upscaler): `<dir>/<id>.png` against the set's `<id>.png`,
//!   with the bytes of `<dir>/<id>.*`'s other file as its size.

mod candidates;
mod metrics;
mod probe;
mod set;
mod tables;

#[cfg(test)]
mod tests;

use std::fs;
use std::io::Cursor;
use std::path::Path;
use std::process::ExitCode;

use metrics::Picture;

/// Where the measurements write, from the repository's root.
pub const OUT_DIR: &str = "target/images/out";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let package = Path::new(env!("CARGO_MANIFEST_DIR"));
    let root = package.parent().unwrap_or(package);
    let errors = run(root, &args);
    for error in &errors {
        eprintln!("error: {error}");
    }
    if errors.is_empty() {
        eprintln!("images: ok");
        ExitCode::SUCCESS
    } else {
        eprintln!("images: {} error(s)", errors.len());
        ExitCode::FAILURE
    }
}

/// Run `images <args>` from the `2901/` folder `root`: the errors, empty
/// when it worked.
pub fn run(root: &Path, args: &[String]) -> Vec<String> {
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        ["set"] => set::make(root, false),
        ["set", "--fetch"] => set::make(root, true),
        ["measure", rest @ ..] => match measure_options(rest) {
            Ok((runs, wasm)) => tables::measure(root, runs, wasm),
            Err(e) => vec![e],
        },
        ["score", name, dir] => tables::score(root, name, Path::new(dir)),
        _ => vec![
            "usage: images (set [--fetch] | measure [--runs <n>] [--no-wasm] | score <name> <dir>)"
                .to_owned(),
        ],
    }
}

/// `measure`'s options: how many decodes are timed, and whether wasm32 is.
fn measure_options(args: &[&str]) -> Result<(usize, bool), String> {
    let (mut runs, mut wasm) = (9, true);
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        match *arg {
            "--no-wasm" => wasm = false,
            "--runs" => {
                runs = args
                    .next()
                    .and_then(|n| n.parse().ok())
                    .filter(|&n| n > 0)
                    .ok_or("--runs takes a count")?;
            }
            other => return Err(format!("measure: unknown option {other}")),
        }
    }
    Ok((runs, wasm))
}

/// The pixels of a PNG or JPEG file named `name`.
pub fn read_picture(name: &str, bytes: &[u8]) -> Result<Picture, String> {
    if bytes.starts_with(&[0x89, b'P', b'N', b'G']) {
        read_png(bytes)
    } else if bytes.starts_with(&[0xff, 0xd8, 0xff]) {
        read_jpeg(bytes)
    } else {
        Err(format!("{name}: neither a PNG nor a JPEG"))
    }
}

/// The pixels of a PNG of any kind, as RGBA.
fn read_png(bytes: &[u8]) -> Result<Picture, String> {
    let mut decoder = png::Decoder::new(Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().map_err(|e| e.to_string())?;
    let size = reader.output_buffer_size().ok_or("the PNG is too large")?;
    let mut buf = vec![0; size];
    let info = reader.next_frame(&mut buf).map_err(|e| e.to_string())?;
    buf.truncate(info.buffer_size());
    let rgba = match info.color_type {
        png::ColorType::Rgba => buf,
        png::ColorType::Rgb => buf
            .as_chunks::<3>()
            .0
            .iter()
            .flat_map(|&[r, g, b]| [r, g, b, 255])
            .collect(),
        png::ColorType::GrayscaleAlpha => buf
            .as_chunks::<2>()
            .0
            .iter()
            .flat_map(|&[v, a]| [v, v, v, a])
            .collect(),
        png::ColorType::Grayscale => buf.iter().flat_map(|&v| [v, v, v, 255]).collect(),
        png::ColorType::Indexed => return Err("a palette PNG the decoder didn't expand".to_owned()),
    };
    Picture::new(info.width, info.height, rgba)
}

/// The pixels of a JPEG, as RGBA.
fn read_jpeg(bytes: &[u8]) -> Result<Picture, String> {
    use zune_jpeg::JpegDecoder;
    use zune_jpeg::zune_core::bytestream::ZCursor;
    use zune_jpeg::zune_core::colorspace::ColorSpace;
    use zune_jpeg::zune_core::options::DecoderOptions;
    let options = DecoderOptions::new_safe()
        .set_max_width(1 << 15)
        .set_max_height(1 << 15)
        .jpeg_set_out_colorspace(ColorSpace::RGBA);
    let mut decoder = JpegDecoder::new_with_options(ZCursor::new(bytes), options);
    let rgba = decoder.decode().map_err(|e| e.to_string())?;
    let (w, h) = decoder.dimensions().ok_or("no frame header")?;
    let side = |s: usize| u32::try_from(s).map_err(|_| "too wide".to_owned());
    Picture::new(side(w)?, side(h)?, rgba)
}

/// `picture` as a PNG's bytes, compressed as well as the `png` crate can.
pub fn png_bytes(picture: &Picture) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, picture.width, picture.height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::High);
    encoder.set_filter(png::Filter::Adaptive);
    let mut writer = encoder.write_header().map_err(|e| e.to_string())?;
    writer
        .write_image_data(&picture.rgba)
        .map_err(|e| e.to_string())?;
    writer.finish().map_err(|e| e.to_string())?;
    Ok(out)
}

/// Write `picture` as a PNG at `path`.
pub fn write_png(path: &Path, picture: &Picture) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    fs::write(path, png_bytes(picture)?).map_err(|e| format!("{}: {e}", path.display()))
}
