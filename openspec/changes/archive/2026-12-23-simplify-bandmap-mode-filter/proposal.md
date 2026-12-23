# Proposal

## Why

Spoty z clustera zwykle nie podają emisji. Program ustala ją z częstotliwości i zna wtedy najczęściej tylko grupę: CW, DIGI albo SSB. Filtr Band Mapy z pozycjami takimi jak RTTY, PSK31 czy AM udaje dokładność, której dane nie mają: spot RTTY bez komentarza i tak jest pokazywany przy każdej emisji cyfrowej.

## What Changes

- Lista nad skalą Band Mapy ma cztery stałe pozycje: „Wszystkie emisje”, „CW”, „DIGI” i „PHONE”. Nazwy trzech grup są takie same po polsku i po angielsku.
- „Wszystkie emisje” zostaje jako wybór domyślny, żeby dało się wyłączyć filtr.
- Pojedyncze emisje i emisje zawodów znikają z listy.
- Wybór emisji w New QSO w trybie Contest ustawia w filtrze jej grupę: SSB, USB i LSB dają PHONE, RTTY i PSK31 dają DIGI, CW daje CW.
- Karta Emisje w Ustawieniach nie wpływa już na Band Mapę. Zostaje dla listy emisji w New QSO w zawodach, których definicja nie podaje emisji.

## Capabilities

### New Capabilities

Brak.

### Modified Capabilities

- `band-map`: pozycje i działanie filtra emisji; emisje zawodów nie trafiają już na listę.
- `qso-entry`: wybór emisji w New QSO ustawia w filtrze grupę.
- `app-settings`: karta Emisje nie steruje listą Band Mapy.

## Impact

- `crates/app/src`: `bandmap.rs` (lista i dopasowanie), `settings.rs`, `contest_app.rs`, testy w `app.rs`.
- `crates/app/locales/pl.ftl`, `en.ftl`: nazwy pozycji i opis na karcie Emisje.
- `README.md`: karta Emisje, filtr Band Mapy, New QSO w trybie Contest.
- Pole filtra w pliku ustawień zostaje. Baza, zależności i Dziennik bez zmian: filtr zmienia tylko widok i nie ma dziś wpisów.
- Zmiana opiera się na wymaganiach z `add-band-segments` (emisja DIGI). Tę zmianę trzeba zarchiwizować wcześniej.
