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
- Kilka kopii programu na jednym komputerze (testy, dwa radia) widzi się nawzajem.
- Brak pracy procesora poza heartbeatem co 5 s i odbiorem pakietów, gdy obecność jest włączona; zero, gdy wyłączona.

**Non-Goals:**
- Szyfrowanie, podpisy, uwierzytelnianie (sieć zespołu uznajemy za zaufaną).
- Przesyłanie częstotliwości przez mDNS (D2).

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

- `instance`: UUID losowany przy każdym uruchomieniu i trzymany tylko w pamięci. Kopie na jednym koncie mają wspólny `settings.ron`, więc zapisany identyfikator byłby taki sam i kopie pomijałyby się nawzajem. Ostatnie 8 znaków jest w nazwie instancji mDNS (D2).
- `seq`: licznik od 0 w każdym uruchomieniu; odbiorca pamięta ostatni `seq` dla `instance`, a po 15 s ciszy zapomina go. Po restarcie kopia ma nowy `instance`, więc jest przyjęta od razu, a poprzedni wpis wygasa.
- Brak wartości: `""` dla tekstu, `0` dla częstotliwości (odbiorca nie rysuje stanowiska bez częstotliwości).
- Pakiety z `v` > 1 są przyjmowane, o ile mają pola wersji 1 (nowe pola są pomijane); bez wymaganych pól są pomijane.

### D2. Wykrywanie przez mDNS, stan po UDP

Usługa `_oxilog-presence._udp.local.` w module mDNS z `add-log-sync-network`, osobna od `_oxilog-sync._tcp`: włączenie obecności nie udostępnia logu ani odwrotnie. Nazwa instancji to `<nazwa stanowiska>-<8 znaków szesnastkowych>` według tych samych zasad przycinania. TXT: `station`, `team` i `instance`. Stanowiska innego zespołu są pomijane już przy wykryciu, więc nie dostają pakietów.

Częstotliwość nie trafia do TXT. mDNS ogranicza częstość ogłoszeń i trzyma je w pamięci podręcznej, a obecność zmienia się przy każdym przestrojeniu.

Gniazdo: jedno na kopię, `0.0.0.0:<port>` (domyślnie 12073), bez współdzielenia. Gdy port jest zajęty, np. przez drugą kopię, system wybiera wolny, a mDNS podaje właściwy. Pod adres z listy bez portu trafia więc pierwsza kopia na danym komputerze; do kolejnej trzeba wpisać port, który pokazuje karta Stanowisko.

Odbiorcy pakietu: stanowiska z mDNS, adresy z listy i nadawcy poprawnych pakietów zespołu z ostatnich 15 s. Dzięki trzeciej grupie adres VPN wpisuje jedna strona, a zniknięcie ogłoszenia mDNS nie przerywa działającej wymiany. Do stanowiska z kilkoma adresami pakiet idzie pod wszystkie, dopóki nie przyjdzie od niego pakiet; potem tylko pod adres, z którego przyszedł. Powtórzenia odrzuca `seq`.

Rozważone: broadcast UDP jako wykrywanie i transport. Nie wymaga listy odbiorców, ale oznacza drugi mechanizm obok mDNS z `add-log-sync-network`, wspólny port dla kilku kopii i zgodę Apple na iPhonie. Koszt wybranego rozwiązania to osobny pakiet do każdego stanowiska, nieistotny przy kilkunastu stanowiskach.

### D3. Zespół

`team = trim(nazwa zespołu)` albo `log_id` jako tekst. Porównanie dokładne (z rozróżnieniem wielkości liter dla UUID, bez rozróżnienia dla nazwy zespołu). Kopia bez otwartego logu nie wysyła i nie odbiera.

### D4. Stan i wygasanie

`HashMap<instance, Peer { station, operator, freq_hz, mode, last_seen, seq }>` w stanie aplikacji. Wygaszanie przy odbiorze pakietu i co 5 s przy heartbeacie (ten sam zegar), więc bez dodatkowego taktu. Przerysowanie Band Mapy tylko przy zmianie widocznych danych.

### D5. Paczka macOS

`NSLocalNetworkUsageDescription` w `Info.plist` przez ustawienia `cargo-packager` (pole `info-plist-path` z plikiem częściowym w repozytorium). Opis: „OxiLog wysyła i odbiera w sieci lokalnej informacje o stanowiskach zespołu (operator, częstotliwość)”.

## Risks / Trade-offs

- [macOS może zablokować mDNS i pakiety, gdy użytkownik odmówi zgody, bez błędu w programie] → Gdy obecność jest włączona, a program nie widzi żadnego stanowiska, karta Stanowisko pokazuje podpowiedź o tej samej sieci, liście adresów i zgodzie „Sieć lokalna”.
- [mDNS nie działa w danej sieci] → Lista adresów; wpisanie po jednej stronie wystarcza.
- [Zapory na Windows i Linuksie blokują odbiór UDP] → Opis w README; sprawdzenie w add-platforms.
- [Nazwa zespołu wpisana różnie (wielkość liter, spacje)] → Porównanie bez wielkości liter, przycięte spacje.
- [Każdy w sieci lokalnej widzi nazwę stanowiska i zespół, a przy pustej nazwie zespołu identyfikator logu] → Funkcja domyślnie wyłączona; operator i częstotliwość idą tylko do stanowisk zespołu, bez szyfrowania.

## Open Questions

Brak.
