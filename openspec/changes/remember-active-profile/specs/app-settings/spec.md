# Spec Delta

## MODIFIED Requirements

### Requirement: Ustawienia kopii programu przechowywane lokalnie
Tryb okien, język interfejsu, nazwa stanowiska, opcja multi-op, ścieżka ostatnio używanego logu, ostatnio aktywny Profil QSO każdego logu, układ okien oraz ustawienia radia, DX Clustera i Band Mapy SHALL być ustawieniami tej kopii programu. Program MUST przechowywać je lokalnie i MUST NOT zapisywać ich w logu.

#### Scenario: Dwie kopie programu na jednym logu
- **GIVEN** dwie kopie programu pracujące na tym samym logu
- **WHEN** użytkownik zmienia język w pierwszej kopii
- **THEN** w drugiej kopii język pozostaje bez zmian

#### Scenario: Różne profile w dwóch kopiach
- **GIVEN** dwie kopie programu pracujące na tym samym logu
- **WHEN** w pierwszej kopii użytkownik wybiera Profil QSO „RUN”, a w drugiej „MULT”, i obie kopie są uruchamiane ponownie
- **THEN** pierwsza kopia ma aktywny „RUN”, a druga „MULT”

## ADDED Requirements

### Requirement: Plik ustawień czytelny dla człowieka
Program SHALL przechowywać wszystkie ustawienia tej kopii programu w jednym pliku tekstowym z nazwami ustawień, jedną wartością lub sekcją na wiersz i wcięciami. Plik, w którym brakuje części ustawień (np. z wcześniejszej wersji programu), MUST dawać dla nich wartości domyślne bez utraty pozostałych.

#### Scenario: Ręczna zmiana ustawienia
- **WHEN** użytkownik zmienia w pliku ustawień edytorem tekstu nazwę stanowiska na RUN1 i uruchamia program
- **THEN** pasek stanu pokazuje stanowisko RUN1

#### Scenario: Plik z wcześniejszej wersji
- **GIVEN** plik ustawień bez zapamiętanych Profili QSO, z językiem angielskim
- **WHEN** program startuje
- **THEN** interfejs jest po angielsku, a logi otwierają się bez aktywnego profilu
