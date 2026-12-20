# Tasks

## 1. Konto Club Log

- [ ] 1.1 Dodać `ServiceId::ClubLog`, ustawienia konta (e-mail, hasło `Secret`, znak logu, klucz API `Secret`) i sekcję Club Log na karcie Serwisy, ze wskazaniem brakujących pól i zaleceniem hasła aplikacji, z tekstami w `pl.ftl` i `en.ftl`. Weryfikacja: test kompletności tłumaczeń, test zapisu i odczytu ustawień (hasło i klucz zaszyfrowane, e-mail i znak jawne) oraz test scenariusza „Brak klucza API”.
- [ ] 1.2 Przed implementacją protokołu potwierdzić w aktualnej dokumentacji serwisu adresy, parametry i treści odpowiedzi podane w design (spisane z pamięci podczas planowania) i zapisać próbki odpowiedzi do katalogu danych testowych. Rozbieżności nanieść na design.md. Dotyczy `realtime.php`, `putlogs.php`, kodów HTTP i treści „OK”, „Dupe”, „Updated QSO” oraz zaleceń Club Log co do liczby zapytań (design D1). Weryfikacja: próbki w `crates/app/tests/data/clublog/` i design D1 (łącznie z progiem 50 QSO) zgodny z dokumentacją Club Log.

## 2. Wysyłka

- [ ] 2.1 Budować rekord z polami z wymagania „Zawartość wysyłki do Club Log” (design D2). Weryfikacja: test scenariusza „QSO z imieniem” oraz test, że pola dodatkowe nie trafiają do rekordu.
- [ ] 2.2 Zaimplementować wysyłkę pojedynczą przez `realtime.php` z zapisem wyniku po każdym QSO i przerwaniem po 403 (design D1). Weryfikacja: testy na lokalnym serwerze testowym dla scenariuszy „Poprawione QSO”, „Odrzucone QSO” i „Odmowa w połowie wysyłki” oraz test, że hasło i klucz są w treści formularza, a nie w adresie.
- [ ] 2.3 Zaimplementować wysyłkę pliku przez `putlogs.php` (`multipart/form-data`, `clear=0`) powyżej 50 QSO. Weryfikacja: testy na lokalnym serwerze testowym dla scenariusza „Pierwsza wysyłka dużego logu”, błędu innego niż 403 (stany bez zmian) i progu: 50 QSO idzie pojedynczo, 51 plikiem.
- [ ] 2.4 Podłączyć `Uploader` Club Log do przebiegu „Wyślij oczekujące”, łącznie z QSO ze stanem `M`. Weryfikacja: test na atrapie serwera, że QSO `M` jest wysyłane i po przyjęciu ma stan „wysłane”, a QSO `N` („nie wysyłać”) nie jest wysyłane.

## 3. Dziennik

- [ ] 3.1 Dodać wpisy z wymagania „Wpisy Club Log w Dzienniku”. Weryfikacja: testy wpisu DEBUG o sposobie wysyłki i scenariusza „Wysyłka pliku w Dzienniku” oraz test, że żaden wpis nie zawiera hasła ani klucza API.

## 4. Sprawdzenie całości

- [ ] 4.1 Uruchomić `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate add-clublog-upload --strict`. Weryfikacja: wszystko przechodzi.
- [ ] 4.2 Ręcznie, na prawdziwym koncie Club Log z własnym kluczem API i nowym logu: wysłać kilka QSO, poprawić raport w jednym i wysłać ponownie, a potem wysłać log z ponad 50 QSO. Weryfikacja: operator potwierdza wyniki w raporcie, w Dzienniku i na stronie Club Log.
