//! The ways of shipping a picture that `images measure` compares (ticket
//! 2901): each one's encoder, the pictures it fits, and what the GPU holds.
//!
//! The encoders are of three kinds: this process's (the crates the engine
//! decodes with), the encode helper's (`images-encode`, the pure-Rust
//! encoders of this package's `images-encode`), and the reference programs
//! (`cjxl`, `cwebp`, `cjpeg`, `avifenc` and `ktx`, from MSYS2 on Windows:
//! `pacman -S mingw-w64-x86_64-{libjxl,libwebp,libjpeg-turbo,libavif,ktx-software}`).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::metrics::Picture;
use crate::png_bytes;

/// The candidate every other is measured against: the PNG, optimized by
/// oxipng at its strongest.
pub const BASELINE: &str = "png";

/// The encode helper's name in [`Encode::Tool`]: the path of the program
/// `images measure` built is put in.
pub const HELPER: &str = "images-encode";

/// How a candidate writes a picture.
#[derive(Debug, Clone, Copy)]
pub enum Encode {
    /// In this process: the file's bytes.
    Rust(fn(&Picture) -> Result<Vec<u8>, String>),
    /// A program, given these arguments with `{in}` (a PNG of the picture)
    /// and `{out}` (the file to write) put in. A GPU format's program also
    /// writes `{out}.rgba`, the picture its blocks show.
    Tool(&'static str, &'static [&'static str]),
    /// As [`Encode::Tool`], for a format the engine doesn't decode: then the
    /// second program decodes `{out}` to `{out}.png`.
    Decoded(
        &'static str,
        &'static [&'static str],
        &'static str,
        &'static [&'static str],
    ),
}

/// One way of shipping a picture.
#[derive(Debug, Clone, Copy)]
pub struct Candidate {
    /// Its name in the tables and the folder of its files.
    pub name: &'static str,
    /// Its files' extension.
    pub ext: &'static str,
    /// Whether it can't hold transparency.
    pub opaque_only: bool,
    /// The groups it is measured on.
    pub groups: &'static [&'static str],
    /// The bytes a pixel takes on the GPU, in hundredths: 400 for RGBA,
    /// what every format the engine decodes uploads.
    pub gpu_centibytes: u32,
    /// How it writes a picture.
    pub how: Encode,
}

/// Every group.
const ALL: &[&str] = &["pixel", "painted", "portrait", "ui"];
/// The groups where a lossy format is worth measuring.
const LOSSY: &[&str] = &["painted", "portrait"];
/// RGBA, 4 bytes a pixel.
const RGBA: u32 = 400;

impl Candidate {
    /// Whether it is measured on a picture of `group`.
    pub fn fits(&self, group: &str, picture: &Picture) -> bool {
        self.groups.contains(&group) && !(self.opaque_only && picture.has_alpha())
    }

    /// Write `picture` to `file`, running the helper at `helper` where the
    /// candidate names it. Gives the picture the file shows when the
    /// engine can't decode it (a GPU format's blocks, an AVIF), else `None`.
    pub fn encode(
        &self,
        picture: &Picture,
        file: &Path,
        helper: &Path,
    ) -> Result<Option<Picture>, String> {
        let (program, args, decoder) = match self.how {
            Encode::Rust(encode) => {
                fs::write(file, encode(picture)?).map_err(|e| e.to_string())?;
                return Ok(None);
            }
            Encode::Tool(program, args) => (program, args, None),
            Encode::Decoded(program, args, decoder, decoder_args) => {
                (program, args, Some((decoder, decoder_args)))
            }
        };
        let input = file.with_extension("in.png");
        fs::write(&input, png_bytes(picture)?).map_err(|e| e.to_string())?;
        let shown_png = PathBuf::from(format!("{}.png", file.display()));
        let ran = run(program, args, &input, file, &shown_png, helper);
        let _ = fs::remove_file(&input);
        ran?;
        let dump = PathBuf::from(format!("{}.rgba", file.display()));
        if dump.exists() {
            let shown = crate::probe::dumped(file);
            let _ = fs::remove_file(&dump);
            return shown.map(Some);
        }
        if let Some((decoder, decoder_args)) = decoder {
            run(decoder, decoder_args, file, file, &shown_png, helper)?;
            let bytes = fs::read(&shown_png).map_err(|e| e.to_string())?;
            let _ = fs::remove_file(&shown_png);
            return crate::read_picture("decoded", &bytes).map(Some);
        }
        Ok(None)
    }
}

