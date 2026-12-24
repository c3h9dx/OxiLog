# ui-theme Specification

## Purpose

Pozwala operatorowi wybrać jasny lub ciemny wygląd OxiLog niezależnie od motywu systemu albo zostawić wygląd systemowy.

## Requirements

### Requirement: Wybór wyglądu z menu
Menu Okno SHALL zawierać podmenu „Wygląd” z zaznaczoną pozycją bieżącą: na macOS System, Jasny i Ciemny, a na Windows i Linuksie tylko Jasny i Ciemny. Wybór MUST działać od razu we wszystkich otwartych oknach i ramkach, w obu trybach okien. Pozycje MUST być dostępne także bez otwartego logu.

#### Scenario: Ciemny wygląd przy jasnym systemie
- **GIVEN** macOS, system w jasnym motywie i wybór System w OxiLog
- **WHEN** użytkownik wybiera w menu Okno → Wygląd pozycję Ciemny
- **THEN** wszystkie otwarte okna OxiLog od razu mają ciemny wygląd, a w menu zaznaczona jest pozycja Ciemny

#### Scenario: Zmiana w trybie wielookienkowym
- **GIVEN** tryb wielookienkowy z otwartymi oknami New QSO, Log i Mapa
- **WHEN** użytkownik wybiera wygląd Jasny
- **THEN** każde z tych okien ma jasny wygląd bez ponownego otwierania

#### Scenario: Menu na Windows i Linuksie
- **GIVEN** program na Windows albo Linuksie
- **WHEN** użytkownik otwiera menu Okno
- **THEN** pozycje wyglądu to tylko Jasny i Ciemny

### Requirement: Wygląd systemowy
Wygląd System MUST być dostępny tylko na macOS. Przy wyborze System program SHALL stosować motyw systemu i MUST podążać za jego zmianą w trakcie pracy. Przy wyborze Jasny lub Ciemny zmiana motywu systemu MUST NOT zmieniać wyglądu OxiLog.

#### Scenario: Zmiana motywu systemu
- **GIVEN** macOS, wybór System i jasny motyw systemu
- **WHEN** użytkownik przełącza system na ciemny motyw
- **THEN** okna OxiLog przechodzą na ciemny wygląd

#### Scenario: Wymuszony wygląd
- **GIVEN** wybór Jasny
- **WHEN** użytkownik przełącza system na ciemny motyw
- **THEN** okna OxiLog pozostają jasne

### Requirement: Zapamiętanie wyglądu
Wybór wyglądu SHALL być ustawieniem tej kopii programu, zapisanym w lokalnym pliku ustawień. Gdy plik ustawień nie zawiera wyboru, program MUST przyjąć System na macOS, a Jasny na Windows i Linuksie. Zapisany wybór System MUST na Windows i Linuksie działać jak Jasny.

#### Scenario: Ponowne uruchomienie
- **GIVEN** wybrany wygląd Ciemny
- **WHEN** użytkownik zamyka i ponownie uruchamia program
- **THEN** program od razu ma ciemny wygląd, a w menu zaznaczona jest pozycja Ciemny

#### Scenario: Ustawienia z wcześniejszej wersji
- **GIVEN** plik ustawień zapisany przez wersję bez wyboru wyglądu
- **WHEN** program go wczytuje
- **THEN** wygląd jest systemowy na macOS, a jasny na Windows i Linuksie, i pozostałe ustawienia są zachowane

#### Scenario: Zapisany System na Windows
- **GIVEN** plik ustawień z wyborem System
- **WHEN** program na Windows go wczytuje
- **THEN** wygląd jest jasny, a w menu zaznaczona jest pozycja Jasny

### Requirement: Jednakowe tło okien w obu trybach
Tło treści okna SHALL mieć w danym wyglądzie ten sam kolor w ramce trybu jednookienkowego i w osobnym oknie systemowym. Dotyczy to też New QSO w oknie głównym trybu wielookienkowego, okien, które są osobne w obu trybach, i okien dialogowych. Tło MUST wypełniać całe okno, razem z marginesami.

#### Scenario: New QSO w obu trybach
- **GIVEN** jasny wygląd i otwarte New QSO w trybie jednookienkowym
- **WHEN** użytkownik przełącza program na tryb wielookienkowy
- **THEN** tło New QSO ma ten sam kolor co przed przełączeniem, aż do krawędzi okna

#### Scenario: Okno zawsze osobne
- **GIVEN** tryb jednookienkowy z ramką Log i otwartym oknem Dziennik
- **WHEN** użytkownik patrzy na oba okna
- **THEN** tło Dziennika ma ten sam kolor co tło ramki Log

#### Scenario: Okno dialogowe
- **GIVEN** jasny wygląd i okno Import ADIF otwarte w trybie wielookienkowym jako osobne okno
- **WHEN** użytkownik porównuje je z tym samym oknem w trybie jednookienkowym
- **THEN** tło treści ma w obu trybach ten sam kolor

#### Scenario: Zmiana wyglądu
- **GIVEN** tryb wielookienkowy z otwartymi oknami New QSO i Log
- **WHEN** użytkownik wybiera wygląd Ciemny
- **THEN** oba okna od razu mają kolor tła ramek ciemnego wyglądu
