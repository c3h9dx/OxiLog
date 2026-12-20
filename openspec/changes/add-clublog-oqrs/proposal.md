# Proposal

## Why

Operator zamawia karty QSL od ekspedycji DX przez OQRS w Club Log. Dziś nigdzie w OxiLog nie widać, od kogo karta jest zamówiona i na którą trzeba jeszcze czekać, a pole ADIF `QSL_RCVD=R` („karta zamówiona”) z importu trafia do pól dodatkowych. Club Log udostępnia przez REST API listę zamówień OQRS dopasowanych do QSO w logu, więc OxiLog może je pobierać jednym poleceniem i oznaczać w QSO.

## What Changes

- Karta QSL w QSO dostaje trzeci stan: „zamówiona” (ADIF `QSL_RCVD=R`), obok „nieotrzymana” i „otrzymana”. Stan jest w Edycji QSO, w imporcie i eksporcie ADIF. „Otrzymana” ma pierwszeństwo, a DXCC liczy tylko karty otrzymane.
- Polecenie „Pobierz zamówienia OQRS z Club Log” w menu Log → Serwisy:
  - pobiera z Club Log zamówienia OQRS dla każdego znaku stacji z logu, od ostatniego udanego pobrania,
  - dopasowuje je do QSO tego znaku stacji jak potwierdzenia z LoTW i eQSL,
  - oznacza kartę jako „zamówioną” w QSO, w którym karta nie jest jeszcze otrzymana,
  - pokazuje raport i dodaje wpisy w Dzienniku.
- Poza zakresem:
  - pobieranie dopasowań logów Club Log (`/matches`) i stanu LoTW z Club Log (`/lotw-state`),
  - stan wysyłania własnych kart (`QSL_SENT`),
  - kolumna albo filtr kart zamówionych w widoku logu,
  - pobieranie automatyczne.

## Capabilities

### New Capabilities
- `club-log-oqrs`: pobieranie zamówień OQRS z Club Log, dopasowanie do QSO, oznaczenie karty jako zamówionej, raport i wpisy w Dzienniku.

### Modified Capabilities
- `qsl-confirmations`: karta QSL ze stanem „zamówiona” w QSO, w Edycji QSO i w ADIF.

## Impact

- Zależności: `add-online-services` (przebieg pobierania, data ostatniego pobrania, menu, raport, Dziennik) i `add-clublog-upload` (token Club Log, transport HTTPS, obsługa błędów, znak stacji QSO jako znak Club Log).
- `oxilog-core`:
  - model potwierdzenia karty ze stanem „zamówiona”, odczyt i zapis kolumny `qsl_rcvd` z literą `R`,
  - mapowanie ADIF `QSL_RCVD`,
  - nowe źródło dopasowania `QslSource::ClubLogOqrs` z dopasowaniem w obrębie znaku stacji.
- `crates/app`: `clublog.rs` (pobieranie stron OQRS), `services.rs` (pobieranie dla Club Log, etykieta polecenia), Edycja QSO, `locales/*.ftl`, `docs/club-log.md`, `docs/schema.md`.
- Bez zmiany schematu bazy: `qsl_rcvd` już przechowuje literę ADIF.
