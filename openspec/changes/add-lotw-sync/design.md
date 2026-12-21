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

Zmiana pola ładuje bibliotekę od nowa w wątku roboczym tqsllib. Poprzednia zostaje w pamięci do końca sesji, bo tqsllib nie ma funkcji zamykającej, a stan globalny nie pozwala jej bezpiecznie zwolnić. Ma to znaczenie tylko przy zmianie katalogu w trakcie pracy.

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
- `sign_and_upload(location, key_password, qsos)`:
  - `Library`: podpis przez tqsllib, a wysyłkę robi OxiLog (D3, D4); wynik dla każdego QSO: podpisane, już wysłane albo błąd tqsllib z treścią;
  - `Cli`: `tqsl.exe` podpisuje i wysyła sam (D6); wynik: liczba wysłanych, liczba pominiętych jako już wysłane albo błąd z kodem wyjścia.

Sprawdzenie okresu ważności i lokatora (spec „QSO, których nie da się podpisać”) robimy w OxiLog przed podpisem, na obu ścieżkach, żeby przyczyny w raporcie były przetłumaczone i spójne. Spike pokazał, że jest to konieczne: tqsllib przepuszcza inny lokator, a QSO spoza okresu certyfikatu przerywa całą konwersję.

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
- `qso_owncall=<znak konta>`,
- `qso_qslsince=YYYY-MM-DD` z `service_sync`; przy pierwszym pobraniu `1900-01-01`. Pominięcie parametru nie daje wszystkich potwierdzeń: serwer bierze wtedy `APP_LoTW_LASTQSL` z poprzedniego pobrania zapamiętany po swojej stronie (dokumentacja LoTW, sprawdzone 2026-12-21, `docs/lotw-tqsllib.md`).

Odpowiedź ze znacznikiem końca nagłówka ADIF (`<eoh>`) trafia do `qsl::plan`. Odpowiedź bez `<eoh>` to nieudane zapytanie: strona z formularzem logowania i tekstem `Username/password incorrect` (próbka `crates/app/tests/data/lotw/bad-login.html`) to `AuthRejected`, a inna strona to `Protocol` bez zmian w logu. Hasło jest w adresie, bo tak działa LoTW. Funkcja czyszcząca adresy usuwa `password` z wpisów.

### D6. Windows: `tqsl.exe` z wiersza poleceń

Na Windows OxiLog zapisuje oczekujące QSO (już po sprawdzeniu dat i lokatora) do tymczasowego pliku ADIF i uruchamia:

```
tqsl.exe -x -d -u -a compliant -l "<lokalizacja>" [-p <hasło klucza>] -t <plik diagnostyczny> <plik.adi>
```

Opcje według `tqsl -h` w TQSL 2.8.8:
- `-x`: koniec po przetworzeniu pliku;
- `-d`: bez okna zakresu dat;
- `-u`: wysyłka po podpisie;
- `-a compliant`: bez pytań, podpisuje tylko poprawne QSO;
- `-l`: lokalizacja stacji;
- `-p`: hasło klucza;
- `-t`: plik diagnostyczny.

TQSL sam prowadzi bazę duplikatów, wysyła plik i odczytuje odpowiedź LoTW.

Kody wyjścia (`apps/tqslapp.h`):

| Kod | Znaczenie | Wynik w OxiLog |
|---|---|---|
| 0 | wysłane | wszystkie QSO „wysłane” |
| 9 | część QSO pominięta (duplikaty) | wszystkie QSO „wysłane”, raport podaje liczbę pominiętych |
| 8 | brak QSO do wysłania | wszystkie QSO „wysłane” jako już obecne |
| 14 | QSO wysłane już wcześniej | jak 8 |
| 2 | LoTW odrzucił plik | bez zmian stanów |
| 15 | złe hasło klucza | bez zmian, komunikat o haśle klucza |
| 11 | brak połączenia | bez zmian, błąd sieci |
| inne | błąd TQSL | bez zmian, ERROR z kodem |

Po wcześniejszym sprawdzeniu dat i lokatora kod 9 oznacza już tylko duplikaty. Te i tak dostają stan „wysłane”, więc stany QSO są poprawne. Raport nie wskazuje jednak, które QSO TQSL pominął.

