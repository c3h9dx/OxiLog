# Delta specyfikacji

## MODIFIED Requirements

### Requirement: Zapamiętanie układu okien dla każdego trybu
Program SHALL zapamiętywać lokalnie, osobno dla każdego trybu okien i trybu pracy (Standard, Contest), które okna robocze są otwarte oraz położenie i rozmiar okna głównego. W trybie jednookienkowym MUST zapamiętywać ułożenie i proporcje ramek, a w wielookienkowym położenie i rozmiar każdego okna. Po zmianie trybu okien lub trybu pracy albo ponownym uruchomieniu program MUST odtworzyć układ zapisany dla bieżących trybów.

#### Scenario: Odtworzenie układu po ponownym uruchomieniu
- **GIVEN** tryb wielookienkowy, okno Log przeniesione w wybrane miejsce
- **WHEN** użytkownik zamyka program i uruchamia go ponownie
- **THEN** okno Log jest otwarte w tym samym miejscu i z tym samym rozmiarem

#### Scenario: Odtworzenie układu ramek
- **GIVEN** tryb jednookienkowy, Mapa przestawiona na prawo od Logu
- **WHEN** użytkownik zamyka program i uruchamia go ponownie
- **THEN** Mapa jest po prawej stronie Logu, a proporcje ramek są takie jak przed zamknięciem

#### Scenario: Osobne układy obu trybów
- **GIVEN** różne położenia okna Log zapisane w obu trybach
- **WHEN** użytkownik przełącza tryb okien
- **THEN** okno Log pojawia się w położeniu zapisanym dla nowego trybu

#### Scenario: Osobne okna trybu Contest
- **GIVEN** tryb Standard z otwartymi oknami Mapa i DXCC oraz zapisany układ Contest z oknami Contest i Band Map
- **WHEN** operator przechodzi w tryb Contest
- **THEN** otwarte są okna Contest i Band Map w zapisanym miejscu, a Mapa i DXCC są zamknięte

#### Scenario: Powrót do trybu Standard
- **GIVEN** tryb Contest, w którym operator zamknął okno Log i przesunął Band Map
- **WHEN** operator wraca do trybu Standard
- **THEN** układ Standard jest taki jak przed wejściem w zawody, z otwartym oknem Log

## ADDED Requirements

### Requirement: Pierwszy układ trybu Contest
Gdy dla trybu Contest w bieżącym trybie okien nie ma zapisanego układu, program SHALL przyjąć kopię bieżącego układu Standard. Okna Ustawień, Edycji QSO i Dziennika MUST zachować stan otwarcia przy zmianie trybu pracy.

#### Scenario: Pierwsze wejście w tryb Contest
- **GIVEN** brak zapisanego układu Contest
- **WHEN** operator pierwszy raz przechodzi w tryb Contest
- **THEN** okna pozostają takie jak w trybie Standard, a późniejsze zmiany zapisują się już tylko w układzie Contest

#### Scenario: Okna niezależne od trybu pracy
- **GIVEN** otwarte okno Dziennik
- **WHEN** operator przechodzi w tryb Contest albo z niego wychodzi
- **THEN** okno Dziennik pozostaje otwarte
