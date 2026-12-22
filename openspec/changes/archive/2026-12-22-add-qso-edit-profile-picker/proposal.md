# Proposal

## Why

Zapisanego QSO nie da się przenieść do innego Profilu QSO. Gdy operator zapisał łączność przy złym profilu, import utworzył niechciany profil albo QSO nie ma profilu, pozostaje usunięcie łączności i wpisanie jej od nowa.

## What Changes

- Edycja QSO ma listę **Profil QSO** ze wszystkimi profilami logu. QSO bez profilu można przypisać do profilu.
- Po wyborze formularz od razu pokazuje dane stacji z nowego profilu. Zmianę zapisuje dopiero **Zapisz zmiany**.
- 14 danych własnej stacji pochodzi po zmianie z nowego profilu, także zamiast wyjątków z importu. Moc, antena i pozostałe nadpisania zostają.
- QSO wysłane do Club Log dostaje stan „zmienione po wysłaniu”, gdy zmiana profilu zmienia znak stacji.

Poza zakresem: odpięcie QSO od profilu, przenoszenie wielu QSO naraz i zmiana operatora.

## Capabilities

### New Capabilities

Brak.

### Modified Capabilities

- `qso-logging`: Edycja QSO może zmienić powiązanie z Profilem QSO; nowe wymaganie o danych stacji po tej zmianie.
- `club-log`: nowe wymaganie o stanie wysłania po zmianie profilu QSO.

## Impact

- **Rdzeń** (`crates/core`): pole profilu w `QsoEdit`, zapis w `logbook.rs` i `store.rs`.
- **Program** (`crates/app`): lista i dane stacji w Edycji QSO (`ui.rs`, `state.rs`, `app.rs`).
- **Baza, ustawienia, tłumaczenia i zależności:** bez zmian.
- **Dokumentacja:** `README.md`.
- Zależność: 14 pól chronionych wprowadza `add-qso-propagation-entry`, którą trzeba zarchiwizować wcześniej.
