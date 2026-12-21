# Zadania

## 1. Plik SOTA w core

- [x] 1.1 Moduł `sota.rs` z czystymi funkcjami: emisja SOTA, pasmo (częstotliwość w MHz na liczbach całkowitych, tabela SOTA i dolna granica innych pasm), notatka z `COMMENT` (apostrof zamiast cudzysłowu, spacja zamiast CR i LF, cudzysłów przy przecinku lub tabulatorze), wiersz V2 z datą `DD/MM/YY` i czasem `HHMM` oraz powody pominięcia (`no station callsign`, `space in callsign`). Testy: wiersze aktywacji, łowu i S2S ze specyfikacji, `7.0MHz`, `14.062MHz`, `145.5MHz`, `144MHz` dla 2M i `70.0MHz` dla 4M bez częstotliwości, USB → SSB, FT8 → Data, DMR → DV, PHONE → Other, notatki z przecinkiem i cudzysłowem, pominięcia.
- [x] 1.2 `Logbook::export_sota_file(ids, path)` przez `export_rows`: tylko QSO z `MY_SOTA_REF` lub `SOTA_REF`, kolejność czasu, CR LF, usunięcie pliku po błędzie i przy zerze wierszy. Wynik z liczbą zapisanych, listą pominiętych i szczytami w kilku dniach UTC. Żądanie usługi `ExportSota` i odpowiedź `SotaExported`. Testy integracyjne: szczyt z profilu i nadpisany w QSO, QSO bez referencji poza plikiem, zakres po identyfikatorach, ten sam szczyt w dwa dni i różne szczyty w różne dni, brak pliku przy zerze QSO SOTA i przy błędzie zapisu.

## 2. Menu, okno i komunikaty

- [x] 2.1 `Command::ExportSota` (wymaga logu) w menu Dyplomy na pasku (`menubar.rs`) i w menu macOS (`menu_macos.rs`). Okno zakresu (cały log albo widoczne) i okno zapisu z nazwą `<log>-sota-RRRR-MM-DD.csv` (rozszerzony `default_file_name`). Klucze PL i EN: pozycja menu, tytuł okna, komunikaty `sota-exported`, `sota-none`, `sota-multi-day`, `sota-io`. Uaktualnić test menu Dyplomy (dwie pozycje, nieaktywne bez logu) i dodać test domyślnej nazwy pliku.
- [x] 2.2 Obsługa odpowiedzi: komunikat o zapisie przez `core.info`, ostrzeżenie o aktywacji w kilku dniach jako WARN na pasku i w Dzienniku, `sota-none`, błąd zapisu jako ERROR. Angielski WARN w Dzienniku dla każdego pominiętego QSO, źródło `sota`. Testy aplikacji: eksport całego logu i widocznych QSO, liczba pominiętych w komunikacie, wpis WARN `SOTA export skipped QSO with … : no station callsign`, ostrzeżenie dla SP/BZ-001 w dwa dni, brak treści komentarza we wpisach Dziennika.

## 3. Komentarz do QSO

- [x] 3.1 Kolumna `qso.comment` w `0001_init.sql` i w widoku w `0008_adif_extra.sql`; pole `comment` w `NewQso`, `QsoEdit`, `Qso`; zapis, edycja i odczyt w `store.rs`; walidacja (trim, CR i LF na spację, pusty = brak). Import ADIF mapuje `COMMENT` na kolumnę, eksport zapisuje go z kolumny. Eksport SOTA bierze notatkę z kolumny. Testy: zapis i edycja komentarza, usunięcie, brak `COMMENT` w polach dodatkowych, eksport jednego `COMMENT`, zmiana komentarza po wysłaniu do Club Log bez `M`, schemat z kolumną. Testy ADIF, które używały `COMMENT` jako pola dodatkowego, przejść na `NOTES`.
- [x] 3.2 Pole Komentarz w New QSO (układ Standard, po QTH) i w Edycji QSO, klucze PL i EN `field-comment`, czyszczenie po zapisie. Test aplikacji: zapis z komentarzem, puste pole po zapisie, poprawka w Edycji QSO.
- [x] 3.3 Dokumentacja: `docs/schema.md`, `docs/review-schematu-adif.md` (liczby mapowań i kolumn), README (pola dodatkowe, notatka SOTA), `docs/club-log.md` i `docs/eqsl.md` (komentarz nie jest wysyłany).

## 4. Dokumentacja i weryfikacja

- [x] 4.1 Opisać eksport w README: menu, zakres, format pliku, emisje, pasma, notatki, pominięcia, ostrzeżenie o kilku dniach i przykład wpisów Dziennika. Uruchomić `cargo test --workspace`, clippy i `openspec validate add-sota-csv-export --strict`. Ręcznie wgrać plik testowy w bazie SOTA (podgląd przed zapisem) i sprawdzić, że nie ma błędów.
