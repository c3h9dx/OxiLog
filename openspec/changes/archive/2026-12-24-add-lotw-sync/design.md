# Design

## Context

- `add-online-services` daje:
  - `Uploader`, `ConfirmationSource`, `service_sync`, raport i menu,
  - klienta HTTPS i `Secret`.
- `add-callbook-lookup` daje kartę Serwisy.
- Import raportu LoTW z pliku już działa (`qsl::plan`, `QslSource::Lotw`). `add-vucc-award` rozszerza go o lokatory z `qso_qsldetail`.
- tqsllib to biblioteka C/C++ z projektu TrustedQSL (ARRL), z API C w `tqsllib.h`. Najważniejsze funkcje:
  - `tqsl_init`,
  - `tqsl_getStationLocation`, `tqsl_getNumStationLocations`,
  - `tqsl_selectCertificates`, `tqsl_beginSigning`,
  - `tqsl_getGABBItCERT`, `tqsl_getGABBItSTATION`, `tqsl_getGABBItCONTACT`,
  - baza już wysłanych QSO w katalogu TQSL.

  Certyfikaty i lokalizacje stacji są w katalogu danych TQSL (`~/.tqsl`, `%APPDATA%\TrustedQSL`), więc OxiLog widzi to samo co TQSL.
- tqsllib zależy od OpenSSL, expat, zlib i LMDB albo Berkeley DB.

## Goals / Non-Goals

**Goals:**
- Podpis i wysyłka bez uruchamiania TQSL, z tym samym magazynem certyfikatów i tą samą bazą już wysłanych QSO.
- Bezpieczny interfejs Rust, który izoluje `unsafe` w jednym crate.

**Non-Goals:**
- Wnioskowanie o certyfikat, odnawianie certyfikatu i edycja lokalizacji stacji.
- Własna implementacja formatu `.tq8` i podpisu bez tqsllib.

## Decisions

### D1. Tylko zainstalowany TQSL

OxiLog nie dołącza tqsllib do programu ani jej nie buduje (decyzja użytkownika). Program sprawdza, czy w systemie jest zainstalowany TQSL. Jeśli tak, na macOS i Linuksie ładuje jego bibliotekę przez `libloading` pełną ścieżką, a na Windows uruchamia program `tqsl.exe` (D6). Jeśli nie, sekcja LoTW w Ustawieniach pokazuje komunikat, że do LoTW potrzebny jest zainstalowany TQSL, a polecenia LoTW są niedostępne.

Użytkownik może wskazać katalog instalacji TQSL w sekcji LoTW (pole „Katalog TQSL”, wybór katalogu przez `rfd`). Ustawienie `lotw.tqsl_dir: Option<PathBuf>`. Wskazany katalog zastępuje typowe miejsca. Biblioteka w nim:

- Windows: `tqsl.exe` bezpośrednio w katalogu (tam jest też `tqsllib2.dll`, potwierdził użytkownik).
- macOS: `tqsl.app/Contents/MacOS/libtqsllib.dylib` w katalogu albo `Contents/MacOS/libtqsllib.dylib`, gdy wskazano sam `tqsl.app`.
- Linux: `libtqsllib.so` w katalogu albo w jego podkatalogu `lib/trustedqsl`.

Każdą bibliotekę program ładuje raz na cały czas działania i nigdy jej nie zwalnia. Ponowne `Tqsl::open` z tą samą ścieżką zwraca ten sam wątek roboczy. Powód: `tqsl_init` rejestruje własne OID w OpenSSL. Na Linuksie, gdzie tqsllib używa systemowego OpenSSL, druga rejestracja w tym samym procesie kończy się błędem `oid exists` (sprawdzone na Ubuntu 22.04). Zmiana pola „Katalog TQSL” na katalog z tą samą biblioteką działa od razu. Przełączenie na inną instalację TQSL w trakcie pracy może na Linuksie zawieść z tym błędem; sekcja LoTW pokazuje wtedy, że trzeba ponownie uruchomić program.

Ścieżki szukania, gdy pole jest puste, w kolejności:

1. zmienna `OXILOG_TQSLLIB` (jedyna ścieżka, gdy ustawiona; do testów i nietypowych instalacji);
2. macOS: `/Applications/TrustedQSL/tqsl.app/Contents/MacOS/libtqsllib.dylib` i ta sama ścieżka w `~/Applications`;
3. Linux: `/usr/lib/trustedqsl/libtqsllib.so` (pakiety Debiana i Ubuntu), `/usr/lib64/trustedqsl/libtqsllib.so`, `/usr/local/lib/libtqsllib.so`, potem sama nazwa `libtqsllib.so`;
4. Windows: `tqsl.exe` w `%ProgramFiles(x86)%\TrustedQSL` i `%ProgramFiles%\TrustedQSL`; zmienna `OXILOG_TQSL` wskazuje `tqsl.exe` do testów.

