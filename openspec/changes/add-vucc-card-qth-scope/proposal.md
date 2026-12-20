# Propozycja: lokatory z karty i zakres QTH w VUCC

## Why

Po zmianie `add-vucc-award` VUCC liczy lokatory z logu i z LoTW, a wynik jest zawsze wstępny. Operator nie może jeszcze zaliczyć lokatora ze sprawdzonej karty QSL, poprawić danych kwalifikacji QSO ani ograniczyć wyniku do QTH mieszczących się w limicie odległości dyplomu. Bez tego VUCC nie pokazuje wyniku, który operator mógłby zgłosić.

## What Changes

- **Lokatory z karty:** Edycja QSO pozwoli zapisać lokator albo listę z granicy pól, sprawdzone na karcie QSL. Cofnięcie otrzymania karty usunie ten lokator, a zmiana znaku, czasu albo pasma oznaczy dane karty i LoTW do ponownej weryfikacji.
- **Dane kwalifikacji VUCC w Edycji QSO:** propagacja (`PROP_MODE`), pasmo odbioru (`BAND_RX`), lokatory graniczne korespondenta (`VUCC_GRIDS`) oraz znaczniki `APP_OXILOG_AIRBORNE` i `APP_OXILOG_LASER`. Pola są zapisywane w kolumnach QSO dodanych w `add-vucc-award`, więc eksport ADIF je zawiera.
- **Zakres QTH:** widok VUCC pogrupuje własne pozycje według profilu i lokatora własnego. Operator wybierze jedną albo kilka pozycji i poświadczy, że mieszczą się w limicie: 200 km dla 50–1296 MHz i Satellite albo okrąg o średnicy 300 m od 2,3 GHz. Poświadczony wynik nie jest oznaczony jako wstępny. Poświadczenie trwa do końca sesji i znika po zmianie wybranych pozycji.
- Poza zakresem: geokodowanie adresów, automatyczne sprawdzanie odległości z lokatorów, składanie wniosków i pobieranie przyznanych kredytów ARRL.

## Capabilities

### New Capabilities

### Modified Capabilities

- `awards` — wybór i poświadczenie zakresu własnych QTH w VUCC oraz dane kwalifikacji VUCC w Edycji QSO.
- `qsl-confirmations` — lokatory ze sprawdzonej karty QSL i ponowna weryfikacja lokatorów potwierdzeń po zmianie QSO.

## Impact

- `crates/core` — zapis i usuwanie wierszy `CARD` w tabeli `qso_grid_confirmation`, ustawianie `needs_review` przy edycji QSO, zapis pól kwalifikacji w kolumnach `qso`. Bez zmian schematu: tabela i kolumny powstają w `add-vucc-award`.
- `crates/app` — pola w Edycji QSO, wybór pozycji i poświadczenie w widoku VUCC, unieważnianie poświadczenia, teksty pl/en.
- `README.md` i `docs/awards.md` — lokatory z karty, dane kwalifikacji i zakres QTH.
- Zależność: wymaga wdrożenia `add-vucc-award`. Archiwizować po niej, bo delta `awards` rozszerza wymagania VUCC z tamtej zmiany.
