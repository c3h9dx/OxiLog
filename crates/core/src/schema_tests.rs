//! Testy zgodności schematu z listą pól stacji (zadanie 3.2) i ustawień SQLite (3.4).

use std::collections::BTreeMap;

use sqlx::{Row, SqlitePool};

use crate::db::{connect_sqlite_file, connect_sqlite_memory};
use crate::migrate::migrate;
use crate::station_fields::{FieldType, STATION_FIELDS};

/// Kolumny tabeli albo widoku w kolejności ze schematu: nazwa i zadeklarowany typ.
async fn ordered_columns(pool: &SqlitePool, table: &str) -> Vec<(String, String)> {
    sqlx::query("SELECT name, type FROM pragma_table_info(?) ORDER BY cid")
        .bind(table)
        .fetch_all(pool)
        .await
        .unwrap()
        .into_iter()
        .map(|r| (r.get(0), r.get(1)))
        .collect()
}

/// Kolumny tabeli albo widoku: nazwa → zadeklarowany typ.
async fn columns(pool: &SqlitePool, table: &str) -> BTreeMap<String, String> {
    ordered_columns(pool, table).await.into_iter().collect()
}

fn sql_type(t: FieldType) -> &'static str {
    match t {
        FieldType::Text => "TEXT",
        FieldType::Integer => "INTEGER",
    }
}

/// Kolumny `qso` i `qso_effective` w kolejności grup (reorder-qso-columns D1), bez `my_*`
/// i `adif_extra`, które stoją za nimi.
const QSO_BASE: &[&str] = &[
    "id", "profile_id",
    // Łączność
    "call", "qso_time", "band", "freq_hz", "band_rx", "freq_rx", "mode", "rst_sent", "rst_rcvd", "tx_pwr", "prop_mode", "sat_name",
    // Zawody
    "contest_id", "stx", "stx_string", "srx", "srx_string",
    // Korespondent
    "name", "qth", "grid", "vucc_grids", "state", "cnty", "dxcc", "cont", "cqz", "ituz",
    // Referencje korespondenta, notatka, pogoda kosmiczna
    "sota_ref", "pota_ref", "wwff_ref", "iota", "comment", "sfi", "k_index", "a_index",
    // Karta QSL, LoTW, eQSL, Club Log
    "qsl_sent", "qslsdate", "qsl_sent_via", "qsl_via", "qsl_rcvd", "qslrdate",
    "lotw_qsl_sent", "lotw_qslsdate", "lotw_qsl_rcvd", "lotw_qslrdate",
    "eqsl_qsl_sent", "eqsl_qslsdate", "eqsl_qsl_rcvd", "eqsl_qslrdate",
    "clublog_qso_upload_status", "clublog_qso_upload_date",
    // Własna stacja
    "operator", "station_call",
];

/// Kolejność kolumn: `base`, pola `my_*` w kolejności listy pól stacji, `last`. Pola stacji
/// spoza `my_*` muszą być w `base`, więc test pilnuje też, że schemat ma wszystkie.
fn expected_columns(base: &[&'static str], last: &[&'static str]) -> Vec<&'static str> {
    let (my, other): (Vec<_>, Vec<_>) = STATION_FIELDS.iter().map(|f| f.column).partition(|c| c.starts_with("my_"));
    assert!(other.iter().all(|c| base.contains(c)), "pola stacji poza `my_*`: {other:?}");
    base.iter().copied().chain(my).chain(last.iter().copied()).collect()
}

