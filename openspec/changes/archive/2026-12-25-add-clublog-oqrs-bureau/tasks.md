# Tasks

## 1. Rozpoznanie i dopasowanie próśb (oxilog-core)

- [x] 1.1 Dodać próbki pliku Club Log w `crates/core/tests/fixtures/` w układzie z designu, ze zmyślonymi znakami i adresami, oraz odczyt znaku stacji z nagłówka (design D1). Weryfikacja: testy znaku ze `/`, scenariuszy „Zwykły eksport logu” i „Brak znaku stacji”.
- [x] 1.2 Wydzielić z `qsl::plan` wspólny wybór najlepszego QSO, bez zmiany importu potwierdzeń (design D3). Weryfikacja: istniejące testy `qsl` przechodzą bez zmian.
- [x] 1.3 Dodać plan importu próśb: wybór rekordów (design D2), QSO tylko znaku stacji z pliku, zmiany karty i liczniki (design D4). Weryfikacja: testy scenariuszy „Dwa znaki stacji”, „Inny zapis emisji”, „Plik z prośbami direct”, „Prośba bez QSO” i „Powtórzona prośba” oraz test każdego wiersza tabeli D4.

## 2. Zapis w logu (oxilog-core)

- [x] 2.1 Dodać w `Store` wiersze próśb z efektywnym znakiem stacji oraz zapis stanu i drogi w jednej transakcji z warunkiem na bieżący stan, dla SQLite i PostgreSQL (design D4). Weryfikacja: test zapisu na obu bazach (PostgreSQL tak jak w istniejących testach) i test, że karta oznaczona w międzyczasie jako wysłana się nie zmienia.
- [x] 2.2 Dodać import próśb w `Logbook` i żądanie w `Service`. Weryfikacja: testy scenariuszy „Pole QSL_RCVD z pliku”, „Wcześniej oznaczona prośba”, „Karta direct”, „Ponowny import po wydruku” i „Stan Club Log”.

## 3. Polecenie, raport i Dziennik (crates/app)

- [x] 3.1 Dodać polecenie pod „Drukuj karty…” w menu w oknie i w menu macOS, z wyborem pliku i tekstami w `pl.ftl` i `en.ftl` (design D5). Weryfikacja: testy scenariuszy „Układ menu QSL”, „Menu QSL bez logu” i „Wyłączony Club Log”, test niedostępności offline i test kompletności tłumaczeń.
- [x] 3.2 Dodać raport, problematyczne wpisy oraz odświeżenie listy QSO i otwartego okna druku (design D6). Weryfikacja: testy scenariuszy „Prośba trafia do druku” i „Prośba bez QSO” oraz test karty pojawiającej się w oknie druku otwartym przed importem.
- [x] 3.3 Dodać wpisy z wymagania „Wpisy importu próśb w Dzienniku”. Weryfikacja: testy scenariuszy „Udany import” i „Odrzucony plik”.
- [x] 3.4 Opisać w `docs/qsl.md` pobranie pliku ze strony Club Log, import, znaczenie `QSL_RCVD` Y w pliku i ostrzeżenie, żeby nie wczytywać go jako potwierdzeń ani zwykłym importem ADIF. Weryfikacja: dokument zgodny ze spec `qsl-requests`.

## 4. Sprawdzenie całości

- [x] 4.1 Uruchomić `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate add-clublog-oqrs-bureau --strict`. Weryfikacja: wszystko przechodzi.
- [x] 4.2 Ręcznie, na kopii prawdziwego logu: zaimportować pliki dla obu znaków stacji, sprawdzić karty w oknie druku i zaimportować te same pliki ponownie. Weryfikacja: operator potwierdza stany kart, raport i wpisy w Dzienniku (`--debug`).
