# Spec Delta

## ADDED Requirements

### Requirement: Pola wymiany według definicji zawodów
W trybie Contest okno New QSO SHALL pokazywać w linii pól, po znaku korespondenta, pola wymiany odbieranej z definicji zawodów, a w wierszu pod spodem wymianę nadawaną z numerem łączności. Zapis QSO MUST być odrzucony, gdy pole odbierane jest puste albo ma niepoprawną wartość (numer niebędący liczbą, strefa spoza zakresu). Program MUST wskazać to pole. Pole strefy MAY być wypełnione podpowiedzią ze znaku (strefa z listy krajów DXCC), którą użytkownik może zmienić.

#### Scenario: Pola CQ WW
- **GIVEN** tryb Contest w CQ WW DX CW
- **WHEN** użytkownik wpisuje znak JA1ABC
- **THEN** linia pól ma znak, RST nadany, RST odebrany i strefę z podpowiedzią 25

#### Scenario: Brak wymiany
- **GIVEN** tryb Contest w SP DX dla stacji spoza Polski, wpisany znak SP9ABC i puste województwo
- **WHEN** użytkownik próbuje zapisać QSO
- **THEN** program nie zapisuje QSO i wskazuje pole województwa
