# Proposal

## Why

Club Log pokazuje statystyki DXCC i najbardziej poszukiwane kraje, a ekspedycje DX prowadzą przez niego OQRS, więc wymaga aktualnego logu. Dziś operator wgrywa tam plik ADIF ręcznie. OxiLog może wysyłać oczekujące QSO jednym poleceniem i pamiętać, które QSO trzeba wysłać ponownie po poprawce.

## What Changes

- Sekcja Club Log na karcie Serwisy w Ustawieniach:
  - przełącznik,
  - e-mail konta,
  - hasło (zalecane: hasło aplikacji z Club Log),
  - znak logu w Club Log, który jest znakiem stacji konta,
  - klucz API, który podaje użytkownik.
- Polecenie „Wyślij oczekujące do Club Log”. Wysyła QSO ze stanem Club Log „do wysłania” albo „zmienione po wysłaniu” i znakiem stacji konta. Mała liczba QSO idzie pojedynczo, z wynikiem dla każdego QSO. Duża liczba idzie jednym plikiem, który Club Log przetwarza później.
- Wspólne zachowanie (wybór QSO, raport, menu, Dziennik) pochodzi z `add-online-services`, a oznaczanie „zmienione po wysłaniu” z jego zmian w `qsl-confirmations`.
- Poza zakresem:
  - usuwanie QSO z Club Log,
  - pobieranie potwierdzeń OQRS,
  - wysyłka automatyczna po każdym QSO (decyzja: tylko ręcznie),
  - kilka logów Club Log naraz.

## Capabilities

### New Capabilities
- `club-log`: konto Club Log, wysyłka QSO pojedynczo i plikiem, odczyt odpowiedzi Club Log, ponowna wysyłka QSO zmienionych po wysłaniu i wpisy w Dzienniku dotyczące Club Log.

### Modified Capabilities

## Impact

- Zależności: `add-online-services` (szkielet, `Uploader`, stan Club Log z `M`) i `add-callbook-lookup` (karta Serwisy, typ `Account`).
- `crates/app`:
  - nowy moduł `clublog.rs` (`realtime.php`, `putlogs.php`, parser odpowiedzi),
  - `services.rs` (`ServiceId::ClubLog`), `settings.rs`, `ui.rs` (sekcja Club Log), `locales/*.ftl`.
- Serwis zewnętrzny Club Log (`https://clublog.org/`). Klucz API to klucz aplikacji wydawany przez Club Log. Użytkownik musi go zdobyć sam, a OxiLog nie dostarcza własnego.
