# Design

## Context

- `add-online-services` daje:
  - traity `Uploader` i `ConfirmationSource`,
  - wybór QSO do wysłania i zapis wyniku,
  - `UploadReport`, `service_sync`, menu Log → Serwisy,
  - klienta HTTPS, `Secret` i zasady Dziennika.
- `add-callbook-lookup` daje kartę Serwisy i typ `Account { enabled, login, password }`.
- Import potwierdzeń eQSL z pliku już działa (`qsl::plan` z `QslSource::Eqsl`).
- eQSL nie ma API JSON. Wysyłka (`ImportADIF.cfm`) i pobieranie (`DownloadInBox.cfm`) zwracają strony HTML z wynikiem w tekście.

## Goals / Non-Goals

**Goals:**
- Wysyłka i pobranie jednym poleceniem, z wynikiem dla każdego QSO.

**Non-Goals:**
- Obsługa kilku QTH Nickname i kilku kont (decyzja: jedno konto na serwis).
- Automatyczna wysyłka i pobieranie (decyzja: tylko ręcznie).

## Decisions

### Źródła (zadanie 1.2)

Protokół sprawdzony 21 grudnia 2026 w dokumentacji eQSL (`Programming.cfm`, `ImportADIF.txt` z 1 marca 2026, `DownloadInBox.txt` z 12 października 2025) i na publicznym koncie testowym z dokumentacji (TEST-SWL). Rekordy testowe były adresowane do samego TEST-SWL. Odpowiedzi leżą w `crates/app/tests/data/eqsl/`:
- `import-batch.html`: 4 rekordy, 2 dodane, zła emisja i złe pasmo;
- `import-batch-again.html`: ten sam plik drugi raz, duplikaty;
- `import-one-duplicate.html`: jeden rekord, duplikat;
- `import-badlogin.html`: błędne hasło;
- `inbox-ok.html` i `inbox.adi`: skrzynka z 12 rekordami i pobrany plik;
- `inbox-empty.html`: pusta skrzynka;
- `inbox-badlogin.html`: błędne hasło.

### D1. Wysyłka: POST `ImportADIF.cfm` w paczkach

- Program wysyła `POST https://www.eqsl.cc/qslcard/ImportADIF.cfm` jako `multipart/form-data` z polem pliku `Filename` (nazwa pliku z rozszerzeniem `.adi`, bo eQSL odrzuca pliki bez rozszerzenia).
- Nagłówek pliku ma `<ADIF_VER>`, `<PROGRAMID>`, `<EQSL_USER>` i `<EQSL_PSWD>`. QTH Nickname idzie w każdym rekordzie jako `<APP_EQSL_QTH_NICKNAME>` (pole rekordu według dokumentacji, nie nagłówka).
- Dane logowania są wewnątrz treści pliku, a nie w adresie, więc nie trafią do logów serwera pośredniego ani do wpisów DEBUG z adresem.
- Paczki mają po 250 QSO, żeby ograniczyć czas odpowiedzi i skutki błędu jednej paczki. Dokumentacja nie podaje limitu.
- Rekordy budujemy funkcją eksportu ADIF z `oxilog-core`, zawężoną do pól z wymagania „Zawartość wysyłki do eQSL”. `PROP_MODE` ma kolumnę dopiero po `add-vucc-award`. Gdy ta zmiana nie jest jeszcze wdrożona, rekord nie ma `PROP_MODE`, co spec dopuszcza („gdy są w QSO”).
- eQSL zwraca `Caution: ProgramID or Logger not found` także z `PROGRAMID` w nagłówku. To nie jest błąd i parser go pomija.

*Alternatywa:* `GET` z `ADIFData` w adresie. Odrzucona, bo hasło i dane QSO byłyby w adresie URL.

### D2. Parser odpowiedzi wysyłki

Odpowiedź to HTML. Parser usuwa skrypty i znaczniki i czyta wiersze tekstu:
- `Result: N out of M records added` podaje sumę kontrolną;
- `Warning: Y=2026 M=12 D=20 TEST-SWL 20M CW Bad record: Duplicate` oznacza „już obecny”;
- inne `Warning: Y=… M=… D=… <znak> [pasmo] [emisja] Bad …: …` oznaczają „odrzucony” z przyczyną (tekst od `Bad`), np. `Bad Mode: XYZ` (bez emisji w wierszu) albo `Bad Band/Freq: 99M` (bez pasma i emisji);
- `Warning: QSO Date/Time in Future: …` i `Warning: Bad QSO Date: …` też oznaczają „odrzucony”;
- `Error: No match on eQSL_User/eQSL_Pswd…` oznacza `AuthRejected`; eQSL kończy wtedy odczyt na tym rekordzie bez wiersza `Result`;
- inne `Error: …` (np. `The system is down`) i kod HTTP inny niż 200 oznaczają błąd serwisu dla całej paczki;
- `Information:` i `Caution:` są pomijane.

