//! Własny mechanizm migracji schematu (design.md, D8).
//!
//! Wersja schematu jest w tabeli `schema_meta` (część kontraktu). Migracje to pliki
//! SQL osadzone w programie, z jedną numeracją dla wszystkich dialektów.

use sqlx::{SqliteConnection, SqlitePool};

use crate::error::{Error, Result};

/// Jedna migracja schematu.
#[derive(Debug, Clone, Copy)]
pub struct Migration {
    /// Wersja schematu po zastosowaniu migracji.
    pub version: i64,
    pub name: &'static str,
    pub sql: &'static str,
}

/// Migracje SQLite, w kolejności wersji.
pub const SQLITE_MIGRATIONS: &[Migration] = &[
    Migration { version: 1, name: "init", sql: include_str!("../migrations/sqlite/0001_init.sql") },
    Migration { version: 2, name: "grid", sql: include_str!("../migrations/sqlite/0002_grid.sql") },
    Migration { version: 3, name: "contacted_refs", sql: include_str!("../migrations/sqlite/0003_contacted_refs.sql") },
    Migration { version: 4, name: "dxcc_qsl", sql: include_str!("../migrations/sqlite/0004_dxcc_qsl.sql") },
    Migration { version: 5, name: "exchange", sql: include_str!("../migrations/sqlite/0005_exchange.sql") },
    Migration { version: 6, name: "contest", sql: include_str!("../migrations/sqlite/0006_contest.sql") },
    Migration { version: 7, name: "profile_contest_id", sql: include_str!("../migrations/sqlite/0007_profile_contest_id.sql") },
    Migration { version: 8, name: "adif_extra", sql: include_str!("../migrations/sqlite/0008_adif_extra.sql") },
];

/// Najnowsza wersja schematu znana programowi.
pub fn known_version() -> i64 {
    SQLITE_MIGRATIONS.last().map_or(0, |m| m.version)
}

/// Bieżąca wersja schematu; 0, gdy baza nie ma jeszcze schematu logu.
pub async fn current_version(conn: &mut SqliteConnection) -> Result<i64> {
    let has_meta: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'schema_meta')",
    )
    .fetch_one(&mut *conn)
    .await?;
    if !has_meta {
        return Ok(0);
    }
    let v: Option<i64> = sqlx::query_scalar("SELECT version FROM schema_meta WHERE id = 1")
        .fetch_optional(&mut *conn)
        .await?;
    Ok(v.unwrap_or(0))
}

