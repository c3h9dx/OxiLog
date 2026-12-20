//! Mierzy wczytanie lekkich wierszy listy QSO (zadanie 5.4 zmiany `add-workspace`).
//!
//! Użycie: `cargo run --release -p oxilog-core --example load_rows -- <plik.oxilog>`
//! Wypisuje liczbę wierszy, czas zapytania i pamięć procesu (RSS) przed i po wczytaniu.

use std::path::PathBuf;
use std::time::Instant;

use oxilog_core::{Log, Logbook};

/// Pamięć rezydentna procesu w MB, odczytana przez `ps` (macOS i Linux).
fn rss_mb() -> f64 {
    let out = std::process::Command::new("ps")
        .args(["-o", "rss=", "-p", &std::process::id().to_string()])
        .output()
        .expect("ps");
    String::from_utf8_lossy(&out.stdout).trim().parse::<f64>().unwrap_or(0.0) / 1024.0
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> oxilog_core::Result<()> {
    let path = PathBuf::from(std::env::args().nth(1).expect("podaj ścieżkę logu"));
    let book = Logbook::new(Log::open_sqlite(&path).await?, false);
    let before = rss_mb();
    let started = Instant::now();
    let rows = book.qso_rows().await?;
    let elapsed = started.elapsed();
    let after = rss_mb();
    println!(
        "Wierszy: {}; czas: {:.0} ms; RSS przed: {before:.1} MB, po: {after:.1} MB (przyrost {:.1} MB)",
        rows.len(),
        elapsed.as_secs_f64() * 1000.0,
        after - before
    );
    book.close().await;
    Ok(())
}
