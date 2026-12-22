# tqsllib w OxiLog: notatka ze spike'u (add-lotw-sync, grupa 1)

Opis danych wysyłanych do LoTW, podpisu QSO i pól raportu potwierdzeń: `docs/lotw.md`.

Spike: `spikes/tqsl/main.c`. To program w C, który ładuje tqsllib przez `dlopen` i ma dwa polecenia:
- `list`: wersja, lokalizacje stacji i certyfikaty;
- `sign`: podpis pliku ADIF z bazą duplikatów, zakończony `commit` albo `rollback`.

Budowanie i uruchomienie (macOS):

```sh
cc -Wall -o tqsl-spike spikes/tqsl/main.c
TQSLDIR=<kopia ~/.tqsl> TQSLLIB=/Applications/TrustedQSL/tqsl.app/Contents/MacOS/libtqsllib.dylib ./tqsl-spike list
```

`TQSLDIR` wskazuje katalog danych TQSL. Spike pracuje na kopii bez kluczy prywatnych i bez `uploaded.db`, żeby nie zmienić danych prawdziwego TQSL.

## 1.1 Licencja

tqsllib jest częścią TrustedQSL (© ARRL 2001–2015, © The TrustedQSL Developers 2003–2026). Licencja w `LICENSE.txt` w pakiecie TQSL i w `src/LICENSE` w źródłach to licencja typu BSD z dodatkowymi warunkami:

1. Rozpowszechnianie źródeł wymaga zachowania noty o prawach autorskich i zastrzeżenia z punktu 5.
2. Rozpowszechnianie w postaci binarnej wymaga umieszczenia tej noty i zastrzeżenia w dokumentacji albo innych materiałach dołączonych do programu.
3. Produkty pochodne albo zawierające to oprogramowanie nie mogą używać „Logbook of the World”, „LoTW” ani innych znaków ARRL w swoich nazwach bez zgody ARRL.
4. Użycie nie oznacza poparcia ARRL i nie wolno takiego poparcia sugerować.

Wnioski:

- **Wariant (a), ładowanie z zainstalowanego TQSL:** OxiLog nie rozpowszechnia tqsllib, tylko ładuje bibliotekę zainstalowaną przez użytkownika. Warunki 1–2 nas nie dotyczą. Nazwa „OxiLog” spełnia warunek 3. Nazwa LoTW w interfejsie opisuje serwis, a nie jest nazwą produktu. Nie wolno sugerować poparcia ARRL (warunek 4). README i okno O programie nie mogą mówić o „certyfikacji” ani „poparciu ARRL”.
- **Wariant (b), dołączenie zbudowanej tqsllib:** odrzucony decyzją użytkownika (design D1); dla porządku: licencja na to pozwala. Trzeba dołączyć notę i zastrzeżenie TrustedQSL do paczki i dokumentacji, a także licencje zależności, gdy są linkowane statycznie lub dołączone:
  - OpenSSL 3: Apache 2.0;
  - LMDB: OpenLDAP Public License;
  - expat: MIT;
  - zlib.

## 1.2 Ładowanie i lokalizacje

| System | Wariant | Biblioteka | Wersja | Wynik |
|---|---|---|---|---|
| macOS 27 (Apple Silicon) | (a) | `/Applications/TrustedQSL/tqsl.app/Contents/MacOS/libtqsllib.dylib` (uniwersalna x86_64 + arm64) | tqsllib 2.8.8, konfiguracja 11.36 | `list`: 4 lokalizacje z znakiem, lokatorem i DXCC, 2 certyfikaty z okresem QSO |
| Windows | biblioteki nie da się użyć: `tqsllib2.dll` jest 32-bitowa (PE `0x14C`, sprawdził użytkownik) | `C:\Program Files (x86)\TrustedQSL\tqsllib2.dll` | — | OxiLog używa `tqsl.exe` z wiersza poleceń (design D6, zadanie 1.5) |
| Linux, Ubuntu 22.04 x86_64 | (a) | `/usr/lib/trustedqsl/libtqsllib.so` z pakietu `trustedqsl` 2.5.9-2 (katalog prywatny, poza ścieżką `ld.so`) | tqsllib 2.5.4, konfiguracja 11.36 | `list`: te same 4 lokalizacje i 2 certyfikaty; zależności `libssl3`, `liblmdb0`, `libexpat1` z systemu |

Ustalenia z macOS:

