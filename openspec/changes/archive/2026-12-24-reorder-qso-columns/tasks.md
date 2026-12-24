# Zadania

## 1. Schemat

- [x] 1.1 Przepisać `0001_init.sql`: `qso`, `qso_profile` i `qso_effective` w kolejności z D1, z komentarzami grup i wszystkimi siedmioma indeksami; usunąć pliki 0002–0008 i zostawić w `SQLITE_MIGRATIONS` jeden wpis w wersji 8 (D2, D3). Weryfikacja: jednorazowe porównanie z dotychczasowym schematem z gita pokazuje te same kolumny, typy, `NOT NULL`, wartości domyślne, `CHECK`, indeksy, triggery i pozostałe tabele; różni się tylko kolejność.
- [x] 1.2 Dostosować testy w `migrate.rs` i `schema_tests.rs` (D4): usunąć przejścia ze starych wersji, dodać test dokładnej kolejności kolumn `qso`, `qso_profile` i `qso_effective` z polami `my_*` na końcu i `adif_extra` za nimi, test listy indeksów oraz dziedziczenie i nadpisanie `contest_id` w widoku. Weryfikacja: testy `migrate` i `schema_tests` w `oxilog-core` przechodzą.
- [x] 1.3 Zaktualizować dokumentację: w `docs/schema.md` wersję 8 w jednym pliku zamiast historii wersji, tabelę kolumn `qso` w kolejności i grupach z D1, pełną listę indeksów (brakuje `qso_call_band_profile` i `qso_profile_call`), usunięte dopiski „Od wersji N” oraz zdanie o czytaniu kolumn po nazwach; w `openspec/config.yaml` zasadę, że tabele i widok są w `0001_init.sql`; w `station_fields.rs` komentarz o dodawaniu pola. Weryfikacja: kolejność kolumn w dokumencie zgadza się z `PRAGMA table_info(qso)`, a wyszukanie nazw plików 0002–0008 poza archiwum i tą zmianą nic nie znajduje.

## 2. Sprawdzenie całości

- [x] 2.1 Otworzyć kopię istniejącego logu w wersji 8 i nowy log: lista QSO, zapis i edycja QSO działają w obu. Weryfikacja: test na bazie utworzonej ze starych plików SQL z gita albo ręcznie w programie na kopii pliku.
- [x] 2.2 Uruchomić `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate reorder-qso-columns --strict`. Weryfikacja: wszystkie trzy przechodzą.
