//! Decode `.cool` files with zencoolchic N times each and print, per file:
//! path, width, height, fastest ns, median ns, FNV-1a 64 of the RGB8 bytes.
//!
//! `zcc-harness [--repeat N] [--out DIR] file.cool...`
//! `--out DIR` writes each picture as `DIR/<stem>.ppm` (binary P6, RGB8).
//! The last line reports the peak memory the platform can tell.

use std::time::Instant;

fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

#[cfg(feature = "codec")]
fn decode(data: &[u8]) -> (u32, u32, Vec<u8>) {
    let pic = zencoolchic::decode(data, &zencoolchic::Limits::default()).expect("decode");
    let rgb = pic.to_rgb8().expect("8-bit RGB stream");
    (pic.width, pic.height, rgb)
}

#[cfg(not(feature = "codec"))]
fn decode(data: &[u8]) -> (u32, u32, Vec<u8>) {
    (0, 0, data.to_vec())
}

fn main() {
    let mut args = std::env::args().skip(1);
    let mut repeat = 1usize;
    let mut out_dir: Option<String> = None;
    let mut files = Vec::new();
    while let Some(a) = args.next() {
        match a.as_str() {
            "--repeat" => repeat = args.next().expect("N").parse().expect("number"),
            "--out" => out_dir = Some(args.next().expect("DIR")),
            _ => files.push(a),
        }
    }
    println!("file\twidth\theight\tfastest_ns\tmedian_ns\tfnv1a64_rgb8");
    for path in &files {
        let data = std::fs::read(path).expect("read");
        let mut times = Vec::with_capacity(repeat);
        let mut last = None;
        for _ in 0..repeat.max(1) {
            let t = Instant::now();
            let decoded = decode(&data);
            times.push(t.elapsed().as_nanos());
            last = Some(decoded);
        }
        let (w, h, rgb) = last.expect("one decode");
        times.sort_unstable();
        let median = times[(times.len() - 1) / 2];
        println!(
            "{path}\t{w}\t{h}\t{}\t{median}\t{:016x}",
            times[0],
            fnv1a64(&rgb)
        );
        if let Some(dir) = &out_dir {
            let stem = std::path::Path::new(path)
                .file_stem()
                .expect("stem")
                .to_string_lossy()
                .into_owned();
            let mut ppm = format!("P6\n{w} {h}\n255\n").into_bytes();
            ppm.extend_from_slice(&rgb);
            std::fs::write(format!("{dir}/{stem}.ppm"), ppm).expect("write ppm");
        }
    }
    println!("peak_memory\t{}", peak_memory());
}

#[cfg(windows)]
fn peak_memory() -> String {
    #[repr(C)]
    struct Counters {
        cb: u32,
        page_fault_count: u32,
        peak_working_set_size: usize,
        working_set_size: usize,
        quota_peak_paged_pool_usage: usize,
        quota_paged_pool_usage: usize,
        quota_peak_non_paged_pool_usage: usize,
        quota_non_paged_pool_usage: usize,
        pagefile_usage: usize,
        peak_pagefile_usage: usize,
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentProcess() -> isize;
        fn K32GetProcessMemoryInfo(process: isize, counters: *mut Counters, cb: u32) -> i32;
    }
    let mut c = Counters {
        cb: size_of::<Counters>() as u32,
        page_fault_count: 0,
        peak_working_set_size: 0,
        working_set_size: 0,
        quota_peak_paged_pool_usage: 0,
        quota_paged_pool_usage: 0,
        quota_peak_non_paged_pool_usage: 0,
        quota_non_paged_pool_usage: 0,
        pagefile_usage: 0,
        peak_pagefile_usage: 0,
    };
    // SAFETY: a correctly sized, writable counters struct and the
    // current-process pseudo-handle.
    let ok = unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut c, c.cb) };
    if ok == 0 {
        return "unknown".into();
    }
    format!(
        "peak_working_set={} peak_private={}",
        c.peak_working_set_size, c.peak_pagefile_usage
    )
}

#[cfg(target_arch = "wasm32")]
fn peak_memory() -> String {
    // Linear memory never shrinks, so its size now is its peak.
    format!("wasm_linear_memory={}", core::arch::wasm32::memory_size(0) * 65536)
}

#[cfg(not(any(windows, target_arch = "wasm32")))]
fn peak_memory() -> String {
    "unknown".into()
}
