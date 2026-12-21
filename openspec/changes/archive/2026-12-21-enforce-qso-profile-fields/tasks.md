# Zadania

## 1. Dane chronione przy powiązanym profilu

- [x] 1.1 Oznaczyć pola w katalogu rdzenia. Testem sprawdzić dokładnie 13 nazw ADIF oraz przypadki kontrolne TX_PWR i GRIDSQUARE korespondenta.
- [x] 1.2 Zastosować regułę przy ręcznym tworzeniu i edycji QSO oraz w formularzach Standard i Contest. Przetestować dziedziczenie po zmianie profilu, brak możliwości ręcznego nadpisania i cofnięcia wyjątku w pojedynczym QSO, zachowanie importowanego wyjątku po edycji raportu, edycję mocy oraz QSO bez profilu.

## 2. Zapis WSJT-X

- [x] 2.1 Zmienić obsługę LoggedADIF w rdzeniu i diagnostykę w aplikacji. Testem odczytać z bazy dziedziczony lokator i porównać obie wartości w WARN. Sprawdzić pustą wartość profilu, brak pola w komunikacie, zgodność, retransmisję oraz zapis bez profilu.

## 3. Import pliku ADIF

- [x] 3.1 Wprowadzić wybór Auto lub konkretnego profilu w dialogu i żądaniu usługi. Sprawdzić dostępność Auto bez istniejących profili oraz komunikaty PL/EN z numerem rekordu i nazwą brakującego pola.
- [x] 3.2 Zbudować dopasowanie po 13 wartościach oraz wspólną transakcję dla profili i łączności. Testować różnicę w każdym z 13 pól, brak kontra wartość, brak kontra brak, różną moc, dwa pasujące profile, dwa rekordy z tym samym nowym kluczem, duplikat i ponowienie importu.
- [x] 3.3 Przed filtrowaniem rekordów sprawdzać STATION_CALLSIGN w całym pliku Auto. Sprawdzić ostatni rekord z brakującym lub pustym znakiem, także duplikat. Potwierdzić brak nowych profili i QSO, ERROR z przyczyną i możliwość zaimportowania tego samego pliku ze wskazanym profilem. Wymusić błąd zapisu po utworzeniu profilu i potwierdzić wycofanie transakcji.
- [x] 3.4 Przy wskazanym profilu zapisać tylko różne, podane dane jako nadpisania. Sprawdzić wartości surowe i efektywne oraz eksport. Zweryfikować WARN w Dzienniku i na stderr dla zatwierdzonych różnic, brak WARN dla zgodności i podsumowanie INFO po sukcesie.
- [x] 3.5 Opisać oba tryby w instrukcji użytkownika. Zweryfikować scenariusz pierwszego importu do pustego logu i uruchomić testy workspace.