Uzasadnienie:

- TQSL i tak jest potrzebny do certyfikatów i lokalizacji stacji.
- Biblioteka z TQSL ma wkompilowane albo systemowe zależności (OpenSSL, LMDB, expat), więc OxiLog ich nie buduje.
- OxiLog używa dokładnie tej wersji, która zapisuje bazę duplikatów TQSL użytkownika.
- OxiLog nie rozpowszechnia tqsllib, więc warunki licencji dotyczące dystrybucji binarnej go nie dotyczą (`docs/lotw-tqsllib.md`).

Odrzucone: budowanie tqsllib ze źródeł i dołączanie jej do paczek. Daje stałą wersję, ale oznacza złożone budowanie na trzech systemach, większe paczki i ryzyko rozjechania się z formatem bazy TQSL użytkownika.

Wynik spike'u (`docs/lotw-tqsllib.md`):

- **macOS:** działa. `tqsl.app/Contents/MacOS/libtqsllib.dylib` z TQSL 2.8.8 jest uniwersalna i ma wkompilowane OpenSSL, LMDB i expat. Trzeba ją ładować pełną ścieżką, bo jej nazwa instalacyjna to ścieżka z komputera budującego. Działa także z programu z hardened runtime podpisanego ad hoc.
- **Linux:** działa z `/usr/lib/trustedqsl/libtqsllib.so` z pakietu dystrybucji (Ubuntu 22.04: TQSL 2.5.9, tqsllib 2.5.4). Katalog jest prywatny, poza ścieżką `ld.so`, stąd pełna ścieżka.
- **Windows:** `tqsllib2.dll` jest w katalogu zainstalowanego TQSL, ale jest 32-bitowa (nagłówek PE `0x14C`, sprawdził użytkownik), więc 64-bitowy OxiLog nie może jej załadować. Na Windows OxiLog używa programu `tqsl.exe` z wiersza poleceń (D6, decyzja użytkownika).

### D2. Crate `crates/tqsl`

Bezpieczne opakowanie z dwoma sposobami podpisu za wspólnym interfejsem:

- `Tqsl::find(dir: Option<&Path>)` → zainstalowany TQSL: wersja, ścieżka, sposób (`Library` na macOS i Linuksie, `Cli` na Windows);
- `locations()` i `certificates()` z plików TQSL (D7), takie same na każdym systemie;
- `sign_and_upload(location, key_password, qsos)`, wywoływane osobno dla każdej lokalizacji dobranej do QSO (D8):
  - `Library`: podpis przez tqsllib, a wysyłkę robi OxiLog (D3, D4); wynik dla każdego QSO: podpisane, już wysłane albo błąd tqsllib z treścią;
  - `Cli`: `tqsl.exe` podpisuje i wysyła sam (D6); wynik: liczba wysłanych, liczba pominiętych jako już wysłane albo błąd z kodem wyjścia.

Dobór lokalizacji (D8) i sprawdzenie okresu certyfikatu (spec „QSO, których nie da się podpisać”) robimy w OxiLog przed podpisem, na obu ścieżkach, żeby przyczyny w raporcie były przetłumaczone i spójne. QSO spoza okresu certyfikatu przerywa w tqsllib całą konwersję, więc nie może do niej trafić.

TQSL sprawdza zgodność QSO z lokalizacją drugi raz. OxiLog przekazuje w rekordach pola `STATION_CALLSIGN`, `MY_GRIDSQUARE`, `MY_DXCC`, `MY_CQ_ZONE`, `MY_ITU_ZONE`, `MY_IOTA`, `MY_STATE` i `MY_CNTY` i ustawia tryb „zgłaszaj” (`TQSL_LOC_REPORT`): w bibliotece przez `tqsl_setConverterQTHDetails`, w programie `tqsl` przez `-f report`. Bez tego ustawienia tqsllib działa w trybie „aktualizuj” (`TQSL_LOC_UPDATE`, domyślnym w konwerterze): po podaniu pól `MY_…` zmieniłaby dane lokalizacji na wartości z QSO i podpisała bez ostrzeżenia. W spike'u inny lokator przeszedł bez błędu, bo rekordy nie miały pól `MY_…`. Niezgodność wykryta przez TQSL (`TQSL_LOCATION_MISMATCH`, `TQSL_CERT_MISMATCH`) oznacza błąd w D8, więc kończy wysyłkę danej lokalizacji błędem z opisem TQSL.

