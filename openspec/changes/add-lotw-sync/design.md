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

### D1. Dołączenie tqsllib: decyduje spike

Dwie drogi, sprawdzane w spike'u (tasks 1):

- **(a) Ładowanie biblioteki z zainstalowanego TQSL** (`libloading`): `tqsllib2.dll` z katalogu TQSL na Windows, biblioteka z pakietu TQSL na macOS, `libtqsllib.so` z pakietu dystrybucji na Linuksie.
  - Plusy:
    - nie budujemy OpenSSL i LMDB,
    - używamy dokładnie tej wersji, którą ma TQSL użytkownika,
    - TQSL i tak jest potrzebny do certyfikatów.
  - Minusy: zgodność ABI między wersjami i to, czy pakiet macOS w ogóle udostępnia bibliotekę.
- **(b) Budowanie tqsllib ze źródeł** razem z OxiLog (`cmake` w `build.rs`, zależności z vcpkg lub Homebrew).
  - Plusy: stała, przetestowana wersja.
  - Minusy:
    - złożone budowanie na trzech systemach,
    - większe pakiety,
    - ryzyko rozjechania się z formatem bazy TQSL użytkownika.

Preferujemy (a), bo mniej buduje i dzieli z TQSL dane oraz wersję. Spike sprawdza najpierw (a) na wszystkich trzech systemach, a (b) tylko tam, gdzie (a) się nie da. Spike sprawdza też licencję tqsllib pod kątem dystrybucji z OxiLog (ważne przy (b)). Gdy żadna droga nie działa na którymś systemie, wracamy do planowania przed resztą tasków. Rozważana wtedy alternatywa to uruchomienie `tqsl` z wiersza poleceń, którą wcześniej odrzuciliśmy.

### D2. Crate `crates/tqsl`

Bezpieczne opakowanie z funkcjami:
- `Tqsl::load()` → wersja i ścieżka biblioteki,
- `locations()` → lista `{ name, call, grid, dxcc }`,
- `certificate(location)` → `{ call, not_before, not_after, qso_not_before, qso_not_after }`,
- `sign(location, key_password, qsos) -> SignOutcome`, gdzie `SignOutcome` zawiera gzipowany plik `.tq8` oraz wynik dla każdego QSO: podpisane, już wysłane (baza duplikatów tqsllib) albo błąd tqsllib z treścią.

Sprawdzenie okresu ważności i lokatora (spec „QSO, których nie da się podpisać”) robimy w OxiLog przed wywołaniem tqsllib, żeby przyczyny w raporcie były przetłumaczone i spójne. Hasło klucza przekazujemy przez wywołanie zwrotne `tqsl_beginSigning` z `Secret`. Nie zapisujemy go nigdzie poza ustawieniami.

Wszystkie wywołania tqsllib idą w jednym, osobnym wątku roboczym, bo tqsllib nie jest bezpieczna wątkowo i używa stanu globalnego.

### D3. Baza już wysłanych QSO tqsllib

tqsllib zapisuje QSO do bazy duplikatów w chwili podpisu. Gdy LoTW odrzuci plik, trzeba je z niej wycofać, inaczej następna próba uzna je za „już wysłane”. Używamy mechanizmu TQSL (`tqsl_beginConverter` z bazą duplikatów i `tqsl_converterRollBack`, a po sukcesie `tqsl_converterCommit`). Spike potwierdza, że ten przebieg jest dostępny w API C ładowanej wersji.

### D4. Wysyłka i odpowiedź LoTW

`POST https://lotw.arrl.org/lotw/upload` jako `multipart/form-data` z plikiem `upfile` (`.tq8`). Odpowiedź HTML zawiera znacznik `<!-- .UPL. accepted -->` albo `<!-- .UPL. rejected -->` i komunikat w `<!-- .UPLMESSAGE. … -->`. Wysyłka nie wymaga loginu i hasła, bo plik jest podpisany. Przyjęcie pliku oznacza kolejkę LoTW, a nie przetworzenie, więc stan „wysłane” ma to samo znaczenie co w TQSL.

### D5. Raport `lotwreport.adi`

`GET https://lotw.arrl.org/lotwuser/lotwreport.adi` z parametrami:
- `login`, `password`,
- `qso_query=1`, `qso_qsl=yes`, `qso_qsldetail=yes`,
- `qso_owncall=<znak konta>`,
- `qso_qslsince=YYYY-MM-DD` z `service_sync`, pominięte przy pierwszym pobraniu.

Odpowiedź zaczynająca się nagłówkiem raportu ADIF trafia do `qsl::plan`. Strona HTML ze słowami o błędnym loginie lub haśle to `AuthRejected`, a inna strona to `Protocol` bez zmian w logu. Hasło jest w adresie, bo tak działa LoTW. Funkcja czyszcząca adresy usuwa `password` z wpisów.

## Risks / Trade-offs

- [tqsllib nie da się załadować albo zbudować na którymś systemie] → Spike jako pierwszy etap, z punktem decyzji przed resztą pracy.
- [Zmiana ABI tqsllib w nowej wersji TQSL] → `Tqsl::load()` sprawdza wersję. Nieobsługiwana wersja to ERROR i sekcja LoTW z informacją. Wersje sprawdzone w spike'u zapisujemy w README.
- [Baza duplikatów niezgodna ze stanem OxiLog, np. QSO podpisane w TQSL poza OxiLog] → Wynik „już obecne” daje stan „wysłane”, więc OxiLog dogania stan TQSL.
- [Porównanie 4 znaków lokatora może odrzucić poprawne QSO z granicy pól] → Komunikat podaje oba lokatory. Operator może poprawić lokator albo wysłać przez TQSL. Złagodzenie reguły to możliwa przyszła zmiana.

## Migration Plan

Nie dotyczy.

## Open Questions

- Czy pakiet TQSL na macOS udostępnia tqsllib do załadowania? Rozstrzyga spike. Wynik zmienia tylko D1 (a albo b), a nie spec.
