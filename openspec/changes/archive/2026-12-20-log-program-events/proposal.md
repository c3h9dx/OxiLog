# Propozycja wpisów o ważnych działaniach programu w Dzienniku

## Why

Dziennik programu pokazuje dziś komunikaty paska stanu, pobieranie danych z internetu i zmianę źródła DXCC. Połączenia z DX Clusterem, radiem przez rigctld i nasłuch WSJT-X, zmiany trybu pracy, profilu i operatora oraz start i zamknięcie programu nie zostawiają w nim śladu. Przy problemach z połączeniem albo nieoczekiwanym zachowaniu operator nie ma czego sprawdzić. Projekt przyjął zasadę, że ważne działania i każde nieprawidłowe działanie trafiają do Dziennika. Ta zmiana uzupełnia brakujące wpisy w istniejącym kodzie.

## What Changes

- Start programu: INFO z wersją HLog, katalogiem danych i trybem pracy. Zamknięcie programu: INFO.
- DX Cluster: INFO przy łączeniu (nazwa serwera, adres i port) i po połączeniu. WARN przy utracie połączenia. INFO przy rozłączeniu przez operatora. Błąd konfiguracji, np. brak znaku do logowania, jako WARN.
- Radio (rigctld): INFO po połączeniu (adres i port). WARN przy utracie połączenia i przy nieudanym pierwszym połączeniu. WARN, gdy radio odrzuca nadawanie CW. Kolejne nieudane ponowienia nie dodają wpisów, dopóki stan się nie zmieni.
- WSJT-X: INFO po otwarciu nasłuchu (port), ERROR przy błędzie gniazda, INFO przy zamknięciu nasłuchu.
- Tryb pracy i zawody: INFO przy przejściu Standard ↔ Contest, z nazwą zawodów i profilu. WARN, gdy przywrócenie sesji zawodów się nie udaje i program wraca do trybu Standard.
- Profil QSO i operator: INFO przy zmianie aktywnego profilu (nazwa) i operatora sesji (znak albo „brak operatora”).
- Nieoczekiwany błąd programu (panika wątku): ERROR z miejscem błędu, zanim program zakończy działanie lub wątek się zatrzyma.
- Otwarcie i zamknięcie logu, import i eksport ADIF, import potwierdzeń i błędy zapisu już mają wpisy przez pasek stanu. Testy to potwierdzą.
- Wpisy nie zawierają haseł ani danych, których program nie może ujawniać. Znak operatora i login do clustera są danymi krótkofalarskimi pokazywanymi w programie i mogą pojawić się we wpisie.

## Capabilities

### New Capabilities

### Modified Capabilities

- `app-log` — nowe wymagania: wpisy o starcie i zamknięciu programu, połączeniach z clusterem, radiem i WSJT-X, trybie pracy, profilu i operatorze oraz nieoczekiwanych błędach.

## Impact

- `crates/app/src/app.rs` — wpisy w obsłudze zdarzeń clustera, radia i WSJT-X, zmian trybu, profilu i operatora, startu i zamknięcia.
- `crates/app/src/contest_app.rs` — wejście w zawody, wyjście i nieudane przywrócenie sesji.
- `crates/app/src/main.rs` lub `applog.rs` — obsługa paniki.
- Teksty w `locales/pl.ftl` i `locales/en.ftl`, README (sekcja Dziennik programu).