Hasło klucza przy `Library` idzie przez wywołanie zwrotne `tqsl_beginSigning` z `Secret`. Przy `Cli` idzie przez argument `-p`, bo TQSL nie ma innej drogi (ryzyko w Risks). Nie zapisujemy go nigdzie poza ustawieniami.

Wszystkie wywołania tqsllib idą w jednym, osobnym wątku roboczym, bo tqsllib nie jest bezpieczna wątkowo i używa stanu globalnego.

### D3. Baza już wysłanych QSO tqsllib

tqsllib zapisuje QSO do bazy duplikatów w chwili podpisu. Gdy LoTW odrzuci plik, trzeba je z niej wycofać, inaczej następna próba uzna je za „już wysłane”. Używamy mechanizmu TQSL (`tqsl_beginConverter` z bazą duplikatów i `tqsl_converterRollBack`, a po sukcesie `tqsl_converterCommit`). Spike potwierdza, że ten przebieg jest dostępny w API C ładowanej wersji.

### D4. Wysyłka i odpowiedź LoTW

`POST https://lotw.arrl.org/lotw/upload` jako `multipart/form-data` (RFC 1867) z plikiem w polu `upfile` (`.tq8`, ciąg rekordów GABBI z konwertera, skompresowany gzipem). Nazwy pola dokumentacja LoTW nie podaje; TQSL używa `upfile` (`DEFAULT_UPL_FIELD` w `apps/tqsl_prefs.h`). Konwerter tqsllib czyta ADIF z pliku, więc oczekujące QSO trafiają do pliku tymczasowego. Odpowiedź HTML zawiera znacznik `<!-- .UPL. accepted -->` albo `<!-- .UPL. rejected -->` i komunikat w `<!-- .UPLMESSAGE. … -->`, który może mieć kilka wierszy (potwierdzone w dokumentacji LoTW 2026-12-21). Wysyłka nie wymaga loginu i hasła, bo plik jest podpisany. Przyjęcie pliku oznacza kolejkę LoTW, a nie przetworzenie, więc stan „wysłane” ma to samo znaczenie co w TQSL.

### D5. Raport `lotwreport.adi`

`GET https://lotw.arrl.org/lotwuser/lotwreport.adi` z parametrami:
- `login`, `password`,
- `qso_query=1`, `qso_qsl=yes`, `qso_qsldetail=yes`,
- bez `qso_owncall`: raport obejmuje wszystkie znaki konta LoTW, tak jak wysyłka bierze QSO wszystkich znaków stacji (D8),
- `qso_qslsince=YYYY-MM-DD` z `service_sync`; przy pierwszym pobraniu `1900-01-01`. Pominięcie parametru nie daje wszystkich potwierdzeń: serwer bierze wtedy `APP_LoTW_LASTQSL` z poprzedniego pobrania zapamiętany po swojej stronie (dokumentacja LoTW, sprawdzone 2026-12-21, `docs/lotw-tqsllib.md`).

Odpowiedź ze znacznikiem końca nagłówka ADIF (`<eoh>`) trafia do `qsl::plan`. Odpowiedź bez `<eoh>` to nieudane zapytanie: strona z formularzem logowania i tekstem `Username/password incorrect` (próbka `crates/app/tests/data/lotw/bad-login.html`) to `AuthRejected`, a inna strona to `Protocol` bez zmian w logu. Zapytanie ma własny limit czasu 10 minut zamiast wspólnych 30 s: LoTW składa cały raport przed wysłaniem odpowiedzi, a pełny raport (pierwsze pobranie) dużego konta trwał w próbie ponad 30 s. Hasło jest w adresie, bo tak działa LoTW. Funkcja czyszcząca adresy usuwa `password` z wpisów.

### D6. Windows: `tqsl.exe` z wiersza poleceń

Na Windows OxiLog zapisuje oczekujące QSO (już po sprawdzeniu dat i lokatora) do tymczasowego pliku ADIF i uruchamia:

```
tqsl.exe -x -d -u -a compliant -f report -l "<lokalizacja>" [-p <hasło klucza>] -t <plik diagnostyczny> <plik.adi>
```

