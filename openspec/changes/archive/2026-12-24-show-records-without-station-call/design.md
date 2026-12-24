# Projekt

## Context

`Logbook::import_adif_named` przy trybie Auto sprawdza rekordy przed zapisem i przerywa na pierwszym bez znaku: `Error::MissingStationCall { record }`. `on_error` w `state.rs` zamienia błąd na `ImportStage::Failed(String)`. Ten etap, w odróżnieniu od `Done`, nie ma problematycznych wpisów, więc `adif_import_dialog` nie pokazuje przycisku. Rekordy pliku są w chwili błędu dostępne w `ImportStage::Running`.

## Goals / Non-Goals

**Goals:**

- Operator widzi od razu wszystkie rekordy, które blokują plik.
- Ten sam przycisk i to samo okno co po udanym imporcie.

**Non-Goals:**

- Zmiana zasady, że Auto odrzuca cały plik.
- Edycja rekordów w programie.

## Decisions

### D1. Błąd niesie numery wszystkich rekordów

`Error::MissingStationCall { records: Vec<usize> }`, z numerami od 1 w kolejności z pliku; lista nigdy nie jest pusta. Rdzeń nadal sam decyduje, który rekord nie ma znaku. Odrzucone: ponowne sprawdzanie rekordów w aplikacji, bo reguła byłaby w dwóch miejscach.

### D2. Etap `Failed` z problematycznymi wpisami

`ImportStage::Failed { error: String, problems: Problems }`. Przy `MissingStationCall` wpisy powstają z rekordów etapu `Running`, z komentarzem w języku interfejsu; przy każdym innym błędzie lista jest pusta. Widok używa istniejącego `problems_button`, który przy pustej liście nic nie pokazuje. Okno wpisów, kopiowanie, zapis i limit 500 działają bez zmian.

Komentarz używa istniejącego wzoru „rekord N: przyczyna” (`adif-report-rejected-line`) z nową przyczyną `adif-reject-no-station-call`.

### D3. Tylko rekordy bez znaku stacji

Do logu nie trafia cały plik, ale lista wszystkich rekordów nie pomogłaby znaleźć przyczyny. Rekordy z innymi wadami (np. bez emisji) i duplikaty nie blokują pliku i pokazuje je dopiero podsumowanie udanego importu.

Odrzucone: import pozostałych rekordów i pokazanie tych bez znaku jako odrzuconych. Specyfikacja celowo wymaga odmowy całego pliku, a plik programu, który nie zapisuje znaku stacji, zwykle nie ma go w żadnym rekordzie. Właściwą drogą jest wtedy wskazanie profilu, co podpowiada komunikat.

### D4. Komunikat i Dziennik

`error-missing-station-call` podaje liczbę rekordów i numer pierwszego, np. „Rekordy bez pola STATION_CALLSIGN: 2, pierwszy to rekord 17. Import Auto wymaga znaku stacji w każdym rekordzie; wybierz Profil QSO, aby zaimportować ten plik.” Wpis ERROR ma tę samą treść, dotychczasową drogą błędów. Numerów pozostałych rekordów w Dzienniku nie ma, bo pokazuje je okno.

## Risks / Trade-offs

- [Plik bez znaku stacji w żadnym z wielu tysięcy rekordów] → wpisy kopiują te rekordy do pamięci raz, tak jak dziś duplikaty przy ponownym imporcie, a pole pokazuje pierwsze 500.
- [Zapisany plik z wpisami zawiera tylko rekordy bez znaku] → README wyjaśnia, że znak trzeba dopisać w pliku źródłowym albo wskazać profil, bo reszta pliku też nie została zaimportowana.
