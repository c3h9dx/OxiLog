# Design

## Context

Motywacja: proposal.md, „Why”. Stan, który wyznacza rozwiązanie:

- `STATION_FIELDS` w `station_fields.rs` jest jedyną listą pól wspólnych dla `qso_profile` i `qso`. Sterują nią zapis i odczyt bazy, ADIF, formularze, API synchronizacji i porównania w `log-sync`. Testy pilnują zgodności listy z migracjami.
- Znacznik `protected` ma dziś 14 z 22 pól. Oznacza pole tylko do odczytu w QSO z profilem i zarazem klucz dopasowania w Auto.
- Nadpisania są w tych samych kolumnach `qso`, gdzie NULL oznacza „dziedzicz”. W QSO bez profilu te kolumny są jego własnymi danymi.
- Moc w `qso` jest dziś nadpisaniem (`StationValues`), a nie polem `NewQso`.
- `add-log-sync-network` jest w trakcie wdrażania i zmienia `sync_api.rs`, `docs/sync-api.json`, `app.rs`, `state.rs` i `ui.rs`.

## Goals / Non-Goals

**Goals:**

- Każde pole stacji zachowuje się tak samo, bez podziału na chronione i pozostałe.
- Moc przechodzi przez te same ścieżki co inne pola QSO, np. komentarz.

**Non-Goals:**

- Usunięcie wyjątków z importu ADIF do wskazanego profilu. Kolumny nadpisań w `qso` zostają.
- Własne kolumny dla pól usuniętych z obsługi.

## Decisions

### D1. Lista pól stacji ma 16 pozycji bez znacznika `protected`

Z listy znika sześć pól, a `my_sig` i `my_sig_info` działają jak reszta. Znacznik byłby wtedy prawdziwy dla każdego pola, więc usuwamy go razem z `protected()`, `protected_part`, `same_protected` i `remove_protected`; ich miejsca używają całej listy. Odrzucone: zostawienie znacznika „na przyszłość”. Martwy warunek w kilkunastu miejscach utrudnia czytanie.

`FieldType::Real` znika, jeśli po zmianie nie używa go żadne pole listy. Moc ma własny odczyt liczby.

### D2. Moc jako pole QSO

`tx_pwr` zostaje w tabeli `qso` jako `REAL` z `CHECK (tx_pwr >= 0)`, poza blokiem pól stacji. `qso_effective` bierze ją wprost z `qso`, bez `COALESCE`. W modelu trafia do `NewQso`, `Qso` i `QsoEdit`, z walidacją w `validate_qso` i `validate_edit`. Dzięki temu nie dotyczą jej zmiana profilu, przywracanie danych z profilu ani usunięcie profilu.

W `log-sync` moc jest zwykłym polem porównania QSO. Wymagania `log-sync` już to obejmują („różnica w każdym innym polu”).

### D3. Miejsce w interfejsie

Moc zostaje w sekcji danych stacji w New QSO i Edycji QSO, pod polami profilu, jako jedyne pole edytowalne przy profilu. Użytkownik szuka jej tam dziś. Wiersz znaku i raportów nie rośnie o rzadko używane pole.

Układ Contest nie pokazuje tej sekcji. Zapis w tym układzie nie bierze mocy z formularza, żeby niewidoczna wartość z trybu Standard nie trafiła do QSO.

Przycisk ↺ znika. Podpowiedzi przy sekcji i komunikaty o dziedziczeniu opisują nowy podział, a w QSO bez profilu pola stacji są zwykłymi polami.

### D4. Usunięte pola w ADIF

Pola spoza listy trafiają do `adif_extra` już dziś, więc wystarczy usunąć ich odwzorowanie. Znikają też przeliczanie współrzędnych (`parse_location`, `format_location`) i jego zaokrąglenia. Zapis z WSJT-X używa tego samego odwzorowania. `to_qso` przyjmuje `TX_PWR` jak inne pola liczbowe: niepoprawna wartość zostaje polem dodatkowym.

### D5. Zawody

Z definicji ARRL DX znika `from_profile: Some("tx_pwr")`, a z `docs/contest-definitions.md` sześć nazw. Program nie sprawdza dziś nazwy w `from_profile`: nieznana kolumna daje puste pole bez błędu. Własna definicja z usuniętym polem działa więc dalej, tylko bez podpowiedzi. Zachowanie wpisanej grupy między QSO już istnieje i nie wymaga kodu.

### D6. Dziennik

Nie ma nowych rodzajów wpisów. Z ostrzeżenia WSJT-X znika część `applied …`, bo rekord nie może już nadpisać profilu. Ostrzeżenia importu ADIF do wskazanego profilu obejmują też `MY_SIG` i `MY_SIG_INFO`.

### D7. Kolejność

Zmianę wdraża się po ukończeniu `add-log-sync-network`. Obie zmieniają kształt API i te same pliki, a przed wydaniem 1.0 zgodność między wersjami programu nie jest wymagana. `exact-adif-duplicates` zmienia inne wymagania i może wejść przed tą zmianą albo po niej.

## Risks / Trade-offs

- [Istniejący log deweloperski ma stary układ kolumn, a wersja schematu się nie zmienia, więc program może go otworzyć i zgłosić błąd bazy dopiero przy zapisie albo odczycie] → Zgodnie z zasadą projektu logi tworzy się od nowa. Dane można przenieść przez eksport ADIF w starej wersji programu i import w nowej.
- [Przy takim przeniesieniu moc z profilu staje się mocą każdego QSO] → To poprawne: eksport zapisuje wartości efektywne.
- [Moc będzie zwykle pusta, bo trzeba ją wpisać przy każdym QSO] → Decyzja użytkownika. Zapamiętywanie mocy można dodać później bez zmiany bazy.
- [Mniej dokładna pozycja na mapie przy lokatorze 4-znakowym] → Program przyjmuje lokatory 6- i 8-znakowe; README to opisuje.
- [Pliki, które różnią się tylko `MY_SIG`, dadzą w Auto więcej profili niż dziś] → Zamierzone: to inna aktywacja, tak jak przy innej referencji POTA.