Program uruchamia `tqsl.exe` osobno dla każdej lokalizacji dobranej do QSO (D8), z plikiem zawierającym tylko jej QSO.

Opcje według `tqsl -h` w TQSL 2.8.8:
- `-x`: koniec po przetworzeniu pliku;
- `-d`: bez okna zakresu dat;
- `-u`: wysyłka po podpisie;
- `-a compliant`: bez pytań, podpisuje tylko poprawne QSO;
- `-f report`: QSO z polami `MY_…` niezgodnymi z lokalizacją jest błędem, a nie zmianą lokalizacji (D2);
- `-l`: lokalizacja stacji;
- `-p`: hasło klucza;
- `-t`: plik diagnostyczny.

TQSL sam prowadzi bazę duplikatów, wysyła plik i odczytuje odpowiedź LoTW.

Kod wyjścia (`apps/tqslapp.h`) dotyczy całego pliku, a nie pojedynczego QSO. TQSL liczy podpisane rekordy, duplikaty, QSO poza okresem certyfikatu i błędy, a na końcu zwraca jeden kod: 0, gdy wszystko podpisał, 9, gdy część pominął, i 8, gdy nic nie podpisał. Spike 1.5 pokazał, że 8 i 9 przychodzą nie tylko przy duplikatach, ale też przy QSO odrzuconych, np. za datę albo lokator. Stan każdego QSO pochodzi więc z tekstu wypisanego przez TQSL:

- **stderr:** dla każdego pominiętego rekordu wiersz przyczyny w języku systemu (np. „Wykryto wcześniej podpisane QSO w linii 3”), a po nim pola rekordu `CALL: …`, `BAND: …`, `MODE: …`, `QSO_DATE: …`, `TIME_ON: …`. Nazwy pól nie zależą od języka.
- **plik `-t`:** dla każdego duplikatu stały wpis `Duplicate QSO dupekey=<znak stacji><pola QSO>`, z datą w postaci `2024-01-15` i czasem `12:00:00Z` (`tqslconvert.cpp`).

OxiLog dopasowuje blok z stderr do QSO po znaku, dacie, czasie i paśmie, a blok do klucza duplikatu po znaku, paśmie, dacie i czasie (emisję TQSL zapisuje po swojemu). Przyczynę bierze z wiersza przed blokiem, bez numeru linii pliku tymczasowego.

| Kod | Wynik w OxiLog |
|---|---|
| 0, 9, 8 | każde QSO osobno: blok w stderr z kluczem duplikatu: „już obecne”; blok bez klucza: zostaje do wysłania z przyczyną od TQSL; bez bloku: „wysłane” przy 0 i 9, a przy 8 (nic nie wysłane) zostaje do wysłania z informacją, że TQSL nie podał przyczyny |
| 14 | QSO wysłane już wcześniej: wszystkie „już obecne” |
| 2 | LoTW odrzucił plik: bez zmian stanów |
| 15 | złe hasło klucza: bez zmian, komunikat o haśle klucza |
| 11 | brak połączenia: bez zmian, błąd sieci |
| inne | błąd TQSL: bez zmian, ERROR z kodem |

Format śladu TQSL nie jest oficjalnym interfejsem. Gdy się zmieni, QSO bez rozpoznanego opisu przy kodzie 8 zostaje do wysłania, a nie dostaje fałszywie stanu „wysłane”. Przy kodzie 9 nierozpoznane odrzucenie dalej dałoby stan „wysłane”; sprawdzenie tego w LoTW (raport z `qso_qsl=no`) to osobna, możliwa zmiana.

Wersję podaje `tqsl.exe -v`. Treść błędu TQSL pochodzi z pliku diagnostycznego `-t`, a jeśli go nie ma, z opisu kodu.

Sprawdzone na Windows (zadanie 1.5, `docs/lotw-tqsllib.md`): `-x` działa bez okien, kody 0, 8 i 10 zgadzają się z tabelą, a plik `-t` i stderr mają opisane wyżej wpisy.

### D7. Lokalizacje i certyfikaty z plików TQSL

Lista lokalizacji i okres certyfikatu pochodzą z plików w katalogu danych TQSL, na każdym systemie tak samo. Na Windows nie ma do nich innej drogi, a wspólny kod daje identyczne sprawdzenie przed podpisem.

