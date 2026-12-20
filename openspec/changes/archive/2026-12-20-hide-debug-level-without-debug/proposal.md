# Propozycja: bez pozycji DEBUG w filtrze Dziennika bez `--debug`

## Why

Filtr progu w oknie Dziennik zawsze oferuje DEBUG, INFO, WARN i ERROR. Bez argumentu `--debug` wpisy DEBUG w ogóle nie powstają, więc pozycja DEBUG w filtrze jest zbędna: pokazuje to samo co INFO i sugeruje, że takie wpisy mogą się pojawić.

## What Changes

- Bez `--debug` filtr progu w oknie Dziennik ma tylko pozycje INFO, WARN i ERROR. Domyślny próg pozostaje INFO.
- Z `--debug` filtr działa jak dotąd: DEBUG, INFO, WARN, ERROR, domyślnie DEBUG.

## Capabilities

### New Capabilities

Brak.

### Modified Capabilities

- `app-log`: wymaganie „Okno Dziennik” odsyła po listę progów do nowego wymagania „Progi filtra Dziennika”, w którym lista zależy od tego, czy program uruchomiono z `--debug`.

## Impact

- `crates/app/src/ui.rs` (okno Dziennik) i `crates/app/src/applog.rs` (lista poziomów do filtra), test w `crates/app/src/app.rs` albo `applog.rs`.
- Bez zmian we wpisach Dziennika: zmienia się tylko lista w filtrze, nie powstaje ani nie znika żaden wpis.
