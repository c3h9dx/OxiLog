# Design

## Context

- Dostęp do bazy jest w `crates/core/src/store.rs` (ok. 1300 linii) za cechami `ProfileRepository`, `QsoRepository` i `OperatorRepository`. Kilka metod jest tylko w `SqliteStore`: `snapshot`, `sync_import`, `receive_profiles`, `contest_qsos`, `export_rows`, `qso_modes_for`. `Log` trzyma konkretny `SqliteStore`.
- Cechy zwracają `impl Future`, więc nie da się ich użyć przez `dyn`.
- `Backend::Postgres`, wartość `postgres` w `log_meta` i nieaktywna pozycja na ekranie startowym już istnieją. Konwencje typów są w `docs/schema.md`.
- `Service` wykonuje polecenia po kolei w osobnym wątku, a interfejs nie czeka na bazę. Aplikacja trzyma lekkie wiersze całego logu w pamięci i odświeża je po własnych zapisach.
- `save_qso` nadaje UUID i czas przed zapisem. Po błędzie New QSO zachowuje wpis, ale ponowny zapis dostaje nowe UUID.

## Goals / Non-Goals

**Goals:**
- Reguły logu (`Logbook`, `sync`, `contest`, `adif`) nie wiedzą, z jakiej bazy korzystają.
- Jeden zestaw testów scenariuszy dla obu baz.
- Decyzje, które nie zamykają drogi do pracy na żywo i offline.

**Non-Goals:**
- Wspólny generator SQL albo ORM.
- Kolumny i tabele potrzebne dopiero kolejnym zmianom.

## Decisions

### D1. Magazyn jako enum

`Log` trzyma `enum Store { Sqlite(SqliteStore), Postgres(PgStore) }`. Metody spoza cech trafiają do cechy, a `Store` przekazuje wywołania do wariantu małym makrem. `store.rs` dzieli się na `store/mod.rs` (cechy, enum, wspólne listy kolumn), `store/sqlite.rs` i `store/postgres.rs`.

- `Logbook<S>` z parametrem typu: parametr przeszedłby na `Service` i testy, a backend i tak jest znany dopiero w czasie działania.
- Sterownik `Any` w sqlx: odrzucony już w `add-log-core` D3 z powodu ograniczonych typów.

### D2. Osobny SQL dla każdej bazy

Każdy wariant ma własne zapytania. Wspólne pozostają listy kolumn i logika bez SQL: dopasowanie profili przy imporcie, plan synchronizacji, składanie `Qso` z wartości. Różnice:

| SQLite | PostgreSQL |
|---|---|
| `?` | `$1`, `$2`... |
| `IFNULL`, `MAX(warunek)` | `COALESCE`, `bool_or(warunek)` |
| `BEGIN IMMEDIATE` | blokady z D5 |
| `ORDER BY name` (porządek bajtów) | `ORDER BY name COLLATE "C"` |
| `IN (?, ?, ...)` | `= ANY($1)` |

`COLLATE "C"` jest potrzebne przy każdym sortowaniu po tekście. Inaczej kolejność zależałaby od ustawień serwera.

### D3. Schemat

Plik `migrations/postgres/0001_init.sql`, wersja 8, te same tabele, kolumny, ograniczenia, indeksy i widok co w SQLite.

- Typy: `uuid`, `timestamptz`, `boolean` dla `locked`, `bigint` dla częstotliwości i numerów łączności, `integer` dla pozostałych liczb, `double precision` dla mocy, `text`. Daty `YYYYMMDD` zostają tekstem, jak w SQLite.
- Czas jest przekazywany jako tekst: zapis przez `$n::text::timestamptz`, odczyt przez `to_char(qso_time AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS"Z"')`. Model trzyma czas jako tekst, więc biblioteka dat nie jest potrzebna. Warunki i sortowanie używają samej kolumny, żeby działał indeks.
- Niezmienność `log_meta.backend` pilnuje funkcja z triggerem.
- Tabele są w schemacie `public`, a połączenie ustawia `search_path` na `public`. Od PostgreSQL 15 tworzenie tabel wymaga tam uprawnień, więc `docs/postgresql.md` zaleca, żeby konto tworzące log było właścicielem bazy.
- Test porównuje kolumny tabel i widoku w obu bazach, więc schematy nie rozjadą się po cichu.

