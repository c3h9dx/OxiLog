# Design

## Context

Potwierdzenia LoTW trafiają do logu jedną drogą, zarówno z pobrania (`Logbook::import_downloaded_confirmations`), jak i z pliku (`Logbook::import_confirmations`):

1. `qsl::plan` dopasowuje rekordy ADIF do lekkich wierszy QSO (`MatchRow`: znak, czas, pasmo, emisja, flaga potwierdzenia) i zwraca pary (id QSO, data potwierdzenia) oraz `ImportReport`.
2. `SqliteStore::set_confirmations` zapisuje potwierdzenia w jednej transakcji, a przy pobraniu także datę pobrania.
3. Program pokazuje raport (`state.rs`, `qsl_report_lines`) i dodaje wpis INFO (`services.rs`).

Rekord QSO już potwierdzonego `plan` liczy dziś jako `already` i pomija. Dane korespondenta są w QSO w kolumnach `dxcc`, `cont`, `cqz`, `ituz` (`DxccFields`, po zmianie `remove-qso-country`), `grid`, `state` i `iota`. Kolumny hrabstwa nie ma: `CNTY` z importu ADIF ląduje w `adif_extra`. Lista krajów jest w programie (`CtyList`) i trafia do rdzenia jako parametr (jak w `save_logged_adif`). Rdzeń nie pisze do Dziennika: wpisy robi program na podstawie raportu.

## Goals / Non-Goals

**Goals:**
- Dane korespondenta zapisane w tej samej transakcji co potwierdzenia.
- Raport importu niesie listę zmian DXCC i stref, z której program robi wpisy WARN.
- `cnty` jako zwykła kolumna QSO: model, zapis, odczyt, ADIF, Edycja QSO.

**Non-Goals:**
- Pełne pobranie raportu od `1900-01-01` dla QSO potwierdzonych wcześniej (decyzja użytkownika).
- Dane korespondenta z eQSL, Club Log i callbooków.
- Kolumna `cnty` w tabeli logu i w filtrach.

## Decisions

### D1. Dane rekordu w planie importu

`plan` zwraca dla każdego dopasowanego rekordu LoTW z `QSL_RCVD` Y także dane korespondenta (`LotwDetails`: dxcc, cqz, ituz, grid, state, cnty, iota), również dla QSO już potwierdzonego (dziś pomijanego po `already += 1`). Wartości przechodzą walidację jak w imporcie ADIF:

| Pole | Warunek | Postać zapisu |
|---|---|---|
| `DXCC` | liczba 1–999 | liczba (`097` → 97) |
| `CQZ` | 1–40 | liczba |
| `ITUZ` | 1–90 | liczba |
| `GRIDSQUARE` | `is_maidenhead` po zamianie na wielkie litery | wielkie litery |
| `IOTA` | `refs::is_iota` po `refs::normalize` | znormalizowana |
| `STATE`, `CNTY` | niepuste po obcięciu spacji | bez zmian |

Niepoprawna wartość jest pomijana (nie trafia do `adif_extra`, bo QSO nie jest importowane). Dla eQSL `plan` danych nie zwraca.

Alternatywa: osobne przejście po raporcie po zapisie potwierdzeń. Odrzucona, bo dopasowanie rekordu do QSO musiałoby się powtórzyć i mogłoby dać inny wynik.

### D2. Zasady zapisu w magazynie

`MatchRow` dostaje bieżące wartości tych pól, więc `plan` (czysta funkcja, testy bez bazy) sam wylicza zmiany:

- `dxcc`, `cqz`, `ituz`: nowa wartość, gdy różna od bieżącej;
- `cont`: przy zmianie DXCC kontynent z wiersza kraju o tym numerze na liście krajów, a gdy listy nie ma albo kraju nie ma na liście, NULL. `CtyList::entity(dxcc)` się nie nadaje, bo zwraca `None` także dla krajów na liście bez zwykłego prefiksu (np. `3Y/b`); potrzebne jest szukanie wprost po numerze, jak w `CtyList::name` z `remove-qso-country`;
- `grid`, `state`, `cnty`, `iota`: tylko gdy bieżąca wartość jest NULL.

Wynik to lista `DetailsUpdate { id, fields }` z samymi polami do zmiany. `set_confirmations` zapisuje je w tej samej transakcji jednym `UPDATE` na QSO. Stany wysłania (`lotw_qsl_sent`, `eqsl_qsl_sent`, `clublog_qso_upload_status`) się nie zmieniają: zmiana z importu nie jest Edycją QSO, a Club Log i tak wyznacza DXCC po swojej stronie.

`CtyList` trafia do `import_confirmations` i `import_downloaded_confirmations` jako `Option<&CtyList>`; `Request::ImportConfirmations` i żądanie pobrania przekazują listę jak przy zapisie z WSJT-X.

### D3. Raport i wpisy WARN

`ImportReport` dostaje:
- `details_changed: usize`: liczba QSO z co najmniej jedną zmianą danych korespondenta;
- `overwritten: Vec<Overwrite>` z `call`, czasem QSO, nazwą pola (`DXCC`, `CQZ`, `ITUZ`), starą i nową wartością: tylko nadpisanie niepustej wartości inną.

Program dodaje wiersz raportu „dane korespondenta zmienione w N QSO” (tylko LoTW) i dla każdego `Overwrite` wpis WARN tylko do Dziennika, po angielsku: `LoTW: J61SY 2026-11-10 22:15 UTC: DXCC 96 -> 97`. Wpisy trafiają do Dziennika także przy imporcie z pliku. Dziennik wypisuje wpisy również na konsolę, więc ostrzeżenie widać w obu miejscach.

### D4. Kolumna `cnty`

`cnty TEXT` w `qso` (w `0006_contest.sql`, obok `state`, z którym tworzy parę ADIF) i w widoku `qso_effective` w `0008_adif_extra.sql`, gdzie widok jest zdefiniowany ostatni raz. Model `Qso` dostaje `cnty: Option<String>`; ADIF `CNTY` z kolumny i do kolumny; pole „Hrabstwo” w Edycji QSO obok pola regionu (`EditField::Cnty`).

Kolumny `country` nie ma: usuwa ją `remove-qso-country` (decyzja użytkownika), więc `COUNTRY` z raportu LoTW nie jest odczytywane, a nazwę kraju pokazuje Edycja QSO z numeru DXCC.

## Risks / Trade-offs

- [Korespondent ma źle ustawioną lokalizację TQSL, np. złą strefę CQ] → nadpisanie psuje poprawną wartość. Wpis WARN pokazuje starą i nową wartość, a Edycja QSO pozwala ją przywrócić; przy następnym pobraniu tego QSO nie będzie (pobranie przyrostowe), więc poprawka ręczna zostaje.
- [Import pliku pobranego ze strony LoTW bez `qso_qsldetail`] → rekordy nie mają pól korespondenta i nic się nie zmienia; to poprawne zachowanie.
- [Dużo wpisów WARN przy pierwszym imporcie dużego pliku LoTW] → po jednym na zmienione pole; to świadomy wybór użytkownika (każde nadpisanie widoczne). Raport podaje łączną liczbę.
- [Ponowne pobranie tego samego dnia] → te same wartości, brak zmian i wpisów (D2 porównuje z bieżącą wartością).
