# Propozycja wpisów o pobieraniu danych z internetu w Dzienniku

## Why

Pobieranie CTY, Big CTY i pogody kosmicznej odbywa się w tle bez śladu w Dzienniku programu. Operator nie wie, czy program próbował pobrać dane, czy próba się udała i kiedy lokalne kopie zostały zaktualizowane. Utrudnia to diagnozę braku listy krajów albo nieaktualnych wartości K i SFI.

## What Changes

- Każda próba pobrania zbioru CTY, Big CTY i pogody kosmicznej, także ponowienie po błędzie, dodaje do Dziennika wpis INFO z nazwą zbioru.
- Udane pobranie CTY i Big CTY dodaje wpis INFO o aktualizacji listy: liczba krajów, dla Big CTY identyfikator wydania, oraz zapis kopii lokalnej.
- Udane pobranie pogody kosmicznej dodaje wpis INFO z nowymi wartościami indeksu K i SFI.
- Nieudana próba (błąd sieci, odrzucone dane) dodaje wpis WARN z przyczyną i terminem następnej próby. Nieudany zapis kopii lokalnej dodaje wpis WARN.
- Wczytanie kopii lokalnej przy starcie dodaje wpis INFO z datą pobrania tej kopii.
- Wpisy trafiają też na konsolę, jak wszystkie wpisy Dziennika. Zmiana nie dotyczy harmonogramu ani zawartości zapytań.

## Capabilities

### New Capabilities

### Modified Capabilities

- `app-log` — nowe wymaganie: wpisy o pobieraniu danych z internetu i aktualizacji kopii.

## Impact

- `crates/app/src/online.rs` — pętla zbiorów zgłasza próby, sukcesy, błędy i wczytanie kopii do `applog`.
- `crates/app/src/cty.rs`, `crates/app/src/space_weather.rs` — opis nowych wartości każdego zbioru do wpisu.
- Teksty wpisów w `locales/pl.ftl` i `locales/en.ftl`.
- README (sekcje Dziennik programu i Dane z internetu) oraz `docs/zrodla-danych-dxcc.md`.
- Zależy od zmiany `use-big-cty-in-standard` (zbiór Big CTY); należy ją zarchiwizować wcześniej.