/// reorder-qso-columns D1: grupy kolumn, `my_*` na końcu, za nimi tylko `adif_extra`; widok jak tabela.
#[tokio::test]
async fn kolejnosc_kolumn_i_pola_stacji() {
    let pool = connect_sqlite_memory().await.unwrap();
    migrate(&pool).await.unwrap();
    let qso = expected_columns(QSO_BASE, &["adif_extra"]);
    let profile = expected_columns(&["id", "name", "locked", "station_call", "contest_id"], &[]);
    for (table, expected) in [("qso", &qso), ("qso_effective", &qso), ("qso_profile", &profile)] {
        let actual = ordered_columns(&pool, table).await;
        assert_eq!(actual.iter().map(|(name, _)| name.as_str()).collect::<Vec<_>>(), *expected, "kolumny {table}");
    }
    // Widok nie ma zadeklarowanych typów, więc typy sprawdzamy tylko w tabelach.
    for table in ["qso", "qso_profile"] {
        let cols = columns(&pool, table).await;
        for f in STATION_FIELDS {
            assert_eq!(cols[f.column], sql_type(f.ty), "typ {table}.{}", f.column);
        }
    }
}

#[tokio::test]
async fn indeksy_qso() {
    let pool = connect_sqlite_memory().await.unwrap();
    migrate(&pool).await.unwrap();
    let names: Vec<String> =
        sqlx::query_scalar("SELECT name FROM sqlite_master WHERE type = 'index' AND tbl_name = 'qso' AND sql IS NOT NULL ORDER BY name")
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(names, ["qso_call", "qso_call_band_profile", "qso_cqz", "qso_dxcc_band", "qso_profile_call", "qso_profile_id", "qso_time"]);
}

#[tokio::test]
async fn widok_laczy_nadpisania_z_profilem() {
    let pool = connect_sqlite_memory().await.unwrap();
    migrate(&pool).await.unwrap();
    sqlx::raw_sql(
        "INSERT INTO qso_profile (id, name, station_call, contest_id, my_grid) VALUES ('p', 'Dom', 'SP9XYZ', 'SP-DX', 'KN09AB');
         INSERT INTO qso (id, profile_id, call, qso_time, band, mode, my_grid, contest_id) VALUES
             ('q1', 'p', 'DL1ABC', '2026-12-17T10:00:00Z', '20M', 'CW', 'KN09AC', NULL),
             ('q2', 'p', 'DL1ABC', '2026-12-17T10:00:00Z', '20M', 'CW', NULL, 'CQ-WW-CW'),
             ('q3', NULL, 'DL1ABC', '2026-12-17T10:00:00Z', '20M', 'CW', NULL, NULL);",
    )
    .execute(&pool)
    .await
    .unwrap();
    let rows: Vec<(Option<String>, Option<String>, Option<String>)> =
        sqlx::query_as("SELECT station_call, my_grid, contest_id FROM qso_effective ORDER BY id").fetch_all(&pool).await.unwrap();
    let row = |call: &str, grid: &str, contest: &str| (Some(call.to_owned()), Some(grid.to_owned()), Some(contest.to_owned()));
    assert_eq!(rows, [row("SP9XYZ", "KN09AC", "SP-DX"), row("SP9XYZ", "KN09AB", "CQ-WW-CW"), (None, None, None)]);
}

#[tokio::test]
async fn usuniecie_profilu_z_qso_bez_wyboru_sciezki_jest_bledem() {
    let pool = connect_sqlite_memory().await.unwrap();
    migrate(&pool).await.unwrap();
    sqlx::raw_sql(
        "INSERT INTO qso_profile (id, name, station_call) VALUES ('p', 'Dom', 'SP9XYZ');
         INSERT INTO qso (id, profile_id, call, qso_time, band, mode)
             VALUES ('q', 'p', 'DL1ABC', '2026-12-17T10:00:00Z', '20M', 'CW');",
    )
    .execute(&pool)
    .await
    .unwrap();
    let err = sqlx::query("DELETE FROM qso_profile WHERE id = 'p'").execute(&pool).await.unwrap_err();
    assert!(err.to_string().contains("FOREIGN KEY"), "{err}");
}