- Biblioteka z pakietu TQSL ma wszystkie potrzebne funkcje:
  - `tqsl_init`, `tqsl_getVersion`;
  - lokalizacje: `tqsl_initStationLocationCapture`, `tqsl_getNumStationLocations`, `tqsl_getStationLocationName`, `tqsl_getStationLocationCallSign`, `tqsl_getStationLocation`, `tqsl_getStationLocationField` (`GRIDSQUARE`, `DXCC`);
  - certyfikaty: `tqsl_selectCertificates` i odczyt dat;
  - konwerter: `tqsl_beginADIFConverter`, `tqsl_getConverterGABBI`, `tqsl_beginSigning`;
  - baza duplikatów: `tqsl_converterCommit`, `tqsl_converterRollBack`;
  - zmienna `tQSL_Error`.
- Zależności biblioteki to tylko systemowe `libz`, `libc++`, CoreFoundation i Carbon. OpenSSL, LMDB i expat są wkompilowane, więc nie trzeba ich instalować.
- Nazwa instalacyjna biblioteki to ścieżka z komputera budującego (`/Users/rmurphy/…`), więc trzeba ją ładować pełną ścieżką. `dlopen` z pełną ścieżką działa.
- Biblioteka jest podpisana Developer ID TQSL (Team ID `9JWNW37KB5`). Program podpisany ad hoc z hardened runtime (tak jak `OxiLog.app`, D6 w `add-hamlib-direct`) ładuje ją bez błędu. Sprawdzone na skopiowanym spike'u podpisanym `codesign -s - --options runtime`.
- Katalog danych: `TQSLDIR`, domyślnie `~/.tqsl`. Kopia z `station_data`, `certs`, `config.xml` i `config.tq6` wystarcza do listy lokalizacji i certyfikatów.
- API konwertera czyta plik ADIF z dysku (`tqsl_beginADIFConverter` przyjmuje nazwę pliku). OxiLog zapisze więc oczekujące QSO do pliku tymczasowego i poda go konwerterowi.
  - Konwerter zwraca kolejne rekordy GABBI, a plik `.tq8` to ich ciąg skompresowany gzipem.
  - `TQSL_SIGNINIT_ERROR` oznacza, że trzeba wywołać `tqsl_beginSigning` z hasłem klucza; hasło idzie przez wywołanie zwrotne.
  - `TQSL_DUPLICATE_QSO` oznacza QSO już wysłane.

## 1.3 Podpis i wycofanie

### macOS

Sprawdzone na kopii katalogu TQSL z kluczem SQ8KFH (za zgodą użytkownika). Kopia jest bez `uploaded.db`, plik nie został wysłany, a kopię klucza usunięto po próbie. QSO testowe: SP9XX i SP9YY, 20M CW, 2024-01-15, lokalizacja „KO10cc”.

| Próba | Wynik |
|---|---|
| Pierwszy podpis na katalogu bez `uploaded.db` | błąd 47 `TQSL_NEW_UPLOAD_DB` (biblioteka utworzyła bazę duplikatów; `tqsl_getErrorString` podaje tu mylący tekst o lokatorze) — trzeba zacząć konwersję od nowa |
| Podpis i `tqsl_converterCommit` | 4 rekordy GABBI (`tCERT`, `tSTATION`, `tCONTACT` i nagłówek), plik `.tq8` z `TQSL_IDENT` |
| Ten sam plik po commit | `TQSL_DUPLICATE_QSO` dla QSO (wynik „już wysłane”) |
| Podpis, `tqsl_converterRollBack`, ponowny podpis | ponowny podpis bez duplikatu — wycofanie działa (D3 potwierdzone) |
| QSO z `MY_GRIDSQUARE` JO90aa przy lokalizacji KO10cc | podpisane bez błędu — tqsllib domyślnie nie porównuje lokatora, więc sprawdzenie w OxiLog przed podpisem (D2) jest konieczne |
| QSO z 2010-01-01 przy certyfikacie od 2011-07-01 | błąd 29 `TQSL_CERT_DATE_MISMATCH` i koniec konwersji (dalsze QSO nie są przetwarzane) — sprawdzenie dat w OxiLog przed podpisem jest konieczne, inaczej jedno QSO zatrzyma całą wysyłkę |
| Hasło klucza | nie sprawdzone: klucz SQ8KFH nie ma hasła, wywołanie zwrotne nie jest wołane. Sprawdzić z kluczem z hasłem (zadanie 2.2) |

