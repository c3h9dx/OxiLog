# Spec Delta

## MODIFIED Requirements

### Requirement: Lista spotów
Okno Cluster SHALL pokazywać spoty w tabeli od najnowszych. Tabela ma kolumny: czas UTC, znak DX, częstotliwość, pasmo, emisja, zgłaszający, komentarz, referencja SOTA, serwer.
- **Kolumna serwer:** MUST zawierać bieżące nazwy serwerów, z których przyszedł spot, w kolejności nadejścia. Ten sam spot z kilku serwerów MUST być jednym wierszem.
- **Szerokość tabeli:** tabela MUST zajmować co najmniej całą szerokość okna. Gdy okno jest szersze niż suma podstawowych szerokości kolumn, nadwyżka MUST być rozdzielona między kolumny proporcjonalnie do ich podstawowych szerokości. Gdy okno jest węższe, tabela MUST dać się przewijać w poziomie.
- **Zakres spotów:** program MUST zachowywać spoty z ostatnich 60 minut, co najwyżej 1000.
- **Linie, które nie są spotami:** MUST trafiać do historii konsoli serwera, z którego przyszły, a nie do tabeli.

#### Scenario: Nowy spot
- **GIVEN** otwarte okno Cluster i połączenie z serwerem
- **WHEN** serwer przysyła linię `DX de SP9XYZ:    14025.0  DL1ABC       CW up 1          1234Z`
- **THEN** na górze tabeli pojawia się spot DL1ABC na 14025,0 kHz, pasmo 20M, zgłoszony przez SP9XYZ o 12:34 UTC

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

### Requirement: Polecenia do clustera
Okno Cluster SHALL mieć pole, z którego użytkownik wysyła dowolne polecenie tekstowe (na przykład `sh/dx 30`) do serwera wybranego przy polu. Spoty z odpowiedzi MUST trafić do tabeli.
- **Historia serwera:** każdy serwer MUST mieć własną historię konsoli z ostatnimi 500 liniami. Zawiera linie z serwera, wysłane polecenia i komunikaty o łączeniu, bez prefiksu z nazwą serwera.
- **Wybór serwera:** wybór serwera przy polu poleceń MUST jednocześnie ustawiać cel poleceń i przełączać pokazywaną historię na historię tego serwera.
- **Rozłączony serwer:** można wybrać serwer rozłączony, który ma historię. Jego historia MUST być widoczna do zamknięcia programu, ale wysłanie polecenia MUST być niemożliwe.

#### Scenario: Ostatnie spoty
- **GIVEN** połączenie z serwerem
- **WHEN** użytkownik wysyła polecenie `sh/dx 10`
- **THEN** spoty z odpowiedzi pojawiają się w tabeli bez powtórzeń spotów już widocznych

#### Scenario: Przełączenie historii
- **GIVEN** połączenie z serwerami SOTA i GB7DJK, konsola z wybranym GB7DJK, wysłane do niego polecenie `sh/dx 5`
- **WHEN** użytkownik wybiera przy polu poleceń serwer SOTA
- **THEN** konsola pokazuje tylko linie serwera SOTA, a następne polecenie idzie do SOTA; po powrocie do GB7DJK widać jego historię razem z poleceniem `sh/dx 5` i odpowiedzią

#### Scenario: Historia rozłączonego serwera
- **GIVEN** konsola z historią serwera GB7DJK
- **WHEN** użytkownik rozłącza GB7DJK
- **THEN** historię GB7DJK nadal można wybrać i przeczytać, a wysłanie polecenia do niego nie jest możliwe
