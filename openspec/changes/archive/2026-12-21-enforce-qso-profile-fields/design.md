# Dane stacji i rozstrzyganie profilu przy zapisie

## Kontekst

`station_fields.rs` wiąże pola ADIF z kolumnami QSO i profilu. NULL w QSO oznacza dziedziczenie. Formularze w `ui.rs` i ścieżki zapisu w `app.rs` obecnie obsługują nadpisania całej listy. Dla WSJT-X rdzeń usuwa wartości równe profilowi, a aplikacja odtwarza ostrzeżenie z pozostałych nadpisań. Import pliku wybiera jeden UUID i po walidacji przekazuje rekordy do zbiorczego zapisu.

## Zakres

Ochrona dotyczy pól własnej stacji przy istniejącym powiązaniu, także w trybie Contest. Sprzęt, moc, współrzędne, pola korespondenta i wymiana zawodnicza zachowują własne reguły. Obecne wymagania profili opisujące skutki nadpisania lokatora lub CONTEST_ID nadal mają zastosowanie do wyjątków zapisanych przez import ręczny. Zbiorcze przywrócenie danych z profilu i odłączenie QSO przy usuwaniu profilu zachowują dotychczasowe znaczenie.

## Decyzje

- Oznaczyć 13 pól w istniejącym katalogu pól stacji. Wykorzystać tę klasyfikację w formularzu, ścieżce zapisu ręcznego, LoggedADIF i budowie klucza Auto. W Edycji QSO sprawdzać profil edytowanej łączności. Aktualizacja innego pola zachowuje wartość wyjątku w bazie; zabezpieczenie powinno działać także przy wywołaniu rdzenia z pominięciem formularza.
- W WSJT-X obliczyć różnice z otrzymanych wartości przed odrzuceniem chronionych nadpisań. Przekazać je razem z wynikiem pomyślnego zapisu. Brak opcjonalnego pola w komunikacie oznacza brak deklaracji, a jawna wartość przy pustym profilu jest rozbieżnością. Duplikat nie powoduje drugiego ostrzeżenia.
- Przekazać tryb Auto lub identyfikator wskazanego profilu z dialogu przez usługę do rdzenia. Auto musi być dostępne także w logu bez profili. Najpierw sprawdzić znak własnej stacji w każdym surowym rekordzie, zanim walidacja lub deduplikacja odfiltruje rekordy. Komunikat błędu PL/EN zawiera numer rekordu, nazwę STATION_CALLSIGN i informację o możliwości wybrania profilu. Ten sam komunikat trafia do Dziennika jako ERROR.
- Porównywać 13 typowanych wartości po zwykłej normalizacji pól używanej przez OxiLog, bez dopasowania prefiksów, skracania lokatora czy traktowania braku jak symbolu wieloznacznego. Jednostki i wielkość liter stosować według danego pola. Własny znak pochodzi z STATION_CALLSIGN, nigdy z CALL lub OPERATOR. Inne pola nie tworzą nowych profili; poprawne dane spoza klucza nadal podlegają zwykłemu zapisowi. Niepoprawne opcjonalne wartości podlegają dotychczasowemu raportowaniu ADIF.
- Dla jednakowych kluczy w kilku zapisanych profilach przyjąć stałą kolejność po identyfikatorze i wybrać pierwszy. Automatyczny profil nazwać od znaku i, gdy jest podany, lokatora; przy kolizji dodać kolejny wolny sufiks liczbowy. Tworzyć profil tylko dla rekordu przeznaczonego do zapisu. W tej samej transakcji zapisu rozstrzygać klucze, tworzyć brakujące profile i wstawiać QSO; inne importy nie mogą utworzyć kolejnego profilu wskutek równoległego odczytu. Nie nakładać globalnej unikalności na profile tworzone ręcznie.
- Przy wyborze profilu zachować różne, obecne wartości ADIF jako wyjątki. Brak pola w tym trybie dziedziczy, nawet gdy profil ma wartość. Ostrzeżenia o zapisanych wyjątkach przekazać po zatwierdzeniu transakcji przez istniejący mechanizm `applog` (Dziennik i stderr). W podsumowaniu INFO uwzględnić tryb i liczbę utworzonych profili, np. `ADIF import completed: mode=auto, imported=2, profiles_created=1`. Zapis wymagań nie wymaga migracji bazy.

## Ryzyka i weryfikacja

Osobne transakcje dla profilów i QSO mogłyby zostawić pusty profil po błędzie. Test wycofania powinien sprawdzić obie tabele. Przetestować zachowanie zaimportowanego wyjątku po edycji innego pola i jego obecność w eksporcie. Testy ostrzeżeń powinny rozróżniać „zachowano profil” w WSJT-X od „zapisano nadpisanie” w imporcie ze wskazaniem.
