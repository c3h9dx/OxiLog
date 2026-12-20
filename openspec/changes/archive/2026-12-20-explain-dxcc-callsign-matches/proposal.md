# Propozycja objaśniania dopasowań DXCC i poprawki dla /MM i /AM

## Why

Po wpisaniu `KL7` okno DXCC pokazuje Alaskę, a po wpisaniu pełnego `KL7S` lub `KL7AR` pokazuje USA. Lokalny `cty.json` pobrany 18 grudnia 2026 r. i plik testowy przypisują oba znaki wprost do USA. Okno pokazuje główny prefiks kraju, lecz pomija informację o regule dopasowania. Przegląd wykazał też osobną rozbieżność ze specyfikacją. Dokładny wpis `=RA0LQ/MM` omija wykluczenie stacji morskiej.

## What Changes

- W oknie DXCC przy znaku z New QSO pokaż źródło dopasowania z Country Files. Rozróżnij pełny znak, pasujący prefiks oraz prefiks użyty z części znaku łamanego. Gdy wyjątek zmienia podmiot względem prefiksu, pokaż także różnicę.
- Zachowaj pierwszeństwo udokumentowanych wyjątków pełnego znaku i ich stref podczas podglądu i zapisu. Brzmienie znaku ani sam adres z katalogu nie rozstrzygają QTH konkretnego QSO.
- Zastosuj regułę `/MM` i `/AM` przed wyszukiwaniem pełnego znaku w klasyfikacji DXCC. Utrzymaj osobną klasyfikację zawodów CQ WW.
- Rozszerz testy na wyjątki przenoszące znak między podmiotami, strefy, znaki łamane, oddzielenie WAE i zgodność danych podglądu z zapisanym QSO. Przy rozbieżności z potwierdzonym QTH operator może skorygować rekord w Edycji QSO.

Automatyczna zmiana istniejącego logu i wprowadzanie ręcznych zamian znaków do Country Files są poza zakresem.

## Capabilities

### New Capabilities

### Modified Capabilities

- `dxcc-data` — pierwszeństwo wykluczenia `/MM` i `/AM` w klasyfikacji DXCC, zgodność rozpoznania z zapisem QSO.
- `dxcc-window` — informacja o tym, jaka reguła Country Files dała pokazany wynik.

## Impact

- `crates/core/src/dxcc.rs` — wynik dopasowania z informacją o regule, wykonanie sprawdzenia `/MM` i `/AM` we właściwym trybie oraz regresje.
- `crates/app/src/dxcc_view.rs` i tłumaczenia pl/en — źródło wyniku w podglądzie New QSO. Test ścieżki zapisu sprawdzi dane DXCC, kontynentu i stref używane przez statystyki.
- [Opis wyjątków i nadpisań Country Files](https://www.country-files.com/cty-dat-format/)
