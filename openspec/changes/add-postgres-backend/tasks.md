# Tasks

## 1. Magazyn niezależny od bazy

- [x] 1.1 Podzielić `store.rs` na `store/mod.rs` i `store/sqlite.rs`, przenieść metody spoza cech do cechy i dodać `enum Store` używany przez `Log` i `Logbook` (design D1), bez zmiany działania. Weryfikacja: `cargo test --workspace` przechodzi bez zmian w testach scenariuszy.
- [x] 1.2 Zastąpić `LogInfo.path` przez `LogLocation` w rdzeniu i aplikacji (design D4). Weryfikacja: istniejące testy Informacji o logu, nazw plików eksportu i ostatniego logu przechodzą.

## 2. Schemat i otwieranie logu PostgreSQL

- [x] 2.1 Dodać do sqlx obsługę PostgreSQL, UUID i TLS (design D8) oraz `PgConfig` z hasłem ukrytym w `Debug`. Weryfikacja: `cargo build --workspace` i test, że `Debug` nie zawiera hasła.
- [x] 2.2 Dodać pomocniczy serwer testowy z `OXILOG_TEST_POSTGRES`: osobny schemat na test, usuwany po nim (design D11), oraz usługę PostgreSQL w przebiegu CI na Linuksie. Opisać uruchamianie testów w `README.md`. Weryfikacja: test zakładający i usuwający schemat przechodzi lokalnie i w CI, a bez zmiennej jest pomijany. Wynik: przebieg CI 52265180162 (commit `fcc158f`), krok „Testy rdzenia na PostgreSQL (Linux)” zielony.
- [x] 2.3 Napisać `migrations/postgres/0001_init.sql` i mechanizm migracji (design D3) oraz uzupełnić typy PostgreSQL w `docs/schema.md`. Weryfikacja: test zgodności kolumn tabel i widoku z SQLite oraz `schema_tests` ograniczeń i niezmienności backendu na PostgreSQL.
- [x] 2.4 Dodać `probe_postgres`, `create_postgres` i `open_postgres` (design D4). Weryfikacja: testy scenariuszy „Utworzenie logu PostgreSQL”, „Tworzenie w bazie z logiem”, „Obca baza” i „Dwie kopie tworzą log jednocześnie” oraz test logu z nowszym schematem.

## 3. Magazyn PostgreSQL

- [x] 3.1 Zaimplementować w `store/postgres.rs` Profile QSO i operatorów (design D2). Weryfikacja: `qso_profiles` i `operator_session` przechodzą na PostgreSQL.
- [x] 3.2 Zaimplementować zapis, odczyt, edycję i usuwanie QSO, wiersze listy i nadpisania. Weryfikacja: `qso_logging`, `adif_columns` i `wsjtx_logging` przechodzą na PostgreSQL.
- [x] 3.3 Zaimplementować zestawienia DXCC, VUCC i zawodów, potwierdzenia, stany wysłania i karty QSL. Weryfikacja: `dxcc`, `vucc`, `contest_summary`, `upload_status` i `card_sent` przechodzą na PostgreSQL.
- [x] 3.4 Zaimplementować import, eksport i synchronizację z blokadami i migawką (design D5). Weryfikacja: `adif_exchange`, `import_profiles`, `sota_export`, `cabrillo_export` i `log_sync` przechodzą na PostgreSQL, a także testy scenariuszy „Ten sam plik ADIF”, „Synchronizacja z logiem terenowym” i dwóch równoczesnych importów, które nie tworzą podwójnych profili.
- [x] 3.5 Uruchomić w CI cały zestaw testów rdzenia drugi raz, z `OXILOG_TEST_POSTGRES`. Weryfikacja: przebieg na Linuksie pokazuje oba uruchomienia. Wynik: przebieg CI 52265180162 (commit `fcc158f`), oba uruchomienia zielone; samo zadanie Linux skończyło się błędem dopiero przy zapisie pamięci podręcznej (brak miejsca na dysku).