Wersję podaje `tqsl.exe -v`. Treść błędu TQSL pochodzi z pliku diagnostycznego `-t`, a jeśli go nie ma, z opisu kodu.

Do sprawdzenia na Windows (zadanie 1.5): czy `-x` działa bez okien i bez konsoli, co zostaje w pliku `-t` po błędzie oraz czy kody wyjścia zgadzają się z tabelą.

### D7. Lokalizacje i certyfikaty z plików TQSL

Lista lokalizacji i okres certyfikatu pochodzą z plików w katalogu danych TQSL, na każdym systemie tak samo. Na Windows nie ma do nich innej drogi, a wspólny kod daje identyczne sprawdzenie przed podpisem.

- Katalog danych: zmienna `TQSLDIR`, a bez niej `~/.tqsl` (macOS, Linux) albo `%APPDATA%\TrustedQSL` (Windows).
- `station_data` to XML `<StationDataFile><StationData name="…">` z polami `CALL`, `GRIDSQUARE`, `DXCC` i innymi.
- `certs/user` to ciąg certyfikatów PEM. Rozszerzenia TQSL (sprawdzone na certyfikacie użytkownika):
  - znak w podmiocie pod OID `1.3.6.1.4.1.12348.1.1`;
  - okres QSO pod `1.3.6.1.4.1.12348.1.2` i `.1.3` (tekst `YYYY-MM-DD`);
  - DXCC pod `.1.4`.

  Odczyt przez crate `x509-parser`.
- Certyfikat dla lokalizacji to certyfikat z tym samym znakiem i DXCC, ważny dziś. Gdy jest ich kilka, bierzemy ten z najpóźniejszym końcem ważności.
- Certyfikat bez klucza prywatnego w `keys` (sam wniosek albo klucz na innym komputerze) daje komunikat „brak certyfikatu” dla lokalizacji.

## Risks / Trade-offs

- [Hasło klucza w argumencie `tqsl.exe` na Windows jest przez chwilę widoczne na liście procesów] → Hasło jest potrzebne tylko dla klucza chronionego hasłem; README to opisuje. Wpisy Dziennika podają polecenie bez wartości `-p`.
- [Na Windows raport nie wskazuje, które QSO TQSL pominął jako duplikaty] → Stany QSO są poprawne („wysłane”), raport podaje liczbę (spec).
- [Format `station_data` i `certs/user` może się zmienić w nowym TQSL] → Testy na próbkach z TQSL 2.5 i 2.8. Błąd odczytu daje komunikat w sekcji LoTW i wpis ERROR.

- [TQSL nie jest zainstalowany albo jego biblioteki nie da się załadować] → Sekcja LoTW pokazuje, że potrzebny jest zainstalowany TQSL, i podaje ścieżki, które program sprawdził. Wpis ERROR w Dzienniku podaje przyczynę. Pobieranie potwierdzeń działa bez TQSL, bo nie wymaga podpisu.
- [Zmiana ABI tqsllib w nowej wersji TQSL] → `Tqsl::load()` sprawdza wersję. Nieobsługiwana wersja to ERROR i sekcja LoTW z informacją. Wersje sprawdzone w spike'u zapisujemy w README.
- [Baza duplikatów niezgodna ze stanem OxiLog, np. QSO podpisane w TQSL poza OxiLog] → Wynik „już obecne” daje stan „wysłane”, więc OxiLog dogania stan TQSL.
- [Porównanie 4 znaków lokatora może odrzucić poprawne QSO z granicy pól] → Komunikat podaje oba lokatory. Operator może poprawić lokator albo wysłać przez TQSL. Złagodzenie reguły to możliwa przyszła zmiana.

## Migration Plan

Nie dotyczy.

## Open Questions

- Czy `tqsllib2.dll` z TQSL na Windows jest 64-bitowa? Rozstrzyga zadanie 1.2 (`dumpbin /headers` albo załadowanie przez spike). Wynik nie zmienia specyfikacji, tylko to, czy LoTW działa na Windows.
