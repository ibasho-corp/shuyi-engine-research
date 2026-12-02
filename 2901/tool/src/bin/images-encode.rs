//! Ticket 2901's encode helper, never shipped: the pure-Rust encoders and
//! the perceptual score that `images measure` runs, kept out of
//! the engine's workspace.
//!
//! - `images-encode <encoder> <in.png> <out>`: write `<in.png>` in one
//!   encoder's format. The GPU formats (`bc1`, `bc7`) write the blocks the
//!   GPU would hold, and beside them `<out>.rgba` (`u32` width and height,
//!   little-endian, then RGBA), the picture those blocks show.
//! - `images-encode ssimulacra2 <list>`: for each line `<source>\t<decoded>`
//!   of `<list>` (each a PNG or such an `.rgba`), print the SSIMULACRA 2
//!   score of the decoded picture, or `-` with why. Both are laid over mid
//!   grey first, since the score has no alpha.

use std::process::ExitCode;

/// A picture's size and RGBA bytes.
struct Pixels {
    width: u32,
    height: u32,
    rgba: Vec<u8>,
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.as_slice() {
        [what, list] if what == "ssimulacra2" => scores(list),
        [encoder, input, output] => encode(encoder, input, output),
        _ => Err("usage: images-encode (<encoder> <in.png> <out> | ssimulacra2 <list>)".to_owned()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("images-encode: {why}");
            ExitCode::FAILURE
        }
    }
}

/// Write `input` as `encoder` gives it to `output`.
fn encode(encoder: &str, input: &str, output: &str) -> Result<(), String> {
    let png = std::fs::read(input).map_err(|e| format!("{input}: {e}"))?;
    let picture = read(&png)?;
    let bytes = match encoder {
        "oxipng" => oxipng::optimize_from_memory(&png, &oxipng::Options::max_compression())
            .map_err(|e| e.to_string())?,
        "jixel-lossless" => jixel(&picture, &jixel_config().with_lossless(true))?,
        "jixel-lossless-slow" => jixel(
            &picture,
            &jixel_config()
                .with_lossless(true)
                .with_speed(jixel::Speed::Slow),
        )?,
        "jixel-d1" => jixel(&picture, &jixel_config().with_distance(1.0))?,
        "jixel-d1-slow" => jixel(
            &picture,
            &jixel_config()
                .with_distance(1.0)
                .with_speed(jixel::Speed::Slow),
        )?,
        "zune-jxl" => zune_jxl(&picture)?,
        "bc1" | "bc7" => {
            let (blocks, shown) = blocks(&picture, encoder == "bc7");
            write_rgba(&format!("{output}.rgba"), &shown)?;
            blocks
        }
        other => return Err(format!("no encoder {other}")),
    };
    std::fs::write(output, bytes).map_err(|e| format!("{output}: {e}"))
}

/// The jixel settings every row shares: one thread, so its output is the
/// same on every run, and only the syntax the engine's jxl-oxide 0.12.6
/// decodes.
fn jixel_config() -> jixel::EncodeConfig {
    jixel::EncodeConfig::default()
        .with_num_threads(1)
        .with_function_fields_portable(true)
}

/// `picture` as a JPEG XL by jixel with `config`.
fn jixel(picture: &Pixels, config: &jixel::EncodeConfig) -> Result<Vec<u8>, String> {
    jixel::encode_image_with_alpha(
        &picture.rgba,
        picture.width as usize,
        picture.height as usize,
        config,
    )
    .map_err(|e| format!("{e:?}"))
}

/// `picture` as a JPEG XL by zune-jpegxl's fast lossless encoder.
fn zune_jxl(picture: &Pixels) -> Result<Vec<u8>, String> {
    use zune_core::bit_depth::BitDepth;
    use zune_core::colorspace::ColorSpace;
    use zune_core::options::EncoderOptions;
    let options = EncoderOptions::new(
        picture.width as usize,
        picture.height as usize,
        ColorSpace::RGBA,
        BitDepth::Eight,
    );
    let mut out = Vec::new();
    zune_jpegxl::JxlSimpleEncoder::new(&picture.rgba, options)
        .encode(&mut out)
        .map_err(|e| format!("{e:?}"))?;
    Ok(out)
}