### D4. Otwieranie i tworzenie

`Log::create_postgres` i `Log::open_postgres` dostają `PgConfig` (serwer, port, baza, użytkownik, hasło, TLS). `LogInfo.path` zastępuje `LogLocation`: `File(PathBuf)`, `Postgres { host, port, database, user }` albo `Memory`. Hasła w nim nie ma, a `Debug` dla `PgConfig` je ukrywa.

Tworzenie działa w jednej transakcji z `pg_advisory_xact_lock` o stałym kluczu: sprawdzenie, że baza nie ma tabel poza schematami systemowymi, schemat, `schema_meta` i `log_meta`. Druga kopia czeka na blokadę i widzi gotowy log, więc dostaje błąd.

`probe_postgres` zwraca stan bazy (pusta, log, obca, nowszy schemat) w transakcji `READ ONLY`. Używają go „Sprawdź połączenie”, tworzenie i otwieranie. Jest osobnym poleceniem usługi i nie rusza otwartego logu.

Obsługiwane są wersje PostgreSQL 14 i nowsze.

### D5. Współbieżność

- Działania, które najpierw czytają, a potem piszą, blokują tylko to, o czym decydują. Synchronizacja z logiem terenowym bierze `LOCK TABLE qso_profile, qso IN SHARE ROW EXCLUSIVE MODE`, a import ADIF w trybie Auto i przyjęcie profili tylko `qso_profile`, więc długi import nie wstrzymuje zapisu QSO na innych stanowiskach. `insert_qso_if_new` używa blokady doradczej: chroni przed tym samym komunikatem WSJT-X odebranym przez dwie kopie. Odczyty działają cały czas.
- Zwykły zapis czeka na cudzą blokadę najwyżej 2 s (`lock_timeout`), a potem kończy się błędem „baza zajęta”. To pewna odpowiedź serwera, a nie utrata połączenia, więc nic nie zostało zapisane.
- Migawka logu i eksport działają w transakcji `REPEATABLE READ READ ONLY`, bo domyślny poziom pozwala dwóm odczytom zobaczyć różny stan.
- Edycja zapisuje wszystkie pola QSO, więc przy równoczesnej edycji wygrywa ostatni zapis. To świadome ograniczenie do czasu ochrony przed nadpisaniem.

### D6. Limity czasu i utrata połączenia

- Pula do 4 połączeń, ze sprawdzeniem połączenia przed użyciem. Dzięki temu następne działanie po przerwie samo łączy się ponownie.
- Limit łączenia: 5 s. Działania na jednym rekordzie: 10 s łącznie z ponowieniem (jedno zapytanie 5 s, każda z dwóch prób zapisu nowego QSO 2,5 s). W działaniach na wielu rekordach limit 30 s dotyczy pojedynczego zapytania, a nie całości.
- Limity są po stronie programu, bo `statement_timeout` serwera nie zadziała przy zerwanej sieci. Po utracie połączenia albo przekroczeniu limitu cała pula jest wymieniana, więc zawieszone połączenie nie wraca do użycia.
- Błędy sqlx są dzielone na nowe warianty `Error`: brak połączenia, odrzucone logowanie, błąd TLS, brak uprawnień (SQLSTATE 42501) i pozostałe. Aplikacja tłumaczy je na komunikaty.

### D7. Niepewny wynik zapisu

Nowe QSO jest zapisywane przez `INSERT ... ON CONFLICT (id) DO NOTHING`. Gdy połączenie padnie po wysłaniu zapytania, magazyn raz powtarza zapis z tym samym rekordem przez nowe połączenie. Zero wstawionych wierszy oznacza, że pierwszy zapis się udał. Gdy ponowienie też się nie uda, wynikiem jest `Error::SaveUnknown`, a komunikat każe sprawdzić log.

Błąd przed wysłaniem zapytania (np. nieudane łączenie) jest zwykłym brakiem połączenia: QSO na pewno nie zostało zapisane. Połączenie utracone po udanym zapisie, przy odczycie zapisanego QSO, też daje `SaveUnknown`.

### D8. TLS

