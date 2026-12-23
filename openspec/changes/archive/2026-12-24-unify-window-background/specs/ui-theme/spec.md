# Zmiany specyfikacji

## ADDED Requirements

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
