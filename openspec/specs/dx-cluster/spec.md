# dx-cluster Specification

## Purpose

Określa okno Cluster (DX Spots): połączenie z serwerem DX Cluster, listę spotów z rozpoznawaniem referencji SOTA oraz przenoszenie spotu do New QSO i radia.

## Requirements

### Requirement: Okno Cluster
Program SHALL udostępniać okno Cluster, które MUST dać się otworzyć i zamknąć z menu Okno i które MUST działać w trybie jednookienkowym i wielookienkowym tak jak pozostałe okna robocze.

#### Scenario: Otwarcie okna Cluster
- **GIVEN** program uruchomiony
- **WHEN** użytkownik wybiera Cluster z menu Okno
- **THEN** program pokazuje okno Cluster, a po ponownym uruchomieniu okno jest otwarte w tym samym miejscu

### Requirement: Połączenie z serwerem DX Cluster
Program SHALL łączyć się po TCP z serwerami z karty Cluster, także z kilkoma naraz, i logować się na każdym znakiem logowania tego serwera, a gdy jest pusty, znakiem stacji aktywnego Profilu QSO. Okno Cluster MUST pokazywać stan połączenia każdego serwera (łączenie, połączone, brak połączenia, rozłączony) i MUST pozwalać połączyć się i rozłączyć ręcznie z każdym serwerem osobno.

#### Scenario: Połączenie i logowanie
- **GIVEN** serwer `dxc.example.org:7300` ze znakiem logowania SP9ABC
- **WHEN** użytkownik łączy się z tym serwerem z okna Cluster
- **THEN** program loguje się znakiem SP9ABC, a okno pokazuje przy tym serwerze stan „połączony” i zaczyna pokazywać spoty

#### Scenario: Dwa serwery naraz
- **GIVEN** na karcie Cluster serwer SOTA i serwer DXSpider
- **WHEN** użytkownik łączy się z oboma
- **THEN** okno pokazuje oba jako połączone, a tabela zawiera spoty z obu serwerów, przy czym ten sam spot otrzymany z obu jest na liście raz

#### Scenario: Rozłączenie jednego serwera
- **GIVEN** połączenie z dwoma serwerami
- **WHEN** użytkownik rozłącza jeden z nich
- **THEN** drugi pozostaje połączony, a program nie łączy się ponownie z rozłączonym

#### Scenario: Brak znaku do logowania
- **GIVEN** serwer bez znaku logowania i brak aktywnego Profilu QSO
- **WHEN** użytkownik próbuje się z nim połączyć
- **THEN** program nie łączy się i wskazuje, że trzeba podać znak logowania na karcie Cluster

### Requirement: Ponowne łączenie z clusterem
Po utracie połączenia z serwerem, które nie zostało przerwane przez użytkownika, program SHALL ponawiać łączenie z tym serwerem z rosnącym odstępem, nie dłuższym niż 60 s, bez komunikatów w oknach i bez wpływu na połączenia z innymi serwerami. Utratę połączenia bez zamknięcia go przez serwer (na przykład po odłączeniu sieci) program MUST wykryć najpóźniej minutę po ostatnich danych z serwera.

#### Scenario: Zerwane połączenie
- **GIVEN** połączenie z serwerem DX Cluster
- **WHEN** serwer zamyka połączenie
- **THEN** okno pokazuje przy tym serwerze brak połączenia, a program sam łączy się z nim ponownie

#### Scenario: Odłączenie sieci
- **GIVEN** połączenie z serwerem DX Cluster
- **WHEN** komputer traci dostęp do sieci na kilka minut
- **THEN** w ciągu minuty okno pokazuje przy tym serwerze brak połączenia, a po powrocie sieci program sam łączy się z nim ponownie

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

### Requirement: Filtr pasm
Okno Cluster SHALL pozwalać ograniczyć listę do wybranych pasm albo do pasma ustawionego w New QSO. Ustawienie filtra MUST być zapamiętane lokalnie.

#### Scenario: Tylko bieżące pasmo
- **GIVEN** spoty na 20M i 40M, w New QSO pasmo 40M, filtr „bieżące pasmo”
- **WHEN** operator przestraja radio na 20M
- **THEN** lista pokazuje tylko spoty z 20M

### Requirement: Emisja spotu
Program SHALL ustalać emisję spotu z komentarza, gdy zawiera nazwę emisji (na przykład CW, SSB, FT8, FT4, RTTY), a w przeciwnym razie z części pasma, w której leży częstotliwość (część telegraficzna: CW, część fonii: SSB). Gdy żadna z reguł nie daje emisji, emisja spotu MUST być pusta.

#### Scenario: FT8 z komentarza
- **WHEN** serwer przysyła spot na 14074,0 kHz z komentarzem „FT8 -12dB”
- **THEN** spot ma emisję FT8

#### Scenario: Emisja z części pasma
- **WHEN** serwer przysyła spot na 14205,0 kHz bez nazwy emisji w komentarzu
- **THEN** spot ma emisję SSB

### Requirement: Referencje SOTA w spotach
Program SHALL rozpoznawać w komentarzu spotu referencję szczytu SOTA w formacie `<przedrostek>/<region>-<numer>` (na przykład `OK/KR-001`, `SP/BZ-001`) i pokazywać ją w kolumnie referencji SOTA. Rozpoznanie MUST działać także dla spotów z clustera SOTA.

#### Scenario: Spot aktywacji SOTA
- **WHEN** serwer przysyła spot OK1ABC/P na 14062,0 kHz z komentarzem „SOTA OK/KR-001 CW”
- **THEN** spot ma referencję SOTA OK/KR-001 i emisję CW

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

