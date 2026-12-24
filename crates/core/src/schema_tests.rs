//! Testy zgodności schematu z listą pól stacji (zadanie 3.2) i ustawień SQLite (3.4).

use std::collections::BTreeMap;

use sqlx::{Row, SqlitePool};

use crate::db::{connect_sqlite_file, connect_sqlite_memory};
use crate::migrate::migrate;
use crate::station_fields::{FieldType, STATION_FIELDS};

/// Kolumny tabeli albo widoku: nazwa → zadeklarowany typ.
async fn columns(pool: &SqlitePool, table: &str) -> BTreeMap<String, String> {
    sqlx::query("SELECT name, type FROM pragma_table_info(?)")
        .bind(table)
        .fetch_all(pool)
        .await
        .unwrap()
        .into_iter()
        .map(|r| (r.get::<String, _>(0), r.get::<String, _>(1)))
        .collect()
}

fn sql_type(t: FieldType) -> &'static str {
    match t {
        FieldType::Text => "TEXT",
        FieldType::Integer => "INTEGER",
    }
}

/// Sprawdza, że kolumny obiektu to dokładnie `base` plus wszystkie pola stacji.
fn assert_station_columns(name: &str, cols: &BTreeMap<String, String>, base: &[&str], check_types: bool) {
    let mut expected: Vec<&str> = base.to_vec();
    expected.extend(STATION_FIELDS.iter().map(|f| f.column));
    expected.sort_unstable();
    let actual: Vec<&str> = cols.keys().map(String::as_str).collect();
    assert_eq!(actual, expected, "kolumny {name} nie zgadzają się z listą pól stacji");
    if check_types {
        for f in STATION_FIELDS {
            assert_eq!(cols[f.column], sql_type(f.ty), "typ {name}.{}", f.column);
        }
    }
}

const QSO_BASE: &[&str] = &[
    "id", "profile_id", "call", "qso_time", "freq_hz", "band", "mode", "rst_sent", "rst_rcvd", "operator", "grid", "name", "qth", "comment", "tx_pwr", "sfi", "k_index", "a_index",
    "sota_ref", "pota_ref", "wwff_ref", "iota", "dxcc", "cont", "cqz", "ituz", "lotw_qsl_rcvd",
    "lotw_qslrdate", "eqsl_qsl_rcvd", "eqsl_qslrdate", "qsl_rcvd", "qslrdate", "stx_string", "srx_string", "stx", "srx", "state", "cnty", "adif_extra",
    "lotw_qsl_sent", "lotw_qslsdate", "eqsl_qsl_sent", "eqsl_qslsdate", "clublog_qso_upload_status", "clublog_qso_upload_date",
    "qsl_sent", "qslsdate", "qsl_sent_via", "qsl_via",
    "prop_mode", "sat_name", "band_rx", "freq_rx", "vucc_grids",
];

#[tokio::test]
async fn pola_stacji_w_schemacie_odpowiadaja_liscie() {
    let pool = connect_sqlite_memory().await.unwrap();
    migrate(&pool).await.unwrap();
    assert_station_columns("qso_profile", &columns(&pool, "qso_profile").await, &["id", "name", "locked"], true);
    assert_station_columns("qso", &columns(&pool, "qso").await, QSO_BASE, true);
    // Widok nie ma zadeklarowanych typów, więc sprawdzamy tylko nazwy.
    assert_station_columns("qso_effective", &columns(&pool, "qso_effective").await, QSO_BASE, false);
}

#[tokio::test]
async fn widok_laczy_nadpisania_z_profilem() {
    let pool = connect_sqlite_memory().await.unwrap();
    migrate(&pool).await.unwrap();
    sqlx::raw_sql(
        "INSERT INTO qso_profile (id, name, station_call, my_grid) VALUES ('p', 'Dom', 'SP9XYZ', 'KN09AB');
         INSERT INTO qso (id, profile_id, call, qso_time, band, mode, my_grid)
             VALUES ('q', 'p', 'DL1ABC', '2026-12-17T10:00:00Z', '20M', 'CW', 'KN09AC');",
    )
    .execute(&pool)
    .await
    .unwrap();
    let r = sqlx::query("SELECT station_call, my_grid FROM qso_effective WHERE id = 'q'")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(r.get::<String, _>(0), "SP9XYZ");
    assert_eq!(r.get::<String, _>(1), "KN09AC");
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
    assert_eq!(r.get::<Option<String>, _>(2), None);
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