- Katalog danych: zmienna `TQSLDIR`, a bez niej `~/.tqsl` (macOS, Linux) albo `%APPDATA%\TrustedQSL` (Windows).
- `station_data` to XML `<StationDataFile><StationData name="…">` z polami `CALL`, `GRIDSQUARE`, `DXCC`, `CQZ`, `ITUZ`, `IOTA` oraz polami stanu i powiatu (`US_STATE`, `US_COUNTY`, `CA_PROVINCE`, `RU_OBLAST`, `CN_PROVINCE`, `AU_STATE`, `JA_PREFECTURE`, `JA_CITY_GUN_KU`, `FI_KUNTA`). OxiLog czyta te pola; wartość `0` w `CQZ` i `ITUZ` oznacza brak, tak jak w TQSL.
- `certs/user` to ciąg certyfikatów PEM. Rozszerzenia TQSL (sprawdzone na certyfikacie użytkownika):
  - znak w podmiocie pod OID `1.3.6.1.4.1.12348.1.1`;
  - okres QSO pod `1.3.6.1.4.1.12348.1.2` i `.1.3` (tekst `YYYY-MM-DD`);
  - DXCC pod `.1.4`.

  Odczyt przez crate `x509-parser`.
- Certyfikat dla QSO to certyfikat ze znakiem i DXCC dobranej lokalizacji, ważny dziś, którego okres QSO obejmuje datę QSO. Gdy jest ich kilka, bierzemy ten z najpóźniejszym końcem ważności. Lista lokalizacji w sekcji LoTW oznacza lokalizację jako „z ważnym certyfikatem”, gdy ma choć jeden certyfikat ważny dziś.
- Certyfikat bez klucza prywatnego w `keys` (sam wniosek albo klucz na innym komputerze) daje komunikat „brak certyfikatu” dla lokalizacji.

### D8. Dobór lokalizacji stacji do QSO

Program dobiera lokalizację dla każdego QSO osobno, według reguł zgodności, które TQSL 2.8.8 stosuje w trybie „zgłaszaj” (`src/tqslconvert.cpp`, `check_station` i obsługa lokatora), z jedną różnicą: pole ustawione w lokalizacji musi być ustawione także w QSO (decyzje użytkownika). TQSL takiego pola w QSO nie sprawdza, więc podpisałby np. QSO bez IOTA lokalizacją z IOTA i wysłał IOTA, którego operator nie zalogował.

| Dane QSO (wartości efektywne) | Pole lokalizacji | Zgodność |
|---|---|---|
| `station_call` | `CALL` | równe, bez względu na wielkość liter; znak jest zawsze wymagany |
| `my_dxcc` | `DXCC` | równe |
| `my_grid` | `GRIDSQUARE` | równe bez względu na wielkość liter; lokalizacja 6-znakowa i QSO 4-znakowe: porównanie pierwszych 4 znaków (przypadek FT8 w TQSL); lokalizacja 4-znakowa i QSO 6-znakowe: niezgodne |
| `my_cq_zone`, `my_itu_zone` | `CQZ`, `ITUZ` | równe |
| `my_iota` | `IOTA` | równe, bez względu na wielkość liter |
| `my_state`, `my_cnty` | pole stanu i powiatu według DXCC lokalizacji (USA 6, 110, 291: `US_STATE`, `US_COUNTY`; Kanada 1: `CA_PROVINCE`; Rosja 15, 54, 61, 125, 151: `RU_OBLAST`; Chiny 318: `CN_PROVINCE`; Australia 150: `AU_STATE`; Japonia 339: `JA_PREFECTURE`, `JA_CITY_GUN_KU`; Finlandia 5, 224: `FI_KUNTA`) | równe; zamiany kodów jak w TQSL: QC→PQ, NL→NF, YR→JA, YN→JN |

Pole ustawione w lokalizacji, a puste w QSO, jest niezgodne (różnica wobec TQSL, który go nie porównuje). Pole puste w lokalizacji przy wartości w QSO jest zgodne, tak jak w TQSL; TQSL wpisuje wtedy do podpisanego rekordu wartość z QSO. Wyjątek lokatora (lokalizacja 6-znakowa, QSO 4-znakowe) dotyczy tylko QSO z lokatorem; QSO bez lokatora nie pasuje do lokalizacji z lokatorem. TQSL porównuje też nazwy z listy (np. pełną nazwę stanu zamiast kodu); OxiLog porównuje tylko kody, więc QSO z nazwą zamiast kodu nie znajdzie lokalizacji, a raport pokaże tę kombinację.

