# Tasks

## 1. Zmiany na żywo w rdzeniu

- [x] 1.1 Dodać triggery powiadomień do schematu PostgreSQL i parametry `oxilog.client` oraz `oxilog.bulk` (design D1); opisać je w `docs/schema.md`. Weryfikacja: testy treści powiadomienia dla dodania, zmiany i usunięcia, zmiany ponad 50 rekordów i importu, który daje jedno powiadomienie.
- [x] 1.2 Dodać nasłuch i zdarzenia usługi obok odpowiedzi na polecenia (design D2). Weryfikacja: testy na dwóch usługach dla scenariuszy „Nowe QSO drugiej stacji”, „Usunięte QSO” i „Zmiana z innego programu”, test zmiany zapisanej w trakcie wczytywania logu i test wczytania od nowa po zerwaniu nasłuchu.

## 2. Zmiany na żywo w aplikacji

- [x] 2.1 Odświeżać okna i zestawienia ze zdarzeń, najwyżej raz na sekundę, z zachowaniem wpisu, edycji, zaznaczenia i przewinięcia. Weryfikacja: testy scenariuszy „Duplikat z drugiej stacji”, „Wpis w trakcie cudzego zapisu”, „Edytowane QSO usunięte” i „Import na drugiej stacji”.
- [x] 2.2 Obsłużyć usunięcie aktywnego profilu przez inną stację, z tekstami pl/en. Weryfikacja: test scenariusza „Usunięty profil” i test kompletności tłumaczeń.
- [x] 2.3 Dodać wpisy DEBUG o cudzych zmianach. Weryfikacja: test scenariusza „QSO drugiej stacji” z wymagania „Cudze zmiany w Dzienniku”.

## 3. Lokalna kopia i bufor

- [x] 3.1 Dodać plik kopii z tabelami `pending_qso` i `pending_upload`, zapis migawki i odświeżanie z zachowaniem bufora (design D3, D4). Weryfikacja: testy zgodności kopii z serwerem, przerwanego odświeżenia i odświeżenia przy niepustym buforze.
- [x] 3.2 Aktualizować kopię po własnym zapisie i z powiadomień oraz odrzucać ją w `open_sqlite`. Weryfikacja: testy scenariuszy „QSO innej stacji w kopii” i „Otwarcie pliku kopii”.
- [x] 3.3 Dodać tryby i kierowanie wywołań do serwera albo kopii oraz `Error::Offline` (design D5). Weryfikacja: testy „Utrata sieci”, „Duplikat z bufora” i „Eksport offline” oraz test, że każdy zablokowany zapis offline zwraca `Error::Offline` i niczego nie zmienia.
- [x] 3.4 Kierować nowe QSO, także z WSJT-X, do bufora (design D6) i usunąć ponowienie z `Error::SaveUnknown`. Weryfikacja: testy scenariuszy „Zapis offline”, „Zamknięcie programu”, „Brak odpowiedzi serwera” i „Odrzucone dane” oraz test powtórzonego komunikatu WSJT-X offline.
- [x] 3.5 Dodać poprawianie i usuwanie QSO z bufora. Weryfikacja: testy scenariuszy „Poprawiony znak”, „Usunięte przed wysłaniem” i „Niepewny wynik”.

## 4. Powrót połączenia

- [x] 4.1 Sprawdzać połączenie w tle i wysyłać bufor (design D5, D7). Weryfikacja: testy z pośrednictwem TCP dla scenariuszy „Wysłanie bufora”, „Zgubiona odpowiedź”, „Przerwana wysyłka” i „Inny log pod tym samym adresem” oraz test QSO zapisanego w trakcie wysyłki.
- [x] 4.2 Obsłużyć odrzucone QSO, brakujące profile i operatorów. Weryfikacja: testy scenariuszy „Jedno odrzucone”, „Profil usunięty na serwerze”, „Profil zmieniony na serwerze” i „Ten sam numer na dwóch stacjach”.
- [x] 4.3 Zapamiętywać stan „wysłane” serwisów bez połączenia. Weryfikacja: test scenariusza „Zerwanie po wysyłce do LoTW”.
- [x] 4.4 Otwierać log z kopii, z `log_id` w zapamiętanym połączeniu (design D9). Weryfikacja: testy scenariuszy „Wyjazd z laptopem” i „Nowy komputer” oraz test, że złe hasło nie otwiera kopii.

## 5. Tryb offline w aplikacji

- [x] 5.1 Pokazać tryb, liczbę czekających i odrzuconych QSO na pasku stanu oraz ponowne połączenie po kliknięciu, z tekstami pl/en. Weryfikacja: testy treści paska w trybach online, offline i z odrzuconym QSO.
- [x] 5.2 Oznaczyć QSO z bufora w oknie Log i pokazać przyczynę odrzucenia w edycji. Weryfikacja: testy scenariusza „Oznaczenie” i widoku odrzuconego QSO.
- [x] 5.3 Zablokować niedostępne polecenia, edycję QSO z serwera i pola profili. Weryfikacja: testy scenariuszy „QSO z serwera”, „Zmiana profilu” i „Utrata sieci w trakcie edycji” oraz test listy nieaktywnych poleceń.
- [x] 5.4 Dodać wpisy Dziennika o trybie offline i wysyłce bufora. Weryfikacja: testy scenariuszy „Przerwa w pracy” i „Częściowo odrzucony bufor”.
- [x] 5.5 Opisać w `docs/postgresql.md` i `README.md` pracę kilku stacji, tryb offline, miejsce kopii i ograniczenia. Weryfikacja: opis zgodny ze spec `log-live-updates` i `log-offline`.

## 6. Sprawdzenie całości

- [x] 6.1 Uruchomić `cargo test --workspace` bez zmiennej i z `OXILOG_TEST_POSTGRES`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate add-postgres-sync --strict`. Weryfikacja: wszystko przechodzi.
- [ ] 6.2 Ręcznie, na dwóch komputerach z jednym logiem: zapisać QSO na obu, odłączyć jeden od sieci, zapisać, poprawić i usunąć QSO, uruchomić program ponownie offline i przywrócić sieć. Weryfikacja: operator potwierdza, że oba komputery pokazują te same QSO bez duplikatów.
