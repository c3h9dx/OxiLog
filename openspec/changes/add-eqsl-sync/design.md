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

### D1. Wysyłka: POST `ImportADIF.cfm` w paczkach

- Program wysyła `POST https://www.eqsl.cc/qslcard/ImportADIF.cfm` jako `multipart/form-data` z polem pliku `Filename`.
- Plik ADIF ma nagłówek z `<EQSL_USER>`, `<EQSL_PSWD>` i opcjonalnym `<APP_EQSL_QTH_NICKNAME>`, a dalej rekordy.
- Dane logowania są wewnątrz treści pliku, a nie w adresie, więc nie trafią do logów serwera pośredniego ani do wpisów DEBUG z adresem.
- Paczki mają po 250 QSO, żeby ograniczyć czas odpowiedzi i skutki błędu jednej paczki.
- Rekordy budujemy funkcją eksportu ADIF z `oxilog-core`, zawężoną do pól z wymagania „Zawartość wysyłki do eQSL”. `PROP_MODE` ma kolumnę dopiero po `add-vucc-award`. Gdy ta zmiana nie jest jeszcze wdrożona, rekord nie ma `PROP_MODE`, co spec dopuszcza („gdy są w QSO”).

*Alternatywa:* `GET` z `ADIFData` w adresie. Odrzucona, bo hasło i dane QSO byłyby w adresie URL.

### D2. Parser odpowiedzi wysyłki

Odpowiedź to HTML. Parser usuwa znaczniki i czyta wiersze tekstu:
- `Result: N out of M records added` podaje sumę kontrolną,
- `Warning: … Bad record: Duplicate` oznacza „już obecny”,
- `Error: …` oraz `Warning: … Bad record: …` z inną przyczyną oznaczają „odrzucony”,
- `No match on eQSL_User/eQSL_Pswd` oznacza `AuthRejected`.

eQSL podaje w ostrzeżeniu zawartość rekordu (znak, data, pasmo), a nie jego numer. Przypisanie do QSO dopasowuje więc znak, datę i czas, pasmo i emisję, z tą samą normalizacją co eksport. Rekordy bez ostrzeżenia uznajemy za przyjęte, gdy suma się zgadza (`N + duplikaty + odrzucone = M`). Gdy się nie zgadza albo brak wiersza `Result`, cała paczka jest „wynik nieznany” (spec „Nieczytelna odpowiedź”).

### D3. Pobieranie: `DownloadInBox.cfm`, a potem plik `.adi`

1. `GET https://www.eqsl.cc/qslcard/DownloadInBox.cfm` z parametrami `UserName`, `Password`, `RcvdSince=YYYYMMDD` (z `service_sync`, pominięty przy pierwszym pobraniu) i `QTHNickname`.
2. W odpowiedzi HTML jest link `.ADI` do katalogu `downloadedfiles/`. Program pobiera ten plik.
3. Plik przechodzi przez istniejące `qsl::plan` z `QslSource::Eqsl`.
4. Brak linku z tekstem „You have no log entries” to pusta skrzynka. Tekst o błędnym loginie to `AuthRejected`.

Dane logowania są w adresie zapytania, bo eQSL nie przyjmuje ich inaczej. Funkcja czyszcząca adresy z `add-online-services` usuwa `Password` z wpisów DEBUG. To ograniczenie eQSL opisujemy w Risks.

`RcvdSince` to dzień, więc potwierdzenia z dnia ostatniego pobrania wrócą drugi raz. Import potwierdzeń jest idempotentny: raport liczy je jako już potwierdzone.

## Risks / Trade-offs

- [eQSL zmieni treść stron HTML] → Testy parsera na zapisanych odpowiedziach. Nieznana odpowiedź to „wynik nieznany” bez zmiany stanów i WARN z fragmentem, więc niczego nie oznaczymy błędnie jako wysłane.
- [Hasło w adresie `DownloadInBox.cfm`] → Zapytanie idzie tylko po HTTPS, a adres jest czyszczony we wpisach. Hasła nie da się przenieść gdzie indziej, bo tak działa eQSL.
- [Duplikaty wymagają dopasowania po treści rekordu] → Normalizacja wspólna z eksportem i test na dwóch QSO z tym samym znakiem w odstępie minut.

## Migration Plan

Nie dotyczy (nowy serwis, bez zmian schematu poza `add-online-services`).
