# Zmiana specyfikacji

## MODIFIED Requirements

### Requirement: Pasek przewijania list w oknie

Przewijana lista wewnątrz okna (lista pól Profilu QSO, lista wyników importu, lista operatorów) SHALL zajmować całą szerokość okna albo jego części, w której jest, a jej pionowy pasek przewijania SHALL być przy prawej krawędzi tego obszaru.

#### Scenario: Lista pól Profilu QSO

- **GIVEN** karta Profile QSO w Ustawieniach z listą pól dłuższą niż jej wysokość
- **WHEN** użytkownik ogląda kartę w oknie szerszym niż pola
- **THEN** pasek przewijania listy pól jest przy prawej krawędzi okna, a lista profili po lewej ma własny pasek przy swojej prawej krawędzi, gdy się nie mieści
