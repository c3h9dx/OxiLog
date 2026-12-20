# Tasks

## 1. Stany wysłania w bazie i modelu

- [ ] 1.1 Dopisać kolumny `lotw_qsl_sent`, `lotw_qslsdate`, `eqsl_qsl_sent`, `eqsl_qslsdate`, `clublog_qso_upload_status` i `clublog_qso_upload_date` do tabeli `qso` w `0001_init.sql` i do widoku `qso_effective` w `0008_adif_extra.sql`, bez nowej migracji i bez zmiany wersji schematu (design D5). Weryfikacja: istniejące testy `migrate.rs` przechodzą, a nowy test pokazuje, że nowy log ma te kolumny w tabeli `qso` i w widoku `qso_effective`.
- [ ] 1.2 Dodać w `model.rs` `SentState` i `UploadStatus` z funkcją stanu dla interfejsu („do wysłania”, „wysłane”, „nie wysyłać”, „zmienione po wysłaniu”) według mapowania ze spec `adif-exchange`. Odczyt i zapis w `store.rs` (`Qso`, `NewQso`, `QsoEdit`). Nowe QSO, także z `LoggedADIF`, zapisuje NULL. Weryfikacja: testy jednostkowe mapowania wszystkich liter oraz test zapisu i odczytu QSO z każdym stanem.
- [ ] 1.3 W `Logbook::edit_qso` zmieniać tylko stany przekazane w edycji (`None` = bez zmian). Litery kanoniczne z design D5. „Wysłane” bez daty dostaje bieżącą datę UTC. Przy ustawieniu stanu usuwać z `adif_extra` niepoprawną wartość tego samego pola (design D7). Weryfikacja: testy scenariuszy „Wyłączenie QSO z wysyłki” i „Ręczne oznaczenie wysłania” ze spec `qsl-confirmations` oraz test, że po ustawieniu stanu LoTW w QSO z `LOTW_QSL_SENT` X w `adif_extra` eksport ma jedno pole `LOTW_QSL_SENT`, a inne pola dodatkowe są bez zmian.
- [ ] 1.4 W `Logbook::edit_qso` ustawiać `M` dla Club Log, gdy zmieniło się pole łączności, a stan był `Y`, i zwracać znacznik tej zmiany (design D6). Weryfikacja: testy scenariuszy „Poprawka raportu po wysłaniu” i „Zmiana tylko potwierdzenia” oraz test, że stan `N` i stan LoTW `Y` się nie zmieniają.

## 2. ADIF

- [ ] 2.1 W `adif/map.rs` przyjmować sześć pól stanu wysłania jako pola QSO. Wartość spoza enumu zostaje w `adif_extra` i trafia do raportu importu. Weryfikacja: testy scenariuszy „Stan wysłania z pliku”, „Oczekujące wysłanie w pliku” i „Niepoprawny stan wysłania” ze spec `adif-exchange`.
- [ ] 2.2 Eksportować stany wysłania i daty po polach potwierdzeń. „Do wysłania” bez litery z pliku eksportować bez pola. Weryfikacja: testy scenariuszy „Eksport wysłanego QSO” i „Zachowanie wartości z pliku” oraz test importu i eksportu rekordu z wszystkimi sześcioma polami bez zmian wartości.

## 3. Edycja stanu wysłania w interfejsie

- [ ] 3.1 Dodać w Edycji QSO (`ui.rs`, pod potwierdzeniami) wybór stanu i pole daty dla LoTW, eQSL i Club Log. Stan „zmienione po wysłaniu” pokazywać tylko dla Club Log. Dodać teksty w `locales/pl.ftl` i `locales/en.ftl`. Weryfikacja: test kompletności kluczy tłumaczeń przechodzi, a ręczne sprawdzenie w programie potwierdza zapis i ponowny odczyt każdego stanu.
- [ ] 3.2 Po edycji, w której `edit_qso` zgłosił zmianę na `M`, dodać wpis INFO ze znakiem i czasem QSO. Weryfikacja: test wpisu Dziennika dla scenariusza „Wpis po poprawce”.

## 4. Wyłącznik „Łącz się z internetem”

- [ ] 4.1 Zmienić `Settings::online_data` na `Settings::internet` (domyślnie `true`) w `settings.rs`, `store.rs`, `app.rs` i `ui.rs`, z nową etykietą w obu plikach tłumaczeń. Poprawić komunikat `dxcc-unavailable`. Weryfikacja: zaktualizowany test w `store.rs` (brak pola daje `true`, zapis `internet: false` przetrwa ponowny odczyt) oraz test, że stare pole `online_data` nie psuje odczytu pozostałych ustawień.
- [ ] 4.2 Dodać wpisy INFO: przy starcie z wyłączonym ustawieniem oraz przy każdym przełączeniu. Weryfikacja: testy wpisów Dziennika dla scenariusza „Start bez łączenia z internetem” i dla przełączenia.

## 5. Sekrety w pliku ustawień

