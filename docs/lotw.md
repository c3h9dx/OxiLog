# LoTW: co jest wysyłane, gdzie jest podpis i co przychodzi w raporcie

OxiLog współpracuje z Logbook of the World (LoTW, ARRL) przez zainstalowany w systemie program TQSL. Szczegóły spike'u, kody wyjścia `tqsl.exe` i zgodność z dokumentacją LoTW opisuje `docs/lotw-tqsllib.md`. Ten plik opisuje, jakie dane krążą między OxiLog a LoTW.

## Wysyłka: podpisany plik `.tq8`, nie ADIF

Do LoTW nie trafia zwykły ADIF. ADIF powstaje tylko na chwilę, jako wejście dla TQSL, i zawiera wyłącznie pola potrzebne LoTW:

`CALL`, `QSO_DATE`, `TIME_ON`, `BAND`, `BAND_RX`, `FREQ`, `FREQ_RX`, `MODE`, `SUBMODE`, `PROP_MODE`, `SAT_NAME`, `STATION_CALLSIGN`, `MY_GRIDSQUARE`, `MY_DXCC`, `MY_CQ_ZONE`, `MY_ITU_ZONE`, `MY_IOTA`, `MY_STATE`, `MY_CNTY`.

**Łączności satelitarne.** TQSL przyjmuje `PROP_MODE` SAT tylko z nazwą satelity, a nazwę satelity tylko z SAT. QSO z jednym z tych pól OxiLog odrzuca przed podpisem, na każdym systemie. Gdy TQSL nie zna podanego satelity, odpada tylko to QSO, z przyczyną od TQSL, a reszta jest podpisywana i wysyłana. Odrzucone QSO zostaje „do wysłania”, a propagację i nazwę satelity poprawia się w Edycji QSO.

Uwagi, RST, nazwisko i inne pola QSO nie są wysyłane (lista `FIELDS` w `crates/app/src/lotw.rs`).

TQSL zamienia te rekordy na format GABBI i zapisuje je jako plik `.tq8` (tekst spakowany gzipem). W pliku są rekordy:

| Rekord | Zawartość |
|---|---|
| `tCERT` | certyfikat publiczny wydany przez ARRL dla znaku (bez klucza prywatnego) |
| `tSTATION` | lokalizacja stacji: znak, DXCC, lokator, strefy CQ i ITU, IOTA, stan i hrabstwo |
| `tCONTACT` | jedno QSO z własnym podpisem |

OxiLog wysyła `.tq8` przez HTTPS: `POST https://lotw.arrl.org/lotw/upload`, `multipart/form-data`, pole `upfile`, bez logowania. Wynik serwer podaje w znacznikach `<!-- .UPL. accepted -->` albo `<!-- .UPL. rejected -->` i `<!-- .UPLMESSAGE. … -->`.

Sposób zależy od systemu:

- **macOS i Linux:** OxiLog przekazuje rekordy bibliotece `tqsllib` z zainstalowanego TQSL, w pamięci, odbiera gotowy `.tq8` i sam go wysyła.
- **Windows:** `tqsllib2.dll` jest 32-bitowa, więc OxiLog zapisuje tymczasowy plik `.adi` i uruchamia `tqsl.exe`, który podpisuje i wysyła `.tq8` sam (design D6 zmiany `add-lotw-sync`). Plik tymczasowy jest potem usuwany.

## Podpis łączności

Każde QSO ma własny podpis w swoim rekordzie `tCONTACT`, w polu `SIGNATURE`. TQSL podpisuje go kluczem prywatnym certyfikatu (RSA), który leży w katalogu TQSL: `~/.tqsl` na macOS i Linuksie, `%APPDATA%\TrustedQSL` na Windows. Podpis obejmuje:

- dane stacji z lokalizacji: znak, DXCC, lokator, strefy i pozostałe pola lokalizacji;
- dane QSO: znak korespondenta, pasmo, emisję, częstotliwość, datę i czas, a przy łącznościach satelitarnych rodzaj propagacji i satelitę.

