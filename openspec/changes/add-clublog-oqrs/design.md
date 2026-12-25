# Design

## Context

- `QslRcvd` ma już stany N, Y, R i I. Przechowuje je baza, ADIF i synchronizacja, a R i I nie potwierdzają QSO. Edycja QSO zachowuje R i I, ale ich nie pokazuje, a kolumna „Karta QSL” jest przy nich pusta.
- `qsl::plan` dopasowuje rekordy ADIF do QSO po znaku korespondenta, paśmie, grupie emisji i czasie ±30 min, bez znaku stacji.
- Club Log ma w programie token, transport HTTPS z atrapą w testach oraz obsługę 401, 403 i 429.
- `GET https://clublog.org/api/v1/logs/{call}/oqrs-matches` zwraca `{"matches": [{"call", "dxcall", "qsodate", "band", "mode"}], "next_cursor"}`. Parametry: `since`, `limit`, `cursor`. Bez `since` odpowiedź obejmuje wszystko. Próbki są w `crates/app/tests/data/clublog/oqrs-*.json`, ze znakiem konta zamienionym na SP9ABC.

## Kierunek zamówień

Dokumentacja Club Log opisuje `oqrs-matches` jako listę stacji, które proszą operatora o kartę. Porównanie z kontem operatora z 2026-12-25 pokazuje co innego:

- wszystkie 10 wierszy to QSO z 5 stacjami, u których operator sam zamówił karty (zakładka Outbound),
- `call` to stacja, u której karta jest zamówiona, a `dxcall` to znak operatora,
- dwie prośby przez biuro do operatora (zakładka Inbound) nie przyszły,
- API nie zwróciło wszystkich zamówień z zakładki Outbound i nie podaje ich statusu,
- każdy wiersz pasuje do QSO w logu, z różnicą czasu do 2 min 15 s.

Wiersz oznacza więc `QSL_RCVD` R, a nie `QSL_SENT`. **Nie wiadomo**, co API zwraca, gdy ktoś zamówi kartę direct u operatora, bo konto nie miało takiej prośby. Rozstrzyga to próba z D1.

## Goals / Non-Goals

**Goals:**
- Stan „zamówiona” widoczny i ustawiany także bez Club Log.
- Dopasowanie w obrębie znaku stacji wspólne z `add-clublog-oqrs-bureau`.

**Non-Goals:**
- Wykrywanie, że zamówiona karta przyszła albo że zamówienie anulowano.

## Wpływ na bazę

| Działanie | `qsl_rcvd` | `qslrdate` |
|---|---|---|
| Pobranie zamówienia, karta nieotrzymana | N → R | pusta |
| Pobranie, karta zamówiona, otrzymana albo pomijana | R, Y, I bez zmian | bez zmian |
| Edycja QSO: „zamówiona” | → R | pusta |
| Edycja QSO: „otrzymana” | → Y | podana data albo dzisiejsza |
| Edycja QSO: „nieotrzymana” | → N | pusta |
| Edycja QSO: „pomijana” | → I | pusta |
| Kolumna „Karta QSL” w oknie Log | tylko odczyt | tylko odczyt |

Pobranie nie zmienia `qsl_sent`, `qslsdate`, `qsl_sent_via`, `qsl_via` ani kolumn LoTW, eQSL i Club Log. Nie zapisuje też daty w `service_sync`.

## Decisions

### D1. Próba z prośbą direct

Próba odbywa się po napisaniu pobierania i oznaczania (decyzja operatora z 2026-12-25), ale przed zakończeniem zmiany. Operator włącza w Club Log przyjmowanie próśb direct, a inna stacja, z którą ma QSO w Club Log, zamawia u niego kartę direct. Odpowiedź API sprzed prośby porównuje się z odpowiedzią po niej.

| Wynik | Skutek |
|---|---|
| Brak nowego wiersza | API podaje tylko własne zamówienia; design bez zmian |
| Nowy wiersz z `dxcall` innym niż znak z zapytania | można go odróżnić; wystarcza pominięcie z D2 |
| Nowy wiersz w tym samym układzie co własne zamówienie | dane są niejednoznaczne: prośba fałszywie oznaczyłaby `qsl_rcvd` jako R |

W trzecim przypadku zasady ustala się z operatorem i poprawia w spec i w kodzie. Możliwości: lista zamówień do zatwierdzenia przed zapisem, odjęcie próśb z pliku „OQRS ADIF Download” albo rezygnacja z pobierania. Fałszywe R nie potwierdza QSO i nie zmienia karty otrzymanej, ale pokazuje zamówienie, którego nie było.