- [ ] 5.1 Dodać zależności `chacha20poly1305` i `getrandom` (workspace) oraz moduł `secret.rs`: typ `Secret` z `Debug` bez wartości, klucz kopii programu w `secret.key` (32 bajty, zapis atomowy, `0600` na Unixie) i szyfrowanie `enc:v1:` (design D3). Weryfikacja: testy jednostkowe zapisu i odczytu z kluczem, odczytu bez klucza i z obcym kluczem (`Unavailable`), losowego nonce (dwa zapisy dają różny tekst), uprawnień pliku na Unixie oraz `format!("{:?}")` bez wartości.
- [ ] 5.2 Podłączyć klucz do serializacji ustawień w `store::load_from` i `store::save_to`. Zaszyfrowany tekst nieodszyfrowanej wartości zostaje w pliku bez zmian. Weryfikacja: test z polem `Secret` w ustawieniach (pole testowe `#[cfg(test)]` albo struktura testowa) dla scenariuszy „Podgląd pliku ustawień”, „Plik ustawień na innym komputerze” i „Hasło w pliku ustawień”: plik nie zawiera jawnego hasła, login jest jawny, a reszta ustawień się wczytuje.
- [ ] 5.3 Dodać wpisy Dziennika: INFO przy utworzeniu klucza oraz WARN z nazwą serwisu, gdy wartości nie da się odszyfrować. Weryfikacja: test wpisów dla scenariusza „Nie da się odszyfrować hasła” i test, że żaden wpis nie zawiera jawnej wartości.
- [ ] 5.4 Dodać w `ui.rs` pomocnicze pole sekretu: maskowane pole tekstowe z informacją o zakresie ochrony hasła i ze wskazaniem „wpisz hasło ponownie” dla `Unavailable`. Teksty w obu plikach tłumaczeń. Weryfikacja: test kompletności tłumaczeń oraz test, że widok pola dla `Secret` nie zawiera jawnej wartości w tekście etykiet.

## 6. Szkielet serwisów

- [ ] 6.1 Dodać moduł `services.rs`: `ServiceId` (z wariantem testowym), `ServiceState`, `ServiceError`, `guard` i czystą funkcję `on_result` z wpisami Dziennika (design D1). Weryfikacja: testy jednostkowe dla scenariuszy:
  - serwis wyłączony i wyłączony internet (`guard` odmawia, komunikat o wyłączonym internecie),
  - odrzucone logowanie (stan trwały, ERROR, brak ponawiania do zmiany danych logowania albo przełącznika),
  - działanie w toku (`Busy` blokuje drugie działanie tego samego serwisu),
  - błąd serwera (ERROR z przyczyną, bez okna z komunikatem),
  - udane działanie (dwa wpisy INFO z liczbą QSO).
- [ ] 6.2 Dodać `services::client()`: tylko HTTPS ze sprawdzaniem certyfikatów, limit czasu, `User-Agent` bez danych użytkownika, oraz funkcję czyszczącą adres z parametrów z sekretami do wpisów DEBUG (design D2). Weryfikacja: test, że klient odrzuca adres `http://`, test czyszczenia adresu (parametry `password`, `api`, `key` i podobne zastąpione `***`) oraz test scenariusza „Diagnostyka zapytania” na wpisie zbudowanym przez `on_result`.

## 7. Wysyłka, raport i pobieranie potwierdzeń

- [ ] 7.1 Dodać `Logbook::pending_uploads` i `Logbook::mark_uploaded` (design D8). Weryfikacja: testy scenariuszy „QSO z innym znakiem stacji”, „QSO oznaczone »nie wysyłać«” i wyboru `M` tylko dla Club Log oraz test transakcyjności `mark_uploaded`.
- [ ] 7.2 Dodać traity `Uploader` i `ConfirmationSource`, przebieg „Wyślij oczekujące” z `UploadReport` i przebieg „Pobierz potwierdzenia” przez `qsl::plan`, z tabelą `service_sync` w `0001_init.sql` (bez migracji). Weryfikacja: testy na atrapie serwisu dla scenariuszy „Część QSO odrzucona”, „Nic do wysłania” (brak połączenia), „Drugie pobranie” (zapytanie z datą ostatniego pobrania) i „Nieudane pobranie” (log i data bez zmian).
- [ ] 7.3 Dodać podmenu Log → Serwisy (także w natywnym menu macOS) z poleceniami włączonych serwisów oraz okno raportu wysyłki, z tekstami w obu plikach tłumaczeń. Weryfikacja: test kompletności tłumaczeń, test scenariusza „Brak otwartego logu” i test, że polecenia są niedostępne w stanie `Busy`.
- [ ] 7.4 Dodać wpisy Dziennika z wymagania „Wpisy wysyłki i pobierania w Dzienniku”. Weryfikacja: test scenariusza „Odrzucone QSO w Dzienniku” na atrapie serwisu.

## 8. Sprawdzenie całości

- [ ] 8.1 Uruchomić `cargo test --workspace` i `cargo clippy --workspace`. Weryfikacja: oba kończą się bez błędów i bez nowych ostrzeżeń.
- [ ] 8.2 Uruchomić `openspec validate add-online-services --strict`. Weryfikacja: zmiana jest poprawna.
- [ ] 8.3 Ręcznie w programie: zaimportować plik ADIF z polami `*_SENT`, zmienić w Edycji QSO stan i raport QSO wysłanego do Club Log, wyeksportować log i wyłączyć „Łącz się z internetem”. Weryfikacja: eksport ma oczekiwane litery i daty, Dziennik ma wpisy INFO o `M` i o wyłączniku, a pogoda kosmiczna przestaje się odświeżać.
