# Propozycja

## Dlaczego

QSO z `LoggedADIF` zapisuje teraz każde pole stacji z rekordu WSJT-X (`STATION_CALLSIGN`, `MY_GRIDSQUARE`…) jako nadpisanie w QSO, także gdy ma tę samą wartość co aktywny Profil QSO. Takie QSO wygląda w Logu i w Edycji QSO na ręcznie zmienione, a późniejsza poprawka profilu go nie obejmuje. Nadpisanie powinno powstać tylko wtedy, gdy dane z WSJT-X różnią się od profilu.

## Co się zmienia

- Przy zapisie z `LoggedADIF` z powiązanym Profilem QSO pole stacji o wartości równej wartości profilu zostaje w QSO puste (`NULL`) i jest dziedziczone z profilu.
- Pole z inną wartością niż w profilu, albo pole, którego profil nie ma, zostaje zapisane w QSO jako nadpisanie.
- Bez profilu (`profile_id = NULL`) wszystkie pola stacji z rekordu nadal są zapisywane w QSO, bo nie ma skąd ich dziedziczyć.
- Gdy QSO z WSJT-X z powiązanym profilem musi nadpisać pola profilu, HLog dodaje wpis WARN do dziennika programu (zmiana `add-app-log`, konsola i okno Dziennik): znak, czas QSO, profil i każde nadpisane pole z wartością z WSJT-X i z profilu.

## Możliwości

### Nowe możliwości

Brak.

### Zmieniane możliwości

- `qso-logging` — wymaganie „Zapis QSO z LoggedADIF”: nadpisania tylko dla danych stacji różnych od profilu.

## Wpływ

- `crates/core`: `Logbook::save_logged_adif` porównuje pola stacji z rekordu z wartościami profilu przed zapisem.
- `crates/app`: wpis WARN w dzienniku po zapisie QSO z nadpisaniami.
- Zależność: wymaga wcześniejszego wdrożenia zmiany `add-app-log`.
- Import pliku ADIF (`import_adif`) się nie zmienia.
- Już zapisane QSO z WSJT-X zachowują swoje nadpisania.
- README: opis zapisu QSO w sekcji WSJT-X.