Wnioski dla implementacji:
- OxiLog obsługuje `TQSL_NEW_UPLOAD_DB`: rollback, `tqsl_endConverter` i jedna ponowna próba;
- przed podpisem odrzuca QSO spoza okresu certyfikatu i z innym lokatorem, tak żeby konwerter nie stanął w połowie;
- liczba podpisanych QSO to liczba rekordów `tCONTACT`, a nie wszystkich rekordów GABBI.

### Linux (Ubuntu 22.04, tqsllib 2.5.4)

Ta sama próba z kopią klucza SQ8KFH na 192.168.33.29, za zgodą użytkownika. Plik nie został wysłany, a kopię klucza i podpisane pliki usunięto po próbie. Baza duplikatów jest tu w formacie LMDB (`data.mdb`).

| Próba | Wynik |
|---|---|
| Pierwszy podpis na katalogu bez bazy duplikatów i commit | 4 rekordy GABBI, bez błędu 47 (ta wersja tworzy bazę bez ponawiania) |
| Ten sam plik po commit | duplikat |
| Podpis, rollback, ponowny podpis | ponowny podpis bez duplikatu — wycofanie działa |
| QSO sprzed certyfikatu | `QSO date is not within the date range specified on your Callsign Certificate` i koniec konwersji, jak na macOS |

Spike odczytywał kod błędu po `tqsl_getErrorString()`, która zeruje `tQSL_Error`, więc wypisał `[0]`. Poprawione w `spikes/tqsl/main.c`: kod trzeba zapamiętać przed pobraniem opisu. To samo dotyczy implementacji.

### Windows

Biblioteki nie da się użyć (32-bitowa). Ścieżkę z `tqsl.exe` sprawdza zadanie 1.5.

## 1.5 `tqsl.exe` na Windows (pierwsze uruchomienie, 2026-12-21)

Skrypt `spikes/tqsl/windows/tqsl-cli-test.ps1` pracował na kopii `%APPDATA%\TrustedQSL`.

- `tqsl.exe` z `C:\Program Files (x86)\TrustedQSL` jest 32-bitowy (PE `14C`). Jako osobny proces nie przeszkadza to 64-bitowemu OxiLog.
- `tqsl.exe -v` wypisuje na stderr `TQSL Version 2.8.8 [v2.8.8]` i kończy się kodem -1.
- Program okienkowy pisze na stderr także w trybie `-x`: wersję, komunikat błędu i wiersz `Final Status: <opis>(<kod>)`. OxiLog może czytać przyczynę z stderr; plik `-t` jest szczegółowym śladem diagnostycznym.
- `TQSLDIR` jest respektowany: katalog roboczy TQSL to kopia.
- W `%APPDATA%\TrustedQSL` na tym komputerze nie było `station_data` ani `certs\user`, więc TQSL nie znalazł lokalizacji. Nieistniejąca lokalizacja daje kod 10 (`Command Syntax Error`), a nie osobny kod. OxiLog sprawdza więc lokalizację w `station_data` przed uruchomieniem `tqsl.exe` (D7).
- Podpisu, duplikatu i QSO sprzed certyfikatu nie sprawdzono, bo brakowało certyfikatu i lokalizacji. Do powtórzenia po skonfigurowaniu TQSL na Windows.
- Przy wypisie w PowerShell 5 polskie znaki z pliku UTF-8 bez BOM wyświetlają się błędnie (sprawa samego skryptu, nie TQSL).

## 1.5 `tqsl.exe` na Windows (drugie uruchomienie, 2026-12-22)

TQSL 2.8.8 z przywróconą konfiguracją: certyfikat SQ8KFH (DXCC Polska) i lokalizacja `SQ8KFH`. Skrypt jak wyżej, na kopii katalogu TQSL ze świeżą bazą duplikatów. Do LoTW nie trafiło żadne nowe QSO.

