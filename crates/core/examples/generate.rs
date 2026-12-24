//! Tworzy log testowy z wieloma QSO (do sprawdzania wydajności UI, zadanie 9.4).
//!
//! Użycie: `cargo run --release -p oxilog-core --example generate -- <plik.oxilog> [liczba_qso]`

use std::path::PathBuf;

use oxilog_core::model::{Confirmation, Confirmations, DxccFields, QsoRecord, SentState, UploadStatus, new_id};
use oxilog_core::{Log, Logbook, NewQso, StationValues};

#[tokio::main(flavor = "current_thread")]
async fn main() -> oxilog_core::Result<()> {
    let mut args = std::env::args().skip(1);
    let path = PathBuf::from(args.next().expect("podaj ścieżkę nowego logu"));
    let count: usize = args.next().map_or(100_000, |n| n.parse().expect("liczba QSO"));

    let book = Logbook::new(Log::create_sqlite(&path).await?, false);
    let home = book
        .create_profile("Domyślny", StationValues::new().with("station_call", "SP9XYZ")?.with("my_grid", "KN09AB")?)
        .await?;
    let sota = book
        .create_profile(
            "SOTA SP/BZ-001",
            StationValues::new().with("station_call", "SP9XYZ/P")?.with("my_sota_ref", "SP/BZ-001")?,
        )
        .await?;
    let bands = [("20M", 14_025_000), ("40M", 7_030_000), ("80M", 3_550_000), ("15M", 21_050_000)];
    let modes = ["CW", "SSB", "FT8"];
    let started = std::time::Instant::now();
    let mut records = Vec::with_capacity(count);
    for i in 0..count {
        let (band, freq) = bands[i % bands.len()];
        let mut overrides = StationValues::new();
        if i % 50 == 0 {
            overrides.set("my_grid", "KN09AC")?;
        }
        let date = format!("2026{:02}{:02}", 1 + i % 12, 1 + i % 28);
        let confirmed = i % 2 == 0;
        records.push(QsoRecord {
            id: new_id(),
            profile_id: Some(if i / 1000 % 5 == 0 { sota.id } else { home.id }),
            qso_time: format!("{}-{:02}-{:02}T{:02}:{:02}:{:02}Z", 2000 + i / 5000, 1 + i / 400 % 12, 1 + i / 24 % 28, i % 24, i % 60, i / 60 % 60),
            operator: None,
            qso: NewQso {
                call: format!("DL{}{}", i % 10, ["ABC", "XYZ", "QRP", "DEF"][i % 4]),
                freq_hz: Some(freq + (i as i64 % 20) * 1000),
                band: Some(band.into()),
                mode: modes[i % modes.len()].into(),
                rst_sent: Some("599".into()),
                rst_rcvd: Some("579".into()),
                grid: (i % 3 == 0).then(|| ["JO62QM", "JN58", "IO91WM", "KO85"][i % 4].into()),
                name: Some(["Hans", "Peter", "Anna"][i % 3].into()),
                qth: Some(["Berlin", "Hamburg", "Bremen"][i % 3].into()),
                tx_pwr: Some([5.0, 20.0, 100.0][i % 3]),
                dxcc: DxccFields { dxcc: Some(230), cont: Some("EU".into()), cqz: Some(14), ituz: Some(28) },
                overrides,
                ..Default::default()
            },
            // Połowa QSO wysłana do LoTW i potwierdzona.
            qsl: Confirmations { lotw: Confirmation { rcvd: if confirmed { oxilog_core::model::QslRcvd::Yes } else { Default::default() }, date: confirmed.then(|| date.clone()) }, ..Default::default() },
            upload: UploadStatus { lotw: SentState { code: confirmed.then_some('Y'), date: confirmed.then_some(date) }, ..Default::default() },
            card_sent: Default::default(),
            adif_extra: None,
        });
    }
    // Import, bo ręczny zapis nie może nadpisać pól profilu.
    book.import_qsos(records, None).await?;
    println!("Zapisano {count} QSO w {:.1} s: {}", started.elapsed().as_secs_f64(), path.display());
    book.close().await;
    Ok(())
}
