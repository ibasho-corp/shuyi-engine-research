//! The smoke test of `images` (ticket 2901): the set's table, the steps,
//! the measures, and every in-process candidate on a fixture picture.

use std::collections::BTreeMap;

use crate::metrics::{Picture, Quality, compare};
use crate::set::{Source, Step, apply, parse};
use crate::tables::{Measured, tables};
use crate::{candidates, probe, read_picture};

/// A 20 × 12 picture: a gradient, a few transparent pixels and a hard edge.
fn fixture() -> Picture {
    let mut rgba = Vec::new();
    for y in 0..12_u8 {
        for x in 0..20_u8 {
            let alpha = if (x + y) % 7 == 3 { 0 } else { 255 };
            let red = if x < 10 { x * 12 } else { 250 };
            rgba.extend_from_slice(&[red, y * 20, 90, alpha]);
        }
    }
    Picture::new(20, 12, rgba).unwrap()
}

#[test]
fn the_table_gives_its_rows_and_refuses_a_bad_one() {
    let text = "\
| Id | Group | Picture | Author | Licence | Source | SHA-256 | Made by |
| --- | --- | --- | --- | --- | --- | --- | --- |
| tiles | pixel | Tiles | Us | MIT | `examples/a.png` | – | as is |
| hill | painted | A hill | Them | CC0 | <https://e.org/a.zip> `PNG/hill.png` | `ab12` | crop 0 0 64 32, shrink 2 |
";
    let rows = parse(text).unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].source, Source::Repo("examples/a.png".into()));
    assert_eq!(
        rows[1].source,
        Source::Url("https://e.org/a.zip".into(), Some("PNG/hill.png".into()))
    );
    assert_eq!(rows[1].steps, [Step::Crop(0, 0, 64, 32), Step::Shrink(2)]);
    let missing_hash = text.replace("`ab12`", "–");
    assert!(parse(&missing_hash).unwrap_err()[0].contains("SHA-256"));
    let bad_group = text.replace("| painted |", "| photo |");
    assert!(parse(&bad_group).unwrap_err()[0].contains("photo"));
}

#[test]
fn crop_and_shrink_keep_what_they_say() {
    let picture = fixture();
    let cropped = apply(picture.clone(), &[Step::Crop(2, 2, 8, 6)]).unwrap();
    assert_eq!((cropped.width, cropped.height), (8, 6));
    assert_eq!(cropped.rgba[..4], picture.rgba[(2 * 20 + 2) * 4..][..4]);
    let shrunk = apply(picture.clone(), &[Step::Shrink(2)]).unwrap();
    assert_eq!((shrunk.width, shrunk.height), (10, 6));
    assert!(apply(picture, &[Step::Crop(15, 0, 8, 1)]).is_err());
}

#[test]
fn a_picture_is_identical_to_itself_and_not_to_a_changed_one() {
    let a = fixture();
    let same = compare(&a, &a).unwrap();
    assert!(same.identical && same.psnr.is_infinite());
    assert!((same.ssim - 1.0).abs() < 1e-9);
    let mut b = a.clone();
    b.rgba[0] = b.rgba[0].wrapping_add(40);
    let changed = compare(&a, &b).unwrap();
    assert!(!changed.identical && changed.psnr.is_finite() && changed.ssim < 1.0);
    // A pixel that shows nothing compares only its alpha.
    let clear = Picture::new(1, 1, vec![9, 9, 9, 0]).unwrap();
    let other = Picture::new(1, 1, vec![200, 0, 0, 0]).unwrap();
    assert!(compare(&clear, &other).unwrap().identical);
}

#[test]
fn every_candidate_in_process_gives_the_picture_back() {
    let picture = fixture();
    let png = read_picture("a.png", &candidates_bytes("png-plain", &picture)).unwrap();
    assert_eq!(png, picture);
    let (_, qoi) = qoi::decode_to_vec(candidates_bytes("qoi", &picture)).unwrap();
    assert_eq!(qoi, picture.rgba);
    let webp = candidates_bytes("webp-lossless-rust", &picture);
    let mut decoder = image_webp::WebPDecoder::new(std::io::Cursor::new(webp)).unwrap();
    let mut rgba = vec![0; decoder.output_buffer_size().unwrap()];
    decoder.read_image(&mut rgba).unwrap();
    assert_eq!(rgba, picture.rgba);
}

#[test]
fn the_candidates_are_named_once_and_the_baseline_leads() {
    let all = candidates::all();
    assert_eq!(all[0].name, candidates::BASELINE);
    let mut names: Vec<&str> = all.iter().map(|c| c.name).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), all.len());
    // A GPU format holds less than RGBA's 4 bytes a pixel; the rest upload RGBA.
    for c in &all {
        let gpu = matches!(c.ext, "bc1" | "bc7" | "ktx2");
        assert_eq!(c.gpu_centibytes < 400, gpu, "{}", c.name);
    }
}

#[test]
fn a_probe_line_reads_back_and_a_table_shows_it() {
    let line = "a.jxl\t20\t12\t2700\t3300\t6329bc8ed8454c45\t4096";
    let probed = probe::parse(line).unwrap();
    assert_eq!((probed.median_ns, probed.peak_bytes), (3300, 4096));
    assert!(probe::parse("a.jxl\terror\tbad").is_err());
    let measured = |bytes, identical| Measured {
        id: "a".into(),
        group: "pixel".into(),
        pixels: 240,
        bytes,
        gpu_bytes: 960,
        encode_ms: 1.0,
        quality: Ok(Quality {
            identical,
            psnr: f64::INFINITY,
            ssim: 1.0,
        }),
        ssimulacra2: Ok(100.0),
        native: Some(Ok(probed.clone())),
        wasm: Some(Ok(probed.clone())),
    };
    let mut results = BTreeMap::new();
    results.insert(candidates::BASELINE.to_owned(), vec![measured(200, true)]);
    results.insert("other".to_owned(), vec![measured(100, true)]);
    let text = tables(&results);
    assert!(
        text.contains("| other | 1 | 100 | 50.0 % | 960 | yes | ∞ |"),
        "{text}"
    );
    assert!(text.ends_with("| yes |\n"), "{text}");
    // A candidate that skips a picture is held against the PNG of the
    // pictures it has, not of the whole group.
    let mut second = measured(300, true);
    second.id = "b".into();
    results.get_mut(candidates::BASELINE).unwrap().push(second);
    let text = tables(&results);
    assert!(text.contains("| other | 1 | 100 | 50.0 % |"), "{text}");
}

/// `name`'s file of `picture`, encoded in this process.
fn candidates_bytes(name: &str, picture: &Picture) -> Vec<u8> {
    let candidate = candidates::all()
        .into_iter()
        .find(|c| c.name == name)
        .unwrap();
    match candidate.how {
        candidates::Encode::Rust(encode) => encode(picture).unwrap(),
        _ => panic!("{name} isn't encoded in this process"),
    }
}
