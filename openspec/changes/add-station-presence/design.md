# Design

## Context

- Nazwa stanowiska jest ustawieniem lokalnym (`Settings.station_name`, karta Stanowisko); operator pochodzi z sesji (`operator-session`); log ma identyfikator `LogInfo.log_id` (UUID w `log_meta`).
- Bieżąca częstotliwość i emisja: stan radia (`add-rig-control`) albo pola New QSO.
- Band Map (`add-band-map`) ma zarezerwowaną lewą stronę skali i funkcję `layout_labels`.
- Na macOS 15+ wysyłanie do sieci lokalnej wymaga zgody użytkownika i opisu w `Info.plist`; bez opisu pakiety po cichu nie wychodzą.
- Specyfikacje: `specs/station-presence`, `specs/band-map`.

## Goals / Non-Goals

**Goals:**
- Format pakietu stabilny i wersjonowany, tak żeby późniejsza wymiana przez PostgreSQL (LISTEN/NOTIFY) i inne programy mogły go użyć bez zmian.
- Kilka kopii programu na jednym komputerze (testy, dwa radia) może wysyłać i odbierać na tym samym porcie.
- Brak pracy procesora poza heartbeatem co 5 s i odbiorem pakietów, gdy obecność jest włączona; zero, gdy wyłączona.

**Non-Goals:**
- Szyfrowanie, podpisy, uwierzytelnianie (sieć zespołu uznajemy za zaufaną).
- Multicast (do rozważenia, gdy broadcast okaże się niewystarczający).

## Decisions

### D1. Format pakietu (wersja 1)

```json
{ "v": 1, "type": "presence",
  "instance": "uuid kopii programu",
  "team": "SP9KDA albo uuid logu",
  "station": "RUN1", "operator": "SP9ABC",
  "freq_hz": 14025300, "mode": "CW",
  "ts": "2026-12-18T12:44:39Z", "seq": 1842 }
```

- `instance`: UUID losowany przy pierwszym uruchomieniu i zapisany w `settings.ron`.
- `seq`: licznik od 0 w każdym uruchomieniu; odbiorca pamięta ostatni `seq` dla `instance`, a po 15 s ciszy zapomina go (restart programu zaczyna od 0 i jest przyjęty).
- Brak wartości: `""` dla tekstu, `0` dla częstotliwości (odbiorca nie rysuje stanowiska bez częstotliwości).
- Pakiety z `v` > 1 są przyjmowane, o ile mają pola wersji 1 (nowe pola są pomijane); bez wymaganych pól są pomijane.

### D2. Gniazdo UDP

- `socket2`: `SO_BROADCAST`, `SO_REUSEADDR` i (na macOS i Linuksie) `SO_REUSEPORT`, żeby kilka kopii na jednym komputerze słuchało na tym samym porcie; potem gniazdo tokio.
- Wysyłanie na `255.255.255.255:<port>` oraz pod adresy z listy. Ograniczony broadcast działa w typowej sieci zespołu (jedna podsieć); adresy rozgłoszeniowe podsieci można dodać do listy ręcznie.
- Port domyślny 12073 (wolny wśród portów typowych programów krótkofalarskich: N1MM używa 12060–12061, WSJT-X 2237).

### D3. Zespół

`team = trim(nazwa zespołu)` albo `log_id` jako tekst. Porównanie dokładne (z rozróżnieniem wielkości liter dla UUID, bez rozróżnienia dla nazwy zespołu). Kopia bez otwartego logu nie wysyła i nie odbiera.

### D4. Stan i wygasanie

`HashMap<instance, Peer { station, operator, freq_hz, mode, last_seen, seq }>` w stanie aplikacji. Wygaszanie przy odbiorze pakietu i co 5 s przy heartbeacie (ten sam zegar), więc bez dodatkowego taktu. Przerysowanie Band Mapy tylko przy zmianie widocznych danych.

### D5. Paczka macOS

`NSLocalNetworkUsageDescription` w `Info.plist` przez ustawienia `cargo-packager` (pole `info-plist-path` z plikiem częściowym w repozytorium). Opis: „OxiLog wysyła i odbiera w sieci lokalnej informacje o stanowiskach zespołu (operator, częstotliwość)”.

## Risks / Trade-offs

- [macOS może zablokować broadcast, gdy użytkownik odmówi zgody, bez błędu w programie] → Program wykrywa brak pakietów własnych (gniazdo odbiera też własne pakiety) i pokazuje na karcie Stanowisko podpowiedź o ustawieniu „Sieć lokalna” w Ustawieniach systemowych.
- [Zapory na Windows i Linuksie blokują odbiór UDP] → Opis w README; sprawdzenie w add-platforms.
- [Nazwa zespołu wpisana różnie (wielkość liter, spacje)] → Porównanie bez wielkości liter, przycięte spacje.
- [Każdy w sieci lokalnej widzi operatora i częstotliwość] → Funkcja domyślnie wyłączona; pakiety nie zawierają innych danych.

## Open Questions

Brak.
