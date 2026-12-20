# Proposal

## Why

Club Log pokazuje statystyki DXCC i najbardziej poszukiwane kraje, a ekspedycje DX prowadzą przez niego OQRS, więc wymaga aktualnego logu. Dziś operator wgrywa tam plik ADIF ręcznie. OxiLog może wysyłać oczekujące QSO jednym poleceniem i pamiętać, które QSO trzeba wysłać ponownie po poprawce.

## What Changes

- Sekcja Club Log na karcie Serwisy w Ustawieniach:
  - przełącznik,
  - token API, który użytkownik tworzy w Club Log (Settings → API). Token obejmuje wszystkie znaki konta Club Log.
- Polecenie „Wyślij oczekujące do Club Log”. Wysyła QSO ze stanem Club Log „do wysłania” albo „zmienione po wysłaniu” przez REST API Club Log, w paczkach po najwyżej 100 QSO, z wynikiem dla każdego QSO. Każde QSO trafia do logu Club Log o swoim znaku stacji (z QSO albo z Profilu QSO); Ustawienia nie mają znaku logu.
- Zmiana znaku stacji w Profilu QSO oznacza QSO tego profilu, które dziedziczą znak i były już wysłane do Club Log, jako „zmienione po wysłaniu”. `add-online-services` (D6) zostawił tę decyzję zmianie Club Log.
- Wspólne zachowanie (wybór QSO, raport, menu, Dziennik) pochodzi z `add-online-services`, a oznaczanie „zmienione po wysłaniu” z jego zmian w `qsl-confirmations`. Wspólny przebieg wysyłki dostaje przerwanie z częściowym wynikiem, żeby QSO przyjęte przed odmową zachowały stan „wysłane”.
- Poza zakresem:
  - dawne API Club Log (`realtime.php`, `putlogs.php`), niedostępne dla nowych programów,
  - wysyłka pliku ADIF do kolejki Club Log,
  - usuwanie QSO z Club Log,
  - pobieranie potwierdzeń OQRS,
  - wysyłka automatyczna po każdym QSO (decyzja: tylko ręcznie),
  - przypisywanie QSO do logu innego znaku niż znak stacji QSO (np. `SP9ABC/P` do logu `SP9ABC`).

## Capabilities

### New Capabilities
- `club-log`: konto Club Log, wysyłka QSO paczkami przez REST API, odczyt wyników, ponowna wysyłka QSO zmienionych po wysłaniu i wpisy w Dzienniku dotyczące Club Log.

### Modified Capabilities

## Impact

- Zależności: `add-online-services` (szkielet, `Uploader`, stan Club Log z `M`) i `add-callbook-lookup` (karta Serwisy).
- `oxilog-core`: `Logbook::edit_profile` i `update_profile` w magazynie (oznaczenie `M` w tej samej transakcji co zmiana profilu).
- `crates/app`:
  - nowy moduł `clublog.rs` (REST API, parser odpowiedzi),
  - `services.rs` (`ServiceId::ClubLog`, przerwanie z częściowym wynikiem w `UploadOutcome`), `app.rs`, `settings.rs`, `ui.rs` (sekcja Club Log), `locales/*.ftl`.
- Serwis zewnętrzny Club Log (`https://clublog.org/api/v1`). Token tworzy każdy użytkownik na swoim koncie; OxiLog nie potrzebuje klucza dewelopera ani hasła konta.
