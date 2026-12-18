# Spec Delta

## Purpose

Określa okno Cluster (DX Spots): połączenie z serwerem DX Cluster, listę spotów z rozpoznawaniem referencji SOTA oraz przenoszenie spotu do New QSO i radia.

## ADDED Requirements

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
Okno Cluster SHALL pokazywać spoty w tabeli z kolumnami: czas UTC, znak DX, częstotliwość, pasmo, emisja, zgłaszający, komentarz, referencja SOTA; od najnowszych. Program MUST zachowywać spoty z ostatnich 60 minut, co najwyżej 1000. Linie serwera, które nie są spotami, MUST trafiać do podglądu konsoli w oknie, a nie do tabeli.

#### Scenario: Nowy spot
- **GIVEN** otwarte okno Cluster i połączenie z serwerem
- **WHEN** serwer przysyła linię `DX de SP9XYZ:    14025.0  DL1ABC       CW up 1          1234Z`
- **THEN** na górze tabeli pojawia się spot DL1ABC na 14025,0 kHz, pasmo 20M, zgłoszony przez SP9XYZ o 12:34 UTC

#### Scenario: Stare spoty
- **GIVEN** spot zgłoszony 61 minut temu
- **WHEN** użytkownik patrzy na okno Cluster
- **THEN** spotu nie ma na liście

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
Okno Cluster SHALL mieć pole, z którego użytkownik wysyła dowolne polecenie tekstowe (na przykład `sh/dx 30`) do wybranego połączonego serwera. Podgląd konsoli MUST pokazywać linie wszystkich serwerów z nazwą serwera, a spoty z odpowiedzi MUST trafić do tabeli.

#### Scenario: Ostatnie spoty
- **GIVEN** połączenie z serwerem
- **WHEN** użytkownik wysyła polecenie `sh/dx 10`
- **THEN** spoty z odpowiedzi pojawiają się w tabeli bez powtórzeń spotów już widocznych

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
