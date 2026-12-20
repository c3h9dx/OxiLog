## ADDED Requirements

### Requirement: Pasek przewijania przy krawędzi okna

Gdy zawartość okna albo ramki nie mieści się w pionie, pionowy pasek przewijania SHALL być przy prawej krawędzi okna albo ramki, niezależnie od szerokości zawartości. Przewijany obszar MUST zajmować całą szerokość okna, więc kółko myszy przewija zawartość w każdym miejscu okna. Zawartość MUST NOT być zasłonięta przez pasek.

#### Scenario: Za małe okno New QSO

- **GIVEN** okno New QSO jest szersze niż jego najszerszy wiersz i za niskie na całą zawartość
- **WHEN** użytkownik ogląda okno
- **THEN** pasek przewijania jest przy prawej krawędzi okna, a nie zaraz za przyciskiem „Zapisz”

#### Scenario: Przewijanie kółkiem obok pól

- **GIVEN** okno z przewijaną zawartością węższą niż okno
- **WHEN** użytkownik obraca kółkiem myszy z kursorem po prawej stronie pól, między nimi a krawędzią okna
- **THEN** zawartość okna przewija się

#### Scenario: Pasek nie zasłania pól

- **GIVEN** okno tak wąskie, że zawartość wypełnia całą jego szerokość
- **WHEN** pasek przewijania jest widoczny
- **THEN** pasek nie zasłania pól ani przycisków

### Requirement: Pasek przewijania list w oknie

Przewijana lista wewnątrz okna (lista pól Profilu QSO, lista wyników importu, lista operatorów) SHALL zajmować całą szerokość okna, a jej pionowy pasek przewijania SHALL być przy prawej krawędzi tego obszaru.

#### Scenario: Lista pól Profilu QSO

- **GIVEN** karta Profile QSO w Ustawieniach z listą pól dłuższą niż jej wysokość
- **WHEN** użytkownik ogląda kartę w oknie szerszym niż pola
- **THEN** pasek przewijania listy jest przy prawej krawędzi okna
