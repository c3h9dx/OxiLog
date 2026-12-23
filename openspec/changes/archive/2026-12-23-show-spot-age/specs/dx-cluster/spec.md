# Spec Delta

## ADDED Requirements

### Requirement: Wiek spotu
Tabela spotów SHALL pokazywać wiek spotu w pełnych minutach od czasu UTC spotu, np. „5 min”. Spot młodszy niż minuta, także z czasem późniejszym niż zegar komputera, MUST mieć zamiast liczby „Teraz” (po angielsku „Now”). Wiek w otwartym oknie MUST być aktualny z dokładnością do 30 sekund, także gdy nie przychodzą nowe spoty.

#### Scenario: Wiek w minutach
- **GIVEN** spot z czasem 12:34 UTC
- **WHEN** jest 12:39:30 UTC
- **THEN** w kolumnie „Wiek” przy spocie widać „5 min”, a tabela nie ma kolumny z czasem UTC

#### Scenario: Świeży spot
- **GIVEN** interfejs po polsku i spot z czasem 12:34 UTC
- **WHEN** jest 12:34:59 UTC
- **THEN** w kolumnie „Wiek” widać „Teraz”

#### Scenario: Zegar komputera spóźnia się
- **WHEN** serwer przysyła spot z czasem o 2 minuty późniejszym niż zegar komputera
- **THEN** w kolumnie „Wiek” widać „Teraz”

#### Scenario: Cisza na clusterze
- **GIVEN** otwarte okno Cluster ze spotem, przy którym widać „Teraz”
- **WHEN** przez dwie minuty nie przychodzi nic nowego, a użytkownik nic nie robi
- **THEN** przy spocie widać kolejno „1 min” i „2 min”

## MODIFIED Requirements

### Requirement: Lista spotów
Cluster SHALL pokazywać do 1000 spotów z ostatnich 60 minut od najnowszych. Kolumny obejmują wiek, znak DX, częstotliwość, emisję, zgłaszającego, komentarz, SOTA i serwer. Jeden spot MUST mieć jeden wiersz z bieżącymi nazwami źródeł w kolejności nadejścia. Tabela MUST wypełniać szerokość okna, rozdzielać nadmiar miejsca proporcjonalnie do podstawowych szerokości kolumn i umożliwiać przewijanie poziome przy ich niedoborze. Inne linie MUST trafiać wyłącznie do konsoli ich serwera.

#### Scenario: Nowy spot
- **GIVEN** otwarte okno Cluster i połączenie z serwerem
- **WHEN** serwer przysyła linię `DX de SP9XYZ:    14025.0  DL1ABC       CW up 1          1234Z`
- **THEN** na górze tabeli pojawia się spot DL1ABC na 14025,0 kHz, zgłoszony przez SP9XYZ, a tabela ma kolumnę częstotliwości bez osobnej kolumny pasma

#### Scenario: Stare spoty
- **GIVEN** spot zgłoszony 61 minut temu
- **WHEN** użytkownik patrzy na okno Cluster
- **THEN** spotu nie ma na liście

#### Scenario: Serwer spotu
- **GIVEN** połączenie z serwerami SOTA i GB7DJK
- **WHEN** serwer SOTA przysyła spot OK1ABC/P
- **THEN** w kolumnie serwera przy OK1ABC/P widać „SOTA”

#### Scenario: Ten sam spot z dwóch serwerów
- **GIVEN** połączenie z serwerami SOTA i GB7DJK
- **WHEN** oba serwery przysyłają ten sam spot DL1ABC, najpierw GB7DJK, potem SOTA
- **THEN** w tabeli jest jeden wiersz DL1ABC, a w kolumnie serwera widać „GB7DJK, SOTA”

#### Scenario: Szerokie okno Cluster
- **GIVEN** okno Cluster szersze niż suma podstawowych szerokości kolumn
- **WHEN** użytkownik patrzy na tabelę spotów
- **THEN** ostatnia kolumna kończy się przy prawej krawędzi okna, bez pustego pasa, a zaznaczony spot jest podświetlony na całej szerokości

#### Scenario: Wąskie okno Cluster
- **GIVEN** okno Cluster węższe niż suma podstawowych szerokości kolumn
- **WHEN** użytkownik przewija tabelę w poziomie
- **THEN** widać kolejne kolumny o podstawowych szerokościach, aż do kolumny serwera

### Requirement: Spoty z WSJT-X
OxiLog SHALL wyświetlać w Clusterze nowe dekody odebrane na żywo z rozpoznawalnym znakiem nadającej stacji i znaną częstotliwością. Spot MUST pokazywać wiek, znak, częstotliwość sygnału, znaną emisję i treść dekodu. Kolumna Serwer MUST zawierać „WSJT-X”. Spoty SHALL podlegać obowiązującym filtrom pasma i limitom listy.

#### Scenario: Dekod CQ
- **GIVEN** WSJT-X odbiera FT8 przy częstotliwości radia 14 074 kHz
- **WHEN** wysyła nowy dekod „CQ JA1ABC PM95” z przesunięciem 1 250 Hz
- **THEN** Cluster pokazuje JA1ABC na 14 075,250 kHz w FT8 ze źródłem „WSJT-X”

#### Scenario: Dekod rozmowy dwóch stacji
- **WHEN** nowy dekod zawiera „SP9ABC JA1ABC -12”
- **THEN** spot dotyczy nadającej stacji JA1ABC

#### Scenario: Odtworzenie dekodu
- **WHEN** OxiLog odbiera dekod historyczny albo dekod z odtwarzanego pliku audio
- **THEN** Cluster nie dodaje go jako bieżącego spotu
