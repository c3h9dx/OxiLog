# Propozycja: zakres QTH w VUCC

## Why

Po zmianie `add-vucc-award` wynik VUCC jest zawsze wstępny, bo obejmuje QSO ze wszystkich własnych QTH. Operator nie może ograniczyć go do QTH mieszczących się w limicie odległości dyplomu.

## What Changes

- **Zakres QTH:** widok VUCC pogrupuje własne pozycje według profilu i własnego lokatora. Operator wybierze jedną albo kilka pozycji i poświadczy, że mieszczą się w limicie: 200 km dla 50–1296 MHz i Satellite albo okrąg o średnicy 300 m od 2,3 GHz. Poświadczony wynik nie jest oznaczony jako wstępny. Poświadczenie trwa do końca sesji i znika po zmianie wybranych pozycji.
- Poza zakresem: geokodowanie adresów, automatyczne sprawdzanie odległości z lokatorów, składanie wniosków i pobieranie przyznanych kredytów ARRL.

## Capabilities

### New Capabilities

### Modified Capabilities

- `awards`: wybór i poświadczenie zakresu własnych QTH w VUCC.

## Impact

- `crates/app`: wybór pozycji i poświadczenie w widoku VUCC, teksty pl/en.
- `README.md` i `docs/awards.md`: zakres QTH.
- Zależność: wdrożyć i zarchiwizować po `add-qso-propagation-entry`, które dodaje edycję danych kwalifikacji i własne lokatory graniczne w Profilu QSO.