Stan karty w Edycji QSO i w oknie Log nie zależy od wyniku.

### D2. Zapytania

Program pyta kolejno o każdy efektywny znak stacji z QSO logu, wielkimi literami. `/` w ścieżce nie jest kodowany, zgodnie z dokumentacją. Zapytanie ma `limit=1000`, a kolejne strony `cursor`, dopóki `next_cursor` nie jest `null`.

Program nie wysyła `since` i nie pamięta daty pobrania. Lista jest krótka, a data gubiłaby zamówienia do QSO dodanych do logu później i do znaków dodanych później do konta.

- Wiersz z `dxcall` innym niż znak z zapytania jest pomijany i liczony.
- 403 → znak spoza konta: pominięty i podany w raporcie.
- 401 → `AuthRejected`, 429 → `RateLimited`, pozostałe kody, błąd sieci i nieczytelna odpowiedź → błąd. Każdy z nich przerywa działanie przed zapisem czegokolwiek.

### D3. Zamówienia jako ADIF

Wiersze zmieniają się w rekordy ADIF: `STATION_CALLSIGN` z `dxcall`, `CALL`, `QSO_DATE` i `TIME_ON` z `qsodate`, `BAND`, `MODE`, `QSL_RCVD` R. Pasmo z Club Log to metry, a 70, 23 i 13 to centymetry. Dzięki temu dopasowanie i problematyczne wpisy działają na tym samym typie co przy innych importach.

### D4. Dopasowanie i zapis

Wybór najlepszego QSO jest wspólną funkcją wydzieloną z `qsl::plan`; kandydatami są tylko QSO z tym samym efektywnym znakiem stacji. Tej samej funkcji potrzebuje `add-clublog-oqrs-bureau`, więc wydziela ją zmiana zrobiona wcześniej. Kolejny wiersz o to samo QSO jest liczony jako „bez zmian”.

Zapis to jedna transakcja: `UPDATE qso SET qsl_rcvd = 'R' WHERE id = ? AND qsl_rcvd = 'N'`. Warunek chroni kartę oznaczoną w międzyczasie. „Pomijana” zostaje, bo operator wybrał ją świadomie.

Zamówienia mają własną ścieżkę zapisu zamiast nowego `QslSource`: źródła potwierdzeń ustawiają Y z datą i zapisują datę pobrania, a tu nie ma żadnej z tych rzeczy.

### D5. Edycja QSO i okno Log

Karta od korespondenta ma listę: „nieotrzymana”, „zamówiona”, „otrzymana”, „pomijana”. Pole daty jest czynne tylko przy „otrzymana”. Bez „pomijana” lista pokazywałaby zaimportowane I jako coś innego. LoTW i eQSL zachowują pole „otrzymane”, bo ich stan ustawia serwis.

Kolumna „Karta QSL” pokazuje „zamówiona” przy R, a przy N i I zostaje pusta. W sortowaniu zamówione są razem, między pustymi a otrzymanymi.

### D6. Dziennik

Wpisy tylko do Dziennika:
- DEBUG: `Club Log: OQRS request: GET <adres z parametrami>; Authorization: Bearer <hidden>; User-Agent: <wysłana wartość>`,
- DEBUG: `Club Log: OQRS SP9ABC: HTTP 200, 3 row(s), next page`,
- DEBUG: `Club Log: OQRS SP9ABC/P: callsign not on the account, skipped`,
- WARN: `Club Log: OQRS SP9ABC: 1 row(s) for another callsign skipped`.

## Risks / Trade-offs

- [Prośba direct innej stacji wygląda jak własne zamówienie] → Próba z D1 przed zakończeniem zmiany; do tego czasu ostrzega o tym `docs/club-log.md`.
- [API nie zwraca wszystkich zamówień] → Stan „zamówiona” można ustawić w Edycji QSO; dokumentacja o tym mówi.
- [Zamówienie anulowane w Club Log zostaje w logu jako R] → Operator zmienia stan w Edycji QSO, ale następne pobranie ustawi R ponownie, jeśli API nadal zwraca ten wiersz.
- [Brak znaku w `User-Agent` grozi blokadą dostępu] → Osobna zmiana, konieczna przed użyciem pobierania na prawdziwym koncie.
- [Wiele znaków stacji zużywa limit 500 zapytań na dobę] → Zwykle jedno zapytanie na znak; 429 kończy pobieranie bez zmian w logu.
