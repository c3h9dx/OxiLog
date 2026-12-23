# Zmiany specyfikacji

## ADDED Requirements

### Requirement: Skracanie tekstu w tabeli spotów
Tekst każdej komórki i nagłówka tabeli spotów SHALL zajmować jedną linię. Tekst szerszy niż kolumna MUST być skrócony na końcu i zakończony znakiem „…” tak, żeby razem z nim mieścił się w kolumnie. Tekst, który się mieści, MUST być pokazany w całości, bez „…”. Skrócenie MUST NOT zmieniać danych spotu.

#### Scenario: Kilka serwerów w wąskiej kolumnie
- **GIVEN** spot z serwerów, których nazwy razem nie mieszczą się w kolumnie serwera
- **WHEN** użytkownik patrzy na wiersz spotu
- **THEN** kolumna pokazuje w jednej linii początek listy nazw zakończony „…”

#### Scenario: Długi komentarz
- **GIVEN** okno Cluster węższe niż suma podstawowych szerokości kolumn i spot z komentarzem szerszym niż kolumna
- **WHEN** użytkownik patrzy na wiersz spotu
- **THEN** komentarz jest w jednej linii i kończy się „…”, a wiersz ma taką samą wysokość jak pozostałe

#### Scenario: Poszerzenie okna
- **GIVEN** komentarz skrócony w wąskim oknie
- **WHEN** użytkownik poszerza okno tak, że cały komentarz mieści się w kolumnie
- **THEN** widać cały komentarz bez „…”

#### Scenario: Skrócony znak
- **GIVEN** spot ze znakiem szerszym niż kolumna znaku
- **WHEN** użytkownik klika spot dwukrotnie
- **THEN** New QSO dostaje pełny znak

### Requirement: Pasek przewijania tabeli spotów
Pionowy pasek przewijania tabeli spotów SHALL być przy prawej krawędzi okna i MUST NOT zasłaniać kolumn. Gdy wszystkie spoty mieszczą się na wysokość, tabela MUST NOT zostawiać na niego miejsca.

#### Scenario: Kilka spotów
- **GIVEN** okno Cluster szersze niż suma podstawowych szerokości kolumn i 3 spoty, które mieszczą się na wysokość
- **WHEN** użytkownik patrzy na tabelę
- **THEN** kolumna serwera i tło wierszy kończą się przy prawej krawędzi okna, bez pustego pasa

#### Scenario: Długa lista spotów
- **GIVEN** okno Cluster szersze niż suma podstawowych szerokości kolumn i 200 spotów
- **WHEN** użytkownik patrzy na tabelę
- **THEN** pionowy pasek jest przy prawej krawędzi okna, a kolumna serwera i tło wierszy kończą się tuż przed nim
