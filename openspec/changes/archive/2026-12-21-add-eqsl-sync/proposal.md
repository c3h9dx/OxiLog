# Proposal

## Why

Operator wysyła dziś QSO do eQSL i pobiera stamtąd potwierdzenia ręcznie: eksportuje plik ADIF, wgrywa go na stronie, a potem pobiera skrzynkę i importuje plik potwierdzeń. OxiLog może zrobić to sam, jednym poleceniem z menu.

## What Changes

- Sekcja eQSL na karcie Serwisy w Ustawieniach: przełącznik, login (znak konta eQSL, który jest też znakiem stacji konta), hasło i opcjonalny QTH Nickname.
- Polecenie „Wyślij oczekujące do eQSL”. Wysyła QSO ze stanem eQSL „do wysłania” i znakiem stacji konta, odczytuje wynik każdego rekordu z odpowiedzi eQSL i oznacza przyjęte oraz duplikaty jako „wysłane”.
- Polecenie „Pobierz potwierdzenia z eQSL”. Pobiera skrzynkę odbiorczą eQSL od ostatniego pobrania i stosuje ją tak jak import potwierdzeń eQSL z pliku.
- Wspólne zachowanie (wybór QSO, raport, zapis chwili pobrania, menu, Dziennik) pochodzi z `add-online-services`.
- Poza zakresem:
  - wysyłanie wiadomości QSL (`QSLMSG`),
  - pobieranie obrazków kart eQSL,
  - kilka QTH Nickname naraz,
  - sprawdzanie statusu AG (Authenticity Guaranteed).

## Capabilities

### New Capabilities
- `eqsl`: konto eQSL, wysyłka QSO do eQSL, odczyt odpowiedzi eQSL, pobieranie skrzynki potwierdzeń i wpisy w Dzienniku dotyczące eQSL.

### Modified Capabilities

## Impact

- Zależności: `add-online-services` (szkielet, `Uploader`, `ConfirmationSource`, stan wysłania) i `add-callbook-lookup` (karta Serwisy, typ `Account`).
- `crates/app`:
  - nowy moduł `eqsl.rs` (budowanie ADIF do wysyłki, parser odpowiedzi `ImportADIF.cfm`, pobranie `DownloadInBox.cfm` i pliku `.adi`),
  - `services.rs` (`ServiceId::Eqsl`), `settings.rs`, `ui.rs` (sekcja eQSL), `locales/*.ftl`.
- Serwis zewnętrzny eQSL.cc (`https://www.eqsl.cc/qslcard/`). Odpowiedzi to strony HTML z wynikiem tekstowym, a nie API. Parser musi być odporny i przetestowany na zapisanych odpowiedziach.
