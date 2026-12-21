# Tasks

## 1. Konto eQSL

- [x] 1.1 Dodać `ServiceId::Eqsl`, ustawienia `Account` z polem QTH Nickname i sekcję eQSL na karcie Serwisy (przełącznik, login, pole sekretu, QTH Nickname), z tekstami w `pl.ftl` i `en.ftl`. Znakiem stacji konta jest login wielkimi literami. Weryfikacja: test kompletności tłumaczeń, test zapisu i odczytu ustawień (hasło zaszyfrowane) oraz test scenariusza „Znak stacji konta”.
- [x] 1.2 Przed implementacją protokołu potwierdzić w aktualnej dokumentacji serwisu adresy, parametry i treści odpowiedzi podane w design (spisane z pamięci podczas planowania) i zapisać próbki odpowiedzi do katalogu danych testowych. Rozbieżności nanieść na design.md. Dotyczy `ImportADIF.cfm` i `DownloadInBox.cfm` (design D1–D3). Weryfikacja: próbki w `crates/app/tests/data/eqsl/` i design zgodny z dokumentacją eQSL.

## 2. Wysyłka

- [x] 2.1 Budować plik do wysyłki: nagłówek z `EQSL_USER`, `EQSL_PSWD` i `APP_EQSL_QTH_NICKNAME` oraz rekordy z polami z wymagania „Zawartość wysyłki do eQSL”, w paczkach po 250 QSO (design D1). Weryfikacja: testy scenariusza „QSO w FT4”, braku innych pól z logu (np. `NAME`, `COMMENT`, `OPERATOR`) i podziału 600 QSO na 3 paczki.
- [x] 2.2 Zaimplementować parser odpowiedzi `ImportADIF.cfm` z przypisaniem wyników do QSO i sprawdzeniem sumy (design D2). Weryfikacja: testy na zapisanych odpowiedziach w `crates/app/tests/data/eqsl/`:
  - wszystkie dodane,
  - duplikat (scenariusz „Duplikat w eQSL”),
  - błąd rekordu z przyczyną,
  - błędne hasło (scenariusz „Błędne hasło eQSL”),
  - niezgodna suma i strona bez wyniku (scenariusz „Nieczytelna odpowiedź”),
  - dwa QSO z tym samym znakiem w odstępie 3 minut.
- [x] 2.3 Podłączyć `Uploader` eQSL do przebiegu „Wyślij oczekujące” z `add-online-services`, z `multipart/form-data` na kliencie `services::client()`. Weryfikacja: test na lokalnym serwerze testowym, że zapytanie jest `POST` z hasłem tylko w treści pliku, a nie w adresie, i że stany QSO po wysyłce są zgodne z odpowiedzią.

## 3. Pobieranie potwierdzeń

- [x] 3.1 Zaimplementować `ConfirmationSource` eQSL: `DownloadInBox.cfm` z `RcvdSince` i `QTHNickname`, odczyt linku `.ADI`, pobranie pliku oraz rozpoznanie pustej skrzynki i błędnego loginu (design D3). Weryfikacja: testy na zapisanych odpowiedziach i lokalnym serwerze testowym dla scenariuszy „Nowe potwierdzenia w skrzynce” i „Pusta skrzynka”, pominięcia `RcvdSince` przy pierwszym pobraniu oraz braku `Password` w adresie we wpisach DEBUG.

## 4. Dziennik

- [x] 4.1 Dodać wpisy z wymagania „Wpisy eQSL w Dzienniku”. Weryfikacja: testy wpisu DEBUG z liczbami i scenariusza „Nieczytelna odpowiedź w Dzienniku” (fragment bez hasła).

## 5. Sprawdzenie całości

- [x] 5.1 Uruchomić `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate add-eqsl-sync --strict`. Weryfikacja: wszystko przechodzi.
- [x] 5.2 Ręcznie, na prawdziwym koncie eQSL i nowym logu z kilkoma QSO: wysłać oczekujące, wysłać je drugi raz (duplikaty), pobrać potwierdzenia i sprawdzić raporty oraz Dziennik. Weryfikacja: operator potwierdza zgodność ze spec `eqsl`.