| Próba | Polecenie (bez `-t`) | Kod | `Final Status` |
|---|---|---|---|
| wersja | `-v` | -1 | — (stderr: `TQSL Version 2.8.8 [v2.8.8]`) |
| podpis do pliku | `-x -d -a compliant -l SQ8KFH -o test.tq8 qso-test.adi` | 0 | `Success(0)`; w kopii zmieniły się `uploaded.db` i `dberr.log` |
| duplikat z wysyłką | `-x -d -u -a compliant -l SQ8KFH qso-test.adi` | 8 | `No QSOs to upload(8)` |
| zła lokalizacja | `-x -d -u -a compliant -l OxiLog-nie-ma-takiej qso-test.adi` | 10 | `Command Syntax Error(10)` |
| QSO sprzed certyfikatu | `-x -d -a compliant -l SQ8KFH -o old.tq8 qso-przed-certyfikatem.adi` | 8 | `No QSOs to upload(8)` |
| inny lokator, `-f report` | `-x -d -a compliant -f report -l SQ8KFH -o grid.tq8 qso-inny-lokator.adi` | 8 | `No QSOs to upload(8)` |
| duplikat, `-f report` | `-x -d -u -a compliant -f report -l SQ8KFH qso-test.adi` | 8 | `No QSOs to upload(8)` |

Wnioski:
- Kody 0, 8 i 10 zgadzają się z tabelą w D6. Każde uruchomienie trwało około 1 s.
- **Kod 8 nie oznacza tylko duplikatów.** TQSL zwraca go także wtedy, gdy wszystkie QSO odrzucił przy sprawdzaniu: data poza certyfikatem albo lokator niezgodny z lokalizacją w trybie `-f report`. OxiLog sprawdza datę i lokalizację przed uruchomieniem `tqsl.exe` (D8), więc te dwie przyczyny nie powinny wystąpić. Inny powód odrzucenia przez TQSL dałby jednak QSO fałszywy stan „już obecne”. Dlatego D6 ustala stan każdego QSO z bloków pominiętych rekordów na stderr (`CALL: …`, `QSO_DATE: …`, `TIME_ON: …`) i kluczy `Duplicate QSO` z pliku `-t`, a nie z samego kodu.
- Komunikaty TQSL na stderr są w języku systemu (tu po polsku: „Wykryto wcześniej podpisane QSO w linii 3”, „Siatka lokatora jest niezgodna z lokalizacją stacji”). Nie da się ich rozpoznawać po treści. Stały, angielski jest tylko wiersz `Final Status: … (<kod>)`.
- W pliku `-t` duplikat ma stały, angielski wpis z kluczem QSO: `tqsl_getConverterGABBI: Duplicate QSO dupekey=SQ8KFH20MSP9XXCW2024-01-1512:00:00Z` (znak stacji, pasmo, znak korespondenta, emisja, data i czas). Inne odrzucenia mają wpis `check_tqsl_error: msg=<komunikat w języku systemu>`.
- `-v` kończy się kodem -1, więc wersję trzeba czytać z tekstu, a nie z kodu. `cli::version` tak robi.
- Przy żadnej próbie nie pojawiło się okno TQSL ani konsola (potwierdził użytkownik); skrypt uruchamiał `tqsl.exe` z PowerShell bez `CREATE_NO_WINDOW`, a OxiLog dodaje tę flagę.
- W trybie `-f report` lokacja bez lokatora w QSO (`qso-test.adi` nie ma `MY_GRIDSQUARE`) nie jest błędem: duplikat dał ten sam wynik co bez `-f report`.

## 1.4 Protokół LoTW: zgodność z dokumentacją

Źródła:
- <https://lotw.arrl.org/lotw-help/developer-submit-qsos/>
- <https://lotw.arrl.org/lotw-help/developer-query-qsos-qsls/>
- źródła TQSL (`apps/tqsl_prefs.h`)

Odczyt z 2026-12-21.

- **Wysyłka:**
  - adres `https://lotw.arrl.org/lotw/upload`, plik w `multipart/form-data` (RFC 1867), bez logowania;
  - pole pliku `upfile`: dokumentacja go nie podaje, ale TQSL używa właśnie tej nazwy (`DEFAULT_UPL_FIELD`);
  - wynik w `<!-- .UPL. accepted -->` albo `<!-- .UPL. rejected -->`, komunikat w `<!-- .UPLMESSAGE. … -->`, który może mieć kilka wierszy; TQSL czyta oba znaczniki wyrażeniami regularnymi.
  - Dokumentacja wymaga, żeby program nie wysyłał ponownie QSO już wysłanych, i zaleca bazę duplikatów TQSL.
