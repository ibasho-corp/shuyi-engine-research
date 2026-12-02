//! How far a decoded picture is from its source (ticket 2901): whether it
//! is identical, its PSNR and its SSIM.
//!
//! A pixel with no alpha shows nothing, so its colour is not compared:
//! every measure here works on colours multiplied by their alpha, and the
//! alpha itself. Floats are fine here: this is a tool, not a simulation.

/// A picture's RGBA pixels, row by row from the top left.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Picture {
    /// Its width in pixels.
    pub width: u32,
    /// Its height in pixels.
    pub height: u32,
    /// Four bytes a pixel: red, green, blue, alpha.
    pub rgba: Vec<u8>,
}

impl Picture {
    /// A picture of `width × height` pixels from its RGBA bytes, or why
    /// they don't make one.
    pub fn new(width: u32, height: u32, rgba: Vec<u8>) -> Result<Self, String> {
        let pixels = u64::from(width) * u64::from(height);
        if pixels == 0 || rgba.len() as u64 != pixels * 4 {
            return Err(format!(
                "{} bytes are not {width} × {height} RGBA pixels",
                rgba.len()
            ));
        }
        Ok(Self {
            width,
            height,
            rgba,
        })
    }

    /// Its pixels, each as `[r, g, b, a]`.
    fn pixels(&self) -> impl Iterator<Item = [u8; 4]> + '_ {
        self.rgba.as_chunks::<4>().0.iter().copied()
    }

    /// Whether any pixel is not fully opaque.
    pub fn has_alpha(&self) -> bool {
        self.pixels().any(|p| p[3] != 255)
    }
}

/// Each pixel's colour multiplied by its alpha (0 to 255), and its alpha.
fn premultiplied(p: [u8; 4]) -> [f64; 4] {
    let a = f64::from(p[3]) / 255.0;
    [
        f64::from(p[0]) * a,
        f64::from(p[1]) * a,
        f64::from(p[2]) * a,
        f64::from(p[3]),
    ]
}

/// What a decoded picture keeps of its source.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Quality {
    /// Every pixel the same: its alpha, and its colour where it shows.
    pub identical: bool,
    /// The peak signal-to-noise ratio in decibels over the premultiplied
    /// RGBA channels; infinite when identical.
    pub psnr: f64,
    /// The structural similarity of the luma (1 is the same), over 8 × 8
    /// windows a step of 4 apart.
    pub ssim: f64,
}

/// How far `decoded` is from `source`, or why they can't be compared.
pub fn compare(source: &Picture, decoded: &Picture) -> Result<Quality, String> {
    if (source.width, source.height) != (decoded.width, decoded.height) {
        return Err(format!(
            "decoded {} × {}, the source is {} × {}",
            decoded.width, decoded.height, source.width, source.height
        ));
    }
    let identical = source
        .pixels()
        .zip(decoded.pixels())
        .all(|(s, d)| s[3] == d[3] && (s[3] == 0 || s == d));
    Ok(Quality {
        identical,
        psnr: if identical {
            f64::INFINITY
        } else {
            psnr(source, decoded)
        },
        ssim: ssim(&luma(source), &luma(decoded), source.width as usize),
    })
}

/// PSNR over the premultiplied channels of two pictures of one size.
fn psnr(a: &Picture, b: &Picture) -> f64 {
    let mut sum = 0.0;
    let mut count = 0.0;
    for (pa, pb) in a.pixels().zip(b.pixels()) {
        let (pa, pb) = (premultiplied(pa), premultiplied(pb));
        for c in 0..4 {
            sum += (pa[c] - pb[c]).powi(2);
            count += 1.0;
        }
    }
    let mse = sum / count;
    if mse == 0.0 {
        f64::INFINITY
    } else {
        10.0 * (255.0 * 255.0 / mse).log10()
    }
}

/// Each pixel's luma (BT.601) of its premultiplied colour.
fn luma(picture: &Picture) -> Vec<f64> {
    picture
        .pixels()
        .map(|p| {
            let [r, g, b, _] = premultiplied(p);
            0.299 * r + 0.587 * g + 0.114 * b
        })
        .collect()
}

/// The side of SSIM's window.
const WINDOW: usize = 8;
/// The step between two windows.
const STEP: usize = 4;

/// `count` as a float: counts of pixels and bytes stay far below 2^52,
/// where a float stops holding every whole number.
#[allow(clippy::cast_precision_loss)]
pub fn float(count: u64) -> f64 {
    count as f64
}

/// The mean SSIM of two luma planes `width` wide, over [`WINDOW`]-square
/// windows [`STEP`] apart; a plane smaller than a window is one window.
fn ssim(source: &[f64], decoded: &[f64], width: usize) -> f64 {
    let height = source.len() / width;
    let starts = |len: usize| -> Vec<usize> {
        if len <= WINDOW {
            vec![0]
        } else {
            (0..=len - WINDOW).step_by(STEP).collect()
        }
    };
    let (columns, rows) = (starts(width), starts(height));
    let side = (WINDOW.min(width), WINDOW.min(height));
    let mut total = 0.0;
    for &top in &rows {
        for &left in &columns {
            let window = |plane: &[f64]| -> Vec<f64> {
                (top..top + side.1)
                    .flat_map(|y| {
                        plane[y * width + left..y * width + left + side.0]
                            .iter()
                            .copied()
                    })
                    .collect()
            };
            total += window_ssim(&window(source), &window(decoded));
        }
    }
    total / float((columns.len() * rows.len()) as u64)
}

/// SSIM of one window's two sets of luma values.
fn window_ssim(source: &[f64], decoded: &[f64]) -> f64 {
    let (c1, c2) = ((0.01 * 255.0_f64).powi(2), (0.03 * 255.0_f64).powi(2));
    let count = float(source.len() as u64);
    let mean = |values: &[f64]| values.iter().sum::<f64>() / count;
    let (mean_s, mean_d) = (mean(source), mean(decoded));
    let (mut var_s, mut var_d, mut cov) = (0.0, 0.0, 0.0);
    for (s, d) in source.iter().zip(decoded) {
        let (ds, dd) = (s - mean_s, d - mean_d);
        var_s += ds * ds;
        var_d += dd * dd;
        cov += ds * dd;
    }
    let (var_s, var_d, cov) = (var_s / count, var_d / count, cov / count);
    ((2.0 * mean_s * mean_d + c1) * (2.0 * cov + c2))
        / ((mean_s * mean_s + mean_d * mean_d + c1) * (var_s + var_d + c2))
}
