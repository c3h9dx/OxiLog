# contest-scoring Specification

## Purpose

Umożliwia operatorowi śledzenie bieżącego wyniku i zdobytych mnożników aktywnych zawodów na podstawie lokalnego logu.

## Requirements

### Requirement: Okno Contest
Program SHALL udostępniać okno „Contest” z menu Okno w obu trybach okien. Dla aktywnych zawodów okno MUST pokazać nazwę zawodów i profilu, liczbę zaliczonych QSO i duplikatów, punkty za QSO, liczbę i listę mnożników oraz szacowany wynik. Zestawienie MUST pokazywać QSO, punkty i mnożniki na poszczególnych pasmach.

#### Scenario: Podsumowanie aktywnych zawodów
- **GIVEN** w aktywnych zawodach zaliczono 6 punktów QSO i 4 mnożniki
- **WHEN** operator otwiera okno „Contest”
- **THEN** okno pokazuje wynik 24, oddzielne wartości 6 i 4 oraz zdobyte mnożniki z przypisaniem do pasm lub do całych zawodów zgodnie z regułą mnożnika

#### Scenario: Okno bez aktywnych zawodów
- **GIVEN** program działa w trybie Standard
- **WHEN** operator otwiera okno „Contest”
- **THEN** okno pokazuje informację o braku aktywnych zawodów

### Requirement: Zakres i odświeżanie wyniku
Podsumowanie SHALL obejmować zapisane QSO aktywnego profilu, których efektywny `CONTEST_ID` pasuje do aktywnej definicji. Program MUST odświeżyć wynik po zapisie, edycji i usunięciu QSO oraz po zmianie aktywnej sesji i wznowieniu jej po uruchomieniu programu.

#### Scenario: Edycja lub usunięcie mnożnika
- **GIVEN** jedno zapisane QSO wnosi jedyny mnożnik za Japonię na 20 m
- **WHEN** operator usuwa je lub poprawia dane tak, że przestaje wnosić ten mnożnik
- **THEN** okno usuwa ten mnożnik i przelicza podsumowanie bez ponownego otwierania okna

#### Scenario: Łączności z innego profilu lub zawodów
- **GIVEN** log zawiera QSO z pasującym identyfikatorem w innym profilu oraz QSO aktywnego profilu z nadpisanym identyfikatorem innych zawodów
- **WHEN** program oblicza wynik
- **THEN** oba QSO są pomijane

### Requirement: Punktacja i zaliczanie QSO
Program SHALL stosować reguły punktacji i mnożników aktywnej definicji do poprawnych QSO na wszystkich pasmach i emisjach dopuszczonych przez definicję. Zalicza pierwsze kwalifikujące się QSO zgodnie z regułą duplikatu. Duplikaty MUST NOT dodawać punktów ani mnożników. Dla CQ WW, ARRL DX, SP DX i IARU HF wynik MUST być iloczynem sumy punktów QSO i sumy zdobytych mnożników. Gdy definicja nie ma mnożników, wynik MUST być sumą punktów QSO.

#### Scenario: Duplikat
- **GIVEN** w ARRL DX zaliczono już QSO z tą samą stacją na tym samym paśmie
- **WHEN** zostaje zapisane kolejne kwalifikujące się QSO z tą stacją na tym paśmie
- **THEN** licznik duplikatów rośnie, a punkty, lista mnożników i wynik pozostają takie same

#### Scenario: QSO za zero punktów z mnożnikiem
- **GIVEN** w CQ WW operator nawiązuje pierwszą kwalifikującą się łączność na paśmie ze stacją z własnego kraju i zdobywa nowy mnożnik
- **WHEN** QSO zostaje zapisane
- **THEN** punkty QSO się nie zwiększają, a zdobyty mnożnik zostaje zaliczony

#### Scenario: Zawody bez mnożników
- **GIVEN** definicja z 1 punktem za QSO i pustą listą mnożników
- **WHEN** w profilu są 3 zaliczone QSO
- **THEN** okno „Contest” pokazuje 3 punkty i wynik 3

#### Scenario: Mnożniki jeszcze niezdobyte
- **GIVEN** definicja z mnożnikami i 3 punkty za QSO bez żadnego mnożnika
- **WHEN** operator otwiera okno „Contest”
- **THEN** wynik wynosi 0

### Requirement: Niedostępna punktacja
Gdy definicja nie określa punktacji, okno SHALL pokazać dostępne statystyki i oznaczyć punkty oraz wynik jako niedostępne. Gdy punktacja jest zdefiniowana, ale do oceny części QSO brakuje wymaganych danych, okno MUST oznaczyć podsumowanie jako niepełne i wskazać liczbę takich QSO.

#### Scenario: Starsza definicja
- **GIVEN** operator używa starszego pliku definicji zawierającego reguły mnożników bez reguł punktacji
- **WHEN** otwiera okno „Contest”
- **THEN** widzi liczbę QSO i zdobyte mnożniki, a przy wyniku widzi informację o braku reguł punktacji

#### Scenario: Brak danych do punktacji
- **GIVEN** definicja uzależnia punkty od kontynentu i przynajmniej jednej łączności nie da się rozstrzygnąć na podstawie dostępnych danych
- **WHEN** program odświeża wynik
- **THEN** pokazuje podsumowanie z dostępnych danych oraz liczbę QSO, których nie udało się ocenić
