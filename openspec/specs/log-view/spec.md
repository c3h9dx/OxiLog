# log-view Specification

## Purpose

Określa okna przeglądania łączności: Log z sortowaniem, wyszukiwaniem i filtrowaniem, Last QSO dla stacji wpisanej w New QSO oraz Edycję QSO otwieraną z tych okien.

## Requirements

### Requirement: Lista QSO w oknie Log
Okno Log SHALL pokazywać QSO otwartego logu w tabeli z kolumnami: czas UTC, znak, częstotliwość, pasmo, emisja, RST nadany, RST odebrany, lokator korespondenta, imię korespondenta, QTH korespondenta, operator, znak stacji, lokator stacji, Profil QSO. Pola nadpisane w QSO MUST być wyróżnione. Okno MUST pokazywać liczbę QSO spełniających bieżące kryteria.

#### Scenario: Nowe QSO na liście
- **GIVEN** otwarte okno Log
- **WHEN** użytkownik zapisuje QSO w New QSO
- **THEN** QSO pojawia się w oknie Log bez ręcznego odświeżania, a liczba QSO rośnie o jeden

#### Scenario: Imię i QTH w tabeli
- **GIVEN** zapisane QSO z imieniem „Hans” i QTH „Berlin”
- **WHEN** użytkownik otwiera okno Log
- **THEN** wiersz QSO ma w kolumnach imienia i QTH wartości „Hans” i „Berlin”, a kliknięcie nagłówka kolumny imienia sortuje listę według imienia

### Requirement: Sortowanie po kolumnach
Kliknięcie nagłówka kolumny w oknie Log SHALL sortować listę według tej kolumny; ponowne kliknięcie MUST odwracać kierunek. Domyślnie lista jest posortowana według czasu UTC, od najnowszych.

#### Scenario: Sortowanie według znaku
- **WHEN** użytkownik klika nagłówek kolumny Znak
- **THEN** QSO są ułożone alfabetycznie według znaku, a nagłówek pokazuje kierunek sortowania

### Requirement: Wyszukiwanie
Okno Log SHALL mieć pole wyszukiwania, które zawęża listę do QSO, których znak korespondenta zawiera wpisany tekst, bez względu na wielkość liter.

#### Scenario: Wyszukanie fragmentu znaku
- **GIVEN** log z QSO ze stacjami DL1ABC, SP9ABC i OK1XYZ
- **WHEN** użytkownik wpisuje „abc” w pole wyszukiwania
- **THEN** lista pokazuje QSO z DL1ABC i SP9ABC

### Requirement: Filtrowanie
Okno Log SHALL pozwalać filtrować QSO według pasma, emisji, Profilu QSO, operatora i zakresu dat UTC. Filtry MUST łączyć się ze sobą i z wyszukiwaniem (wszystkie warunki naraz) i MUST dać się wyczyścić jednym poleceniem.

#### Scenario: Filtr pasma i emisji
- **GIVEN** log z QSO na 20M i 40M w CW i SSB
- **WHEN** użytkownik ustawia filtr pasma 20M i emisji CW
- **THEN** lista pokazuje tylko QSO na 20M w CW

#### Scenario: Wyczyszczenie filtrów
- **GIVEN** ustawione filtry i tekst wyszukiwania
- **WHEN** użytkownik wybiera polecenie czyszczenia filtrów
- **THEN** lista pokazuje wszystkie QSO logu

### Requirement: Wydajność listy
Okno Log SHALL płynnie przewijać, sortować i filtrować log zawierający 100 000 QSO.

#### Scenario: Duży log
- **GIVEN** log ze 100 000 QSO
- **WHEN** użytkownik zmienia sortowanie albo wpisuje tekst wyszukiwania
- **THEN** lista odświeża się w czasie krótszym niż 0,5 s, a przewijanie pozostaje płynne

### Requirement: Okno Last QSO
Okno Last QSO SHALL pokazywać, w takim samym układzie kolumn jak Log, wyłącznie QSO ze stacją, której znak jest wpisany w New QSO, od najnowszych. Lista MUST aktualizować się podczas wpisywania znaku; dla pustego znaku okno MUST być puste.

#### Scenario: Wcześniejsze łączności ze stacją
- **GIVEN** log z trzema QSO ze stacją DL1ABC
- **WHEN** użytkownik wpisuje DL1ABC w New QSO
- **THEN** okno Last QSO pokazuje te trzy QSO

### Requirement: Edycja QSO z listy
Dwukrotne kliknięcie QSO w oknie Log albo Last QSO SHALL otwierać okno Edycja QSO, w którym można zmienić pola łączności, moc i Profil QSO, a w QSO bez profilu także dane stacji. Edycja MUST stosować reguły zapisu QSO i danych stacji. W trybie jednookienkowym Edycja QSO MUST otwierać się jako okno dialogowe nad ramkami, a w trybie wielookienkowym jako osobne okno systemowe.