/// Run `program` with `args`, `{in}`, `{out}` and `{png}` put in.
fn run(
    program: &str,
    args: &[&str],
    input: &Path,
    output: &Path,
    png: &Path,
    helper: &Path,
) -> Result<(), String> {
    let program = if program == HELPER {
        helper.to_path_buf()
    } else {
        tool(program)
    };
    let args: Vec<String> = args
        .iter()
        .map(|a| {
            a.replace("{in}", &input.to_string_lossy())
                .replace("{out}", &output.to_string_lossy())
                .replace("{png}", &png.to_string_lossy())
        })
        .collect();
    let out = Command::new(&program)
        .args(&args)
        .output()
        .map_err(|e| format!("{}: {e}", program.display()))?;
    if out.status.success() {
        Ok(())
    } else {
        Err(format!(
            "{}: {}",
            program.display(),
            String::from_utf8_lossy(&out.stderr).trim()
        ))
    }
}

/// Where the program `name` is: MSYS2's copy on Windows when it has one,
/// else whatever the `PATH` finds.
pub fn tool(name: &str) -> PathBuf {
    let msys = PathBuf::from(format!("C:/msys64/mingw64/bin/{name}.exe"));
    if cfg!(windows) && msys.exists() {
        msys
    } else {
        PathBuf::from(name)
    }
}

/// A candidate with RGBA on the GPU.
const fn file(
    name: &'static str,
    ext: &'static str,
    groups: &'static [&'static str],
    how: Encode,
) -> Candidate {
    Candidate {
        name,
        ext,
        opaque_only: false,
        groups,
        gpu_centibytes: RGBA,
        how,
    }
}

/// Every candidate, the baseline first.
pub fn all() -> Vec<Candidate> {
    let mut all = lossless();
    all.extend(lossy());
    all.extend(gpu());
    all
}

/// The lossless candidates, the baseline first.
fn lossless() -> Vec<Candidate> {
    vec![
        file(
            BASELINE,
            "png",
            ALL,
            Encode::Tool(HELPER, &["oxipng", "{in}", "{out}"]),
        ),
        file("png-plain", "png", ALL, Encode::Rust(png_bytes)),
        file("qoi", "qoi", ALL, Encode::Rust(qoi)),
        file(
            "webp-lossless-rust",
            "webp",
            ALL,
            Encode::Rust(webp_lossless),
        ),
        file(
            "webp-lossless",
            "webp",
            ALL,
            Encode::Tool(
                "cwebp",
                &[
                    "-quiet",
                    "-lossless",
                    "-z",
                    "9",
                    "-exact",
                    "{in}",
                    "-o",
                    "{out}",
                ],
            ),
        ),
        file(
            "jxl-lossless",
            "jxl",
            ALL,
            Encode::Tool("cjxl", &["{in}", "{out}", "-d", "0", "-e", "7", "--quiet"]),
        ),
        file(
            "jxl-lossless-e9",
            "jxl",
            ALL,
            Encode::Tool("cjxl", &["{in}", "{out}", "-d", "0", "-e", "9", "--quiet"]),
        ),
        file(
            "jixel-lossless",
            "jxl",
            ALL,
            Encode::Tool(HELPER, &["jixel-lossless", "{in}", "{out}"]),
        ),
        file(
            "zune-jxl-fast",
            "jxl",
            ALL,
            Encode::Tool(HELPER, &["zune-jxl", "{in}", "{out}"]),
        ),
    ]
}

