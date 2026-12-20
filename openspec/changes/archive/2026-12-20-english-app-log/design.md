# Design

## Context

- Wpisy Dziennika powstają w `applog::add` i funkcjach `applog::{debug, info, warn, error}`. Serwisy i callbooki składają wpisy przez `services::LogEntry` i `services::log`.
- Prawie wszystkie wpisy biorą dziś tekst z `tr!`, czyli z `pl.ftl` albo `en.ftl` według języka interfejsu.
- Część wpisów to te same komunikaty, które widać na pasku stanu albo w oknie:
  - `Core::info` i `Core::error`,
  - odmowa działania serwisu i wynik działania serwisu (`services::on_result`),
  - brak logowania do clustera i odrzucenie CW przez radio.
- Kilka wpisów DEBUG ma polskie teksty wpisane w kod: adresy Big CTY w `cty.rs`, odczyt radia w `rig.rs`.
- Wpisy DEBUG callbooka są już angielskimi tekstami w kodzie (add-callbook-lookup 4.4).

## Goals / Non-Goals

**Goals:**
- Wpis tylko do Dziennika ma tę samą angielską treść przy każdym języku interfejsu.
- Komunikat widoczny także na pasku stanu albo w oknie zostaje w Dzienniku w języku interfejsu, tak jak go widzi operator.

**Non-Goals:**
- Tłumaczenie interfejsu okna Dziennik (tytuł, filtr, przyciski zostają przetłumaczone).
- Zmiana poziomów, źródeł i zakresu wpisów.
- Komunikaty `oxilog-core` (błędy rdzenia już są po angielsku w `Display`, a na pasek stanu idą przez `i18n::core_error`).

## Decisions

### D1. Podział wpisów

Wpis jest „tylko do Dziennika”, gdy jego tekst nie trafia w tej samej chwili na pasek stanu ani do okna. Takie wpisy dostają stały angielski tekst w kodzie (`format!`). Wpisy ze wspólnym komunikatem dalej biorą tekst z `tr!` i przekazują go do Dziennika bez zmian.

Wspólne komunikaty, które zostają przetłumaczone:
- `Core::info` i `Core::error` (pasek stanu),
- `service_start` (odmowa działania serwisu na pasku stanu),
- `services::on_result` (tekst `Done.status` i wpisu jest ten sam),
- `cw-radio-unsupported` (`cw_error` w oknie) i `cluster-no-login` (`cluster_error` w oknie).

Wszystkie pozostałe wpisy przechodzą na angielski, m.in.:
- `log-*` i `online-*`,
- `service-enabled` i `service-disabled-log`,
- `service-upload-start`, `service-download-start`, `service-lookup-start` i `service-upload-rejected`,
- `secret-key-created` i `secret-unavailable`,
- `msg-clublog-modified`,
- ostrzeżenie o polach stacji z WSJT-X,
- wpisy INFO, WARN i ERROR callbooka.

### D2. Treść angielska

Treść wpisu to dzisiejszy tekst z `en.ftl` dla danego klucza, przeniesiony do kodu bez zmian w brzmieniu. Gdzie `en.ftl` ma formy liczebników, wpis używa formy neutralnej, np. `uploading 3 QSO(s)`. Operator z angielskim interfejsem widzi więc te same treści co dziś.

Klucze, których po zmianie nie używa już żaden kod, znikają z obu plików tłumaczeń. Pilnuje tego istniejący test `brak_nieuzywanych_kluczy`.

### D3. Argumenty wpisów

Argumenty, które dziś same są tłumaczone, dostają angielskie odpowiedniki:
- **Nazwa zbioru danych** (`online::Dataset::name`, np. „pogoda kosmiczna”): `Dataset` dostaje pole `log_name: &'static str` (`CTY`, `Big CTY`, `space weather (K, SFI)`). Interfejs dalej używa `name`.
- **Szczegóły zbioru** (`describe`, np. liczba krajów): drugi opis `log_describe` po angielsku, w treści jak dzisiejsze `online-*-details` z `en.ftl`.
- **Przyczyna błędu serwisu**: `ServiceError` dostaje `impl Display` po angielsku (np. `timeout`, `server error 503`, `network error: …`). Wpisy tylko do Dziennika używają `Display`, a pasek stanu dalej `reason()`.
- **Pola stacji w ostrzeżeniu WSJT-X**: nazwy kolumn (`my_grid`, `tx_pwr`) zamiast etykiet z tłumaczeń, a brak wartości to `none`.
- **Tryb pracy**: `Standard` i `Contest` jak dziś.
- **Czas następnej próby pobrania**: format UTC bez zmian.

Teksty z serwera albo biblioteki (`reqwest`, `io::Error`) zostają bez zmian.

### D4. Ochrona przed powrotem tłumaczeń

Test w `applog.rs` czyta źródła programu (do pierwszego `#[cfg(test)]`, jak test kluczy tłumaczeń). Zgłasza wywołania `applog::{debug, info, warn, error, add}`, których argument tekstu zaczyna się od `tr!(`. Wspólne komunikaty przekazują zmienną (`text.clone()`), więc test ich nie zgłasza.

Testy treści wpisów ustawiają język polski i sprawdzają tekst angielski. Pokazują tym samym, że wpis nie zależy od języka interfejsu.

## Risks / Trade-offs

- [Wpis i pasek stanu mogą opisywać to samo zdarzenie różnymi słowami, np. odmowa serwisu po polsku na pasku i angielski wpis callbooka] → Wspólne komunikaty zostają jednym tekstem (D1). Różnica dotyczy tylko zdarzeń opisanych osobno.
- [Angielski tekst w kodzie może się rozjechać z `en.ftl`, gdy ktoś zmieni jedno z nich] → Klucze tylko do Dziennika znikają z `en.ftl`, więc nie ma czego rozjechać.
- [Wiele testów sprawdza dziś polskie treści wpisów] → Zadania obejmują przegląd testów w każdym module.
- [Test D4 nie wyłapie tekstu z `tr!` przypisanego najpierw do zmiennej] → Przegląd wywołań w zadaniach. Wpis ze zmienną `text` jest dopuszczony tylko przy wspólnym komunikacie z D1.

## Migration Plan

Nie dotyczy: zmieniają się tylko teksty wpisów w pamięci programu, bez danych na dysku.

## Open Questions

Brak.