## 4. Połączenie i błędy

- [x] 4.1 Dodać limity czasu, podział błędów i ponowne łączenie (design D6). Weryfikacja: testy z pośrednictwem TCP dla scenariuszy „Serwer przestaje odpowiadać” i „Powrót sieci” oraz testy złego hasła i konta tylko do odczytu.
- [x] 4.2 Dodać ponowienie niepewnego zapisu i `Error::SaveUnknown` (design D7). Weryfikacja: testy scenariuszy „Zgubiona odpowiedź” i „Ponowienie nieudane” na pośrednictwie TCP.
- [x] 4.3 Sprawdzić tryby TLS (design D8). Weryfikacja: testy scenariuszy „Serwer bez szyfrowania” i „Własny certyfikat serwera” z serwerem testowym z włączonym i wyłączonym TLS.
- [x] 4.4 Test pracy dwóch kopii. Weryfikacja: testy scenariuszy „QSO z drugiego komputera” i „Zapisy w tej samej chwili” na dwóch osobnych `Logbook`.

## 5. Aplikacja

- [x] 5.1 Dodać do ustawień zapamiętane połączenie z hasłem jako `Secret` i backend ostatniego logu (design D9). Weryfikacja: testy trzech scenariuszy z wymagania „Zapamiętane połączenie z bazą logu”.
- [x] 5.2 Dodać polecenia usługi dla sprawdzenia, tworzenia i otwierania logu PostgreSQL oraz okno połączenia z tekstami pl/en (design D10). Weryfikacja: testy scenariuszy „Brak nazwy bazy”, „Ponowne użycie danych”, „Pusta baza” i „Złe hasło” oraz test kompletności tłumaczeń.
- [x] 5.3 Uaktywnić PostgreSQL na ekranie startowym i dodać „Otwórz log z PostgreSQL…” tam i w menu Log. Otwierać ostatni log przy starcie. Weryfikacja: testy scenariuszy „Ostatni log w PostgreSQL” i „Serwer niedostępny przy starcie” oraz test, że ścieżka z argumentu ma pierwszeństwo.
- [x] 5.4 Pokazać połączenie w Informacjach o logu i użyć nazwy bazy w nazwach plików eksportu. Weryfikacja: test scenariusza „Okno informacji” i test proponowanej nazwy pliku ADIF.
- [x] 5.5 Dodać komunikaty błędów, w tym ostrzeżenie o niepewnym zapisie, z zachowaniem wpisu w New QSO i w Edycji QSO. Weryfikacja: test aplikacji, że po każdym z tych błędów wpis zostaje, a log jest otwarty.
- [x] 5.6 Dodać wpisy Dziennika po angielsku. Weryfikacja: testy wpisów ze scenariuszy „Otwarcie logu”, „Przerwa w sieci” i „Odrzucone hasło”, w tym że hasło nie występuje w żadnym wpisie.
- [x] 5.7 Napisać `docs/postgresql.md` (założenie bazy i konta, uprawnienia, TLS, praca kilku kopii i jej ograniczenia, kopia zapasowa) i dodać odnośnik w `README.md`. Weryfikacja: polecenia z dokumentu wykonane na czystym serwerze dają bazę, w której program tworzy log.

## 6. Sprawdzenie całości

- [x] 6.1 Uruchomić `cargo test --workspace` bez zmiennej i z `OXILOG_TEST_POSTGRES`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate add-postgres-backend --strict`. Weryfikacja: wszystko przechodzi.
- [x] 6.2 Ręcznie, na serwerze w sieci lokalnej: utworzyć log, zaimportować prawdziwy plik ADIF, zapisać i edytować QSO, odłączyć i przywrócić sieć, uruchomić program ponownie i otworzyć log z drugiego komputera. Weryfikacja: operator potwierdza wyniki.