/// The lossy candidates, for paintings and portraits.
fn lossy() -> Vec<Candidate> {
    vec![
        Candidate {
            opaque_only: true,
            ..file(
                "jpeg-q90",
                "jpg",
                LOSSY,
                Encode::Tool(
                    "cjpeg",
                    &["-quality", "90", "-optimize", "-outfile", "{out}", "{in}"],
                ),
            )
        },
        file(
            "webp-q90",
            "webp",
            LOSSY,
            Encode::Tool(
                "cwebp",
                &["-quiet", "-q", "90", "-m", "6", "{in}", "-o", "{out}"],
            ),
        ),
        file(
            "jxl-d1",
            "jxl",
            LOSSY,
            Encode::Tool("cjxl", &["{in}", "{out}", "-d", "1", "-e", "7", "--quiet"]),
        ),
        file(
            "jxl-d2",
            "jxl",
            LOSSY,
            Encode::Tool("cjxl", &["{in}", "{out}", "-d", "2", "-e", "7", "--quiet"]),
        ),
        file(
            "jixel-d1",
            "jxl",
            LOSSY,
            Encode::Tool(HELPER, &["jixel-d1", "{in}", "{out}"]),
        ),
        file(
            "avif-q80",
            "avif",
            LOSSY,
            Encode::Decoded(
                "avifenc",
                &["-q", "80", "-s", "6", "-j", "1", "{in}", "{out}"],
                "avifdec",
                &["{out}", "{png}"],
            ),
        ),
    ]
}

/// The GPU formats: what the GPU holds, and their bytes on disk.
fn gpu() -> Vec<Candidate> {
    vec![
        Candidate {
            gpu_centibytes: 50,
            ..file(
                "bc1",
                "bc1",
                ALL,
                Encode::Tool(HELPER, &["bc1", "{in}", "{out}"]),
            )
        },
        Candidate {
            gpu_centibytes: 100,
            ..file(
                "bc7",
                "bc7",
                ALL,
                Encode::Tool(HELPER, &["bc7", "{in}", "{out}"]),
            )
        },
        Candidate {
            gpu_centibytes: 50,
            ..file(
                "basis-etc1s",
                "ktx2",
                ALL,
                Encode::Decoded(
                    "ktx",
                    &[
                        "create",
                        "--format",
                        "R8G8B8A8_SRGB",
                        "--encode",
                        "basis-lz",
                        "--testrun",
                        "{in}",
                        "{out}",
                    ],
                    "ktx",
                    &["extract", "--transcode", "rgba8", "{out}", "{png}"],
                ),
            )
        },
        Candidate {
            gpu_centibytes: 100,
            ..file(
                "basis-uastc",
                "ktx2",
                ALL,
                Encode::Decoded(
                    "ktx",
                    &[
                        "create",
                        "--format",
                        "R8G8B8A8_SRGB",
                        "--encode",
                        "uastc",
                        "--zstd",
                        "18",
                        "--testrun",
                        "{in}",
                        "{out}",
                    ],
                    "ktx",
                    &["extract", "--transcode", "rgba8", "{out}", "{png}"],
                ),
            )
        },
    ]
}

/// QOI, by the `qoi` crate the engine decodes with.
fn qoi(picture: &Picture) -> Result<Vec<u8>, String> {
    qoi::encode_to_vec(&picture.rgba, picture.width, picture.height).map_err(|e| e.to_string())
}

/// Lossless WebP, by `image-webp`'s encoder (the crate the engine decodes
/// with).
fn webp_lossless(picture: &Picture) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    image_webp::WebPEncoder::new(&mut out)
        .encode(
            &picture.rgba,
            picture.width,
            picture.height,
            image_webp::ColorType::Rgba8,
        )
        .map_err(|e| e.to_string())?;
    Ok(out)
}
