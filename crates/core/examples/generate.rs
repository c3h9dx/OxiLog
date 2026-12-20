//! Tworzy log testowy z wieloma QSO (do sprawdzania wydajności UI, zadanie 9.4).
//!
//! Użycie: `cargo run --release -p oxilog-core --example generate -- <plik.oxilog> [liczba_qso]`

use std::path::PathBuf;

use oxilog_core::{Log, Logbook, NewQso, StationValues};

#[tokio::main(flavor = "current_thread")]
async fn main() -> oxilog_core::Result<()> {
    let mut args = std::env::args().skip(1);
    let path = PathBuf::from(args.next().expect("podaj ścieżkę nowego logu"));
    let count: usize = args.next().map_or(100_000, |n| n.parse().expect("liczba QSO"));

    let mut book = Logbook::new(Log::create_sqlite(&path).await?, false);
    let home = book
        .create_profile("Domyślny", StationValues::new().with("station_call", "SP9XYZ")?.with("my_grid", "KN09AB")?)
        .await?;
    let sota = book
        .create_profile(
            "SOTA SP/BZ-001",
            StationValues::new().with("station_call", "SP9XYZ/P")?.with("my_sota_ref", "SP/BZ-001")?.with("tx_pwr", 5.0)?,
        )
        .await?;
    let bands = [("20M", 14_025_000), ("40M", 7_030_000), ("80M", 3_550_000), ("15M", 21_050_000)];
    let modes = ["CW", "SSB", "FT8"];
    let started = std::time::Instant::now();
    for i in 0..count {
        if i % 1000 == 0 {
            book.set_active_profile(if i % 5000 == 0 { sota.id } else { home.id }).await?;
        }
        let (band, freq) = bands[i % bands.len()];
        let mut overrides = StationValues::new();
        if i % 50 == 0 {
            overrides.set("my_grid", "KN09AC")?;
        }
        book.save_qso(NewQso {
            call: format!("DL{}{}", i % 10, ["ABC", "XYZ", "QRP", "DEF"][i % 4]),
            freq_hz: Some(freq + (i as i64 % 20) * 1000),
            band: Some(band.into()),
            mode: modes[i % modes.len()].into(),
            rst_sent: Some("599".into()),
            rst_rcvd: Some("579".into()),
            grid: (i % 3 == 0).then(|| ["JO62QM", "JN58", "IO91WM", "KO85"][i % 4].into()),
            overrides,
            ..Default::default()
        })
        .await?;
    }
    println!("Zapisano {count} QSO w {:.1} s: {}", started.elapsed().as_secs_f64(), path.display());
    book.close().await;
    Ok(())
}
