# app-settings Specification

## Purpose

Określa okno Ustawień z kategoriami na kartach oraz ustawienia tej kopii programu, które są przechowywane lokalnie, a nie w logu.

## Requirements

### Requirement: Kategorie Ustawień na kartach
Okno Ustawień SHALL dzielić ustawienia na kategorie przełączane kartami u góry okna. Kategoriami są co najmniej: Profile QSO, Stanowisko, Ogólne; funkcje programu MAY dodawać własne karty (na przykład Radio albo Cluster), które działają tak samo jak pozostałe.

#### Scenario: Przełączenie kategorii
- **GIVEN** otwarte okno Ustawień na karcie Ogólne
- **WHEN** użytkownik wybiera kartę Profile QSO
- **THEN** okno pokazuje zarządzanie Profilami QSO, a karta Profile QSO jest oznaczona jako wybrana

### Requirement: Zarządzanie Profilami QSO w Ustawieniach
Tworzenie, edycja, blokada, przywracanie danych, usuwanie i wybór aktywnego Profilu QSO SHALL być dostępne na karcie Profile QSO okna Ustawień. Okna robocze (New QSO, Log, Last QSO) MUST NOT zawierać edytora Profilu QSO.

#### Scenario: Edycja profilu z Ustawień
- **GIVEN** otwarty log z Profilem QSO „Domyślny”
- **WHEN** użytkownik otwiera Ustawienia, wybiera kartę Profile QSO i zmienia lokator profilu
- **THEN** program stosuje zmianę według zasad edycji Profilu QSO, łącznie z ostrzeżeniem o powiązanych QSO

#### Scenario: Ustawienia bez otwartego logu
- **GIVEN** żaden log nie jest otwarty
- **WHEN** użytkownik wybiera kartę Profile QSO
- **THEN** karta informuje, że Profile QSO wymagają otwartego logu, a pozostałe karty działają normalnie

### Requirement: Ustawienia kopii programu przechowywane lokalnie
Wszystkie ustawienia z okna Ustawień poza Profilami QSO (między innymi tryb okien, język interfejsu, nazwa stanowiska, opcja multi-op, pobieranie danych z internetu) oraz ścieżka ostatnio używanego logu SHALL być ustawieniami tej kopii programu. Program MUST przechowywać je lokalnie i MUST NOT zapisywać ich w logu.

#### Scenario: Dwie kopie programu na jednym logu
- **GIVEN** dwie kopie programu pracujące na tym samym logu
- **WHEN** użytkownik zmienia język w pierwszej kopii
- **THEN** w drugiej kopii język pozostaje bez zmian

#### Scenario: Wyłączenie pobierania w jednej kopii
- **GIVEN** dwie kopie programu pracujące na tym samym logu
- **WHEN** użytkownik wyłącza pobieranie danych z internetu w pierwszej kopii
- **THEN** druga kopia nadal pobiera dane

### Requirement: Nazwa stanowiska
Karta Stanowisko SHALL pozwalać ustawić nazwę stanowiska (na przykład „RUN1”). Nazwa MAY być pusta; nazwa niepusta MUST mieć co najwyżej 32 znaki. Program MUST pokazywać nazwę stanowiska w pasku stanu okna głównego.

#### Scenario: Ustawienie nazwy stanowiska
- **WHEN** użytkownik wpisuje na karcie Stanowisko nazwę RUN1
- **THEN** pasek stanu okna głównego pokazuje stanowisko RUN1, a po ponownym uruchomieniu programu nazwa jest zachowana

#### Scenario: Zbyt długa nazwa
- **WHEN** użytkownik wpisuje nazwę stanowiska dłuższą niż 32 znaki
- **THEN** program nie zapisuje nazwy i wskazuje limit długości

### Requirement: Zmiany ustawień działają od razu
Zmiana ustawienia w oknie Ustawień SHALL działać od razu, bez ponownego uruchamiania programu i bez osobnego przycisku zapisu.

#### Scenario: Zmiana trybu okien z Ustawień
- **GIVEN** tryb jednookienkowy
- **WHEN** użytkownik wybiera tryb wielookienkowy na karcie Ogólne
- **THEN** program od razu przełącza tryb okien