### Requirement: Spot do New QSO
Dwukrotne kliknięcie spotu (albo Enter na wybranym spocie) SHALL wpisać do New QSO znak, częstotliwość, pasmo, emisję (gdy znana) i referencję SOTA (gdy jest), czyszcząc pozostałe pola łączności. Gdy radio jest połączone, program MUST przestroić je na częstotliwość i emisję spotu.

#### Scenario: Dwuklik w spot SOTA
- **GIVEN** połączone radio i spot OK1ABC/P, 14062,0 kHz, CW, OK/KR-001
- **WHEN** użytkownik klika spot dwukrotnie
- **THEN** New QSO ma znak OK1ABC/P, częstotliwość 14062,0 kHz, pasmo 20M, emisję CW i referencję SOTA korespondenta OK/KR-001, a radio stoi na 14 062,0 kHz w CW

#### Scenario: Dwuklik bez radia
- **GIVEN** sterowanie radiem wyłączone
- **WHEN** użytkownik klika spot dwukrotnie
- **THEN** pola New QSO są wypełnione, a program nie zgłasza błędu

### Requirement: Karta Cluster w Ustawieniach
Okno Ustawień SHALL mieć kartę Cluster z listą serwerów, którą użytkownik MUST móc zmieniać: dodawać własne serwery, poprawiać nazwę, adres, port i znak logowania oraz usuwać serwery. Każdy serwer MUST mieć ustawienie „łącz przy starcie” (domyślnie wyłączone). Lista MUST zawierać na początku co najmniej jeden serwer SOTA i jeden ogólny, które użytkownik może zmienić albo usunąć.

#### Scenario: Dodanie serwera
- **WHEN** użytkownik dodaje na karcie Cluster serwer z nazwą, adresem i portem
- **THEN** serwer pojawia się w oknie Cluster i da się z nim połączyć, a po ponownym uruchomieniu programu jest na liście

#### Scenario: Zmiana serwera
- **GIVEN** połączenie z serwerem z listy
- **WHEN** użytkownik zmienia jego adres albo port na karcie Cluster
- **THEN** program rozłącza się z tym serwerem i łączy według nowych ustawień

#### Scenario: Łączenie przy starcie
- **GIVEN** dwa serwery z włączonym „łącz przy starcie”
- **WHEN** użytkownik uruchamia program z otwartym logiem
- **THEN** program łączy się z oboma serwerami

### Requirement: Stopnie oznaczeń nowości w spotach
Oznaczenia nowości w oknie Cluster SHALL mieć dwa stopnie: czerwony, gdy w bieżącym logu nie ma żadnego pasującego QSO, i pomarańczowy, gdy pasujące QSO są, ale żadne nie jest potwierdzone (potwierdzenie jak w oknie DXCC). Oznaczenia MUST aktualizować się po zapisie, edycji i usunięciu QSO oraz po imporcie potwierdzeń.

#### Scenario: Oznaczenie po zapisie QSO
- **GIVEN** spot JA1ABC na 20M w CW z czerwonym wierszem
- **WHEN** użytkownik zapisuje QSO z JA1ABC na 20M w CW
- **THEN** cały wiersz spotu jest pomarańczowy, a komórki pasma i emisji nie mają czerwonego oznaczenia

### Requirement: Nowy kraj w spocie
Okno Cluster SHALL wyróżniać cały wiersz spotu według QSO z krajem DXCC stacji. Bez listy krajów DXCC wiersz MUST NOT być wyróżniany.

#### Scenario: Spot nowego kraju
- **GIVEN** log bez QSO z Japonią
- **WHEN** cluster przysyła spot JA1ABC na 14 025 kHz w CW
- **THEN** cały wiersz spotu jest czerwony, a komórki pasma i emisji nie mają osobnego oznaczenia

#### Scenario: Brak listy krajów
- **GIVEN** lista krajów DXCC jest niedostępna
- **WHEN** cluster przysyła spot JA1ABC
- **THEN** wiersz, pasmo i emisja są bez oznaczeń

### Requirement: Nowe pasmo i emisja w spocie
Okno Cluster SHALL wyróżniać komórkę pasma według QSO z krajem stacji na paśmie spotu, a komórkę emisji według QSO z tym krajem na paśmie spotu w grupie emisji spotu (CW, fonia, cyfrowe). Gdy cały wiersz jest czerwony, te komórki MUST NOT mieć osobnego oznaczenia. Spot bez emisji MUST NOT mieć oznaczenia emisji.

#### Scenario: Kraj zrobiony, niepotwierdzony
- **GIVEN** log z niepotwierdzonym QSO z Japonią na 40M w CW i bez innych QSO z Japonią
- **WHEN** cluster przysyła spot JA1ABC na 14 025 kHz w CW
- **THEN** cały wiersz jest pomarańczowy, a komórki pasma 20M i emisji CW są czerwone

#### Scenario: Nowa emisja na paśmie
- **GIVEN** log z potwierdzonym QSO z Japonią na 20M w CW
- **WHEN** cluster przysyła spot JA1ABC na 14 074 kHz z komentarzem FT8
- **THEN** wiersz i komórka pasma nie są wyróżnione, a komórka emisji jest czerwona

### Requirement: Nowy szczyt SOTA w spocie
Okno Cluster SHALL wyróżniać komórkę SOTA według QSO z referencją SOTA spotu na dowolnym paśmie, niezależnie od wyróżnienia wiersza i od dostępności listy krajów. Spot bez referencji SOTA MUST NOT mieć tego oznaczenia.

#### Scenario: Nowy szczyt SOTA
- **GIVEN** log z potwierdzonymi QSO z krajem OK na wszystkich pasmach i bez QSO z referencją OK/KR-001
- **WHEN** cluster przysyła spot OK1ABC/P z referencją OK/KR-001
- **THEN** wiersz nie jest wyróżniony, a komórka SOTA jest czerwona
