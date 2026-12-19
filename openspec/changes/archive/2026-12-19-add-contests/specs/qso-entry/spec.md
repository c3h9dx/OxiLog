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

#### Scenario: Wymiana IARU HF zamiast podpowiedzi strefy
- **GIVEN** tryb Contest w IARU HF i podpowiedź strefy 28 dla niemieckiego znaku
- **WHEN** operator wpisuje odebrany skrót DARC i zapisuje QSO
- **THEN** QSO zostaje zapisane z wymianą DARC, a oznaczenie mnożnika wynika z DARC

### Requirement: Przyciski makr CW w New QSO
W trybie Contest okno New QSO SHALL pokazywać przyciski F1–F8 bezpośrednio pod kontrolkami formularza. Każdy przycisk MUST pokazywać numer klawisza i skonfigurowaną etykietę aktywnego zestawu Run lub S&P. Kliknięcie MUST wysłać ten sam komunikat CW co odpowiadający mu klawisz. Kliknięcie MUST NOT zapisywać QSO.

#### Scenario: Wysłanie makra z bieżącego zestawu
- **GIVEN** tryb Contest i ustawione różne etykiety oraz treści F1 dla Run i S&P
- **WHEN** operator przełącza na S&P i klika przycisk F1
- **THEN** przycisk pokazuje etykietę S&P, a program wysyła komunikat z tego zestawu
