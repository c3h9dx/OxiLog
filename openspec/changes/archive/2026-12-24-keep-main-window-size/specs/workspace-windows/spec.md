# Zmiany specyfikacji

## ADDED Requirements

### Requirement: Rozmiar okna głównego przy zmianie ramek
W trybie jednookienkowym upuszczenie, otwarcie i zamknięcie ramki MUST NOT zmieniać rozmiaru okna głównego. Zmiana trybu pracy i otwarcie logu MUST NOT powiększać okna ponad rozmiar zapisany dla danego trybu.

#### Scenario: Upuszczenie ramki obok Mapy
- **GIVEN** tryb jednookienkowy, okno główne 1000 × 700 px i Mapa zajmująca prawą połowę okna
- **WHEN** użytkownik upuszcza ramkę Log na lewej krawędzi Mapy
- **THEN** okno główne ma nadal 1000 × 700 px, a Log jest po lewej stronie Mapy

#### Scenario: Otwarcie Mapy w ciasnym układzie
- **GIVEN** tryb jednookienkowy, okno główne 700 × 400 px z kilkoma ramkami
- **WHEN** użytkownik otwiera Mapę z menu Okno
- **THEN** Mapa pojawia się jako ramka, a okno główne ma nadal 700 × 400 px

#### Scenario: Zmiana trybu pracy
- **GIVEN** tryb jednookienkowy, okno 1400 × 900 px w trybie Standard i zapisany układ Contest z Mapą w oknie 900 × 600 px
- **WHEN** operator przechodzi w tryb Contest
- **THEN** okno główne ma 900 × 600 px

### Requirement: Miejsce dla Mapy po zmianie ramek
Gdy po upuszczeniu, otwarciu albo zamknięciu ramki Mapa jest mniejsza niż jej minimum (`map-view`), program SHALL przesunąć granice ramek tak, żeby je miała. Granice MUST przesunąć się tylko o brakujące miejsce, a inne ramki MUST NOT zejść przez to poniżej 120 px. Gdy to nie wystarcza, Mapa MUST dostać tyle miejsca, ile się da, a układ ramek MUST pozostać taki, jaki wybrał użytkownik.

#### Scenario: Miejsce kosztem sąsiada
- **GIVEN** okno główne 1000 × 700 px i Mapa zajmująca prawą połowę okna
- **WHEN** użytkownik upuszcza ramkę Log na lewej krawędzi Mapy
- **THEN** mapa ma co najmniej 300 × 150 px, a pozostałe ramki co najmniej 120 px szerokości

#### Scenario: Wystarczające miejsce
- **GIVEN** okno główne, w którym Mapa po podziale nadal ma co najmniej 300 × 150 px
- **WHEN** użytkownik upuszcza na jej krawędzi inną ramkę
- **THEN** obie ramki mają po połowie miejsca, a pozostałe granice się nie przesuwają

#### Scenario: Brak miejsca
- **GIVEN** okno główne 520 px szerokości z trzema ramkami obok siebie, w tym Mapą
- **WHEN** użytkownik upuszcza między nimi czwartą ramkę
- **THEN** ramka jest w wybranym miejscu, a mapa ma mniej niż 300 px szerokości
