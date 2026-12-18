# Tasks

## 1. Format ADIF w rdzeniu (D1, D2)

- [ ] 1.1 Moduł `hlog_core::adif`: `parse` i `write` dla `.adi` (D1). Weryfikacja: testy:
  - nagłówek z `<EOH>` i plik bez nagłówka;
  - typy pól i małe litery w nazwach;
  - tekst między znacznikami;
  - długości w bajtach dla tekstu UTF-8 oraz plik z długościami w znakach;
  - plik w Latin-1;
  - pusty plik i plik bez `<EOR>` na końcu;
  - `write` → `parse` daje te same pola.
- [ ] 1.2 Odwzorowanie rekord ↔ QSO: `to_qso` i `from_qso` z tabelą pól, emisje z `SUBMODE`, pasmo z częstotliwości, niepoprawne wartości do pól dodatkowych (D2). Weryfikacja: testy scenariuszy:
  - „Emisja z SUBMODE”, „Pasmo z częstotliwości”, „Rekord bez emisji”, „FT4 w eksporcie”, „Niepoprawny lokator z pliku”;
  - `SSB` na 40M → `SUBMODE` LSB, a na 20M → USB;
  - `TIME_ON` `1830` i `183015`;
  - pasmo sprzeczne z częstotliwością.

## 2. Baza i zapis paczki (D3, D4)

- [ ] 2.1 Migracja z kolumną `adif_extra` i widokiem `qso_effective`; odczyt i zapis kolumny; Edycja QSO jej nie zmienia; wpis w `docs/schema.md`. Weryfikacja:
  - test migracji starego logu;
  - test schematu;
  - test scenariusza „Edycja QSO z polami dodatkowymi”;
  - `SchemaTooNew` z nowym numerem.
- [ ] 2.2 `Logbook::import_qsos` w jednej transakcji z walidacją `validate_qso`, czasem, operatorem i nadpisaniami z rekordu; indeks duplikatów (D4). Weryfikacja: testy scenariuszy:
  - „Import z danymi stacji”, „Operator z pliku”, „Ponowny import tego samego pliku”;
  - duplikat w obrębie pliku;
  - czas różny o 301 s nie jest duplikatem;
  - błąd zapisu w połowie paczki zostawia log bez zmian.
- [ ] 2.3 Eksport z `qso_effective` dla całego logu albo listy identyfikatorów, z polami dodatkowymi bez powtórzeń pól z kolumn (D3, D6). Weryfikacja:
  - testy scenariuszy „Eksport po filtrze” i „Import i eksport”;
  - test „Wymiana bez utraty danych” na pliku z kilkunastoma rodzajami pól;
  - pomiar importu i eksportu 100 000 QSO w wersji release (wyniki w opisie przeglądu).

## 3. Interfejs (D5)

- [ ] 3.1 Polecenia „Importuj ADIF…” i „Eksportuj ADIF…” w menu Log (natywne menu macOS i pasek menu w oknie), niedostępne bez logu; tłumaczenia pl i en. Weryfikacja:
  - test kluczy tłumaczeń i test `needs_log`;
  - ręcznie scenariusz „Brak otwartego logu”.
- [ ] 3.2 Okno importu: plik, liczba rekordów, Profil QSO, postęp, raport (zaimportowane, duplikaty, odrzucone z numerami i powodami, pola dodatkowe); odświeżenie okna Log po imporcie. Weryfikacja: ręcznie na paczce `HLog.app` w obu trybach okien scenariusze:
  - „Import z danymi stacji”, „Ponowny import tego samego pliku”, „Pola dodatkowe w raporcie”, „Rekord bez emisji”;
  - interfejs reaguje podczas importu 100 000 rekordów.
- [ ] 3.3 Okno eksportu: zakres (cały log albo widoczne w oknie Log z liczbą QSO), wybór pliku z domyślną nazwą, zapis w tle, informacja o wyniku. Weryfikacja: ręcznie scenariusz „Eksport po filtrze”; plik z eksportu otwiera się bez błędów w innym programie (sprawdzenie przez użytkownika).

## 4. Sprawdzenie całości

- [ ] 4.1 README: import i eksport ADIF, pola dodatkowe, kopia logu przed dużym importem. Sprawdzenie na paczce `HLog.app`: import pliku z innego programu (od użytkownika, za jego zgodą), eksport i ponowny import do nowego logu bez różnic. Weryfikacja: wyniki w opisie przeglądu; `cargo test --workspace` i `cargo clippy --workspace --all-targets -- -D warnings` bez błędów.

## Workflow follow-up

- `add-dxcc` (zadanie 2.4) tworzy moduł `hlog_core::adif` z odczytem według D1 tej zmiany (decyzja użytkownika 2026-12-18); zadanie 1.1 tutaj go rozbudowuje o zapis i dopełnia testy. Numer migracji dostaje zmiana wdrażana wcześniej.
