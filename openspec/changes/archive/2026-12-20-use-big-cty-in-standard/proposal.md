# Propozycja równoległej obsługi CTY i Big CTY

## Why

HLog korzysta dziś z jednej listy Country Files we wszystkich trybach. Big CTY obejmuje więcej pełnych znaków potrzebnych w codziennym logowaniu, a tryb Contest potrzebuje dotychczasowej listy używanej do klasyfikacji zawodów.

## What Changes

- Tryb Standard korzysta z Big CTY, a Contest z CTY. Obie listy są wczytywane i aktualizowane niezależnie, a wybór aktywnego źródła wynika z trybu pracy.
- Gdy lista właściwa dla trybu jest niedostępna, HLog informuje o braku tej listy i pozwala zapisać QSO bez automatycznych danych DXCC. Ostatnia poprawna kopia właściwego źródła jest dostępna offline.
- Zmiana źródła generuje jeden wpis INFO w Dzienniku programu, widoczny też na konsoli. Okno DXCC pokazuje nazwę źródła również przy braku dopasowania lub lokalnej kopii.
- Dodać porównawczy test czasu wyszukiwania po wczytaniu obu list, na tym samym zestawie znaków, oraz dokument `docs/zrodla-danych-dxcc.md` z opisem obu źródeł i poleceniem uruchomienia pomiaru.
- Przełączenie listy wpływa na bieżący podgląd i nowe przypisania. Wcześniej zapisane pola DXCC, CQ i ITU pozostają danymi danego QSO.

## Capabilities

### New Capabilities

### Modified Capabilities

- `dxcc-data` — dwie listy Country Files, wybór według trybu pracy i dostępność offline.
- `dxcc-window` — widoczna nazwa aktywnego źródła i natychmiastowa aktualizacja po przełączeniu.
- `app-log` — wpis INFO po zmianie źródła DXCC.

## Impact

- `crates/app` — pobieranie i kopie obu list, obsługa trybu pracy, konsola i Dziennik oraz wszystkie funkcje klasyfikujące znak.
- `crates/core` — test porównawczy obu list na lokalnych plikach wzorcowych oraz utrzymanie dotychczasowych reguł klasyfikacji.
- Dokument źródeł DXCC w `docs/` i odsyłacz w README. Wcześniejsza propozycja `explain-dxcc-callsign-matches` dotyczy reguły dopasowania pojedynczego znaku. Nazwa listy z tej zmiany jest odrębną informacją w tym samym oknie.
- [Big CTY w Country Files](https://www.country-files.com/big-cty/), [Kanał wydań Big CTY](https://www.country-files.com/category/big-cty/feed/).
