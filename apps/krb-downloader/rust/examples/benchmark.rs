//! Micro-benchmarks for the pure, allocation-light helpers that sit on the
//! hot paths of a download (categorisation, filename sanitising, speed
//! metering and localisation lookups).
//!
//! Run with: `cargo run --release --example benchmark`
//! These numbers are for relative comparisons on the same machine only;
//! network throughput benchmarks belong in a controlled LAN test.

use std::hint::black_box;
use std::time::{Duration, Instant};

use krb_downloader::categories;
use krb_downloader::download::safe_filename;
use krb_downloader::i18n;
use krb_downloader::metrics::SpeedMeter;
use krb_downloader::settings::UiLanguage;

fn bench<T>(label: &str, iterations: u64, mut work: impl FnMut() -> T) {
    // Warm-up so lazy static catalogues and caches are hot.
    for _ in 0..1_000 {
        black_box(work());
    }
    let started = Instant::now();
    for _ in 0..iterations {
        black_box(work());
    }
    let elapsed = started.elapsed();
    let per_op = elapsed.as_nanos() as f64 / iterations as f64;
    println!("{label:<42} {iterations:>10} ops  {per_op:>9.1} ns/op  ({elapsed:?})");
}

fn main() {
    println!("KRB DOWNLOADER micro-benchmarks");
    println!("--------------------------------");

    let urls = [
        "https://cdn.example.test/releases/app-2.0.0-setup.exe",
        "https://example.test/media/movie.mkv?token=abc",
        "ftp://files.example.test/archive/backup.tar.gz",
        "https://example.test/docs/manual.pdf#page=3",
    ];
    bench("categories::categorise", 200_000, || {
        let mut total = 0usize;
        for url in &urls {
            total += categories::categorise(url).len();
        }
        total
    });

    let names = [
        "../evil/../../name with spaces?.zip",
        "बैङ्क विवरण २०८२.xlsx",
        "normal-file_v2.0.0-final.tar.gz",
    ];
    bench("download::safe_filename", 200_000, || {
        let mut total = 0usize;
        for name in &names {
            total += safe_filename(name).len();
        }
        total
    });

    bench("i18n::tr (NE, fallback EN)", 1_000_000, || {
        i18n::tr(UiLanguage::Nepali, "settings_segments").len()
            + i18n::tr(UiLanguage::Hindi, "browser_handoff").len()
            + i18n::tr(UiLanguage::English, "definitely_missing_key_xyz").len()
    });

    let mut meter = SpeedMeter::default();
    let at = Instant::now();
    bench("metrics::SpeedMeter::add+speed", 200_000, || {
        meter.add(64 * 1024, at);
        meter.speed()
    });

    bench("i18n::tr (all UI keys x3 langs)", 20_000, || {
        let mut total = 0usize;
        for language in [UiLanguage::English, UiLanguage::Nepali, UiLanguage::Hindi] {
            for key in i18n::keys(language) {
                total += i18n::tr(language, key).len();
            }
        }
        total
    });

    let _ = Duration::ZERO;
    println!("\nDone. Compare before/after a change on the same machine and build.");
}
