# Proposal

## Why

Eksport ADIF nie zawiera nazwy Profilu QSO. Po imporcie w Auto profile dostają nazwy utworzone ze znaku, lokatora albo zawodów, a profile o tych samych danych stacji, np. „SP DX 2025” i „SP DX 2026”, zlewają się w jeden. Program liczy duplikaty, numery i wynik zawodów według profilu, więc takie połączenie je psuje.

## What Changes

- Eksport ADIF zapisuje nazwę profilu w polu programu `APP_OXILOG_PROFILE_NAME`. QSO bez profilu nie ma tego pola.
- Import w Auto dopasowuje profil po danych stacji i nazwie z pliku, a nowy profil dostaje tę nazwę.
- Rekordy bez tego pola, np. z innych programów, działają jak dotąd.
- Przy imporcie do wskazanego profilu nazwa z pliku jest pomijana.

Poza zakresem:

- pełne odtworzenie logu: identyfikatory, blokada profilu, profile bez QSO, oznaczenie nadpisań, lista operatorów i daty pobrania potwierdzeń,
- sprawdzanie zgodności profili i przerywanie importu z powodu różnic,
- wybór, czy eksport ma zawierać nazwę profilu.

## Capabilities

### New Capabilities

Brak.

### Modified Capabilities

- `adif-exchange`: nazwa profilu w eksporcie, dopasowanie i nazwa profilu w imporcie Auto.

## Impact

- **Rdzeń** (`crates/core`): odwzorowanie ADIF, eksport, wybór profilu w imporcie Auto.
- **Program** (`crates/app`): opis trybu Auto w oknie importu, tłumaczenia pl i en.
- **Baza, ustawienia, API synchronizacji, wysyłka do serwisów i zależności:** bez zmian.
- **Prywatność:** nazwy profili widzi każdy, kto dostanie wyeksportowany plik.
- **Dokumentacja:** `README.md`, „Import i eksport ADIF”.
- **Kolejność:** po `trim-station-fields`, która ustala 16 pól stacji i zmienia to samo wymaganie o dopasowaniu.