Trzy tryby odpowiadają `verify-full`, `require` i `disable`. Trybu `prefer` nie ma, bo po cichu przechodzi na połączenie bez szyfrowania. Certyfikaty są sprawdzane w magazynie systemu (`tls-rustls-aws-lc-rs-native-roots`), więc działa też własny urząd dodany do systemu. Ta sama biblioteka kryptograficzna jest już w programie przez `reqwest`.

### D9. Ustawienia

Do ustawień dochodzą `postgres: Option<PgConnection>` (hasło jako `Secret`) i `last_backend`. `last_log` pozostaje ścieżką pliku. Program pamięta jedno połączenie; lista zapisanych połączeń może dojść później bez zmiany działania. Zapis następuje dopiero po udanym otwarciu.

### D10. Interfejs

Wybór PostgreSQL na ekranie startowym jest aktywny. „Utwórz log” otwiera okno połączenia w trybie tworzenia. Polecenie „Otwórz log z PostgreSQL…” na ekranie startowym i w menu Log otwiera to samo okno w trybie otwierania. Okno korzysta z mechanizmu okien dialogowych programu.

### D11. Testy

Testy scenariuszy w `crates/core/tests` tworzą log przez wspólną funkcję `common::logbook()`. Ze zmienną `OXILOG_TEST_POSTGRES` (adres bazy i konto z prawem tworzenia schematów) funkcja zakłada dla każdego testu osobny schemat o losowej nazwie i usuwa go po teście; do tego służy ukryte pole `PgConfig::schema`, w programie zawsze `public`. Osobne bazy wymagałyby konta z `CREATEDB`. Cały zestaw jest więc uruchamiany dwa razy: bez zmiennej i ze zmienną. Testy właściwe dla PostgreSQL bez zmiennej są pomijane z komunikatem. W CI serwer jest usługą w przebiegu na Linuksie. Zerwane połączenia i zgubioną odpowiedź testuje małe pośrednictwo TCP w teście, które przerywa ruch na żądanie.

## Ustalenia dla kolejnych zmian

Wyniki eksploracji z 2026-12-24. Nie są częścią tej zmiany. Kolejność:

1. **`add-postgres-sync`** (spisana): cudze zmiany na żywo, lokalna kopia, tryb offline i bufor nowych QSO. Zastępuje ponowienie zapisu z D7 buforem.
2. **Ochrona przed nadpisaniem** (niespisana): ostrzeżenie, gdy ktoś zmienił edytowane QSO. Prawdopodobnie wymaga numeru wersji w rekordzie; dodanie kolumny przed pierwszym wydaniem nie wymaga migracji.
3. **Wspólna numeracja w zawodach** (niespisana, otwarta): operator sprawdza regulaminy (numery wspólne, osobne dla pasma albo nadajnika, dopuszczalne luki). Rozważany wariant wspólny rezerwuje numer na serwerze, gdy operator zaczyna wpisywać znak, a po wyczyszczeniu wpisu zostawia go stanowisku.

## Risks / Trade-offs

- [Dwa zestawy SQL mogą się rozjechać] → Te same testy scenariuszy na obu bazach i test zgodności schematów.
- [Polecenia idą po kolei, więc przy zerwanej sieci każde czeka na swój limit] → Krótkie limity i osobny wątek. Pełne rozwiązanie da tryb offline.
- [Wczytanie całego logu przez wolne łącze trwa dłużej niż z pliku] → Lekkie wiersze czytane strumieniowo, jak dziś. Pomiar dopiero, gdy okaże się to problemem.
- [Kilka stanowisk w zawodach może nadać ten sam numer] → Ograniczenie opisane w `docs/postgresql.md` do czasu wspólnej numeracji.
- [Po niepewnym zapisie operator może sam utworzyć duplikat] → Automatyczne ponowienie i wyraźny komunikat. Ryzyko znika z buforem offline.
- [Domyślny tryb TLS nie zadziała z typowym serwerem domowym bez certyfikatu] → Błąd nazywa przyczynę, a tryb zmienia się w tym samym oknie. Bezpieczny wybór domyślny jest ważniejszy niż wygoda.

## Migration Plan

Nie dotyczy: istniejące logi SQLite działają bez zmian, a schemat PostgreSQL jest nowy.
