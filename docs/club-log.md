# Club Log: wysyłka QSO i zamówienia OQRS

OxiLog wysyła QSO do Club Log (https://clublog.org/) przez REST API Club Log, poleceniem **Synchronizacja → Wyślij oczekujące do Club Log**. Wysyłka działa tylko ręcznie, nigdy sama po zapisie QSO.

## Konto

Ustawienia → Serwisy → Club Log ma tylko dwa pola:

| Pole | Opis |
|---|---|
| Włączony | przełącznik serwisu |
| Token API | tworzysz go w Club Log: Settings → API → Create token. Jest zaszyfrowany w pliku ustawień i zamaskowany w oknie. Hasło konta nie jest potrzebne |

Bez tokenu polecenie w menu jest niedostępne, a sekcja to wskazuje.

Token testowy (tryb testowy Club Log) sprawdza QSO i niczego nie zapisuje. OxiLog pokazuje wtedy w raporcie przy każdym QSO komunikat Club Log, np. „Test mode: parameters ok, nothing stored.”, i nie zmienia stanu QSO. Można nim bezpiecznie sprawdzić konto na prawdziwym logu.

## Znaki stacji i logi Club Log

Jedno konto Club Log może mieć wiele znaków (Settings → Callsigns), a każdy znak ma w Club Log osobny log. Token obejmuje całe konto.

OxiLog nie ma w Ustawieniach znaku logu. Każde QSO trafia do logu Club Log o swoim **znaku stacji**: nadpisanym w QSO albo dziedziczonym z Profilu QSO. Przykład:

| Znak stacji QSO | Log w Club Log |
|---|---|
| SP9ABC (z profilu „Dom”) | SP9ABC |
| SP9ABC/P (nadpisany w QSO albo z profilu „Portable”) | SP9ABC/P |
| SP0KLUB (profil klubowy) | SP0KLUB |

- Każdy znak trzeba dodać do konta Club Log, także wersję z `/P` albo z prefiksem (`EA8/SP9ABC`). Dla Club Log `SP9ABC` i `SP9ABC/P` to dwa różne logi. Club Log prosi, żeby log zawierał tylko QSO swojego znaku.
- QSO ze znakiem, którego nie ma na koncie, Club Log odrzuca z komunikatem „That callsign is not on this account.”. QSO zostaje „do wysłania”, a raport podaje przyczynę. Po dodaniu znaku w Club Log następna wysyłka je dostarczy.
- QSO bez znaku stacji (np. zaimportowane bez Profilu QSO) nie są wysyłane. Raport podaje ich liczbę jako „pominięte (brak znaku stacji)”.
- Znaki z tego samego kraju DXCC można w Club Log połączyć (Settings → Linking). Łączy to tylko wyniki w tabelach ligowych, a logi zostają osobne.

## Stan wysłania QSO

Każde QSO ma dla Club Log własny stan, niezależny od LoTW i eQSL. Stan to litera pola ADIF `CLUBLOG_QSO_UPLOAD_STATUS`, a data wysłania to `CLUBLOG_QSO_UPLOAD_DATE`:

| Litera | Stan | Oczekujące? |
|---|---|---|
| brak | do wysłania (np. nowe QSO) | tak |
| `M` | zmienione po wysłaniu | tak |
| `Y` | wysłane (z datą) | nie |
| `N` | nie wysyłać | nie |

Każda inna litera, np. z importu ADIF, też liczy się jako oczekująca. Stan można zmienić ręcznie w oknie edycji QSO, np. ustawić „nie wysyłać” dla QSO, które nie mają trafić do Club Log.

## QSO oczekujące

„Oczekujące” to QSO, których Club Log jeszcze nie dostał albo musi dostać ponownie: każde QSO bez stanu `Y` i `N`, każdego znaku stacji. Gdy nie ma nic do wysłania, program tylko pokazuje to na pasku stanu i nie łączy się z Club Log.

## Przebieg wysyłki

1. Program dzieli oczekujące QSO na paczki po najwyżej 100 i wysyła je kolejno. Na przykład 1200 QSO to 12 paczek. Jedna paczka może zawierać QSO różnych znaków stacji: każde QSO ma w paczce własny znak.
2. Club Log zwraca wynik dla każdego QSO w paczce.
3. Program zapisuje wynik:

| Wynik Club Log | Znaczenie | Nowy stan QSO |
|---|---|---|
| `created` | nowe QSO | wysłane (`Y`, dzisiejsza data) |
| `updated` | poprawione QSO | wysłane (`Y`, dzisiejsza data) |
| `duplicate` | Club Log już ma to QSO | wysłane (`Y`, dzisiejsza data) |
| `rejected` | odrzucone z przyczyną | bez zmian: QSO pójdzie przy następnej wysyłce |
| tryb testowy | sprawdzone, niezapisane | bez zmian |

Po wysyłce program otwiera raport: wysłane, już obecne, odrzucone (z przyczyną przy każdym QSO), a gdy takie są, także pominięte bez znaku stacji i niewysłane przy przerwanej wysyłce.

### Błędy

Program nie ponawia nieudanej paczki, tylko kończy wysyłkę i pokazuje błąd na pasku stanu. QSO z paczek przyjętych przed błędem mają już stan „wysłane”, a reszta zostaje bez zmian.

| Odpowiedź | Co robi program |
|---|---|
| 401 (zły albo cofnięty token), 403 | dane logowania odrzucone; Club Log jest zablokowany do zmiany tokenu w Ustawieniach |
| 429 (limit zapytań) | błąd z czasem oczekiwania z nagłówka `Retry-After` |
| 422 i inne kody, brak sieci, przekroczony czas | błąd z przyczyną |

Limity Club Log: 60 zapytań na minutę i zwykle 10 000 zapytań wysyłki QSO na dobę UTC. Paczka liczy się jako jedno zapytanie.

## Kiedy QSO dostaje stan „zmienione po wysłaniu” (`M`)

QSO ze stanem „wysłane” (`Y`) dostaje `M`, gdy:

- **Edycja QSO** zmieni pole łączności: znak, czas, częstotliwość, pasmo, emisję, raporty, lokator, referencje albo wymianę. Dziennik dostaje wpis INFO.
- **Edycja Profilu QSO** zmieni znak stacji. `M` dostają wtedy QSO tego profilu, które dziedziczą znak z profilu. QSO z własnym znakiem stacji, niewysłane i „nie wysyłać” się nie zmieniają, a data wysłania zostaje. Dziennik dostaje wpis INFO z liczbą oznaczonych QSO i nazwą profilu.

Zmiana innych pól stacji w profilu (lokator, moc, sprzęt) nie ustawia `M`, bo Club Log tych pól nie dostaje. Przywrócenie danych profilu też nie ustawia `M`.

QSO z `M` przy następnej wysyłce idzie do Club Log ponownie. Club Log rozpoznaje QSO po znaku, czasie i paśmie, więc:

- Poprawka raportu albo lokatora poprawia QSO w Club Log (`updated`).
- Poprawka znaku, czasu albo pasma tworzy w Club Log nowe QSO, a stara wersja zostaje. OxiLog nie usuwa QSO z Club Log.
- Po zmianie znaku w profilu QSO z `M` trafią do logu nowego znaku, jeśli ten znak jest na koncie Club Log. Wersje w logu starego znaku zostają w Club Log.

## Wysyłane dane

Zapytanie: `POST https://clublog.org/api/v1/qso/batch` z nagłówkami:

- `Authorization: Bearer <token>`: token jest tylko tutaj, nigdy w adresie ani w Dzienniku;
- `Content-Type: application/json`;
- `User-Agent: OxiLog/<wersja>`: bez danych użytkownika.

Treść to paczka QSO; każde QSO to znak stacji tego QSO (log Club Log) i jeden rekord ADIF:

```json
{"qsos": [
  {"call": "SP9ABC", "adif": "<CALL:6>DL1ABC <QSO_DATE:8>20261220 <TIME_ON:6>140300 <BAND:3>20m <FREQ:9>14.025000 <MODE:2>CW <RST_SENT:3>599 <RST_RCVD:3>579 <GRIDSQUARE:4>JO62 <LOTW_QSL_RCVD:1>Y <LOTW_QSLRDATE:8>20261201 <EOR>"}
]}
```

Pola rekordu (pole trafia do rekordu tylko wtedy, gdy QSO ma wartość):

| Pole ADIF | Co to jest |
|---|---|
| `CALL` | znak korespondenta |
| `QSO_DATE`, `TIME_ON` | data i czas UTC |
| `BAND`, `FREQ` | pasmo i częstotliwość w MHz |
| `MODE`, `SUBMODE` | emisja, jak w eksporcie ADIF: USB i LSB jako `SSB` + `USB`/`LSB`, ogólne SSB jako samo `SSB`, FT4 jako `MFSK` + `FT4` |
| `RST_SENT`, `RST_RCVD` | raporty |
| `GRIDSQUARE` | lokator korespondenta |
| `QSL_RCVD`, `QSLRDATE` | otrzymana karta QSL i jej data |
| `LOTW_QSL_RCVD`, `LOTW_QSLRDATE` | potwierdzenie LoTW i jego data |

Potwierdzenia są wysyłane, bo Club Log liczy z nich potwierdzone kraje.

Nie są wysyłane:

- imię i QTH korespondenta;
- operator i pola stacji (własny lokator, moc, sprzęt); znak stacji idzie w polu `call` paczki, a nie w rekordzie (`STATION_CALLSIGN` Club Log i tak pomija);
- pola DXCC (kraj, strefy, kontynent): Club Log wylicza je sam;
- referencje SOTA, POTA, WWFF i IOTA oraz wymiana zawodów;
- potwierdzenia eQSL i stany wysłania do serwisów;
- komentarz QSO i pola dodatkowe ADIF (`adif_extra`).

## Pobieranie zamówień OQRS

**Synchronizacja → Pobierz zamówienia OQRS z Club Log** oznacza karty, które zamówiłeś u innych stacji przez OQRS. W pasującym QSO stan karty od korespondenta (`qsl_rcvd`) zmienia się z „nieotrzymana” (`N`) na „zamówiona” (`R`). Karty zamówione, otrzymane i pomijane zostają bez zmian, tak samo Twoja własna karta (`qsl_sent`) i stany wysłania.

1. Program pyta o każdy znak stacji z QSO logu: `GET https://clublog.org/api/v1/logs/<znak>/oqrs-matches`. Zawsze pobiera całą listę, więc QSO dodane później też dostanie swój stan.
2. Zamówienie pasuje do QSO z tym samym znakiem stacji, znakiem korespondenta, pasmem i grupą emisji oraz czasem ±30 min.
3. Raport podaje liczby i znaki, których nie ma na koncie Club Log. Zamówienia bez pasującego QSO pokazuje przycisk **Pokaż problematyczne**.

Błąd (odrzucony token, limit zapytań, brak sieci) przerywa pobieranie i nie zmienia żadnego QSO.

**Ograniczenia:**

- Club Log nie zwraca przez API wszystkich zamówień, np. przez biuro. Brakujące oznacz w Edycji QSO: **Karta QSL** → „zamówiona”.
- Zamówienie anulowane w Club Log zostaje w logu jako „zamówiona”, dopóki nie zmienisz go w Edycji QSO.
- Nie sprawdzono jeszcze, czy API zwraca też prośby innych stacji o Twoją kartę direct. Jeśli zwraca je w tej samej postaci, program oznaczy takie QSO jako „zamówiona”, choć karty nie zamawiałeś. Po pobraniu porównaj wynik z zakładką Outbound w Club Log.

## Wpisy w Dzienniku

Wpisy tylko do Dziennika są po angielsku. Żaden wpis nie zawiera tokenu.

| Poziom | Kiedy | Przykład |
|---|---|---|
| INFO | początek wysyłki | `Club Log: uploading 120 QSO(s)` |
| DEBUG | przed każdą paczką | `Club Log: batch 1/2, 100 QSO(s)` |
| DEBUG | całe zapytanie paczki: metoda, adres, nagłówki z ukrytym tokenem i treść JSON taka, jak wysłana | `Club Log: batch 1/2 request: POST https://clublog.org/api/v1/qso/batch; Authorization: Bearer <hidden>; Content-Type: application/json; User-Agent: OxiLog/0.1.0; body: {"qsos":[...]}` |
| DEBUG | po odpowiedzi na paczkę | `Club Log: batch 1/2: HTTP 200, created 98, rejected 2` |
| WARN | każde odrzucone QSO | `Club Log: rejected QSO with DL1ABC at 2026-12-01 12:34 UTC: That callsign is not on this account.` |
| WARN | limit zapytań | `Club Log: rate limit reached at batch 2/2; retry after 300 s` |
| INFO albo ERROR | koniec wysyłki | podsumowanie albo błąd, ten sam tekst co na pasku stanu |
| INFO | początek pobierania zamówień | `Club Log: downloading OQRS orders` |
| DEBUG | zapytanie o stronę zamówień | `Club Log: OQRS request: GET https://clublog.org/api/v1/logs/SP9ABC/oqrs-matches?limit=1000; Authorization: Bearer <hidden>; User-Agent: OxiLog/0.1.0` |
| DEBUG | odpowiedź ze stroną zamówień | `Club Log: OQRS SP9ABC: HTTP 200, 3 row(s), next page` |
| DEBUG | znak spoza konta | `Club Log: OQRS SP9ABC/P: callsign not on the account, skipped` |
| WARN | wiersze innego znaku | `Club Log: OQRS SP9ABC: 1 row(s) for another callsign skipped` |
| INFO albo ERROR | koniec pobierania zamówień | podsumowanie albo błąd, ten sam tekst co na pasku stanu |
| INFO | oznaczenie `M` po zmianie znaku w profilu | `Club Log: 3 QSO(s) marked as modified after the station callsign changed in QSO Profile "Dom"` |

Wpisy DEBUG widać tylko po uruchomieniu programu z `--debug`.