LoTW sprawdza podpis certyfikatem z `tCERT`, a ten certyfikat jest podpisany przez ARRL. Dzięki temu wiadomo, że QSO pochodzi od posiadacza znaku i nie zostało zmienione po drodze. Klucz prywatny nie opuszcza komputera. Gdy jest chroniony hasłem, TQSL dostaje hasło klucza z ustawień LoTW w OxiLog.

TQSL zapisuje podpisane QSO w swojej bazie duplikatów i nie podpisuje ich drugi raz; takie QSO OxiLog oznacza jako „już obecne”.

## Pobieranie: zwykły ADIF, bez podpisu

Potwierdzenia przychodzą jako zwykły ADIF:

```
GET https://lotw.arrl.org/lotwuser/lotwreport.adi?login=…&password=…&qso_query=1&qso_qsl=yes&qso_qsldetail=yes&qso_qslsince=RRRR-MM-DD
```

Logowanie jest loginem i hasłem konta LoTW (nie certyfikatem). Plik nie ma podpisu; jego autentyczność zapewnia HTTPS do serwera ARRL. `qso_qslsince` to data poprzedniego udanego pobrania, a przy pierwszym `1900-01-01`. LoTW traktuje tę datę włącznie, więc ponowne pobranie tego samego dnia zwraca potwierdzenia już zapisane; OxiLog liczy wtedy 0 nowych potwierdzeń.

Przykład (syntetyczny, `crates/app/tests/data/lotw/report-confirmations.adi`):

```
<PROGRAMID:4>LoTW
<APP_LoTW_LASTQSL:19>2026-12-20 08:15:02
<APP_LoTW_NUMREC:1>1
<eoh>
<APP_LoTW_OWNCALL:6>SP9ABC
<STATION_CALLSIGN:6>SP9ABC
<CALL:5>J61SY
<BAND:4>160M
<FREQ:8>1.840000
<MODE:3>FT8
<APP_LoTW_MODEGROUP:4>DATA
<QSO_DATE:8>20261110
<APP_LoTW_RXQSO:19>2026-11-12 19:03:11 // QSO record inserted/modified at LoTW
<TIME_ON:6>221500
<APP_LoTW_QSO_TIMESTAMP:20>2026-11-10T22:15:00Z // QSO Date & Time; ISO-8601
<QSL_RCVD:1>Y
<QSLRDATE:8>20261220
<APP_LoTW_RXQSL:19>2026-12-20 08:15:02 // QSL record matched/modified at LoTW
<DXCC:3>097
<COUNTRY:9>ST. LUCIA
<APP_LoTW_DXCC_ENTITY_STATUS:7>Current
<PFX:2>J6
<APP_LoTW_2xQSL:1>Y
<GRIDSQUARE:4>FK93
<CQZ:2>08
<ITUZ:2>11
<eor>
<APP_LoTW_EOF>
```

Przed nagłówkiem jest kilka wierszy tekstu (tytuł raportu, data, parametry zapytania). Strona bez `<eoh>` oznacza błąd, np. zły login (HTML z formularzem logowania).

### Pola nagłówka

| Pole | Znaczenie | OxiLog |
|---|---|---|
| `PROGRAMID` | `LoTW` | — |
| `APP_LoTW_LASTQSL` | czas najnowszego potwierdzenia w raporcie | — (następne pobranie zaczyna się od daty pobrania) |
| `APP_LoTW_NUMREC` | liczba rekordów | — (OxiLog liczy znaczniki `<eor>`) |
| `APP_LoTW_EOF` | koniec raportu | — |

### Pola rekordu

Przy `qso_qsl=yes&qso_qsldetail=yes`:

