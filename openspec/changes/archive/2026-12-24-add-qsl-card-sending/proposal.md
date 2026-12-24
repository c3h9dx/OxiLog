# Propozycja: stan wysłania własnej karty QSL

## Why

Program ma w przyszłości drukować karty QSL, ale dziś nie wie, komu kartę wysłać, którędy i co już poszło. Pola ADIF `QSL_SENT`, `QSLSDATE`, `QSL_SENT_VIA` i `QSL_VIA` trafiają do pól dodatkowych, których nie da się edytować ani użyć do wyboru QSO.

## What Changes

- QSO przechowuje stan własnej karty: niewysłana (domyślnie), poproszono o kartę, w kolejce do druku, wysłana z datą albo nie wysyłać. Do tego drogę wysłania (biuro, direct, elektronicznie) i managera QSL.
- Edycja QSO pozwala zmienić wszystkie cztery dane.
- Import i eksport ADIF używają tych danych zamiast pól dodatkowych.
- Synchronizacja logów przenosi je z nowymi QSO, ale nie uznaje różnic w nich za niezgodność.
- Baza przyjmuje w `QSL_SENT` i `QSL_RCVD` tylko wartości ADIF, a domyślną jest `N`.

Poza zakresem: drukowanie, szablony kart i etykiet, okno kolejki, zbiorcza zmiana stanu, kolumny i filtry w oknie Log, adres korespondenta, historia wysyłek, wiadomość na karcie (`QSLMSG`), manager z callbooka oraz karta zamówiona u korespondenta (`QSL_RCVD` R, zmiana `add-clublog-oqrs`).

## Capabilities

### New Capabilities

Brak.

### Modified Capabilities

- `qsl-confirmations`: stan, data, droga i manager własnej karty QSL w QSO i w Edycji QSO.
- `adif-exchange`: odwzorowanie czterech pól ADIF; `QSL_SENT` i `QSL_RCVD` o wartości N nie wracają w eksporcie.
- `log-sync`: dane własnej karty pomijane w porównaniu QSO.

## Impact

- **Baza:** cztery nowe kolumny w tabeli `qso`, ograniczenie `qsl_rcvd`, widok `qso_effective`. Zmiana w istniejących plikach migracji, więc logi deweloperskie trzeba utworzyć od nowa.
- **Rdzeń** (`crates/core`): model, zapis i odczyt, ADIF, synchronizacja.
- **Program** (`crates/app`): Edycja QSO, `sync_api.rs`, tłumaczenia pl i en. Obie kopie programu przy synchronizacji muszą mieć tę samą wersję, jak dotąd.
- **Serwisy:** bez zmian. LoTW, eQSL i Club Log mają własne listy wysyłanych pól i nowych danych nie dostaną.
- **Dokumentacja:** `README.md`, `docs/schema.md`, `docs/sync-api.json`, `docs/review-schematu-adif.md`.
- **Otwarta zmiana `add-clublog-oqrs`:** jej design zakładał `NULL` w `qsl_rcvd`; opis jest poprawiony razem z tą propozycją. Obie zmiany dotykają Edycji QSO i `adif/map.rs`, więc trzeba je wdrażać po kolei.
