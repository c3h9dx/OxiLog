# Propozycja: uporządkowana kolejność kolumn QSO

## Why

Kolumny tabeli `qso` stoją w kolejności, w jakiej powstawały kolejne funkcje. Pola `my_*` są w środku, a pola korespondenta, zawodów i potwierdzeń są rozrzucone po obu ich stronach. Utrudnia to czytanie schematu i przeglądanie logu w narzędziach SQLite. Przed pierwszym wydaniem można to poprawić bez migracji.

## What Changes

- **Grupy w `qso`:** kolumny są ułożone w opisane komentarzami grupy: łączność, zawody, korespondent, referencje, notatka, pogoda kosmiczna, karta QSL, LoTW, eQSL, Club Log, własna stacja, dodatkowe pola ADIF. Pola `my_*` są na końcu, a za nimi stoi tylko `adif_extra`.
- **Ta sama kolejność w widoku:** `qso_effective` ma kolumny w takiej samej kolejności jak `qso`.
- **Profil QSO:** `contest_id` stoi w `qso_profile` przed polami `my_*`, a nie za nimi.
- **Jeden plik SQL:** cały schemat jest w `0001_init.sql`, a pliki 0002–0008 znikają. Dziś dopisują kolumny na końcu tabeli, więc bez tego `my_*` nie mogą być na końcu. Numer wersji schematu zostaje 8.
- **BREAKING:** program nie otworzy logów deweloperskich w wersji schematu 1–7. Logi w wersji 8 działają dalej, ale zachowują starą kolejność kolumn.
- Poza zakresem: nazwy, typy, ograniczenia i znaczenie kolumn, nowe kolumny, kolejność pól w oknach programu i w eksporcie ADIF.

## Capabilities

### New Capabilities

### Modified Capabilities

Żadne wymaganie się nie zmienia: kolejność kolumn i podział schematu na pliki to szczegóły implementacji (`skip_specs: true`).

## Impact

- `crates/core/migrations/sqlite/`: nowa treść `0001_init.sql`, usunięte pliki 0002–0008.
- `crates/core/src/migrate.rs` i `schema_tests.rs`: jedna migracja, usunięte testy przejścia ze starych wersji, nowe testy kolejności i indeksów.
- `docs/schema.md` i `openspec/config.yaml`: opis schematu w jednym pliku.
- Bez zmian w zapytaniach programu: wszystkie czytają i zapisują kolumny po nazwach. Bez zmian w działaniu, więc bez wpisów do Dziennika.
