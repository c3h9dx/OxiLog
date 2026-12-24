//! Wspólne pomocnicze funkcje testów scenariuszy.
#![allow(dead_code)]

use std::path::PathBuf;

use oxilog_core::{Log, Logbook, NewQso, Qso, QsoProfile, StationValues};

/// Nowy log w pamięci z sesją bez multi-op.
pub async fn logbook() -> Logbook {
    Logbook::new(Log::create_in_memory().await.unwrap(), false)
}

pub fn station(pairs: &[(&str, &str)]) -> StationValues {
    let mut v = StationValues::new();
    for (k, val) in pairs {
        v.set(k, *val).unwrap();
    }
    v
}

pub async fn profile(lb: &Logbook, name: &str, pairs: &[(&str, &str)]) -> QsoProfile {
    lb.create_profile(name, station(pairs)).await.unwrap()
}

pub fn qso(call: &str) -> NewQso {
    NewQso {
        call: call.into(),
        freq_hz: Some(14_025_000),
        mode: "CW".into(),
        rst_sent: Some("599".into()),
        rst_rcvd: Some("579".into()),
        ..Default::default()
    }
}

/// QSO z wyjątkami w danych stacji, zapisane jak przy imporcie do aktywnego profilu: ręczny
/// zapis pól chronionych jest odrzucany (enforce-qso-profile-fields).
pub async fn save_imported(lb: &Logbook, q: NewQso) -> Qso {
    use std::sync::atomic::{AtomicU64, Ordering};
    // Kolejne sekundy, żeby kolejność QSO była taka jak kolejność zapisu.
    static SECOND: AtomicU64 = AtomicU64::new(0);
    let n = SECOND.fetch_add(1, Ordering::Relaxed);
    let id = uuid::Uuid::now_v7();
    let record = oxilog_core::model::QsoRecord {
        id,
        profile_id: lb.session().active_profile(),
        qso_time: format!("2030-01-01T{:02}:{:02}:{:02}Z", n / 3600 % 24, n / 60 % 60, n % 60),
        operator: lb.session().operator().map(str::to_owned),
        qso: q,
        qsl: Default::default(),
        upload: Default::default(),
        card_sent: Default::default(),
        adif_extra: None,
    };
    lb.import_qsos(vec![record], None).await.unwrap();
    lb.qso(id).await.unwrap()
}

pub async fn save(lb: &Logbook, call: &str) -> Qso {
    lb.save_qso(qso(call)).await.unwrap()
}

/// Ścieżka do pliku tymczasowego; pliki logu są usuwane przez [`TempLog`].
pub struct TempLog(pub PathBuf);

impl TempLog {
    pub fn new() -> Self {
        Self(std::env::temp_dir().join(format!("oxilog-test-{}.sqlite", uuid_like())))
    }
}

impl Drop for TempLog {
    fn drop(&mut self) {
        for suffix in ["", "-wal", "-shm"] {
            let _ = std::fs::remove_file(format!("{}{suffix}", self.0.display()));
        }
    }
}

/// Unikalna nazwa w obrębie procesu (testy biegną równolegle) i między procesami.
fn uuid_like() -> String {
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::{SystemTime, UNIX_EPOCH};
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let n = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    format!("{n}-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed))
}
