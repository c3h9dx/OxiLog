# eQSL: wysyłka QSO i pobieranie potwierdzeń

OxiLog współpracuje z eQSL.cc (https://www.eqsl.cc/) dwoma poleceniami z menu **Log → Serwisy**:

- **Wyślij oczekujące do eQSL** wysyła QSO, dla których eQSL ma wystawić karty;
- **Pobierz potwierdzenia z eQSL** pobiera karty otrzymane w skrzynce odbiorczej eQSL i oznacza potwierdzone QSO.

Oba działają tylko ręcznie, nigdy same po zapisie QSO. eQSL nie ma API JSON: obie usługi odpowiadają stronami HTML z wynikiem w tekście, a OxiLog odczytuje z nich wynik.

## Konto

Ustawienia → Serwisy → eQSL:

| Pole | Opis |
|---|---|
| Włączony | przełącznik serwisu |
| Login | znak konta eQSL, np. `SP9ABC`; wielkość liter nie ma znaczenia |
| Hasło | hasło konta eQSL (w eQSL wielkość liter ma znaczenie). Jest zaszyfrowane w pliku ustawień i zamaskowane w oknie |
| QTH Nickname | opcjonalny; podaj go, gdy znak ma w eQSL kilka kont |

Bez loginu albo hasła polecenia w menu są niedostępne. Gdy eQSL odrzuci login lub hasło, polecenia eQSL są zablokowane, dopóki nie zmienisz danych w Ustawieniach.

## Znaki stacji i konta eQSL

W eQSL każde konto ma jeden znak. Inny znak to inne konto, dołączone (attached account) do konta głównego. OxiLog ma w Ustawieniach jedno konto eQSL. Wysyła więc tylko QSO, których **znak stacji** jest równy loginowi: nadpisany w QSO albo dziedziczony z Profilu QSO, porównany wielkimi literami.

| Znak stacji QSO | Login `sp9abc` |
|---|---|
| SP9ABC (z profilu „Dom”) | wysyłane |
| SP9ABC/P (profil „Portable”) | pominięte (inny znak stacji) |
| JW/SP9ABC (profil „Svalbard”) | pominięte (inny znak stacji) |
| brak znaku stacji | pominięte (inny znak stacji) |

- Pominięte QSO zostają „do wysłania”. Raport i pasek stanu podają ich liczbę jako „pominięte (inny znak stacji)”.
- QSO innego znaku wyślesz po zmianie loginu i hasła w Ustawieniach na konto tego znaku.
- OxiLog nie wysyła QSO z `/P` na konto znaku bazowego. eQSL zaleca dopisek przy pracy poza domem, bo znak z dopiskiem pozwala dostarczyć kartę na właściwe konto (FAQ eQSL, temat 1091). Dla dyplomów eQSL każde QTH wymaga osobnego konta (temat 1048).
- Dla nowego znaku, np. z prefiksem `JW/`, eQSL każe założyć konto dołączone, zalogować się na nie i wgrywać tam logi tego znaku (temat 1006). Login takiego konta sprawdź na liście kont dołączonych w swoim profilu eQSL.
- eQSL nie przyjmuje w wysyłce `STATION_CALLSIGN` ani `OPERATOR`. Konto wybiera tylko login z nagłówka pliku.

### QTH Nickname

Jeden znak może mieć w eQSL kilka kont, np. dla różnych QTH albo okresów. QTH Nickname odróżnia te konta (temat 1072). Ma do 20 liter, cyfr i spacji i musi być unikalny dla znaku. Nickname nie pozwala wysłać QSO innego znaku: znak stacji nadal musi być równy loginowi.

- Z nickname wszystkie wysyłane QSO trafiają na to konto (pole `APP_EQSL_QTH_NICKNAME` w każdym rekordzie). Pobieranie skrzynki też dotyczy tego konta.
- Bez nickname eQSL wybiera konto znaku po dacie QSO i okresie ważności konta ustawionym w profilu eQSL. Dwa konta tego samego znaku z nakładającymi się okresami to błąd po stronie eQSL.
- OxiLog obsługuje jeden nickname naraz.

## Stan wysłania QSO

Każde QSO ma dla eQSL własny stan, niezależny od LoTW i Club Log. Stan to litera pola ADIF `EQSL_QSL_SENT`, a data wysłania to `EQSL_QSLSDATE`:

| Litera | Stan | Oczekujące? |
|---|---|---|
| brak, `N`, `R`, `Q` i inne | do wysłania | tak |
| `Y` | wysłane (z datą) | nie |
| `I` | nie wysyłać | nie |

eQSL nie ma stanu „zmienione po wysłaniu”. Edycja QSO wysłanego do eQSL nie zmienia jego stanu. Żeby wysłać poprawione QSO jeszcze raz, ustaw w oknie edycji QSO stan eQSL „do wysłania”.

## QSO oczekujące

„Oczekujące” to QSO bez stanu `Y` i `I` ze znakiem stacji równym loginowi. Gdy nie ma nic do wysłania, program tylko pokazuje to na pasku stanu i nie łączy się z eQSL.

## Przebieg wysyłki

1. Program dzieli oczekujące QSO na paczki po najwyżej 250 i wysyła je kolejno jako plik ADIF.
2. eQSL odpowiada stroną z wierszem `Result: N out of M records added` i ostrzeżeniem dla każdego rekordu, którego nie dodał, np. `Warning: Y=2026 M=12 D=20 DL1ABC 20M CW Bad record: Duplicate`.
3. Program przypisuje ostrzeżenia do QSO po dacie, znaku, paśmie i emisji. Rekordy bez ostrzeżenia są przyjęte, jeśli liczby się zgadzają.
4. Ostrzeżenie nie podaje godziny. Gdy pasuje do kilku QSO (np. dwa QSO z DL1ABC tego samego dnia na 20M w CW), program wysyła te QSO drugi raz, każde osobno. QSO już dodane wraca wtedy jako duplikat, więc wynik jest jednoznaczny.
5. Program zapisuje wynik:

| Wynik eQSL | Znaczenie | Nowy stan QSO |
|---|---|---|
| dodany (bez ostrzeżenia) | nowe QSO | wysłane (`Y`, dzisiejsza data) |
| `Bad record: Duplicate` | eQSL już ma to QSO | wysłane (`Y`, dzisiejsza data) |
| inne `Warning: … Bad …`, np. `Bad Mode: XYZ`, `Bad Band/Freq: 99M`, `QSO Date/Time in Future` | odrzucone z przyczyną | bez zmian: QSO pójdzie przy następnej wysyłce |

Po wysyłce program otwiera raport: wysłane, już obecne, odrzucone (z przyczyną przy każdym QSO), pominięte z innym znakiem stacji i, przy przerwanej wysyłce, niewysłane.

### Błędy

Program nie ponawia nieudanej paczki, tylko kończy wysyłkę i pokazuje błąd na pasku stanu. QSO z paczek przyjętych przed błędem mają już stan „wysłane”, a reszta zostaje bez zmian.

| Odpowiedź | Co robi program |
|---|---|
| `Error: No match on eQSL_User/eQSL_Pswd …` | dane logowania odrzucone; eQSL jest zablokowany do zmiany danych w Ustawieniach. eQSL daje ten błąd także wtedy, gdy data QSO nie mieści się w okresie żadnego konta tego znaku |
| inny wiersz `Error: …`, np. `The system is down` | błąd z treścią z eQSL |
| strona bez wiersza `Result` albo liczby się nie zgadzają | wynik nieznany: wszystkie QSO paczki zostają „do wysłania”, a Dziennik dostaje WARN z fragmentem strony |
| kod HTTP inny niż 200 (np. 503 w czasie przerwy technicznej), brak sieci, przekroczony czas | błąd z przyczyną |

Komunikat `Caution: ProgramID or Logger not found` nie jest błędem i program go pomija.

## Wysyłane dane

Zapytanie: `POST https://www.eqsl.cc/qslcard/ImportADIF.cfm` jako `multipart/form-data`, z plikiem `oxilog.adi` w polu `Filename` i nagłówkiem `User-Agent: OxiLog/<wersja>`. Login i hasło są tylko w treści pliku, nigdy w adresie:

```
OxiLog ADIF export
<ADIF_VER:5>3.1.5
<PROGRAMID:6>OxiLog
<PROGRAMVERSION:5>0.1.0
<EQSL_USER:6>SP9ABC
<EQSL_PSWD:…>…
<EOH>
<CALL:6>DL1ABC <QSO_DATE:8>20261220 <TIME_ON:6>140300 <BAND:3>20m <FREQ:9>14.025000 <MODE:2>CW <RST_SENT:3>599 <EOR>
```

Pola rekordu (pole trafia do rekordu tylko wtedy, gdy QSO ma wartość):

| Pole ADIF | Co to jest |
|---|---|
| `CALL` | znak korespondenta |
| `QSO_DATE`, `TIME_ON` | data i czas UTC |
| `BAND`, `FREQ` | pasmo i częstotliwość w MHz |
| `MODE`, `SUBMODE` | emisja, jak w eksporcie ADIF: USB i LSB jako `SSB` + `USB`/`LSB`, ogólne SSB jako samo `SSB`, FT4 jako `MFSK` + `FT4` |
| `RST_SENT` | raport nadany (trafia na kartę) |
| `PROP_MODE` | rodzaj propagacji, gdy QSO go ma |
| `APP_EQSL_QTH_NICKNAME` | QTH Nickname z Ustawień, gdy jest podany |

Nie są wysyłane:

- raport odebrany, imię i QTH korespondenta, lokator korespondenta;
- znak stacji, operator i pola stacji (własny lokator, moc, sprzęt): konto wybiera login, a własne dane bierze z profilu konta eQSL;
- pola DXCC, referencje SOTA, POTA, WWFF i IOTA oraz wymiana zawodów;
- potwierdzenia i stany wysłania do serwisów;
- komentarz QSO i pola dodatkowe ADIF (`adif_extra`), m.in. wiadomości QSL.

## Pobieranie potwierdzeń

1. Program wysyła `GET https://www.eqsl.cc/qslcard/DownloadInBox.cfm` z parametrami `UserName`, `Password`, `RcvdSince` i `QTHNickname` (gdy podany).
   - `RcvdSince` to dzień ostatniego udanego pobrania (`RRRRMMDD`). Przy pierwszym pobraniu go nie ma, więc eQSL zwraca całą skrzynkę.
   - eQSL przyjmuje dane logowania do skrzynki tylko w adresie. Zapytanie idzie wyłącznie po HTTPS, a we wpisach Dziennika hasło jest zastąpione `***`.
2. eQSL odpowiada stroną `Your ADIF log file has been built` z linkiem do pliku `.adi` w katalogu `downloadedfiles` i program od razu pobiera ten plik. eQSL usuwa go po kilku godzinach.
3. Plik przechodzi przez ten sam import co **Log → Importuj potwierdzenia…** z rodzajem eQSL. Rekord pasuje do QSO z tym samym znakiem, pasmem i grupą emisji, z czasem różnym najwyżej o 30 minut. Data potwierdzenia pochodzi z pola `EQSL_QSLRDATE` pliku eQSL.
4. Raport podaje liczbę rekordów, potwierdzonych QSO, już wcześniej potwierdzonych i rekordów bez pasującego QSO. Program zapisuje datę pobrania.

`RcvdSince` to dzień, więc karty z dnia ostatniego pobrania wrócą przy następnym. Raport liczy je jako już potwierdzone.

| Odpowiedź skrzynki | Co robi program |
|---|---|
| `You have no log entries` | pusta skrzynka: raport z zerem rekordów, data pobrania aktualizowana |
| `Error: No such Username/Password found` | dane logowania odrzucone, jak przy wysyłce |
| strona bez linku do pliku `.adi` | błąd, a Dziennik dostaje WARN z fragmentem strony |

Plik skrzynki to log **przychodzący**: znak i raport w rekordzie to dane nadawcy karty. Import zmienia tylko pola potwierdzenia eQSL, nigdy raportów ani innych danych QSO.

## Wpisy w Dzienniku

Wpisy tylko do Dziennika są po angielsku. Żaden wpis nie zawiera hasła.

| Poziom | Kiedy | Przykład |
|---|---|---|
| INFO | początek wysyłki | `eQSL: uploading 120 QSO(s)` |
| DEBUG | przed każdą paczką | `eQSL: batch 1/1, 120 QSO(s)` |
| DEBUG | całe zapytanie paczki, z ukrytym hasłem | `eQSL: batch 1/1 request: POST https://www.eqsl.cc/qslcard/ImportADIF.cfm; multipart field Filename; body: OxiLog ADIF export <ADIF_VER:5>3.1.5 … <EQSL_PSWD:9><hidden> <EOH> …` |
| DEBUG | po odpowiedzi na paczkę | `eQSL: batch 1/1: sent 120, added 117, duplicate 2, rejected 1` |
| DEBUG | ostrzeżenia pasujące do kilku QSO | `eQSL: batch 1/1: 2 ambiguous warning match(es), sending one by one` |
| WARN | każde odrzucone QSO | `eQSL: rejected QSO with DL1ABC at 2026-12-20 14:03 UTC: Bad Mode: XYZ` |
| WARN | nieczytelna odpowiedź | `eQSL: unreadable upload reply (batch 1/1): …` z fragmentem strony |
| INFO | początek pobierania | `eQSL: downloading confirmations` |
| DEBUG | zapytania skrzynki, z ukrytym hasłem | `eQSL: GET https://www.eqsl.cc/qslcard/DownloadInBox.cfm?UserName=SP9ABC&Password=***&RcvdSince=20261205` |
| DEBUG | liczba rekordów w pobranym pliku | `eQSL: inbox file has 12 record(s)` |
| INFO albo ERROR | koniec działania | podsumowanie albo błąd, ten sam tekst co na pasku stanu |

Wpisy DEBUG widać tylko po uruchomieniu programu z `--debug`.

## Źródła

Protokół sprawdzono 21 grudnia 2026 w dokumentacji eQSL dla programistów (`Programming.cfm`, `ImportADIF.txt`, `DownloadInBox.txt`, `ADIFContentSpecs.cfm`) i w FAQ eQSL (tematy 1006, 1048, 1072, 1091). Treść odpowiedzi sprawdzono na publicznym koncie testowym z dokumentacji (TEST-SWL). Zapisane odpowiedzi leżą w `crates/app/tests/data/eqsl/` i służą do testów.
