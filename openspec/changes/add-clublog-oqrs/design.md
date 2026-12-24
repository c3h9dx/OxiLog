# Design

## Context

- `add-online-services` daje przebieg pobierania potwierdzeń: `ConfirmationSource::download(since) -> ADIF`, potem `Logbook::import_downloaded_confirmations(source, key, adif, at)`, który dopasowuje rekordy do QSO (`qsl::plan`), zapisuje potwierdzenia i datę ostatniego pobrania w jednej transakcji, a aplikacja pokazuje raport i wpisy w Dzienniku.
- `add-clublog-upload` daje token Club Log, transport HTTPS z atrapą w testach (D6), obsługę 401, 403 i 429 oraz zasadę, że log Club Log to znak stacji QSO (D8).
- Karta QSL w QSO to dziś `Confirmation { rcvd, date }` z kolumn `qsl_rcvd` i `qslrdate`. Import ADIF przyjmuje tylko `QSL_RCVD` Y; każda inna wartość trafia do pól dodatkowych.
- Club Log REST API: `GET https://clublog.org/api/v1/logs/{call}/oqrs-matches` z parametrami `since` (czas otrzymania zamówienia, ISO 8601), `limit` (zwykle 1000, najwyżej 5000) i `cursor`. Próbki odpowiedzi z 2026-12-20 są w `crates/app/tests/data/clublog/oqrs-*.json`, ze znakiem konta zamienionym na SP9ABC.

## Kierunek zamówień

Dokumentacja Club Log opisuje `oqrs-matches` jako „kto prosił Ciebie o kartę”, ale odpowiedź dla znaku zwykłego operatora zawiera jego zamówienia u ekspedycji: `call` to ekspedycja (J51A, TJ1GD), a `dxcall` to znak konta. Operator potwierdził, że to karty, które sam zamówił. Dlatego zamówienie oznacza kartę od korespondenta jako „zamówioną” (`QSL_RCVD=R`), a nie prośbę korespondenta (`QSL_SENT=R`).

## Goals / Non-Goals

**Goals:**
- Jednym poleceniem oznaczyć w logu karty zamówione przez OQRS.
- Stan „zamówiona” w QSO, Edycji QSO i ADIF, także bez Club Log.

**Non-Goals:**
- Dopasowania logów (`/matches`) i stan LoTW z Club Log (`/lotw-state`).
- Stan wysyłania własnych kart (`QSL_SENT`): zmiana `add-qsl-card-sending`.
- Widok albo filtr kart zamówionych.

## Decisions

### D1. Stan karty „zamówiona”

`Confirmation` dostaje pole `requested: bool`, używane tylko dla karty QSL. Kolumna `qsl_rcvd` przechowuje literę ADIF: `Y` (otrzymana, z datą `qslrdate`), `R` (zamówiona, bez daty) albo `N` (nieotrzymana, wartość domyślna). Kolumna z `NOT NULL` i listą dozwolonych liter pochodzi ze zmiany `add-qsl-card-sending`, więc ta zmiana nie zmienia schematu.

- „Otrzymana” ma pierwszeństwo: zapis karty otrzymanej czyści „zamówiona”, a import zamówień nigdy nie zmienia karty otrzymanej.
- DXCC i dyplomy liczą tylko `rcvd`, więc karta zamówiona nie potwierdza QSO.
- ADIF: import `QSL_RCVD` R ustawia `requested` bez pola dodatkowego. Eksport karty zamówionej to `QSL_RCVD` R bez `QSLRDATE`. `LOTW_QSL_RCVD` i `EQSL_QSL_RCVD` z R zostają polami dodatkowymi jak dotąd.
- Edycja QSO: zamiast pola wyboru karty jest wybór „nieotrzymana / zamówiona / otrzymana”, a data tylko przy „otrzymana”. LoTW i eQSL zostają polami wyboru.

### D2. Które znaki i jakie zapytania

Program pyta o każdy znak stacji, który występuje w QSO logu (efektywny znak: nadpisany w QSO albo z Profilu QSO, wielkimi literami, bez pustych). Znak ze `/` idzie w ścieżce bez kodowania ukośnika, jak w dokumentacji (`/logs/VP8/G7VJR/...`); pozostałe znaki ścieżki są kodowane.

Dla każdego znaku: `GET .../oqrs-matches?since=<data>T00:00:00Z&limit=1000`, a dopóki `next_cursor` nie jest `null`, kolejne strony z `cursor`. Odpowiedź 200 to `{"matches": [{"call", "dxcall", "qsodate", "band", "mode"}], "next_cursor"}`. Zapytania idą kolejno, jedno na raz. Każda strona to jedno zapytanie z ogólnego limitu Club Log (500 na dobę UTC), więc znaki i strony są liczone w Dzienniku.