| Pole | Przykład | Znaczenie | OxiLog |
|---|---|---|---|
| `APP_LoTW_OWNCALL` | SP9ABC | znak konta LoTW | — |
| `STATION_CALLSIGN` | SP9ABC | własny znak użyty w QSO (np. `SP9ABC/P`) | — |
| `CALL` | J61SY | korespondent | dopasowanie |
| `BAND` | 160M | pasmo | dopasowanie |
| `FREQ` | 1.840000 | częstotliwość, gdy była wysłana | — |
| `MODE` | FT8 | emisja | dopasowanie (grupa emisji) |
| `SUBMODE` | FT4, USB | podemisja, gdy jest | przy kilku pasujących QSO wygrywa to z dokładną emisją |
| `APP_LoTW_MODEGROUP` | DATA | grupa emisji: CW, PHONE albo DATA | — (OxiLog wyznacza grupę sam) |
| `QSO_DATE`, `TIME_ON` | 20261110, 221500 | data i czas QSO (UTC) | dopasowanie, z tolerancją czasu |
| `APP_LoTW_QSO_TIMESTAMP` | 2026-11-10T22:15:00Z | data i czas QSO w ISO 8601 | — |
| `APP_LoTW_RXQSO` | 2026-11-12 19:03:11 | kiedy LoTW przyjął własne QSO | — |
| `QSL_RCVD` | Y | potwierdzone | rekord bez `Y` jest pomijany |
| `QSLRDATE` | 20261220 | data potwierdzenia | zapisywana jako data potwierdzenia LoTW |
| `APP_LoTW_RXQSL` | 2026-12-20 08:15:02 | kiedy LoTW sparował potwierdzenie | — |
| `APP_LoTW_2xQSL` | Y | obie strony podały to samo pasmo i emisję | — |
| `DXCC` | 097 | podmiot DXCC korespondenta z jego certyfikatu | zastępuje DXCC w QSO |
| `COUNTRY`, `PFX` | ST. LUCIA, J6 | nazwa podmiotu i prefiks korespondenta | — |
| `APP_LoTW_DXCC_ENTITY_STATUS` | Current | podmiot aktualny albo skreślony (`Deleted`) | — |
| `CQZ`, `ITUZ` | 08, 11 | strefy korespondenta z jego lokalizacji | zastępują strefy w QSO |
| `GRIDSQUARE` | FK93 | lokator korespondenta z jego lokalizacji | uzupełnia puste pole |
| `STATE`, `CNTY`, `IOTA` | — | gdy korespondent je podał (USA: stan i hrabstwo) | uzupełniają puste pola |
| `PROP_MODE`, `SAT_NAME` | SAT, RS-44 | propagacja i satelita | uzupełniają puste pola |
| `VUCC_GRIDS` | JO90,JO91 | lokatory korespondenta na granicy pól | uzupełnia puste pole |

OxiLog używa więc pól do dopasowania rekordu do QSO (`CALL`, `BAND`, `MODE`, `SUBMODE`, `QSO_DATE`, `TIME_ON`), statusu i daty potwierdzenia (`QSL_RCVD`, `QSLRDATE`) oraz danych korespondenta opisanych niżej. Raport pobrania w oknie podaje liczbę nowych potwierdzeń, rekordów pasujących do QSO już potwierdzonych i rekordów bez pasującego QSO; te ostatnie pokazuje w całości przycisk „Pokaż problematyczne (N)”. Wpis INFO w Dzienniku podaje tylko liczbę rekordów (policzonych po `<eor>`) i nowych potwierdzeń.

### Dane korespondenta zapisywane w QSO

`DXCC` pochodzi z certyfikatu korespondenta, a strefy, lokator, stan, hrabstwo i IOTA z jego lokalizacji TQSL. Propagację i satelitę podaje samo QSO. OxiLog zapisuje je w dopasowanym QSO w tej samej transakcji co potwierdzenie, także gdy QSO było już potwierdzone:

| Pole | Zasada |
|---|---|
| `DXCC`, `CQZ`, `ITUZ` | zastępują wartość QSO zawsze, także wpisaną ręcznie |
| `STATE`, `CNTY`, `IOTA`, `PROP_MODE` | trafiają do QSO tylko wtedy, gdy pole jest puste |
| `SAT_NAME` | jak wyżej, i tylko do QSO z propagacją SAT |
| `GRIDSQUARE` | jak wyżej, o ile nie przeczy lokatorom granicznym QSO |
| `VUCC_GRIDS` | jak wyżej, o ile zawiera lokator QSO (albo QSO go nie ma) |