#### Scenario: Cofnięcie nadpisania w Edycji QSO
- **GIVEN** QSO w profilu „Dom” z lokatorem stacji z importu, innym niż w profilu
- **WHEN** użytkownik wybiera w Edycji QSO profil „Wakacje” i zapisuje QSO
- **THEN** QSO dziedziczy lokator z profilu „Wakacje”, a wyróżnienie znika w oknie Log

#### Scenario: Dane stacji w Edycji QSO
- **GIVEN** jedno QSO w profilu „Dom” i jedno bez profilu
- **WHEN** użytkownik otwiera każde z nich w Edycji QSO
- **THEN** w pierwszym dane stacji są tylko do odczytu, a moc edytowalna, w drugim edytowalne są dane stacji i moc

#### Scenario: Edycja QSO w trybie jednookienkowym
- **GIVEN** tryb jednookienkowy, ramki New QSO i Log
- **WHEN** użytkownik klika dwukrotnie QSO w oknie Log
- **THEN** Edycja QSO otwiera się jako okno dialogowe nad ramkami, a układ ramek się nie zmienia

### Requirement: Last QSO w trybie Contest
W trybie Contest okno Last QSO SHALL pokazywać wyłącznie QSO z wpisaną stacją z aktywnego profilu zawodów.

#### Scenario: QSO spoza zawodów
- **GIVEN** tryb Contest z profilem „CQWW CW 2026”, w logu QSO z DL1ABC z profilu „Dom” i jedno z profilu zawodów
- **WHEN** użytkownik wpisuje DL1ABC w New QSO
- **THEN** Last QSO pokazuje tylko QSO z profilu zawodów

### Requirement: Log w trybie Contest
Po wejściu w tryb Contest okno Log SHALL filtrować po profilu zawodów i pokazywać kolumny numerów oraz wymiany nadanej i odebranej. Do wyjścia z trybu Contest filtr Profilu QSO MUST być zablokowany, także dla polecenia czyszczenia filtrów. Po powrocie do trybu Standard program MUST przywrócić filtry i kolumny sprzed wejścia.

#### Scenario: Filtr po wejściu w zawody
- **GIVEN** log z QSO z profili „Dom” i „CQWW CW 2026”
- **WHEN** użytkownik wchodzi w tryb Contest z profilem „CQWW CW 2026”
- **THEN** okno Log pokazuje tylko QSO z „CQWW CW 2026” z kolumnami numerów i wymiany

#### Scenario: Zablokowany filtr profilu
- **GIVEN** tryb Contest z profilem „CQWW CW 2026”
- **WHEN** użytkownik otwiera filtry okna Log
- **THEN** wybór Profilu QSO pokazuje „CQWW CW 2026” i jest nieaktywny

#### Scenario: Czyszczenie filtrów w zawodach
- **GIVEN** tryb Contest z profilem „CQWW CW 2026” oraz ustawiony filtr pasma 20M i tekst wyszukiwania
- **WHEN** użytkownik wybiera polecenie czyszczenia filtrów
- **THEN** lista pokazuje wszystkie QSO z „CQWW CW 2026”, a filtr Profilu QSO pozostaje ustawiony na ten profil

#### Scenario: Powrót do trybu Standard
- **GIVEN** przed wejściem w zawody filtr Profilu QSO ustawiony na „Dom”, a w trybie Contest dodatkowo filtr pasma 40M
- **WHEN** użytkownik przełącza na tryb Standard
- **THEN** filtr Profilu QSO wskazuje „Dom”, filtra pasma nie ma, a wybór Profilu QSO jest znów aktywny

### Requirement: Tabela wypełnia szerokość okna
Tabela QSO w oknach Log i Last QSO SHALL zajmować co najmniej całą szerokość okna. Gdy okno jest szersze niż suma podstawowych szerokości kolumn, nadwyżka MUST być rozdzielona między kolumny proporcjonalnie do ich podstawowych szerokości, a nagłówki, tło wierszy i zaznaczenie MUST sięgać prawej krawędzi okna. Gdy okno jest węższe, kolumny MUST mieć podstawowe szerokości, a tabela MUST dać się przewijać w poziomie.

#### Scenario: Szerokie okno Log
- **GIVEN** okno Log szersze niż suma podstawowych szerokości kolumn
- **WHEN** użytkownik patrzy na listę QSO
- **THEN** ostatnia kolumna kończy się przy prawej krawędzi okna, bez pustego pasa, a zaznaczony wiersz jest podświetlony na całej szerokości

#### Scenario: Poszerzenie ramki
- **GIVEN** tryb jednookienkowy, ramka Last QSO z listą QSO
- **WHEN** użytkownik poszerza ramkę, przeciągając granicę z sąsiednią ramką
- **THEN** kolumny tabeli poszerzają się razem z ramką i nadal wypełniają ją do prawej krawędzi

#### Scenario: Wąskie okno
- **GIVEN** okno Log węższe niż suma podstawowych szerokości kolumn
- **WHEN** użytkownik przewija tabelę w poziomie
- **THEN** widać kolejne kolumny o podstawowych szerokościach