/// Doprowadza schemat do najnowszej znanej wersji i zwraca tę wersję.
///
/// Brakujące migracje są stosowane w jednej transakcji (wszystkie albo żadna).
/// Schemat nowszy od znanego kończy się błędem [`Error::SchemaTooNew`], bez zmian w bazie.
pub async fn migrate(pool: &SqlitePool) -> Result<i64> {
    // IMMEDIATE: blokada zapisu od początku, żeby dwie kopie programu otwierające
    // ten sam nowy log nie stosowały migracji jednocześnie.
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    let version = current_version(&mut tx).await?;
    let known = known_version();
    if version > known {
        return Err(Error::SchemaTooNew { found: version, known });
    }
    if version == 0 {
        let tables: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%'",
        )
        .fetch_one(&mut *tx)
        .await?;
        if tables > 0 {
            return Err(Error::NotALog);
        }
    }
    if version == known {
        return Ok(version);
    }
    for m in SQLITE_MIGRATIONS.iter().filter(|m| m.version > version) {
        sqlx::raw_sql(m.sql).execute(&mut *tx).await?;
    }
    sqlx::query(
        "INSERT INTO schema_meta (id, version) VALUES (1, ?)
         ON CONFLICT (id) DO UPDATE SET version = excluded.version",
    )
    .bind(known)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(known)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::connect_sqlite_memory;

    async fn version(pool: &SqlitePool) -> i64 {
        current_version(&mut pool.acquire().await.unwrap()).await.unwrap()
    }

    #[tokio::test]
    async fn pusta_baza_dostaje_najnowsza_wersje() {
        let pool = connect_sqlite_memory().await.unwrap();
        assert_eq!(version(&pool).await, 0);
        assert_eq!(migrate(&pool).await.unwrap(), 8);
        assert_eq!(version(&pool).await, 8);
    }

    /// Stosuje migracje do podanej wersji włącznie (stan logu ze starszej wersji programu).
    async fn migrate_to(pool: &SqlitePool, upto: i64) {
        for m in SQLITE_MIGRATIONS.iter().filter(|m| m.version <= upto) {
            sqlx::raw_sql(m.sql).execute(pool).await.unwrap();
        }
        sqlx::query("INSERT INTO schema_meta (id, version) VALUES (1, ?)").bind(upto).execute(pool).await.unwrap();
    }

    #[tokio::test]
    async fn baza_w_wersji_1_z_qso_przechodzi_do_wersji_2_bez_utraty_danych() {
        let pool = connect_sqlite_memory().await.unwrap();
        migrate_to(&pool, 1).await;
        sqlx::query("INSERT INTO qso_profile (id, name, station_call, my_grid) VALUES ('p1', 'Domyślny', 'SP9XYZ', 'KN09AB')")
            .execute(&pool)
            .await
            .unwrap();
        sqlx::query(
            "INSERT INTO qso (id, profile_id, call, qso_time, freq_hz, mode, my_city)
             VALUES ('q1', 'p1', 'DL1ABC', '2026-01-01T10:00:00Z', 7030000, 'CW', 'Kraków')",
        )
        .execute(&pool)
        .await
        .unwrap();
        assert_eq!(migrate(&pool).await.unwrap(), 8);
        assert_eq!(version(&pool).await, 8);
        let row = sqlx::query("SELECT call, freq_hz, my_grid, my_city, grid FROM qso_effective WHERE id = 'q1'")
            .fetch_one(&pool)
            .await
            .unwrap();
        use sqlx::Row;
        assert_eq!(row.get::<String, _>("call"), "DL1ABC");
        assert_eq!(row.get::<i64, _>("freq_hz"), 7_030_000);
        assert_eq!(row.get::<String, _>("my_grid"), "KN09AB", "dziedziczenie z profilu działa po migracji");
        assert_eq!(row.get::<String, _>("my_city"), "Kraków");
        assert_eq!(row.get::<Option<String>, _>("grid"), None);
    }

    #[tokio::test]
    async fn baza_w_wersji_2_z_qso_przechodzi_do_najnowszej_bez_zmian() {
        let pool = connect_sqlite_memory().await.unwrap();
        migrate_to(&pool, 2).await;
        sqlx::raw_sql(
            "INSERT INTO qso_profile (id, name, station_call) VALUES ('p1', 'Domyślny', 'SP9XYZ');
             INSERT INTO qso (id, profile_id, call, qso_time, freq_hz, mode, grid)
                 VALUES ('q1', 'p1', 'OK1ABC/P', '2026-01-01T10:00:00Z', 14062000, 'CW', 'JO70');",
        )
        .execute(&pool)
        .await
        .unwrap();
        assert_eq!(migrate(&pool).await.unwrap(), 8);
        use sqlx::Row;
        let row = sqlx::query("SELECT call, grid, station_call, sota_ref, pota_ref, wwff_ref, iota FROM qso_effective WHERE id = 'q1'")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(row.get::<String, _>("call"), "OK1ABC/P");
        assert_eq!(row.get::<String, _>("grid"), "JO70");
        assert_eq!(row.get::<String, _>("station_call"), "SP9XYZ");
        for c in ["sota_ref", "pota_ref", "wwff_ref", "iota"] {
            assert_eq!(row.get::<Option<String>, _>(c), None, "{c} po migracji pusty");
        }
    }

    #[tokio::test]
    async fn baza_w_wersji_3_dostaje_puste_dxcc_i_potwierdzenia() {
        let pool = connect_sqlite_memory().await.unwrap();
        migrate_to(&pool, 3).await;
        sqlx::raw_sql(
            "INSERT INTO qso_profile (id, name, station_call) VALUES ('p1', 'Domyślny', 'SP9XYZ');
             INSERT INTO qso (id, profile_id, call, qso_time, freq_hz, mode, sota_ref)
                 VALUES ('q1', 'p1', 'DL1ABC', '2026-01-01T10:00:00Z', 14062000, 'CW', 'DM/BW-001');",
        )
        .execute(&pool)
        .await
        .unwrap();
        assert_eq!(migrate(&pool).await.unwrap(), 8);
        use sqlx::{Row, ValueRef};
        let row = sqlx::query("SELECT * FROM qso_effective WHERE id = 'q1'").fetch_one(&pool).await.unwrap();
        assert_eq!(row.get::<String, _>("call"), "DL1ABC");
        assert_eq!(row.get::<String, _>("sota_ref"), "DM/BW-001");
        assert_eq!(row.get::<String, _>("station_call"), "SP9XYZ");
        for c in ["dxcc", "cont", "cqz", "ituz", "lotw_qsl_rcvd", "lotw_qslrdate", "eqsl_qsl_rcvd", "qslrdate"] {
            assert!(row.try_get_raw(c).unwrap().is_null(), "{c} po migracji pusty");
        }
        assert_eq!(row.get::<String, _>("qsl_rcvd"), "N", "karta nieotrzymana");
        let idx: Vec<String> = sqlx::query_scalar("SELECT name FROM sqlite_master WHERE type = 'index' AND tbl_name = 'qso' ORDER BY name")
            .fetch_all(&pool)
            .await
            .unwrap();
        assert!(idx.contains(&"qso_dxcc_band".into()) && idx.contains(&"qso_cqz".into()), "{idx:?}");
    }

    #[tokio::test]
    async fn identyfikator_zawodow_przechodzi_do_jednorodnego_profilu() {
        let pool = connect_sqlite_memory().await.unwrap();
        migrate_to(&pool, 6).await;
        sqlx::raw_sql(
            "INSERT INTO qso_profile (id, name, station_call) VALUES
                ('p1', 'Zawody', 'SP9XYZ'), ('p2', 'Mieszany', 'SP9XYZ'), ('p3', 'Różne zawody', 'SP9XYZ');
             INSERT INTO qso (id, profile_id, call, qso_time, band, mode, contest_id) VALUES
                ('q1', 'p1', 'DL1ABC', '2026-01-01T10:00:00Z', '20M', 'CW', 'CQ-WW-CW'),
                ('q2', 'p1', 'DL2ABC', '2026-01-01T10:00:00Z', '20M', 'CW', 'CQ-WW-CW'),
                ('q3', 'p2', 'DL1ABC', '2026-01-01T10:00:00Z', '20M', 'CW', 'SP-DX'),
                ('q4', 'p2', 'DL2ABC', '2026-01-01T10:00:00Z', '20M', 'CW', NULL),
                ('q5', NULL, 'DL3ABC', '2026-01-01T10:00:00Z', '20M', 'CW', 'SP-DX'),
                ('q6', 'p3', 'DL1ABC', '2026-01-01T10:00:00Z', '20M', 'CW', 'SP-DX'),
                ('q7', 'p3', 'DL2ABC', '2026-01-01T10:00:00Z', '20M', 'CW', 'CQ-WW-CW');",
        )
        .execute(&pool)
        .await
        .unwrap();
        let before: Vec<Option<String>> = sqlx::query_scalar("SELECT contest_id FROM qso_effective ORDER BY id")
            .fetch_all(&pool).await.unwrap();
        assert_eq!(migrate(&pool).await.unwrap(), 8);
        let after: Vec<Option<String>> = sqlx::query_scalar("SELECT contest_id FROM qso_effective ORDER BY id")
            .fetch_all(&pool).await.unwrap();
        assert_eq!(after, before);
        let profiles: Vec<Option<String>> = sqlx::query_scalar("SELECT contest_id FROM qso_profile ORDER BY id")
            .fetch_all(&pool).await.unwrap();
        assert_eq!(profiles, [Some("CQ-WW-CW".into()), None, None]);
        let overrides: i64 = sqlx::query_scalar("SELECT COUNT(contest_id) FROM qso WHERE profile_id = 'p1'")
            .fetch_one(&pool).await.unwrap();
        assert_eq!(overrides, 0);
    }

    #[tokio::test]
    async fn baza_w_wersji_7_dostaje_puste_pola_dodatkowe() {
        let pool = connect_sqlite_memory().await.unwrap();
        migrate_to(&pool, 7).await;
        sqlx::raw_sql(
            "INSERT INTO qso_profile (id, name, station_call, my_grid) VALUES ('p1', 'Dom', 'SP9XYZ', 'JO82');
             INSERT INTO qso (id, profile_id, call, qso_time, band, mode, grid)
                 VALUES ('q1', 'p1', 'DL1ABC', '2026-01-01T10:00:00Z', '20M', 'CW', 'JO62');",
        )
        .execute(&pool)
        .await
        .unwrap();
        assert_eq!(migrate(&pool).await.unwrap(), 8);
        use sqlx::Row;
        let row = sqlx::query("SELECT call, grid, my_grid, adif_extra FROM qso_effective WHERE id = 'q1'").fetch_one(&pool).await.unwrap();
        assert_eq!(row.get::<String, _>("call"), "DL1ABC");
        assert_eq!(row.get::<String, _>("grid"), "JO62");
        assert_eq!(row.get::<String, _>("my_grid"), "JO82");
        assert_eq!(row.get::<Option<String>, _>("adif_extra"), None);
    }

    #[tokio::test]
    async fn baza_w_najnowszej_wersji_pozostaje_bez_zmian() {
        let pool = connect_sqlite_memory().await.unwrap();
        migrate(&pool).await.unwrap();
        sqlx::query("INSERT INTO operator (call) VALUES ('SP9XYZ')").execute(&pool).await.unwrap();
        assert_eq!(migrate(&pool).await.unwrap(), 8);
        assert_eq!(version(&pool).await, 8);
        let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM operator").fetch_one(&pool).await.unwrap();
        assert_eq!(n, 1, "ponowna migracja nie może ruszać danych");
    }

    #[tokio::test]
    async fn nowsza_wersja_schematu_jest_odrzucana() {
        let pool = connect_sqlite_memory().await.unwrap();
        migrate(&pool).await.unwrap();
        sqlx::query("UPDATE schema_meta SET version = 99").execute(&pool).await.unwrap();
        let err = migrate(&pool).await.unwrap_err();
        assert!(matches!(err, Error::SchemaTooNew { found: 99, known: 8 }), "{err:?}");
        assert_eq!(version(&pool).await, 99, "odmowa nie może zmieniać bazy");
    }

    #[tokio::test]
    async fn obca_baza_nie_jest_migrowana() {
        let pool = connect_sqlite_memory().await.unwrap();
        sqlx::query("CREATE TABLE cos (x)").execute(&pool).await.unwrap();
        assert!(matches!(migrate(&pool).await.unwrap_err(), Error::NotALog));
        assert_eq!(version(&pool).await, 0);
    }
}
