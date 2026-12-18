# Spec Delta

## ADDED Requirements

### Requirement: Tabela wypełnia szerokość okna
Tabela QSO w oknach Log i Last QSO SHALL zajmować co najmniej całą szerokość okna. Gdy okno jest szersze niż suma podstawowych szerokości kolumn, nadwyżka MUST być rozdzielona między kolumny proporcjonalnie do ich podstawowych szerokości, a nagłówki, tło wierszy i zaznaczenie MUST sięgać prawej krawędzi okna. Gdy okno jest węższe, kolumny MUST mieć podstawowe szerokości, a tabela MUST dać się przewijać w poziomie.

#### Scenario: Szerokie okno Log
- **GIVEN** okno Log szersze niż suma podstawowych szerokości kolumn
- **WHEN** użytkownik patrzy na listę QSO
- **THEN** ostatnia kolumna kończy się przy prawej krawędzi okna, bez pustego pasa, a zaznaczony wiersz jest podświetlony na całej szerokości

#### Scenario: Poszerzenie ramki
- **GIVEN** tryb jednookienkowy, ramka Last QSO z listą QSO
- **WHEN** użytkownik poszerza ramkę, przeciągając granicę z sąsiednią ramką
- **THEN** kolumny tabeli poszerzają się razem z ramką i nadal wypełniają ją do prawej krawędzi

#### Scenario: Wąskie okno
- **GIVEN** okno Log węższe niż suma podstawowych szerokości kolumn
- **WHEN** użytkownik przewija tabelę w poziomie
- **THEN** widać kolejne kolumny o podstawowych szerokościach