- **Raport:**
  - `GET https://lotw.arrl.org/lotwuser/lotwreport.adi` z `login`, `password` i `qso_query=1`;
  - `qso_qsl=yes`: domyślnie tak, tylko potwierdzenia;
  - `qso_qslsince`: `YYYY-MM-DD` albo `YYYY-MM-DD HH:MM:SS`;
  - `qso_owncall`;
  - `qso_qsldetail=yes`: lokalizacja drugiej stacji, tylko przy `QSL_RCVD=Y`;
  - `qso_mydetail=yes`: własna lokalizacja.
  - Nagłówek odpowiedzi ma `APP_LoTW_LASTQSL` (data i czas pierwszego rekordu) oraz `APP_LoTW_NUMREC`.
- **Rozbieżność 1:** bez `qso_qslsince` serwer nie zwraca wszystkich potwierdzeń. Zwraca te od `APP_LoTW_LASTQSL` z poprzedniego pobrania, które zapamiętał po swojej stronie. Pierwsze pobranie musi więc podać jawną datę, np. `qso_qslsince=1900-01-01`.
- **Rozbieżność 2:** nieudane zapytanie rozpoznaje się po braku znacznika końca nagłówka ADIF (`<eoh>`). Do tego wystarczy sprawdzić, czy jest `<eoh>`, bez szukania słów.
  - Próbka błędnego loginu: `crates/app/tests/data/lotw/bad-login.html`, pobrana 2026-12-21 dla nieistniejącego konta. Ma HTTP 200, `text/html`, formularz logowania i tekst `Username/password incorrect`; adres IP zastąpiony adresem 192.0.2.1.
  - Inna strona bez `<eoh>` to błąd protokołu.
- **Próbki** w `crates/app/tests/data/lotw/` (opis w `README.md` tego katalogu):
  - prawdziwe: `bad-login.html` i `upload-rejected.html`, z komunikatem `File does not appear to be a TrustedQSL file`;
  - syntetyczne według dokumentacji: `upload-accepted.html` i `report-confirmations.adi`, do zastąpienia prawdziwymi przy zadaniu 7.3.

## Grupa 2: crate `crates/tqsl` z prawdziwą tqsllib

Testy `cargo test -p oxilog-tqsl --test real -- --ignored` (kopia katalogu TQSL z kluczem SQ8KFH, usuwana po próbie; nic nie wysłano):

| System | tqsllib | Lokalizacje i certyfikaty z plików | Podpis, duplikat, wycofanie, błąd przy QSO, zła lokalizacja |
|---|---|---|---|
| macOS (Apple Silicon) | 2.8.8 z TQSL 2.8.8 | 4 lokalizacje, certyfikaty z okresem QSO | przechodzi; pierwszy podpis ponowiony po `TQSL_NEW_UPLOAD_DB` |
| Ubuntu 22.04 x86_64 | 2.5 z pakietu `trustedqsl` 2.5.9 (trzecia część wersji to 0) | te same | przechodzi |

Ustalenia z implementacji:
- `tqsl_getConverterLine` i `tqsl_getErrorString` zerują `tQSL_Error`, więc kod trzeba odczytać jako pierwszy.
- Numer wiersza z `tqsl_getConverterLine` przy błędzie wskazuje właściwe QSO (jedno QSO w wierszu, dwa wiersze nagłówka).
- Na Linuksie drugie załadowanie tqsllib w tym samym procesie daje `OpenSSL error: … oid exists` z `tqsl_init`. Biblioteka jest więc ładowana raz na proces i nie jest zwalniana (design D1).
- Hasło klucza sprawdzone tylko na atrapie: klucz SQ8KFH nie ma hasła.


## Tryb „zgłaszaj” (zadanie 4.4)

Test `niezgodny_lokator_w_trybie_zglaszaj` (`crates/tqsl/tests/real.rs`) na TQSL 2.8.8 (macOS), na kopii katalogu danych z kluczem, bez wysyłki do LoTW:

- rekord z `STATION_CALLSIGN` i `MY_GRIDSQUARE` równym lokatorowi lokalizacji podpisuje się;
- rekord z innym `MY_GRIDSQUARE` po `tqsl_setConverterQTHDetails(conv, TQSL_LOC_REPORT)` kończy konwersję błędem 46 (`TQSL_LOCATION_MISMATCH`): „The Station Location 'Gridsquare' has value '…' while QSO has '…'”.

Testy z prawdziwym TQSL używają jednego wątku TQSL w procesie, więc idą po kolei (blokada w teście): nowy podpis wycofuje niezatwierdzony podpis innego testu. Na Linuksie (TQSL 2.5) biblioteka ma symbol `tqsl_setConverterQTHDetails`; tego testu tam nie uruchomiono.
