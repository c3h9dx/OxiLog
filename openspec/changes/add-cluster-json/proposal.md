# Propozycja

## Why

GoCluster potrafi wysyłać spoty jako JSON, z danymi, których nie ma w zwykłym tekście ani w CC11: skąd serwer zna emisję, czy zgłosił ją człowiek, jaki był raport i jak pewny jest znak. OxiLog nie umie tego formatu włączyć ani odczytać, a CC11 włącza poleceniem w polu, które operator może przypadkiem usunąć.

## What Changes

- Karta Cluster dostaje przy każdym serwerze wybór formatu spotów: DX, CC11 (domyślnie) albo JSON. Program sam wysyła po zalogowaniu polecenie, które włącza wybrany format, a potem polecenia z pola.
- Domyślna wartość pola „Polecenia po zalogowaniu” to `sh/dx 5`, bez `set/ve7cc`. Pole działa jak dotąd.
- Program czyta spoty JSON z GoClustera. Wszystkie trzy formaty rozpoznaje sam, niezależnie od wyboru, a dymek serwera podaje ten, który naprawdę przychodzi.
- Emisję podaną przez serwer w JSON program przyjmuje, gdy pochodzi od zgłaszającego, automatu albo z niedawnych spotów. Emisję zgadniętą przez serwer z częstotliwości pomija i ustala ją sam, według karty Pasma i emisje.
- Dymek spotu pokazuje dodatkowe dane z JSON: źródło emisji, człowiek albo automat, radiolatarnia, raport, prędkość CW, pewność znaku, ocena propagacji, programy (np. POTA) i miejsce na liście Club Log.
- Konsola pokazuje w trybie JSON czytelny tekst zamiast surowych rekordów.
- Nowy dokument `docs/cluster.md` opisuje formaty spotów, ich włączanie, dane i różnice.

Poza zakresem: filtrowanie spotów według nowych danych, prognoza propagacji (`SHOW PROP`), „kto mnie słyszy” (`WHOSPOTSME`), kompresja i samoczynne przejście na CC11, gdy serwer nie zna JSON.

## Capabilities

### New Capabilities

Brak.

### Modified Capabilities

- `dx-cluster`: wybór formatu spotów, odczyt JSON, emisja z danych serwera, konsola w trybie JSON, dymek serwera i dymek spotu, domyślne polecenia po zalogowaniu.
- `app-log`: wpis o włączaniu formatu spotów i format JSON we wpisie o rozpoznanym formacie.

## Impact

- `crates/core/src/spot.rs` i nowy moduł odczytu JSON obok niego; `serde_json` (już używany w projekcie) staje się zależnością `oxilog-core`.
- `crates/app/src/cluster.rs`, `app.rs`, `cluster_view.rs`, `spot_hint.rs`, pliki tłumaczeń.
- `settings.ron`: nowe pole formatu przy serwerze; brak pola oznacza CC11. Zapisane wcześniej `set/ve7cc\nsh/dx 5` zostaje i operator usuwa z niego `set/ve7cc` sam.
- `docs/cluster.md` (nowy), `README.md`.
- Zmiana poprawia wymagania dodane przez `add-cluster-cc11`, więc tamta musi być zarchiwizowana wcześniej.