`since` to data ostatniego udanego pobrania z `add-online-services` (`YYYYMMDD`) od północy UTC. Zamówienia z dnia ostatniego pobrania przychodzą ponownie, co niczego nie psuje (D4). Bez wcześniejszego pobrania program pomija `since` i dostaje całą zaległość.

Odpowiedzi:
- 403 → znak spoza konta: pominięty, z wpisem DEBUG i w raporcie, a pobieranie trwa dla pozostałych znaków,
- 401 → `AuthRejected`, 429 → `RateLimited` z `Retry-After`, inne kody, błąd sieci albo nieczytelna odpowiedź → błąd. Każdy z nich przerywa całe pobieranie, zanim cokolwiek się zapisze.

### D3. Zamówienia jako ADIF

`ConfirmationSource` Club Log zwraca ADIF zbudowany z wierszy wszystkich znaków: `STATION_CALLSIGN` = `dxcall`, `CALL` = `call`, `QSO_DATE` i `TIME_ON` z `qsodate`, `BAND` = pasmo w metrach z literą `M` (`17` → `17M`, `70` i `23` w centymetrach), `MODE` = `mode`, `QSL_RCVD` = R. Dzięki temu dopasowanie, zapis, data ostatniego pobrania, raport i Dziennik idą wspólnym przebiegiem z LoTW i eQSL. Znaki spoza konta wracają do aplikacji obok ADIF.

### D4. Dopasowanie w obrębie znaku stacji

Nowe źródło `QslSource::ClubLogOqrs`:
- `MatchRow` dostaje znak stacji. Dla tego źródła wiersze pochodzą z `qso_effective` (efektywny znak stacji), a rekord pasuje tylko do QSO, którego znak stacji równa się `STATION_CALLSIGN` rekordu. Poza tym zasady dopasowania są te same co dla LoTW i eQSL (znak, pasmo, grupa emisji, czas ±30 min, dokładna emisja ma pierwszeństwo).
- „Już potwierdzone” to karta otrzymana albo już zamówiona: takie QSO trafia do licznika bez zmian.
- Zapis: `UPDATE qso SET qsl_rcvd = 'R' WHERE id = ? AND qsl_rcvd NOT IN ('Y', 'R')`, bez zmiany `qslrdate`.

### D5. Polecenie i raport

Polecenie ma własną etykietę „Pobierz zamówienia OQRS z Club Log”: `Account` dostaje etykietę polecenia pobierania zależną od serwisu. Raport to raport pobierania potwierdzeń z innymi nazwami liczników (zamówienia, oznaczone jako zamówione, bez zmian, bez pasującego QSO) i dodatkową listą znaków spoza konta.

### D6. Wpisy w Dzienniku

Wpisy tylko do Dziennika są po angielsku:
- DEBUG z zapytaniem każdej strony: `Club Log: OQRS request: GET <adres z parametrami>; Authorization: Bearer <hidden>; User-Agent: OxiLog/<wersja>`,
- DEBUG z odpowiedzią: `Club Log: OQRS SP9ABC: HTTP 200, 3 row(s), next page`,
- DEBUG o znaku spoza konta: `Club Log: OQRS SP9ABC/P: callsign not on the account, skipped`.

Start, podsumowanie i błędy idą wspólnym przebiegiem `add-online-services`.

## Risks / Trade-offs

- [Dokumentacja i odpowiedź Club Log opisują kierunek zamówień różnie] → Kierunek ustalony na próbkach i potwierdzony przez operatora. Gdyby Club Log zwracał dla ekspedycji zamówienia od innych, wiersze z `dxcall` innym niż znak z zapytania zostaną pominięte (z wpisem DEBUG), zamiast oznaczyć złe QSO.
- [Wiele znaków stacji w logu zużywa ogólny limit 500 zapytań na dobę] → Jedno zapytanie na znak przy kolejnych pobraniach (`since`). Przy 429 pobieranie kończy się błędem bez zmian w logu.
- [Pasmo w metrach z Club Log nie odpowiada wprost polu `BAND`] → Tabela odwzorowania z testem dla każdego pasma Club Log.

## Migration Plan

Nie dotyczy: kolumna `qsl_rcvd` już przechowuje literę ADIF; wartości `R` z wcześniejszych importów są dziś w `adif_extra` i do wersji 1.0 nie są przenoszone.