/// `picture` as BC1 or BC7 blocks (its edges repeated out to a multiple of
/// four), and the picture they show, cut back to its size.
fn blocks(picture: &Pixels, bc7: bool) -> (Vec<u8>, Pixels) {
    use block_compression::{BC7Settings, CompressionVariant};
    let (w, h) = (
        picture.width.div_ceil(4) * 4,
        picture.height.div_ceil(4) * 4,
    );
    let mut padded = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            let (sx, sy) = (x.min(picture.width - 1), y.min(picture.height - 1));
            let i = ((sy * picture.width + sx) * 4) as usize;
            padded.extend_from_slice(&picture.rgba[i..i + 4]);
        }
    }
    let alpha = picture.rgba.as_chunks::<4>().0.iter().any(|p| p[3] != 255);
    let variant = match (bc7, alpha) {
        (false, _) => CompressionVariant::BC1,
        (true, false) => CompressionVariant::BC7(BC7Settings::opaque_slow()),
        (true, true) => CompressionVariant::BC7(BC7Settings::alpha_slow()),
    };
    let mut blocks = vec![0; variant.blocks_byte_size(w, h)];
    block_compression::encode::compress_rgba8(variant, &padded, &mut blocks, w, h, w * 4);
    let mut shown = vec![0; (w * h * 4) as usize];
    block_compression::decode::decompress_blocks_as_rgba8(variant, w, h, &blocks, &mut shown);
    let mut rgba = Vec::with_capacity(picture.rgba.len());
    for y in 0..picture.height {
        let start = (y * w * 4) as usize;
        rgba.extend_from_slice(&shown[start..start + (picture.width * 4) as usize]);
    }
    let shown = Pixels {
        width: picture.width,
        height: picture.height,
        rgba,
    };
    (blocks, shown)
}

/// The pixels of a PNG, or of an `.rgba` dump.
fn read(bytes: &[u8]) -> Result<Pixels, String> {
    if !bytes.starts_with(&[0x89, b'P', b'N', b'G']) {
        let side = |at: usize| -> Result<u32, String> {
            let four = bytes
                .get(at..at + 4)
                .ok_or("a dump shorter than its header")?;
            Ok(u32::from_le_bytes([four[0], four[1], four[2], four[3]]))
        };
        return Ok(Pixels {
            width: side(0)?,
            height: side(4)?,
            rgba: bytes.get(8..).unwrap_or_default().to_vec(),
        });
    }
    let mut decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().map_err(|e| e.to_string())?;
    let size = reader.output_buffer_size().ok_or("too large")?;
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
        png::ColorType::Indexed => return Err("an unexpanded palette".to_owned()),
    };
    Ok(Pixels {
        width: info.width,
        height: info.height,
        rgba,
    })
}

/// Write `picture` as an `.rgba` dump.
fn write_rgba(path: &str, picture: &Pixels) -> Result<(), String> {
    let mut raw = Vec::with_capacity(8 + picture.rgba.len());
    raw.extend_from_slice(&picture.width.to_le_bytes());
    raw.extend_from_slice(&picture.height.to_le_bytes());
    raw.extend_from_slice(&picture.rgba);
    std::fs::write(path, raw).map_err(|e| format!("{path}: {e}"))
}

/// Print the SSIMULACRA 2 score of each pair the list names.
fn scores(list: &str) -> Result<(), String> {
    let text = std::fs::read_to_string(list).map_err(|e| format!("{list}: {e}"))?;
    for line in text.lines().filter(|l| !l.is_empty()) {
        let score = line
            .split_once('\t')
            .ok_or_else(|| format!("{line:?} is not two paths"))
            .and_then(|(a, b)| ssimulacra2(a, b));
        match score {
            Ok(score) => println!("{score:.3}"),
            Err(why) => println!("-\t{why}"),
        }
    }
    Ok(())
}

/// The SSIMULACRA 2 score of the picture at `decoded` against `source`.
fn ssimulacra2(source: &str, decoded: &str) -> Result<f64, String> {
    let load = |path: &str| -> Result<ssimulacra2::Rgb, String> {
        let picture = read(&std::fs::read(path).map_err(|e| format!("{path}: {e}"))?)?;
        let grey = picture
            .rgba
            .as_chunks::<4>()
            .0
            .iter()
            .map(|p| {
                let a = f32::from(p[3]) / 255.0;
                let over = |c: u8| (f32::from(c) * a + 128.0 * (1.0 - a)) / 255.0;
                [over(p[0]), over(p[1]), over(p[2])]
            })
            .collect();
        ssimulacra2::Rgb::new(
            grey,
            picture.width as usize,
            picture.height as usize,
            ssimulacra2::TransferCharacteristic::SRGB,
            ssimulacra2::ColorPrimaries::BT709,
        )
        .map_err(|e| format!("{e:?}"))
    };
    ssimulacra2::compute_frame_ssimulacra2(load(source)?, load(decoded)?)
        .map_err(|e| format!("{e:?}"))
}
