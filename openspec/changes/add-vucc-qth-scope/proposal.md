# Propozycja: zakres QTH i dane kwalifikacji w VUCC

## Why

Po zmianie `add-vucc-award` wynik VUCC jest zawsze wstępny, bo obejmuje QSO ze wszystkich własnych QTH. Operator nie może ograniczyć go do QTH mieszczących się w limicie odległości dyplomu. Nie może też poprawić części danych, od których zależy zaliczenie QSO: pochodzą tylko z importu.

## What Changes

- **Dane kwalifikacji w Edycji QSO:** pasmo i częstotliwość odbioru (`BAND_RX`, `FREQ_RX`) oraz lokatory graniczne korespondenta (`VUCC_GRIDS`). Propagację i nazwę satelity dodaje już `add-vucc-award`.
- **Zakres QTH:** widok VUCC pogrupuje własne pozycje według profilu i własnego lokatora. Operator wybierze jedną albo kilka pozycji i poświadczy, że mieszczą się w limicie: 200 km dla 50–1296 MHz i Satellite albo okrąg o średnicy 300 m od 2,3 GHz. Poświadczony wynik nie jest oznaczony jako wstępny. Poświadczenie trwa do końca sesji i znika po zmianie wybranych pozycji.
- Poza zakresem: geokodowanie adresów, automatyczne sprawdzanie odległości z lokatorów, składanie wniosków i pobieranie przyznanych kredytów ARRL.

## Capabilities

### New Capabilities

### Modified Capabilities

- `awards`: wybór i poświadczenie zakresu własnych QTH w VUCC.
- `qso-logging`: dane kwalifikacji VUCC w Edycji QSO.

## Impact

- `crates/core`: nowe pola w `QsoEdit` i ich zapis w kolumnach `qso`. Bez zmian schematu: kolumny powstają w `add-vucc-award`.
- `crates/app`: pola w Edycji QSO, wybór pozycji i poświadczenie w widoku VUCC, teksty pl/en.
- `README.md` i `docs/awards.md`: dane kwalifikacji i zakres QTH.
- Zależność: wdrożyć i zarchiwizować po `add-vucc-award`.
