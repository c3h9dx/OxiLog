# Tasks

## 1. Konto Club Log

- [x] 1.1 Dodać `ServiceId::ClubLog`, ustawienia konta (tylko przełącznik i token `Secret`) i sekcję Club Log na karcie Serwisy, ze wskazaniem braku tokenu, uwagą o tokenie testowym i o znakach na koncie Club Log, z tekstami w `pl.ftl` i `en.ftl`. Weryfikacja: test kompletności tłumaczeń, test zapisu i odczytu ustawień (token zaszyfrowany, bez znaku logu) oraz test scenariusza „Brak tokenu”.
- [x] 1.2 Potwierdzić w dokumentacji OpenAPI Club Log (`https://clublog.org/api/docs/index.php`) treść zapytania i odpowiedzi `/api/v1/qso/batch` oraz treść błędów 401, 403 i 429 (design D1) i zapisać próbki odpowiedzi do `crates/app/tests/data/clublog/`. Rozbieżności nanieść na design.md. Weryfikacja: próbki w katalogu danych testowych i design D1 zgodny z dokumentacją.

## 2. Wysyłka

- [x] 2.1 Budować rekord z polami z wymagania „Zawartość wysyłki do Club Log” (design D2). Weryfikacja: test scenariusza „QSO z imieniem” oraz test, że pola dodatkowe nie trafiają do rekordu.
- [x] 2.2 Dodać `interrupted` do `UploadOutcome` i obsłużyć je w `App` oraz w raporcie (design D4). Weryfikacja: test na atrapie serwisu, że przyjęte QSO mają stan „wysłane”, pozostałe są bez zmian, raport podaje niewysłane, a `AuthRejected` blokuje serwis.
- [x] 2.3 Zaimplementować wysyłkę paczkami przez `/api/v1/qso/batch` z odczytem wyników, tokenem testowym i obsługą 401, 403, 422 i 429 (design D1, D3, D5, D6). Weryfikacja: testy na atrapie transportu z próbkami odpowiedzi dla scenariuszy „Poprawione QSO”, „Odrzucone QSO”, „Pierwsza wysyłka dużego logu”, „Wysyłka tokenem testowym”, „Odmowa w połowie wysyłki” i „Limit zapytań” oraz test zbudowanego zapytania: token w nagłówku `Authorization`, a nie w adresie.
- [x] 2.4 Podłączyć `Uploader` Club Log do przebiegu „Wyślij oczekujące”, łącznie z QSO ze stanem `M`, z wyborem QSO bez filtra znaku i ze znakiem stacji QSO w polu `call` (design D8). Weryfikacja: test na atrapie transportu, że QSO `M` jest wysyłane i po przyjęciu ma stan „wysłane”, a QSO `N` („nie wysyłać”) nie jest wysyłane; testy scenariuszy „QSO dwóch znaków” i „Znak spoza konta”; test `oxilog-core`, że wybór bez znaku zwraca QSO wszystkich znaków i liczy QSO bez znaku stacji.

## 3. Dziennik

- [x] 3.1 Dodać wpisy z wymagania „Wpisy Club Log w Dzienniku”, po angielsku. Weryfikacja: test scenariusza „Paczki w Dzienniku”, test wpisu WARN przy limicie zapytań i test, że żaden wpis nie zawiera tokenu.

## 5. Zmiana znaku stacji w Profilu QSO

- [x] 5.1 Oznaczać `M` w `update_profile` w tej samej transakcji, gdy zmienia się znak stacji, i zwracać liczbę oznaczonych QSO z `Logbook::edit_profile` (design D7). Weryfikacja: testy `oxilog-core` dla scenariuszy „Nowy znak w profilu” i „Zmiana lokatora w profilu” (stany QSO w bazie).
- [x] 5.2 Dodać wpis INFO z wymagania „Zmiana znaku stacji w Profilu QSO”. Weryfikacja: test aplikacji, że po edycji profilu ze zmianą znaku Dziennik ma wpis z liczbą QSO i nazwą profilu, a po zmianie samego lokatora nie ma wpisu.
- [x] 5.3 Opisać w `docs/club-log.md` QSO oczekujące, stany wysłania, oznaczanie `M` (także po zmianie znaku w profilu) i wysyłane dane. Weryfikacja: dokument zgodny ze spec `club-log` i z listą pól w `clublog.rs`.

## 6. Zapytanie w Dzienniku

- [x] 6.1 Dodawać wpis DEBUG z całym zapytaniem każdej paczki: metoda, adres, nagłówki (`Authorization: Bearer <hidden>`, `Content-Type`, `User-Agent`) i treść JSON taka, jak wysłana. Weryfikacja: test, że wpis zawiera dokładnie treść wysłaną przez transport i nie zawiera tokenu.

## 4. Sprawdzenie całości

- [x] 4.1 Uruchomić `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate add-clublog-upload --strict`. Weryfikacja: wszystko przechodzi.
- [x] 4.2 Ręcznie, na prawdziwym koncie Club Log z własnym tokenem i nowym logu: wysłać kilka QSO (także z drugiego znaku na koncie i ze znaku spoza konta), poprawić raport w jednym i wysłać ponownie, a potem wysłać log z ponad 100 QSO. Weryfikacja: operator potwierdza wyniki w raporcie, w Dzienniku i na stronie Club Log.
