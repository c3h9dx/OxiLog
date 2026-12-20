# Tasks

## 1. Wspólne narzędzia

- [x] 1.1 Dodać angielski `impl Display` dla `ServiceError` (design D3), a w `online::Dataset` pola `log_name` i `log_describe`. Weryfikacja: test `Display` dla każdego wariantu `ServiceError` bez danych logowania w tekście oraz test angielskich szczegółów CTY, Big CTY i pogody kosmicznej przy języku polskim.
- [x] 1.2 Dodać w `applog.rs` test z design D4: brak wywołań `applog::{debug, info, warn, error, add}` z argumentem zaczynającym się od `tr!(` w źródłach programu. Weryfikacja: test przechodzi dopiero po zadaniach z grup 2 i 3; przed nimi zgłasza wszystkie dzisiejsze wywołania.

## 2. Wpisy tylko do Dziennika po angielsku

- [x] 2.1 `app.rs`, `contest_app.rs`, `icon.rs`: start, zamknięcie, nieznany argument, karta graficzna, ikona, wyłącznik internetu, radio, cluster, WSJT-X, tryb pracy, źródło DXCC, włączenie i wyłączenie serwisu. Weryfikacja: testy tych wpisów (m.in. `komunikaty_paska_stanu_w_dzienniku`, `karta_graficzna_w_dzienniku`, `wpisy_polaczen_clustera_radia_i_wsjtx`, `wpisy_startu_profilu_operatora_i_zawodow`, `nieudane_przywrocenie_zawodow_w_dzienniku`, `zrodlo_dxcc_wedlug_trybu`) przy języku polskim sprawdzają teksty angielskie, a scenariusz „Start programu przy polskim interfejsie” ma test.
- [x] 2.2 `state.rs`: profil, operator, QSO zmienione po wysłaniu do Club Log, ostrzeżenie o polach stacji z WSJT-X (`wsjtx.rs`, nazwy kolumn zamiast etykiet). Weryfikacja: testy tych wpisów sprawdzają teksty angielskie przy języku polskim.
- [x] 2.3 `online.rs`, `cty.rs`, `rig.rs`: próby pobrania, aktualizacje, kopie lokalne, wpisy DEBUG adresów Big CTY i odczytu radia. Weryfikacja: testy wpisów `online.rs` sprawdzają teksty angielskie przy języku polskim, a scenariusz „Utrata połączenia z clusterem” ma test.
- [x] 2.4 `services.rs`, `callbook.rs`, `secret.rs`, `store.rs`: start działania serwisu, odrzucone QSO z raportu wysyłki, logowanie, komunikat i błędy callbooka (z przyczyną z `Display`), klucz szyfrowania i hasło, którego nie da się odszyfrować. Wpisy z `on_result` i `service_start` zostają przetłumaczone (design D1). Weryfikacja: testy `wpisy_dziennika`, `nieudane_sprawdzenie_w_dzienniku` i testy wpisów serwisów sprawdzają teksty angielskie przy języku polskim, a scenariusz „Przekroczony czas callbooka” ma test.

## 3. Wspólne komunikaty i tłumaczenia

- [x] 3.1 Sprawdzić, że wspólne komunikaty z design D1 trafiają do Dziennika w języku interfejsu. Weryfikacja: test scenariusza „Błąd zapisu QSO” przy języku polskim (pasek stanu i wpis ERROR z tą samą polską treścią).
- [x] 3.2 Usunąć z `pl.ftl` i `en.ftl` klucze używane już tylko przez wpisy Dziennika. Weryfikacja: testy `brak_nieuzywanych_kluczy` i kompletności tłumaczeń przechodzą.
- [x] 3.3 Zaktualizować w `add-callbook-lookup` spec `callbook` i design, jeśli podają treść wpisów inną niż angielska. Weryfikacja: `openspec validate add-callbook-lookup --strict` przechodzi.

## 4. Sprawdzenie całości

- [x] 4.1 Uruchomić `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate english-app-log --strict`. Weryfikacja: wszystko przechodzi.
- [x] 4.2 Ręcznie: uruchomić program z polskim interfejsem i `--debug`, otworzyć log, połączyć cluster i radio, sprawdzić znak w HamQTH i otworzyć okno Dziennik. Weryfikacja: operator potwierdza, że wpisy tylko do Dziennika są po angielsku, a komunikaty z paska stanu po polsku.