#[tokio::test]
async fn plik_logu_jest_w_trybie_wal() {
    let path = std::env::temp_dir().join(format!("oxilog-test-{}.sqlite", uuid::Uuid::now_v7()));
    let pool = connect_sqlite_file(&path, true).await.unwrap();
    let mode: String = sqlx::query_scalar("PRAGMA journal_mode").fetch_one(&pool).await.unwrap();
    let fk: i64 = sqlx::query_scalar("PRAGMA foreign_keys").fetch_one(&pool).await.unwrap();
    pool.close().await;
    for suffix in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{suffix}", path.display()));
    }
    assert_eq!(mode, "wal");
    assert_eq!(fk, 1);
}

#[tokio::test]
async fn backend_logu_jest_tylko_do_odczytu() {
    let pool = connect_sqlite_memory().await.unwrap();
    migrate(&pool).await.unwrap();
    sqlx::query("INSERT INTO log_meta (id, log_id, backend, created_at) VALUES (1, 'x', 'sqlite', '2026-12-17T10:00:00Z')")
        .execute(&pool)
        .await
        .unwrap();
    let err = sqlx::query("UPDATE log_meta SET backend = 'postgres'").execute(&pool).await.unwrap_err();
    assert!(err.to_string().contains("backend logu"), "{err}");
}

/// add-online-services 1.1: stany wysłania są kolumnami TEXT w `qso` i są widoczne w widoku.
#[tokio::test]
async fn stany_wyslania_w_tabeli_i_widoku() {
    const SENT: [&str; 6] =
        ["lotw_qsl_sent", "lotw_qslsdate", "eqsl_qsl_sent", "eqsl_qslsdate", "clublog_qso_upload_status", "clublog_qso_upload_date"];
    let pool = connect_sqlite_memory().await.unwrap();
    migrate(&pool).await.unwrap();
    assert_eq!(crate::migrate::known_version(), 8, "bez nowej migracji");
    let (table, view) = (columns(&pool, "qso").await, columns(&pool, "qso_effective").await);
    for c in SENT {
        assert_eq!(table.get(c).map(String::as_str), Some("TEXT"), "qso.{c}");
        assert!(view.contains_key(c), "qso_effective.{c}");
    }
    sqlx::raw_sql(
        "INSERT INTO qso (id, call, qso_time, band, mode, lotw_qsl_sent, lotw_qslsdate, clublog_qso_upload_status)
             VALUES ('q', 'DL1ABC', '2026-12-17T10:00:00Z', '20M', 'CW', 'Y', '20261201', 'M');",
    )
    .execute(&pool)
    .await
    .unwrap();
    let r = sqlx::query("SELECT lotw_qsl_sent, lotw_qslsdate, eqsl_qsl_sent, clublog_qso_upload_status FROM qso_effective")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(r.get::<String, _>(0), "Y");
    assert_eq!(r.get::<String, _>(1), "20261201");
    assert_eq!(r.get::<String, _>(2), "N", "domyślnie „do wysłania”");
    assert_eq!(r.get::<String, _>(3), "M");
}

/// add-online-services 7.2: tabela `service_sync` w schemacie początkowym, bez migracji.
#[tokio::test]
async fn tabela_pobran_z_serwisow() {
    let pool = connect_sqlite_memory().await.unwrap();
    migrate(&pool).await.unwrap();
    let cols = columns(&pool, "service_sync").await;
    assert_eq!(cols.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect::<Vec<_>>(), [("last_download", "TEXT"), ("service", "TEXT")]);
    assert!(sqlx::query("INSERT INTO service_sync (service, last_download) VALUES ('', '20261220')").execute(&pool).await.is_err());
}

