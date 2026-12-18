# Proposal

## Why

Po przełączeniu motywu reszta interfejsu od razu przyjmuje nowe kolory, ale mapa świata zachowuje kolory poprzedniego motywu. Ponowne uruchomienie aplikacji pokazuje mapę we właściwej palecie.

## What Changes

- Otwarta mapa odświeży kolory razem z interfejsem przy przełączeniu z jasnego motywu na ciemny oraz z ciemnego na jasny.
- Wzorem dla obu motywów jest kolorystyka mapy widoczna dziś po uruchomieniu aplikacji w danym motywie.

## Capabilities

### New Capabilities

### Modified Capabilities

- `map-view` — odświeżanie kolorów mapy po zmianie aktywnego motywu.

## Impact

Zmiana dotyczy podkładu mapy świata rysowanego przez wspólny widok w ramce i w osobnym oknie.
