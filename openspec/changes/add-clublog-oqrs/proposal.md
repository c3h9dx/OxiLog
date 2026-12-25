# Proposal

## Why

Operator zamawia karty QSL u innych stacji przez OQRS w Club Log. Stan „zamówiona” (`QSL_RCVD` R) jest już w bazie, ADIF i synchronizacji, ale nie da się go ustawić ani zobaczyć w programie. Club Log podaje przez REST API zamówienia direct z dokładnością do QSO, więc OxiLog może oznaczać je jednym poleceniem.

## What Changes

- Edycja QSO: karta od korespondenta ma wybór stanu zamiast pola „otrzymane”, więc „zamówiona” da się ustawić i zobaczyć. LoTW i eQSL zostają bez zmian.
- Okno Log: kolumna „Karta QSL” pokazuje „zamówiona”.
- Polecenie „Pobierz zamówienia OQRS z Club Log” w menu Synchronizacja, pod wysyłką do Club Log:
  - pobiera wszystkie zamówienia każdego znaku stacji z logu,
  - w pasujących QSO zmienia kartę nieotrzymaną (`QSL_RCVD` N) na zamówioną (R),
  - pokazuje raport i dodaje wpisy w Dzienniku.
- Przed zakończeniem zmiany: próba na prawdziwym koncie, co API zwraca, gdy ktoś zamówi kartę direct u operatora. Jeśli takiej prośby nie da się odróżnić od własnego zamówienia, zasady pobierania trzeba ustalić od nowa.
- Poza zakresem:
  - prośby innych o kartę operatora (`QSL_SENT`): zmiana `add-clublog-oqrs-bureau`,
  - zamówienia, których API nie zwraca, np. przez biuro: operator oznacza je w Edycji QSO,
  - pobieranie automatyczne, `/matches` i `/lotw-state` z Club Log.

## Capabilities

### New Capabilities
- `club-log-oqrs`: pobieranie z Club Log kart zamówionych przez operatora, dopasowanie do QSO, oznaczenie, raport i wpisy w Dzienniku.

### Modified Capabilities
- `qsl-confirmations`: wybór stanu karty od korespondenta w Edycji QSO.
- `log-view`: zamówiona karta w kolumnie „Karta QSL”.
- `online-services`: drugie polecenie Club Log w menu Synchronizacja.

## Impact

- Warunek przed pobieraniem z konta: `User-Agent` ze znakiem właściciela tokenu, wymagany przez Club Log. To osobna zmiana, bo dotyczy też wysyłki QSO.
- `oxilog-core`: dopasowanie zamówień w obrębie znaku stacji i zapis `qsl_rcvd` w SQLite i PostgreSQL.
- `crates/app`: `clublog.rs` (strony OQRS), `services.rs`, menu w oknie i na macOS, Edycja QSO, okno Log, `locales/*.ftl`.
- Dokumentacja: `docs/club-log.md`, `docs/qsl.md`.
- Bez zmiany schematu bazy i bez nowych zależności.
