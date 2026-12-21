## Why

Operator ma zapisane łączności zawodnicze w profilu QSO. Do zgłoszenia wyniku potrzebuje pliku Cabrillo z kategorią udziału i wierszami QSO sformatowanymi według wymagań organizatora.

## What Changes

- Dodać polecenie **Contest → Eksportuj Cabrillo…** i okno wyboru profilu, kategorii i pozostałych wymaganych danych zgłoszenia.
- Opisać wymagania eksportu w definicjach zawodów. Objąć sześć dostarczanych wariantów: CQ WW CW i SSB, ARRL DX CW i SSB, IARU HF oraz SP DX.
- Tworzyć plik Cabrillo 3.0 z zapisanych raportów, numerów i tekstów obu stron. Wskazywać konkretne braki przed zapisem.

## Capabilities

### New Capabilities

- `cabrillo-export` — przygotowanie, walidacja i lokalny zapis zgłoszenia dla jednego profilu zawodniczego.

## Impact

Menu aplikacji, dialog PL/EN, rdzeń eksportu, definicje RON w katalogu contests oraz Dziennik programu. Eksport korzysta z istniejących danych QSO.
