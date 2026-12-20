# Proposal

## Why

Przy wpisywaniu QSO operator przepisuje ręcznie imię, QTH i lokator korespondenta albo ich nie wpisuje. Callbooki QRZ.com i HamQTH mają te dane dla większości znaków. OxiLog może je pobrać sam i uzupełnić puste pola, zanim operator zapisze łączność.

## What Changes

- QSO dostaje pola imienia (`NAME`) i QTH (`QTH`) korespondenta, z własnymi kolumnami w `qso`. Pola są w układzie Standard okna New QSO, w Edycji QSO i jako kolumny w oknach Log i Last QSO.
- Po wyjściu z pola znaku w układzie Standard program sprawdza znak w callbooku: najpierw w QRZ.com, a gdy ten serwis jest wyłączony albo nie zna znaku, w HamQTH. Wynik uzupełnia tylko puste pola: imię, QTH i lokator. Nie nadpisuje niczego, co wpisał operator.
- Wyniki są trzymane w pamięci podręcznej sesji, także odpowiedź „nie znaleziono”.
- Wynik, który przyjdzie dla znaku innego niż bieżący w polu, jest pomijany.
- W układzie Contest program nie sprawdza znaków w callbooku.
- Nowa karta „Serwisy” w Ustawieniach, z sekcjami QRZ.com i HamQTH: przełącznik, login i hasło (maskowane, zaszyfrowane według `add-online-services`). Kolejne serwisy (eQSL, Club Log, LoTW) dodają tu własne sekcje.
- Import i eksport ADIF przyjmują `NAME` i `QTH` jako pola QSO. Do tej pory trafiały one do pól dodatkowych.
- Poza zakresem:
  - sprawdzanie znaku w callbooku dla QSO z WSJT-X i przy imporcie,
  - inne pola z callbooka (adres, e-mail, strefy),
  - zdjęcia i biografia,
  - wysyłanie QSO do logbooka QRZ.com.

## Capabilities

### New Capabilities
- `callbook`: sprawdzanie znaku korespondenta w QRZ.com i HamQTH, kolejność źródeł, uzupełnianie pustych pól New QSO, pamięć podręczna, obsługa błędów i wpisy w Dzienniku.

### Modified Capabilities
- `qso-logging`: pola imienia i QTH korespondenta w QSO i w Edycji QSO.
- `qso-entry`: pola imienia i QTH w układzie Standard i ich czyszczenie po zapisie.
- `adif-exchange`: `NAME` i `QTH` jako pola QSO; przykład pól dodatkowych w raporcie importu zmieniony na `COMMENT` i `QSL_VIA`.
- `log-view`: kolumny imienia i QTH korespondenta w oknach Log i Last QSO.
- `app-settings`: karta „Serwisy”.

## Impact

- Zależność: wymaga `add-online-services`, czyli szkieletu serwisów, sekretów i wyłącznika „Łącz się z internetem”. Ta zmiana jest pierwszą z serwisem i dodaje kartę „Serwisy”. Zmiany `add-eqsl-sync`, `add-clublog-upload` i `add-lotw-sync` dodają na niej swoje sekcje.
- `crates/core`:
  - kolumny `name` i `qth` w `qso` dopisane do istniejącego schematu (`0001_init.sql`, widok w `0008_adif_extra.sql`),
  - `model.rs`, `store.rs`,
  - `adif/map.rs`.
- `crates/app`:
  - nowy moduł `callbook.rs` (klienci QRZ.com XML i HamQTH XML, sesja, pamięć podręczna),
  - `services.rs` (nowe `ServiceId`),
  - `ui.rs` (pola New QSO i Edycji QSO, karta „Serwisy”), `settings.rs`, `locales/*.ftl`.
- Nowa zależność: parser XML (np. `quick-xml`).
- Serwisy zewnętrzne:
  - QRZ.com XML: pełne dane tylko z subskrypcją XML, bez niej sama nazwa.
  - HamQTH XML: darmowe konto.