/// add-qsl-card-sending 1.1: domyślne `N` w obu kolumnach karty i odrzucone wartości spoza listy.
#[tokio::test]
async fn ograniczenia_kolumn_karty_qsl() {
    let pool = connect_sqlite_memory().await.unwrap();
    migrate(&pool).await.unwrap();
    sqlx::raw_sql("INSERT INTO qso (id, call, qso_time, band, mode) VALUES ('q', 'DL1ABC', '2026-12-17T10:00:00Z', '20M', 'CW');")
        .execute(&pool)
        .await
        .unwrap();
    let r = sqlx::query("SELECT qsl_sent, qsl_rcvd, qslsdate, qsl_sent_via, qsl_via FROM qso_effective").fetch_one(&pool).await.unwrap();
    assert_eq!((r.get::<String, _>(0), r.get::<String, _>(1)), ("N".into(), "N".into()));
    for i in 2..5 {
        assert_eq!(r.get::<Option<String>, _>(i), None);
    }
    let set = |column: &str, value: &str| {
        let sql = format!("UPDATE qso SET {column} = {value}");
        let pool = pool.clone();
        async move { sqlx::raw_sql(sqlx::AssertSqlSafe(sql)).execute(&pool).await.is_ok() }
    };
    for (column, good, bad) in [
        ("qsl_sent", &["'Y'", "'N'", "'R'", "'Q'", "'I'"][..], &["NULL", "'y'", "'X'", "'M'", "''"][..]),
        ("qsl_rcvd", &["'Y'", "'N'", "'R'", "'I'"][..], &["NULL", "'y'", "'V'", "'Q'", "''"][..]),
        ("qsl_sent_via", &["'B'", "'D'", "'E'", "NULL"][..], &["'b'", "'M'", "''"][..]),
    ] {
        for v in good {
            assert!(set(column, v).await, "{column} = {v}");
        }
        for v in bad {
            assert!(!set(column, v).await, "{column} = {v}");
        }
    }
}

/// Wartości z `CHECK (<kolumna> IN (…))` w definicji tabeli `qso`.
async fn check_list(pool: &SqlitePool, column: &str) -> Vec<String> {
    let sql: String = sqlx::query_scalar("SELECT sql FROM sqlite_master WHERE name = 'qso'").fetch_one(pool).await.unwrap();
    let (_, rest) = sql.split_once(&format!("CHECK ({column} IN (")).unwrap_or_else(|| panic!("brak listy {column}"));
    rest.split_once(')').unwrap().0.split(',').map(|v| v.trim().trim_matches('\'').to_owned()).collect()
}

