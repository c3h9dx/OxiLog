# Spec Delta

## MODIFIED Requirements

### Requirement: Lista spotów
Okno Cluster SHALL pokazywać spoty w tabeli od najnowszych. Tabela ma kolumny: czas UTC, znak DX, częstotliwość, emisja, zgłaszający, komentarz, referencja SOTA, serwer.
- **Kolumna serwer:** MUST zawierać bieżące nazwy serwerów, z których przyszedł spot, w kolejności nadejścia. Ten sam spot z kilku serwerów MUST być jednym wierszem.
- **Szerokość tabeli:** tabela MUST zajmować co najmniej całą szerokość okna. Gdy okno jest szersze niż suma podstawowych szerokości kolumn, nadwyżka MUST być rozdzielona między kolumny proporcjonalnie do ich podstawowych szerokości. Gdy okno jest węższe, tabela MUST dać się przewijać w poziomie.
- **Zakres spotów:** program MUST zachowywać spoty z ostatnich 60 minut, co najwyżej 1000.
- **Linie, które nie są spotami:** MUST trafiać do historii konsoli serwera, z którego przyszły, a nie do tabeli.

#### Scenario: Nowy spot
- **GIVEN** otwarte okno Cluster i połączenie z serwerem
- **WHEN** serwer przysyła linię `DX de SP9XYZ:    14025.0  DL1ABC       CW up 1          1234Z`
- **THEN** na górze tabeli pojawia się spot DL1ABC na 14025,0 kHz, zgłoszony przez SP9XYZ o 12:34 UTC, a tabela ma kolumnę częstotliwości bez osobnej kolumny pasma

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

### Requirement: Stopnie oznaczeń nowości w spotach
W trybie Standard oznaczenia nowości w oknie Cluster SHALL mieć dwa stopnie: czerwony, gdy w bieżącym logu nie ma żadnego pasującego QSO, i pomarańczowy, gdy pasujące QSO są, ale żadne nie jest potwierdzone (potwierdzenie jak w oknie DXCC). Oznaczenia MUST aktualizować się po zapisie, edycji i usunięciu QSO oraz po imporcie potwierdzeń.

#### Scenario: Oznaczenie po zapisie QSO
- **GIVEN** spot JA1ABC na 20M w CW z czerwonym znakiem DX
- **WHEN** użytkownik zapisuje QSO z JA1ABC na 20M w CW
- **THEN** znak DX, częstotliwość i emisja są pomarańczowe

### Requirement: Nowy kraj w spocie
W trybie Standard okno Cluster SHALL wyróżniać tekst znaku DX według QSO z krajem DXCC stacji. Bez listy krajów DXCC znak MUST mieć zwykły kolor tekstu.

#### Scenario: Spot nowego kraju
- **GIVEN** log bez QSO z Japonią
- **WHEN** cluster przysyła spot JA1ABC na 14 025 kHz w CW
- **THEN** znak DX, częstotliwość i emisja są czerwone

#### Scenario: Brak listy krajów
- **GIVEN** lista krajów DXCC jest niedostępna
- **WHEN** cluster przysyła spot JA1ABC
- **THEN** znak DX, częstotliwość i emisja mają zwykły kolor tekstu

### Requirement: Nowe pasmo i emisja w spocie
W trybie Standard okno Cluster SHALL wyróżniać tekst częstotliwości według QSO z krajem stacji na paśmie spotu, a tekst emisji według QSO z tym krajem na paśmie spotu w grupie emisji spotu (CW, fonia, cyfrowe). Dla nowego kraju Cluster MUST oznaczyć również rozpoznane pasmo i emisję na tym paśmie. Oznaczona częstotliwość i emisja MUST mieć pogrubiony tekst. Spot bez emisji MUST NOT mieć oznaczenia emisji.

#### Scenario: Kraj zrobiony, niepotwierdzony
- **GIVEN** log z niepotwierdzonym QSO z Japonią na 40M w CW i bez innych QSO z Japonią
- **WHEN** cluster przysyła spot JA1ABC na 14 025 kHz w CW
- **THEN** znak DX jest pomarańczowy, a częstotliwość i emisja CW są czerwone

#### Scenario: Nowa emisja na paśmie
- **GIVEN** log z potwierdzonym QSO z Japonią na 20M w CW
- **WHEN** cluster przysyła spot JA1ABC na 14 074 kHz z komentarzem FT8
- **THEN** znak DX i częstotliwość mają zwykły kolor tekstu, a napis FT8 jest czerwony i pogrubiony

### Requirement: Nowy szczyt SOTA w spocie
W trybie Standard okno Cluster SHALL wyróżniać tekst referencji SOTA według QSO z referencją SOTA spotu na dowolnym paśmie, niezależnie od wyróżnienia znaku DX i od dostępności listy krajów. Oznaczona referencja SOTA MUST mieć pogrubiony tekst. Spot bez referencji SOTA MUST NOT mieć tego oznaczenia.

#### Scenario: Nowy szczyt SOTA
- **GIVEN** log z potwierdzonymi QSO z krajem OK na wszystkich pasmach i bez QSO z referencją OK/KR-001
- **WHEN** cluster przysyła spot OK1ABC/P z referencją OK/KR-001
- **THEN** znak DX ma zwykły kolor tekstu, a napis OK/KR-001 jest czerwony i pogrubiony

## ADDED Requirements

### Requirement: Tło oznaczeń spotów
W trybie Standard oznaczenia nowości SHALL wyróżniać tekst bez zmiany tła. W trybie Contest oznaczenie nowej stacji SHALL zmieniać kolor tekstu znaku DX, a nowy mnożnik SHALL zmieniać tło całego wiersza. Tło pozostałych spotów MUST wynikać ze zwykłego stylu tabeli i zaznaczenia. Zaznaczenie wiersza z mnożnikiem MUST pozostawać widoczne razem z oznaczeniem mnożnika.

#### Scenario: Oznaczenie nowości w trybie Standard
- **GIVEN** spot oznaczony jako nowy kraj DXCC albo nowa referencja SOTA
- **WHEN** operator przegląda tabelę w trybie Standard i zaznacza ten spot
- **THEN** oznaczenie nowości dotyczy tekstu, a tło reaguje na zaznaczenie tak jak dla zwykłego spotu

#### Scenario: Nowa stacja bez nowego mnożnika w trybie Contest
- **GIVEN** aktywny profil zawodów i spot nowej stacji bez nowego mnożnika
- **WHEN** operator przegląda tabelę w trybie Contest
- **THEN** znak DX ma wyróżniony kolor tekstu, a wiersz ma zwykłe tło

#### Scenario: Zaznaczenie nowego mnożnika w trybie Contest
- **GIVEN** aktywny profil zawodów i spot, który da nowy mnożnik
- **WHEN** operator zaznacza spot w tabeli
- **THEN** cały wiersz ma tło oznaczające mnożnik, a zaznaczenie jest widoczne

#### Scenario: Zapis QSO z mnożnikiem
- **GIVEN** spot z tłem oznaczającym nowy mnożnik w aktywnym profilu zawodów
- **WHEN** operator zapisuje QSO, które zalicza ten mnożnik
- **THEN** wiersz traci tło mnożnika po ponownej ocenie spotu
