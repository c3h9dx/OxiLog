## Why

OxiLog gubi wstęgę podaną w ADIF lub przez radio. Przy ponownym eksporcie łączność na USB na 40 m może przez to otrzymać błędne oznaczenie LSB.

## What Changes

Zapisywać USB, LSB lub ogólne SSB w istniejącym polu emisji QSO. Eksportować znaną wstęgę jako SUBMODE przy MODE=SSB. Pomijać SUBMODE, jeśli źródło podało tylko SSB.

## Capabilities

### Modified Capabilities

- `adif-exchange` — zachowanie wstęgi przy imporcie i eksporcie.
- `rig-control` — zachowanie emisji zgłoszonej przez radio oraz ustawianie jawnie wybranej wstęgi.
- `contests` — USB i LSB (oraz inne podtryby) spełniają dozwoloną emisję ogólną zawodów.

## Impact

Mapowanie ADIF, sprawdzanie emisji w zawodach i Cabrillo, synchronizacja formularza New QSO z radiem, polecenia strojenia, dokumentacja i testy. Istniejąca tekstowa kolumna mode mieści wszystkie trzy wartości.
