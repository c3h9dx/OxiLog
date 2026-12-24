# Propozycja: log w bazie PostgreSQL

## Why

Log jest dziś zawsze plikiem na jednym komputerze, więc nie da się pracować na nim z kilku komputerów ani udostępnić go innym programom przez serwer. Schemat od początku przewiduje drugi backend, a przed pierwszym wydaniem można go dodać bez migracji.

## What Changes

- **Backend PostgreSQL:** przy tworzeniu logu można wybrać PostgreSQL. Jeden log to jedna baza na serwerze. Program tworzy tabele w pustej bazie, ale samej bazy nie zakłada.
- **Okno połączenia:** serwer, port, baza, użytkownik, hasło i szyfrowanie połączenia, z przyciskiem „Sprawdź połączenie”. To samo okno otwiera istniejący log.
- **Te same funkcje:** wszystko, co działa na logu w pliku, działa na logu PostgreSQL.
- **Ostatni log:** program zapamiętuje połączenie z zaszyfrowanym hasłem i otwiera ten log przy starcie.
- **Problemy z siecią:** każde działanie ma limit czasu. Po utracie połączenia program działa dalej i łączy się ponownie przy następnym działaniu. Gdy nie wiadomo, czy QSO zostało zapisane, program o tym informuje.
- **Dziennik:** wpisy o połączeniu, jego utracie i odzyskaniu, bez hasła.
- Poza zakresem:
  - cudze QSO na żywo, praca offline i lokalny bufor QSO (zmiana `add-postgres-sync`),
  - ochrona przed nadpisaniem równoczesnej edycji i wspólna numeracja łączności (osobne, późniejsze zmiany),
  - zakładanie baz i kont oraz nadawanie uprawnień z programu,
  - przenoszenie logu między backendami; QSO można przenieść przez ADIF.

## Capabilities

### New Capabilities

Brak.

### Modified Capabilities

- `log-storage`: tworzenie, otwieranie i praca z logiem PostgreSQL, szyfrowanie połączenia, utrata połączenia, praca kilku kopii programu.
- `app-settings`: ostatnio używany log jako plik albo połączenie z bazą.
- `app-log`: wpisy o połączeniu z bazą logu.

## Impact

- `crates/core`: drugi magazyn danych obok SQLite, schemat `migrations/postgres/0001_init.sql`, tworzenie i otwieranie logu, nowe błędy, testy na obu bazach.
- `crates/app`: ekran startowy, okno połączenia, Informacje o logu, nazwy plików eksportu, ustawienia, Dziennik, teksty pl/en.
- Zależności: sqlx z obsługą PostgreSQL, UUID i TLS przez używaną już bibliotekę rustls. Bez `libpq`.
- CI: serwer PostgreSQL w przebiegu na Linuksie.
- Dokumentacja: `docs/schema.md`, `README.md` i nowy `docs/postgresql.md`.
- Bez zmian w schemacie SQLite.
