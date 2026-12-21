# Proposal

## Why

LoTW jest podstawowym źródłem potwierdzeń do DXCC, WAS i VUCC. Dziś operator eksportuje ADIF, podpisuje go w TQSL, wysyła, a potwierdzenia pobiera osobno i importuje z pliku. OxiLog może wysyłać oczekujące QSO i pobierać potwierdzenia sam. Do podpisu użyje biblioteki tqsllib, czyli tej samej, której używa TQSL, bez uruchamiania zewnętrznego programu.

## What Changes

- Sekcja LoTW na karcie Serwisy w Ustawieniach:
  - przełącznik,
  - login i hasło do strony LoTW (pobieranie potwierdzeń),
  - wybór lokalizacji stacji z TQSL (lista z tqsllib),
  - opcjonalne hasło klucza prywatnego certyfikatu.

  Znakiem stacji konta jest znak certyfikatu wybranej lokalizacji. Gdy tqsllib nie znajdzie certyfikatów ani lokalizacji, sekcja wyjaśnia, że trzeba je przygotować w TQSL.
- Polecenie „Wyślij oczekujące do LoTW”. Podpisuje QSO ze stanem LoTW „do wysłania” certyfikatem wybranej lokalizacji i wysyła podpisany plik do LoTW. QSO poza okresem ważności certyfikatu i QSO z własnym lokatorem innym niż lokalizacja stacji są odrzucane z przyczyną. QSO, które tqsllib zna już jako wysłane, są „już obecne”.
- Polecenie „Pobierz potwierdzenia z LoTW”. Pobiera raport potwierdzeń od ostatniego pobrania, ze szczegółami (także lokatorami), i stosuje go tak jak import potwierdzeń LoTW z pliku.
- OxiLog nie dołącza tqsllib do programu. Gdy w systemie jest zainstalowany TQSL, program ładuje jego bibliotekę. Gdy go nie ma, sekcja LoTW pokazuje komunikat, że potrzebny jest zainstalowany TQSL (design D1).
- Pierwszy etap to spike: załadowanie tqsllib z zainstalowanego TQSL na macOS, Windows i Linux, podpis jednego QSO i sprawdzenie licencji.
- Wspólne zachowanie (wybór QSO, raport, menu, Dziennik, `service_sync`) pochodzi z `add-online-services`.
- Poza zakresem:
  - zarządzanie certyfikatami i lokalizacjami stacji (to robi TQSL),
  - wysyłka z kilku lokalizacji naraz,
  - automatyczna wysyłka i pobieranie (decyzja: tylko ręcznie).

## Capabilities

### New Capabilities
- `lotw`: konto i lokalizacja stacji LoTW, podpis QSO przez tqsllib, wysyłka podpisanego pliku, pobieranie raportu potwierdzeń i wpisy w Dzienniku dotyczące LoTW.

### Modified Capabilities

## Impact

- Zależności: `add-online-services` i `add-callbook-lookup` (karta Serwisy). Lokatory z potwierdzeń LoTW zapisuje `add-vucc-award`, jeśli jest już wdrożony. Bez niego pobieranie zapisuje tylko potwierdzenia.
- Nowy crate `crates/tqsl` z bezpiecznym interfejsem Rust do tqsllib (FFI do API C z `tqsllib.h`).
- `crates/app`:
  - nowy moduł `lotw.rs` (wysyłka do `https://lotw.arrl.org/lotw/upload`, raport `lotwreport.adi`),
  - `services.rs` (`ServiceId::Lotw`), `settings.rs`, `ui.rs`, `locales/*.ftl`.
- Budowanie i pakowanie: bez zmian. tqsllib nie jest budowana ani dołączana; program ładuje bibliotekę zainstalowanego TQSL w czasie działania.
- Wymaganie dla użytkownika: zainstalowany TQSL z zaimportowanym certyfikatem i zdefiniowaną lokalizacją stacji.
