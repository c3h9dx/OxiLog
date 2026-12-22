# Proposal

## Why

Band Mapa pokazuje spoty we wszystkich emisjach naraz. Operator, który pracuje np. tylko na CW, widzi też stacje z fonii i emisji cyfrowych, a w tłoku ich podpisy wypierają te, których szuka. Lista emisji do wyboru ma być jedna dla całego programu i dopasowana do operatora, bo w przyszłości skorzysta z niej też Edycja QSO.

## What Changes

- Nad skalą Band Mapy pojawia się lista wyboru emisji. Skala pokazuje tylko spoty pasujące do wyboru.
- Pozycje listy: wszystkie emisje, grupy Fonia i Cyfrowe oraz emisje zaznaczone w Ustawieniach. Domyślnie wybrane są wszystkie.
- Ustawienia dostają kartę „Emisje”: operator zaznacza na niej emisje, które program ma pokazywać na listach wyboru. Domyślnie zaznaczone są CW, SSB, AM, FM, FT8, FT4, RTTY, PSK31, JT65, Q65 i MSK144.
- Lista z Ustawień jest wspólna dla całego programu. W tej zmianie korzysta z niej tylko Band Mapa.
- Spot bez emisji pasuje do każdego wyboru.
- Wybór jest wspólny dla wszystkich pasm i zapamiętany po zamknięciu programu.

Poza zakresem: lista emisji w Edycji QSO i New QSO (pole emisji zostaje tekstowe), dopisywanie własnych nazw emisji, zmiana kolejności listy, filtr emisji w oknie Cluster, wybór kilku pozycji naraz, osobny filtr dla każdego pasma, podążanie filtra za emisją radia oraz zmiana sposobu ustalania emisji spotu.

## Capabilities

### New Capabilities

Brak.

### Modified Capabilities

- `app-settings`: nowa karta Emisje i wspólna lista emisji do wyboru.
- `band-map`: nowy filtr emisji; wymaganie „Spoty na skali” dostaje wyjątek dla spotów niepasujących do filtra.

## Impact

- **Program** (`crates/app`): wybór spotów i lista w `bandmap.rs`; lista emisji w `settings.rs`; karta w `ui.rs` i `state.rs`; komunikaty w `app.rs`; teksty w `pl.ftl` i `en.ftl`.
- **Rdzeń** (`crates/core`): katalog znanych emisji w `band.rs`.
- **Ustawienia:** nowa lista emisji i nowe pole w sekcji Band Map; ich brak w pliku oznacza emisje domyślne i brak filtra.
- **Baza i zależności:** bez zmian.
- **Dokumentacja:** `README.md`, część „DX Cluster” i opis karty Emisje.
- **Kolejność archiwizacji:** ukończona, jeszcze niezarchiwizowana zmiana `add-bandmap-clear-menu` zmienia to samo wymaganie „Spoty na skali”. Trzeba ją zarchiwizować przed tą zmianą. Tekst w tej propozycji zawiera już jej wyjątek.
