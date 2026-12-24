# Design

## Context

Motywacja: proposal.md, „Why”. Stan, który wyznacza rozwiązanie:

- Karta otrzymana to `Confirmation { rcvd, date }` w kolumnach `qsl_rcvd` i `qslrdate`. Program zapisuje `Y` albo `NULL`, a zapytania DXCC i dyplomów sprawdzają tylko `Y`.
- Stany wysłania do serwisów to `SentState` z surową literą, gdzie brak wartości znaczy „do wysłania”.
- `adif_extra` trzyma pola bez kolumny i wartości, których program nie przyjął. Eksport pomija z nich pola zapisane już z kolumn, a Edycja QSO usuwa te, których odpowiednik użytkownik zmienił (`drop_fields` w `logbook.rs`).
- Do wydania 1.0 schemat zmienia się w istniejących plikach migracji.

## Goals / Non-Goals

**Goals:**

- Zmiana drukowania ma móc wybrać QSO jednym warunkiem: `qsl_sent = 'Q'`.
- Żadne QSO nie trafia do kolejki bez decyzji operatora.

**Non-Goals:**

- Osobna tabela partii albo historii wysyłek.
- Zmiana kolumn LoTW, eQSL i Club Log.

## Decisions

### D1. Kolumny

W `0001_init.sql`, w tabeli `qso`:

```sql
qsl_sent     TEXT NOT NULL DEFAULT 'N' CHECK (qsl_sent IN ('Y', 'N', 'R', 'Q', 'I')),
qslsdate     TEXT,
qsl_sent_via TEXT CHECK (qsl_sent_via IN ('B', 'D', 'E')),
qsl_via      TEXT,
```

W `0004_dxcc_qsl.sql`:

```sql
ALTER TABLE qso ADD COLUMN qsl_rcvd TEXT NOT NULL DEFAULT 'N' CHECK (qsl_rcvd IN ('Y', 'N', 'R', 'I'));
```

SQLite przyjmuje `ADD COLUMN` z `NOT NULL`, stałą wartością domyślną i `CHECK`. `NOT NULL` jest potrzebne, bo `CHECK` przepuszcza `NULL`. Małe litery są odrzucane, więc program zapisuje zawsze wielkie. Widok `qso_effective` dostaje nowe kolumny w ostatniej definicji (`0008_adif_extra.sql`).

`N` jako wartość domyślna odpowiada ADIF, gdzie brak pola znaczy `N`. `qsl_sent_via` zostaje z `NULL`, bo ADIF nie daje drodze wartości domyślnej. `V` w `QSL_RCVD` i `M` w `QSL_SENT_VIA` służą w ADIF tylko do importu, więc baza ich nie przyjmuje.

Kolumny LoTW i eQSL się nie zmieniają: tam `NULL` w stanie wysłania znaczy „do wysłania” i domyślne `N` zmieniłoby działanie wysyłki.

### D2. Osobny model zamiast `UploadService`

Nowy typ `CardSent { state, date, via, manager }` z wyliczeniem stanów `No`, `Requested`, `Queued`, `Sent`, `Ignored`. Karta nie jest kolejnym `UploadService`: brak wartości znaczy tam „do wysłania”, a pętle po `UploadService::ALL` uruchamiają wysyłkę do serwisów.

| Litera | Stan w interfejsie |
|---|---|
| `N` | niewysłana |
| `R` | poproszono o kartę |
| `Q` | w kolejce do druku |
| `Y` | wysłana |
| `I` | nie wysyłać |

### D3. Data tylko przy karcie wysłanej

Kolumna `qslsdate` ma wartość tylko przy `Y`. ADIF dopuszcza datę także przy `Q` i `I`, ale program jej tam nie używa. Data z importu przy innym stanie zostaje w polach dodatkowych, tak jak `QSLRDATE` bez karty otrzymanej, i wraca w eksporcie.

Import nie wymyśla daty: `Y` bez `QSLSDATE` zostaje bez daty. Dzisiejszą datę UTC wpisuje tylko Edycja QSO, gdy użytkownik sam ustawia „wysłana”. Dlatego edycja przekazuje dane karty jako zmianę (`None` = bez zmian), tak jak stany wysłania do serwisów.

### D4. Pola dodatkowe

- Niepoprawna wartość `QSL_SENT`, `QSL_SENT_VIA` albo `QSLSDATE` zostaje w `adif_extra`, a kolumna ma wartość domyślną.
- `QSL_RCVD` R, I i V nadal zostaje w `adif_extra`, a kolumna ma `N`. Stan „zamówiona” wprowadza `add-clublog-oqrs`.
- `QSL_SENT` N i `QSL_RCVD` N są przyjęte i nie trafiają do `adif_extra`. Eksport nie zapisuje `N`, bo każde QSO dostałoby dwa zbędne pola. To jedyna utrata względem pliku, bez zmiany znaczenia.
- Zmiana stanu karty w Edycji QSO usuwa z `adif_extra` pola `QSL_SENT` i `QSLSDATE`, zmiana drogi `QSL_SENT_VIA`, a zmiana managera `QSL_VIA`. Inaczej stara wartość z pliku wróciłaby w eksporcie po ustawieniu „niewysłana”.
- `QSL_VIA` to dowolny tekst, np. `SP9ZZ` albo `via bureau`. Program obcina spacje na brzegach i nie zmienia wielkości liter.

### D5. Synchronizacja

Nowe QSO ze slave przenosi wszystkie cztery dane, więc `sync_api.rs` i `docs/sync-api.json` dostają cztery pola. Stan jest w nich zawsze literą, a litera spoza listy odrzuca dane jak inne niepoprawne wartości.

Porównanie QSO pomija wszystkie cztery, także managera. Karty obsługuje się zwykle na masterze, więc dopisany tam manager nie może robić niezgodności przy każdym następnym imporcie.

### D6. Bez wpisów w Dzienniku

Dane karty zmienia tylko Edycja QSO, która nie ma wpisów o zmianie pól, oraz import i synchronizacja, które mają już swoje podsumowania.

## Risks / Trade-offs

- [`NOT NULL` odrzuci każdy zapis `NULL` w `qsl_rcvd`] → Zapis nowego QSO, import i Edycja QSO używają `N`; pilnują tego testy zapisu na prawdziwym schemacie.
- [Logi deweloperskie ze starym schematem przestaną działać] → Tworzy się je od nowa, zgodnie z zasadami projektu.
- [Wydruk nie jest wysłaniem, a ADIF nie ma stanu „wydrukowana”] → Karta zostaje w kolejce, dopóki operator nie oznaczy jej jako wysłanej. Zmiana drukowania ma to uwzględnić.
- [`add-clublog-oqrs` zmienia te same miejsca] → Wdrażać po kolei; `qsl_rcvd` dopuszcza już `R`.
