# Tasks

## 1. Imię i QTH w QSO

- [x] 1.1 Dopisać kolumny `name` i `qth` do tabeli `qso` w `0001_init.sql` i do widoku `qso_effective` w `0008_adif_extra.sql` (bez nowej migracji). Dodać je do `Qso`, `NewQso`, `QsoEdit` i `QsoRow` oraz do zapisu i odczytu w `store.rs`, z obcinaniem spacji. Weryfikacja: istniejące testy `migrate.rs` przechodzą, a nowy test zapisu i odczytu QSO z imieniem i QTH oraz test scenariusza „Poprawka imienia” przechodzą.
- [x] 1.2 W `adif/map.rs` przyjmować `NAME` i `QTH` jako pola QSO i eksportować je z kolumn. Weryfikacja: testy scenariuszy „Import imienia” i „Eksport imienia” oraz istniejący test „Import i eksport” (`NAME` Hans, `COMMENT` tnx QSO) przechodzą.
- [x] 1.3 Dodać pola imienia i QTH w New QSO (układ Standard, po lokatorze, w kolejności Tab, czyszczone po zapisie), w Edycji QSO i jako kolumny w oknach Log i Last QSO (delta `log-view`), z tekstami w `pl.ftl` i `en.ftl`. Weryfikacja: test kompletności tłumaczeń, test aplikacji dla scenariusza „Zapis z imieniem” i test sortowania po imieniu.

## 2. Ustawienia callbooków

- [x] 2.1 Dodać `ServicesSettings` z `Account { enabled, login, password: Secret }` dla QRZ.com i HamQTH (design D5) oraz warianty `ServiceId::Qrz` i `ServiceId::HamQth`. Weryfikacja: test zapisu i odczytu ustawień, w którym login jest jawny, hasło zaszyfrowane, a brak sekcji w pliku daje wyłączone serwisy.
- [x] 2.2 Dodać kartę „Serwisy” w Ustawieniach z sekcjami QRZ.com i HamQTH (przełącznik, login, pole sekretu, informacja o subskrypcji XML przy QRZ.com), działającą bez otwartego logu. Teksty w obu plikach tłumaczeń. Weryfikacja: test kompletności tłumaczeń, test aplikacji dla scenariusza „Karta bez otwartego logu” oraz ręczne sprawdzenie maskowania hasła.
- [x] 2.3 Przed implementacją protokołu potwierdzić w aktualnej dokumentacji serwisu adresy, parametry i treści odpowiedzi podane w design (spisane z pamięci podczas planowania) i zapisać próbki odpowiedzi do katalogu danych testowych. Rozbieżności nanieść na design.md. Dotyczy QRZ.com XML i HamQTH XML (design D2). Weryfikacja: próbki w `crates/app/tests/data/callbook/` i design D2 zgodny z dokumentacją.

## 3. Klienci callbooków

- [x] 3.1 Dodać `quick-xml` i moduł `callbook.rs` z traitem `Provider`, parserem odpowiedzi QRZ.com i HamQTH oraz klasyfikacją błędów (design D2). Weryfikacja: testy na zapisanych odpowiedziach XML w `crates/app/tests/data/callbook/`:
  - znaleziony znak,
  - „nie znaleziono”,
  - wygasła sesja,
  - złe hasło,
  - odpowiedź QRZ.com bez subskrypcji (bez `grid`),
  - niepoprawny XML.
- [x] 3.2 Zaimplementować logowanie, ponowne logowanie po wygaśnięciu sesji z jednym powtórzeniem zapytania oraz `resolve` z kolejnością QRZ.com → HamQTH (design D4), na kliencie z `services::client()`. Weryfikacja: testy na lokalnym serwerze testowym (albo atrapie `Provider`) dla scenariuszy „Znak nieznany w QRZ.com” i „Wygasła sesja” oraz test, że zapytanie do HamQTH nie zawiera danych logowania QRZ.com.

## 4. Sprawdzanie znaku w New QSO

- [x] 4.1 Wywoływać sprawdzenie przy utracie fokusu niepustego pola znaku w układzie Standard, z tokenem generacji formularza. Uzupełniać tylko puste pola, odrzucać niepoprawny lokator i pomijać nieaktualne wyniki (design D3). Weryfikacja: testy stanu aplikacji dla scenariuszy:
  - „Wyjście Tabem z pola znaku”,
  - „Układ Contest”,
  - „Wpisane imię”,
  - „Zapis przed odpowiedzią”,
  - wyniku z niepoprawnym lokatorem.
- [x] 4.2 Dodać pamięć podręczną sesji („nie znaleziono” też jest zapamiętywane, błędy nie są) czyszczoną przy zmianie ustawień callbooka. Weryfikacja: testy scenariusza „Drugie QSO z tym samym znakiem”, czyszczenia po zmianie hasła i braku wpisu w pamięci po błędzie.
- [x] 4.3 Dodać wpisy Dziennika z wymagania „Wpisy callbooka w Dzienniku”. Weryfikacja: testy wpisów DEBUG, INFO, WARN i ERROR, w tym scenariusza „Nieudane sprawdzenie” i „Brak sieci” (bez okna z komunikatem), oraz test, że żaden wpis nie zawiera hasła ani klucza sesji.

- [x] 4.4 Dodać wpisy DEBUG z wymagania „Dane z callbooka w Dzienniku”, bez tłumaczenia: pola imienia, QTH i lokatora pod nazwami serwisu z wartościami jak w odpowiedzi, uzupełnione pola, pominięty niepoprawny lokator i nieaktualny wynik, bez adresu, e-maila i klucza sesji. Weryfikacja: test `wpisy_dziennika` w `callbook.rs`.

## 5. Sprawdzenie całości

- [x] 5.1 Uruchomić `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate add-callbook-lookup --strict`. Weryfikacja: wszystko przechodzi.
- [x] 5.2 Ręcznie, z prawdziwym kontem HamQTH (a jeśli jest, także QRZ.com), na nowym logu: wpisać kilka znaków, sprawdzić uzupełnianie, pierwszeństwo wpisu operatora, pracę bez sieci i Dziennik. Weryfikacja: operator potwierdza działanie zgodne ze spec `callbook`.