- **Wpis WARN:** każde zastąpienie niepustej wartości `DXCC`, `CQZ` albo `ITUZ` inną ma wpis w Dzienniku i na konsoli, np. `LoTW: J61SY 2026-11-10 22:15 UTC: DXCC 96 -> 97`. Wpisanie wartości w puste pole i ta sama wartość nie dają wpisu.
- **Inny lokator w LoTW:** lokator QSO się nie zmienia. W kategoriach VUCC (pasma od 6M do 1MM i łączności satelitarne) Dziennik dostaje wpis WARN, np. `LoTW: DL1ABC 2026-11-10 22:15 UTC: grid JO91 in the log, JO90 in LoTW`. Porównywane są pierwsze cztery znaki. Potwierdzenie bez lokatora i QSO na KF nie dają wpisu. Ponowny import tego samego potwierdzenia powtarza wpis, dopóki lokatory się różnią.
- **Kontynent:** po zmianie DXCC jest ustawiany z listy krajów. Dla kraju spoza listy (np. skreślonego), dla `DXCC` 0 (korespondent poza podmiotem DXCC) i bez wczytanej listy jest pusty.
- **Nazwa kraju:** `COUNTRY` jest pomijane; nazwę pokazuje Edycja QSO według numeru DXCC.
- **Niepoprawna wartość**, np. strefa CQ 55, jest pomijana.
- **Stany wysłania** do LoTW, eQSL i Club Log się nie zmieniają.
- **Starsze potwierdzenia:** pobieranie jest przyrostowe, więc dane dostają tylko QSO z potwierdzeniami pobranymi od wprowadzenia tej funkcji. Wcześniejsze można uzupełnić, importując plik z raportem LoTW, który zawiera dane korespondenta (QSL → Importuj potwierdzenia LoTW z ADIF…).

Raport pobrania i importu podaje liczbę QSO ze zmienionymi danymi korespondenta. Potwierdzenia eQSL tych pól nie zmieniają.

### Do rozważenia: lokator z LoTW zamiast lokatora z QSO

Dziś lokator z LoTW trafia tylko w puste pole. Warto rozważyć, czy nie powinien zastępować także wpisanego lokatora, tak jak `DXCC` i strefy. To pomysł, a nie działanie programu.

- **Za:** ARRL zalicza do VUCC lokator z potwierdzenia, więc wynik byłby bliższy oficjalnemu. Lokatory z callbooków bywają nieaktualne, a LoTW często podaje dokładniejsze, co poprawiłoby też mapę i odległości.
- **Przeciw:** korespondent mógł podpisać QSO złą lokalizacją TQSL, np. domową zamiast wyjazdowej. Import mógłby też skasować lokator poprawiony według karty QSL, bo program nie wie, skąd pochodzi lokator w QSO.

Możliwe zasady:

| Sytuacja | Lokator po imporcie |
|---|---|
| LoTW bez lokatora albo z początkiem lokatora z QSO (JO90 i JO90AB) | bez zmian |
| to samo pole, LoTW dokładniejszy albo z innym dalszym ciągiem | z LoTW, bez wpisu |
| inne pole | z LoTW, z wpisem WARN ze starą i nową wartością |
| inne pole, a QSO ma otrzymaną kartę QSL | bez zmian, tylko WARN |

Do ustalenia przed wdrożeniem:

- czy otrzymana karta ma chronić lokator z QSO. Chroniłaby też stare lokatory z callbooka;
- co zrobić z lokatorami granicznymi QSO, gdy LoTW podaje inny lokator albo inną listę;
- czy zasada ma działać na wszystkich pasmach. Pierwszy pełny import może wtedy dać dużo wpisów w Dzienniku;
- że ponowny import pliku znów zastąpi lokator przywrócony ręcznie.