Ostrzeżenie nie ma godziny ani numeru rekordu. Przypisanie do QSO: data QSO i znak muszą się zgadzać, a pasmo i emisja, gdy są w wierszu, też (emisja w postaci `MODE` ADIF, np. MFSK dla FT4). Gdy ostrzeżenie pasuje do dokładnie jednego jeszcze nieprzypisanego QSO, wynik należy do niego. Gdy pasuje do kilku (np. dwa QSO z tym samym znakiem tego samego dnia na tym samym paśmie), program wysyła te QSO drugi raz, każde osobno. QSO już dodane wraca wtedy jako duplikat, więc wynik jest jednoznaczny (decyzja użytkownika). Rekordy bez ostrzeżenia uznajemy za przyjęte, gdy suma się zgadza (`N + liczba ostrzeżeń = M`). Gdy się nie zgadza albo brak wiersza `Result`, cała paczka ma wynik nieznany (spec „Nieczytelna odpowiedź”).

### D3. Pobieranie: `DownloadInBox.cfm`, a potem plik `.adi`

1. `GET https://www.eqsl.cc/qslcard/DownloadInBox.cfm` z parametrami `UserName`, `Password`, `RcvdSince=YYYYMMDD` (z `service_sync`, pominięty przy pierwszym pobraniu) i `QTHNickname`. Dokumentacja podaje format `YYYYMMDDHHMM`, ale jej przykład i próba na koncie testowym działają z 8 cyframi („uploaded on or after 01-Jan-2025 00:00Z”).
2. Sukces ma tekst `Your ADIF log file has been built` i link `href="../downloadedfiles/<nazwa>.adi"` (obok link `.txt` z tą samą treścią). Program rozwiązuje go względem adresu zapytania (`https://www.eqsl.cc/downloadedfiles/…`) i pobiera plik. Plik znika po kilku godzinach, więc pobranie następuje od razu.
3. Plik przechodzi przez istniejące `qsl::plan` z `QslSource::Eqsl`. Plik eQSL ma datę potwierdzenia w `EQSL_QSLRDATE` (i `EQSL_QSL_RCVD` Y), a nie w `QSLRDATE`. Dla `QslSource::Eqsl` `plan` czyta więc `EQSL_QSLRDATE`, a dopiero bez niej `QSLRDATE` i datę dzisiejszą (spec „Nowe potwierdzenia w skrzynce”: data z eQSL).
4. `You have no log entries` to pusta skrzynka. `Error: No such Username/Password found` to `AuthRejected`. Strona bez żadnego z tych tekstów i bez linku `.adi` to błąd protokołu z fragmentem w WARN.

Dane logowania są w adresie zapytania, bo eQSL nie przyjmuje ich inaczej. Funkcja czyszcząca adresy z `add-online-services` usuwa `Password` z wpisów DEBUG. To ograniczenie eQSL opisujemy w Risks.

`RcvdSince` to dzień, więc potwierdzenia z dnia ostatniego pobrania wrócą drugi raz. Import potwierdzeń jest idempotentny: raport liczy je jako już potwierdzone.

### D4. Konto i kod

- Ustawienia: `ServicesSettings.eqsl: EqslSettings { login: ServiceLogin, qth_nickname: String }`. `ServiceLogin` daje przełącznik, login i hasło zaszyfrowane (`Secret`). Nazwa `Account` z planu oznacza dziś w `services.rs` konto z protokołami.
- `ServiceId::Eqsl` z kluczem `eqsl`. `Account` ma `station_call` z loginu wielkimi literami, `upload` (`UploadService::Eqsl`) i `confirmations`.
- Moduł `eqsl.rs` wzorowany na `clublog.rs`: `Transport` (HTTPS w programie, atrapa w testach) z metodami `post_file` i `get`, czyste funkcje budowy pliku i parserów, wpisy DEBUG przez `Sink`.

## Risks / Trade-offs

- [eQSL zmieni treść stron HTML] → Testy parsera na zapisanych odpowiedziach. Nieznana odpowiedź to „wynik nieznany” bez zmiany stanów i WARN z fragmentem, więc niczego nie oznaczymy błędnie jako wysłane.
- [Hasło w adresie `DownloadInBox.cfm`] → Zapytanie idzie tylko po HTTPS, a adres jest czyszczony we wpisach. Hasła nie da się przenieść gdzie indziej, bo tak działa eQSL.
- [Duplikaty wymagają dopasowania po treści rekordu] → Normalizacja wspólna z eksportem i test na dwóch QSO z tym samym znakiem w odstępie minut.

## Migration Plan

Nie dotyczy (nowy serwis, bez zmian schematu poza `add-online-services`).
