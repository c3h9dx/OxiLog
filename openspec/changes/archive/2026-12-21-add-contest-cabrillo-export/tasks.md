## 1. Definicje i wzorce organizatorów

- [x] 1.1 Udokumentować dla sześciu dostarczanych wariantów oficjalne reguły danej edycji, identyfikator Cabrillo, kategorie, wymagane i warunkowe nagłówki, format częstotliwości, emisji, wymiany i ewentualnego oznaczenia nadajnika.
- [x] 1.2 Rozszerzyć parser i dokumentację RON, opisać warianty w contests/ i przetestować ładowanie plików z sekcją Cabrillo oraz bez niej.

## 2. Eksporter w rdzeniu

- [x] 2.1 Pobrać spójny zestaw danych wybranego profilu. Złożyć osobno obie grupy z raportu, serialu i zapisanego tekstu zgodnie z regułami obu uczestników. Przetestować luki w numeracji, tekst liczbowy, asymetrię SP/DX i jednoczesny numer oraz tekst w różnych kolejnościach.
- [x] 2.2 Wygenerować nagłówki i chronologiczne wiersze QSO. Porównać pełne pliki dla sześciu wariantów z niezależnymi wzorcami opartymi na wymaganiach organizatorów. Uwzględnić strefę lub skrót HQ w IARU oraz stan/prowincję lub moc w ARRL DX.
- [x] 2.3 Zwracać błędy z nazwą pola i identyfikacją QSO. Sprawdzić pusty profil, brak wymaganego serialu, dane sprzeczne z profilem, niedozwoloną kategorię, brak wymaganego numeru nadajnika i błędy formatu uniemożliwiające zapis.

## 3. Menu, dialog i zapis

- [x] 3.1 Dodać menu Contest z eksportem i dialog PL/EN z wyborem profilu, licznikiem QSO, kategorią, polami warunkowymi, uzupełnianiem danych i komunikatami walidacji.
- [x] 3.2 Podłączyć wybór ścieżki i bezpieczny zapis lokalnego pliku .log. Przetestować zmianę profilu przy aktywnych filtrach logu, sukces, anulowanie, błąd zapisu oraz ochronę istniejącego pliku.
- [x] 3.3 Sprawdzić wpisy Dziennika dla sukcesu, nieudanej walidacji i błędu zapisu, poziomy INFO/WARN/ERROR i pominięcie danych kontaktowych. Opisać obsługę eksportu w README.
