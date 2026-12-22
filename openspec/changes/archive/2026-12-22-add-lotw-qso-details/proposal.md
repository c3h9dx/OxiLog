# Proposal

## Why

Raport potwierdzeń LoTW z `qso_qsldetail=yes` podaje dane korespondenta z jego certyfikatu i lokalizacji TQSL: DXCC, strefy CQ i ITU, lokator, stan, hrabstwo i IOTA. DXCC certyfikatu sprawdza ARRL, więc jest pewniejsze niż wyliczenie ze znaku według listy CTY (znaki specjalne, `/P`, wyprawy). OxiLog pobiera dziś te dane i je pomija, a mógłby nimi poprawiać i uzupełniać QSO, np. do DXCC, WAZ, WAS i dyplomów hrabstw USA.

## What Changes

- Import potwierdzeń LoTW (pobranie z serwisu i import z pliku) zapisuje w potwierdzonym QSO dane korespondenta z rekordu:
  - `DXCC`, `CQZ` i `ITUZ` nadpisują wartości QSO zawsze; gdy nadpisanie zmienia wartość, Dziennik dostaje wpis WARN;
  - kontynent idzie za zmienionym DXCC (z listy krajów, a dla kraju spoza listy jest pusty); `COUNTRY` raportu program pomija;
  - `GRIDSQUARE`, `STATE`, `CNTY` i `IOTA` trafiają do QSO tylko wtedy, gdy pole w QSO jest puste.
- Raport importu potwierdzeń podaje liczbę QSO z uzupełnionymi albo zmienionymi danymi.
- Nowa kolumna `cnty` w tabeli `qso` (hrabstwo korespondenta, ADIF `CNTY`): import i eksport ADIF z kolumny, edycja w Edycji QSO.
- `docs/lotw.md` opisuje, które pola raportu OxiLog zapisuje i na jakich zasadach.

Poza zakresem: jednorazowe pełne pobranie raportu dla QSO potwierdzonych wcześniej (decyzja użytkownika). Dane dostają QSO, których potwierdzenia przyjdą w pobraniach od wdrożenia albo w zaimportowanym pliku.

## Capabilities

### New Capabilities

Brak.

### Modified Capabilities

- `qsl-confirmations`: import potwierdzeń LoTW zapisuje dane korespondenta (nowe wymaganie i wpis WARN), a wymaganie „Raport z importu” przestaje zakazywać zmiany innych pól i podaje liczbę QSO z nowymi danymi.
- `adif-exchange`: pole `CNTY` w imporcie i eksporcie ADIF.
- `qso-logging`: hrabstwo korespondenta w QSO i w Edycji QSO.

## Impact

- **Baza:** kolumna `cnty` w `qso` i w widoku `qso_effective`, w istniejących plikach `crates/core/migrations/sqlite/` (bez migracji).
- **Rdzeń:** `crates/core/src/qsl.rs` (dane rekordu w planie importu, raport), `crates/core/src/logbook.rs` i `store.rs` (zapis w tej samej transakcji co potwierdzenie), `model.rs` (pole `cnty`), `adif/map.rs` (`CNTY`).
- **Program:** wpisy WARN w Dzienniku przy imporcie (`crates/app/src/services.rs`, `state.rs`), pole hrabstwa w Edycji QSO (`ui.rs`, `app.rs`), tłumaczenia w `pl.ftl` i `en.ftl`.
- **Dokumentacja:** `docs/lotw.md`.
- Zależy od `add-lotw-sync` (pobieranie raportu z `qso_qsldetail=yes`) i `remove-qso-country` (QSO bez nazwy kraju); obie wdrożyć wcześniej.