Wynik dla QSO:
- jedna pasująca lokalizacja: podpis certyfikatem tej lokalizacji (D7), gdy jego okres QSO obejmuje datę QSO, inaczej odrzucenie z przyczyną „data poza okresem certyfikatu”;
- kilka pasujących: odrzucenie z nazwami pasujących lokalizacji (decyzja użytkownika); TQSL nie ma takiej sytuacji, bo w nim lokalizację wybiera operator;
- żadna: odrzucenie. Raport grupuje takie QSO według kombinacji danych stacji (pola z tabeli, puste oznaczone „—”) z liczbą QSO, a Dziennik ma jeden wpis WARN na kombinację.

QSO dobrane do jednej lokalizacji tworzą jeden plik i jeden podpis. Pliki są wysyłane po kolei. Przerwanie po części plików korzysta z `UploadOutcome::interrupted` (jak w Club Log): wyniki przyjętych plików zostają, reszta QSO jest „niewysłana”.

Konto LoTW nie ma jednego znaku stacji (`station_call: None`, jak w Club Log): wysyłka bierze oczekujące QSO wszystkich znaków, a QSO bez znaku stacji są pomijane.

Jedno hasło klucza z sekcji LoTW jest używane dla wszystkich kluczy. Gdy klucze mają różne hasła, podpis lokalizacji z innym hasłem kończy się błędem hasła klucza; obsługa kilku haseł to możliwa przyszła zmiana.

## Risks / Trade-offs

- [Hasło klucza w argumencie `tqsl.exe` na Windows jest przez chwilę widoczne na liście procesów] → Hasło jest potrzebne tylko dla klucza chronionego hasłem; README to opisuje. Wpisy Dziennika podają polecenie bez wartości `-p`.
- [Na Windows wynik każdego QSO, także duplikatu, zależy od tekstu wypisanego przez `tqsl`, który nie jest oficjalnym interfejsem] → Duplikaty rozpoznaje stały wpis `Duplicate QSO dupekey=` w pliku `-t`, a przy kodzie 8 QSO bez rozpoznanego opisu zostaje do wysłania (D6).
- [Format `station_data` i `certs/user` może się zmienić w nowym TQSL] → Testy na próbkach z TQSL 2.5 i 2.8. Błąd odczytu daje komunikat w sekcji LoTW i wpis ERROR.

- [TQSL nie jest zainstalowany albo jego biblioteki nie da się załadować] → Sekcja LoTW pokazuje, że potrzebny jest zainstalowany TQSL, i podaje ścieżki, które program sprawdził. Wpis ERROR w Dzienniku podaje przyczynę. Pobieranie potwierdzeń działa bez TQSL, bo nie wymaga podpisu.
- [Zmiana ABI tqsllib w nowej wersji TQSL] → `Tqsl::load()` sprawdza wersję. Nieobsługiwana wersja to ERROR i sekcja LoTW z informacją. Wersje sprawdzone w spike'u zapisujemy w README.
- [Baza duplikatów niezgodna ze stanem OxiLog, np. QSO podpisane w TQSL poza OxiLog] → Wynik „już obecne” daje stan „wysłane”, więc OxiLog dogania stan TQSL.
- [Lokalizacja w TQSL z 4-znakowym lokatorem nie pasuje do QSO z 6-znakowym (reguła TQSL)] → Raport pokazuje brakującą kombinację z pełnym lokatorem; operator dodaje w TQSL lokalizację z dokładniejszym lokatorem albo skraca lokator w profilu.
- [Kilka lokalizacji o tych samych danych blokuje QSO] → Przyczyna w raporcie wymienia lokalizacje; operator usuwa w TQSL zbędną. Puste pole w lokalizacji pasuje do każdej wartości, więc lokalizacje różniące się tylko polem pustym w jednej z nich mogą pasować razem.
- [Profil bez pola ustawionego w lokalizacji TQSL (np. bez stref CQ i ITU) nie pasuje do żadnej lokalizacji] → Raport i Dziennik pokazują brakującą kombinację z pustym polem („—”); operator uzupełnia profil albo usuwa pole z lokalizacji w TQSL.
- [Reguły zgodności TQSL mogą się zmienić w nowej wersji] → TQSL sprawdza QSO drugi raz w trybie „zgłaszaj” (D2), więc rozbieżność kończy się błędem z opisem TQSL, a nie błędnym podpisem.

## Migration Plan

Nie dotyczy.

## Open Questions

Brak. Pytanie o `tqsllib2.dll` na Windows rozstrzygnęło zadanie 1.2: biblioteka jest 32-bitowa, więc OxiLog używa tam `tqsl.exe` (D1, D6).
