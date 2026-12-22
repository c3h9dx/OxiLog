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
Wszystkie ustawienia z okna Ustawień poza Profilami QSO (między innymi tryb okien, język interfejsu, nazwa stanowiska, opcja multi-op, łączenie z internetem, ustawienia i dane logowania serwisów internetowych), układ okien, ścieżka ostatnio używanego logu i ostatnio aktywny Profil QSO każdego logu SHALL być ustawieniami tej kopii programu. Program MUST przechowywać je lokalnie i MUST NOT zapisywać ich w logu.

#### Scenario: Dwie kopie programu na jednym logu
- **GIVEN** dwie kopie programu pracujące na tym samym logu
- **WHEN** użytkownik zmienia język w pierwszej kopii
- **THEN** w drugiej kopii język pozostaje bez zmian

#### Scenario: Wyłączenie pobierania w jednej kopii
- **GIVEN** dwie kopie programu pracujące na tym samym logu
- **WHEN** użytkownik wyłącza łączenie z internetem w pierwszej kopii
- **THEN** druga kopia nadal pobiera dane

#### Scenario: Różne profile w dwóch kopiach
- **GIVEN** dwie kopie programu pracujące na tym samym logu
- **WHEN** w pierwszej kopii użytkownik wybiera Profil QSO „RUN”, a w drugiej „MULT”, i obie kopie są uruchamiane ponownie
- **THEN** pierwsza kopia ma aktywny „RUN”, a druga „MULT”

### Requirement: Plik ustawień czytelny dla człowieka
Program SHALL przechowywać wszystkie ustawienia tej kopii programu w jednym pliku tekstowym z nazwami ustawień, jedną wartością lub sekcją na wiersz i wcięciami. Hasła i klucze API MUST być w tym pliku zaszyfrowane; pozostałe wartości są zapisane jawnie. Plik, w którym brakuje części ustawień (np. z wcześniejszej wersji programu), MUST dawać dla nich wartości domyślne bez utraty pozostałych.

#### Scenario: Ręczna zmiana ustawienia
- **WHEN** użytkownik zmienia w pliku ustawień edytorem tekstu nazwę stanowiska na RUN1 i uruchamia program
- **THEN** pasek stanu pokazuje stanowisko RUN1

#### Scenario: Plik z wcześniejszej wersji
- **GIVEN** plik ustawień bez zapamiętanych Profili QSO, z językiem angielskim
- **WHEN** program startuje
- **THEN** interfejs jest po angielsku, a logi otwierają się bez aktywnego profilu

#### Scenario: Hasło w pliku ustawień
- **GIVEN** serwis z wpisanym hasłem
- **WHEN** użytkownik otwiera plik ustawień edytorem tekstu
- **THEN** login serwisu jest zapisany jawnie, a hasło w postaci zaszyfrowanej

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

### Requirement: Karta Serwisy
Okno Ustawień SHALL mieć kartę „Serwisy” z sekcją dla każdego serwisu internetowego obsługiwanego przez program. Pola haseł i kluczy na tej karcie podlegają zasadom maskowania i szyfrowania serwisów internetowych. Karta MUST działać bez otwartego logu.

#### Scenario: Karta bez otwartego logu
- **GIVEN** żaden log nie jest otwarty
- **WHEN** użytkownik wybiera w Ustawieniach kartę Serwisy
- **THEN** karta pokazuje sekcje serwisów, a zmiany są zapisywane od razu

### Requirement: Karta Emisje
Okno Ustawień SHALL mieć kartę „Emisje” z polem wyboru przy każdej emisji znanej programowi, w grupach CW, Fonia i Cyfrowe. Zaznaczone emisje MUST tworzyć jedną, wspólną dla całego programu listę emisji do wyboru, w tej samej kolejności co na karcie. Domyślnie MUST być zaznaczone CW, SSB, AM, FM, FT8, FT4, RTTY, PSK31, JT65, Q65 i MSK144. Karta MUST działać bez otwartego logu.

#### Scenario: Pierwsze uruchomienie
- **GIVEN** plik ustawień bez listy emisji
- **WHEN** operator otwiera w Ustawieniach kartę Emisje
- **THEN** zaznaczone są emisje domyślne, a pozostałe, np. USB, LSB i JT9, są niezaznaczone

#### Scenario: Zaznaczenie emisji
- **GIVEN** otwarte okno Band Map i niezaznaczona emisja JT9
- **WHEN** operator zaznacza JT9 na karcie Emisje
- **THEN** JT9 jest od razu na liście emisji Band Mapy, także po ponownym uruchomieniu programu

#### Scenario: Karta bez otwartego logu
- **GIVEN** żaden log nie jest otwarty
- **WHEN** operator odznacza PSK31 na karcie Emisje
- **THEN** zmiana jest zapisana, a PSK31 nie ma na liście emisji

### Requirement: Zasięg listy emisji
Lista z karty Emisje SHALL wyznaczać tylko to, co program proponuje do wyboru. Odznaczenie emisji MUST NOT zmieniać zapisanych QSO, ustalania emisji spotów, importu ani eksportu, ani blokować zapisu QSO w tej emisji.

#### Scenario: QSO w odznaczonej emisji
- **GIVEN** odznaczona emisja RTTY i log z QSO w RTTY
- **WHEN** operator wpisuje w New QSO emisję RTTY i zapisuje kolejne QSO
- **THEN** QSO jest zapisane w RTTY, a wcześniejsze QSO się nie zmieniają
