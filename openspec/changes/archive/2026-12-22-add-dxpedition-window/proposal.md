# Proposal

## Why

Operator planuje pracę pod ekspedycje DX, a dziś musi szukać ich poza programem i sam pamiętać, które znaki do nich należą. ADXO (NG3K) publikuje zapowiedzi i trwające ekspedycje w kanale RSS, więc OxiLog może je pokazać i wskazać tę, której znak pojawił się właśnie w Clusterze.

## What Changes

- Nowe okno robocze **DX-pedition** w menu Okno, z tabelą ekspedycji: podmiot, znak (jeśli jest znany) i zakres dat.
- Tabela obejmuje ekspedycje trwające i zaczynające się w ciągu 60 dni, od najwcześniejszej daty rozpoczęcia. Trwające bez znanego znaku są pomijane.
- Trwające ekspedycje są zaznaczone. Ekspedycja, której znak jest w spotach Clustera, jest dodatkowo wyróżniona.
- Program pobiera kanał RSS ADXO w tle raz na dobę, tylko przy włączonym ustawieniu „Łącz się z internetem”, i trzyma lokalną kopię.
- Próby pobrania, aktualizacje i pominięte wpisy trafiają do Dziennika.

Poza zakresem: oznaczanie krajów, których nie ma w logu, oznaczanie spotów ekspedycji w Clusterze i na Band Mapie, powiadomienia, opis ekspedycji (pasma, emisje, QSL), inne źródła niż ADXO i osobne tabele ADXO dla zawodów.

## Capabilities

### New Capabilities

- `dxpeditions`: okno DX-pedition, lista ekspedycji z ADXO, zaznaczenie trwających i wyróżnienie tych, których znak jest w spotach.

### Modified Capabilities

- `app-log`: wpisy o próbach pobrania i o aktualizacji danych obejmują także ekspedycje z ADXO.

## Impact

- **Program** (`crates/app`): nowy zbiór danych i odczyt RSS (`dxpedition.rs`), nowe okno (`dxpedition_view.rs`), nowy rodzaj okna w `settings.rs`, `windows.rs`, `dock.rs` i `ui.rs`, subskrypcja i stan w `app.rs`, teksty w `pl.ftl` i `en.ftl`.
- **Sieć:** jedno zapytanie na dobę do `https://www.ng3k.com/adxo.xml` (około 22 KB), bez danych użytkownika.
- **Dysk:** kopia `cache/adxo.json` obok pozostałych kopii.
- **Zależności:** bez nowych; `quick-xml` i `reqwest` już są w programie.
- **Baza i rdzeń:** bez zmian.
- **Dokumentacja:** `README.md`.
- `add-station-presence` i `add-vucc-award` nie zmieniają tych samych wymagań.