/// constrain-adif-columns 4.1 („Wartość spoza listy”, „Wartość spoza zakresu”, „Tekst w kolumnie
/// liczbowej”, „Nieznany kraj i kontynent”, „Stany nowego QSO”): listy w bazie są takie same jak
/// w kodzie, a wartości spoza list i zakresów są odrzucane.
#[tokio::test]
async fn wartosci_adif_pilnowane_przez_baze() {
    use crate::model::{CardState, QslRcvd, UploadService};
    let pool = connect_sqlite_memory().await.unwrap();
    migrate(&pool).await.unwrap();
    sqlx::query("INSERT INTO qso (id, call, qso_time, freq_hz, mode) VALUES ('q', 'DL1ABC', '2026-12-24T12:00:00Z', 14025000, 'CW')").execute(&pool).await.unwrap();
    sqlx::query("INSERT INTO qso_profile (id, name, station_call) VALUES ('p', 'Dom', 'SP9XYZ')").execute(&pool).await.unwrap();
    // Wartość jako literał SQL; w transakcji wycofywanej, więc próby są niezależne.
    let accepts = async |table: &str, column: &str, value: &str| {
        let mut tx = pool.begin().await.unwrap();
        let r = sqlx::query(sqlx::AssertSqlSafe(format!("UPDATE {table} SET {column} = {value}"))).execute(&mut *tx).await;
        if let Err(e) = &r {
            assert!(e.as_database_error().is_some_and(|e| e.message().contains("constraint failed") || e.message().contains("cannot store")), "{column} {value}: {e}");
        }
        r.is_ok()
    };

    let letters = |codes: &[char]| codes.iter().map(char::to_string).collect::<Vec<_>>();
    let names = |v: &[&str]| v.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    let bands: Vec<String> = crate::band::BANDS.iter().map(|(name, ..)| (*name).to_owned()).collect();
    let rcvd = letters(&QslRcvd::ALL.map(QslRcvd::code));
    for (column, expected, nullable) in [
        ("band", bands.clone(), true),
        ("band_rx", bands, true),
        ("prop_mode", names(&crate::band::PROP_MODES), true),
        ("cont", names(&crate::logbook::CONTINENTS), true),
        ("qsl_rcvd", rcvd.clone(), false),
        ("lotw_qsl_rcvd", rcvd.clone(), false),
        ("eqsl_qsl_rcvd", rcvd, false),
        ("qsl_sent", letters(&CardState::ALL.map(CardState::code)), false),
        ("lotw_qsl_sent", letters(UploadService::Lotw.codes()), false),
        ("eqsl_qsl_sent", letters(UploadService::Eqsl.codes()), false),
        ("clublog_qso_upload_status", letters(UploadService::ClubLog.codes()), true),
    ] {
        let (mut listed, mut in_code) = (check_list(&pool, column).await, expected.clone());
        listed.sort();
        in_code.sort();
        assert_eq!(listed, in_code, "lista {column}");
        for v in &expected {
            assert!(accepts("qso", column, &format!("'{v}'")).await, "{column} {v}");
            // Baza przyjmuje tylko wielkie litery.
            assert!(!accepts("qso", column, &format!("'{}'", v.to_lowercase())).await, "{column} {v} małymi literami");
        }
        for bad in ["'XX'", "''", "'11M'", "0"] {
            assert!(!accepts("qso", column, bad).await, "{column} {bad}");
        }
        assert_eq!(accepts("qso", column, "NULL").await, nullable, "{column} NULL");
    }

    let ranges = [("dxcc", 0, Some(999)), ("cqz", 1, Some(40)), ("ituz", 1, Some(90)), ("stx", 0, None), ("srx", 0, None)];
    let station = [("my_dxcc", 0, Some(999)), ("my_cq_zone", 1, Some(40)), ("my_itu_zone", 1, Some(90))];
    let all = ranges.iter().chain(&station).map(|r| ("qso", r)).chain(station.iter().map(|r| ("qso_profile", r)));
    for (table, &(column, lo, hi)) in all {
        for ok in [lo, hi.unwrap_or(100_000)] {
            assert!(accepts(table, column, &ok.to_string()).await, "{table}.{column} {ok}");
        }
        for bad in [Some(lo - 1), hi.map(|h: i64| h + 1)].into_iter().flatten() {
            assert!(!accepts(table, column, &bad.to_string()).await, "{table}.{column} {bad}");
        }
        assert!(!accepts(table, column, "'abc'").await && accepts(table, column, "NULL").await, "{table}.{column}");
    }

    // Typy pilnowane w każdej tabeli.
    assert!(!accepts("qso", "freq_hz", "'abc'").await);
    let loose: Vec<String> = sqlx::query_scalar("SELECT name FROM pragma_table_list WHERE schema = 'main' AND type = 'table' AND strict = 0 AND name NOT LIKE 'sqlite_%'")
        .fetch_all(&pool).await.unwrap();
    assert!(loose.is_empty(), "tabele bez STRICT: {loose:?}");

    // Nowe QSO bez podanych stanów.
    let row = sqlx::query("SELECT qsl_sent, qsl_rcvd, lotw_qsl_sent, lotw_qsl_rcvd, eqsl_qsl_sent, eqsl_qsl_rcvd, clublog_qso_upload_status, dxcc, cont, cqz, ituz FROM qso")
        .fetch_one(&pool).await.unwrap();
    assert!((0..6).all(|i| row.get::<String, _>(i) == "N"));
    assert_eq!(row.get::<Option<String>, _>(6), None);
}
