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
Cluster SHALL pokazywać do 1000 spotów z ostatnich 60 minut od najnowszych. Kolumny obejmują czas UTC, znak DX, częstotliwość, emisję, zgłaszającego, komentarz, SOTA i serwer. Jeden spot MUST mieć jeden wiersz z bieżącymi nazwami źródeł w kolejności nadejścia. Tabela MUST wypełniać szerokość okna, rozdzielać nadmiar miejsca proporcjonalnie do podstawowych szerokości kolumn i umożliwiać przewijanie poziome przy ich niedoborze. Inne linie MUST trafiać wyłącznie do konsoli ich serwera.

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
Cluster SHALL mieć pole dowolnych poleceń tekstowych. Wybór serwera MUST ustawiać cel poleceń i pokazywać jego ostatnie 500 linii konsoli, w tym odpowiedzi, polecenia i komunikaty o łączeniu bez prefiksu nazwy. Spoty z odpowiedzi MUST trafiać do tabeli. Historię rozłączonego serwera MUST dać się wybrać i czytać do zamknięcia programu. Wysyłanie do niego MUST być zablokowane.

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

### Requirement: Oznaczenia spotów w trybie Contest
W trybie Contest okno Cluster SHALL zamiast oznaczeń nowości DXCC wyróżniać komórkę znaku, gdy z tą stacją nie ma QSO w aktywnym profilu zawodów według reguły duplikatu z definicji (dla pasma i emisji spotu), a cały wiersz, gdy łączność da nowy mnożnik. Band Map SHALL używać tych samych oznaczeń w kolorze podpisu.

#### Scenario: Nowa stacja bez mnożnika
- **GIVEN** zawody CQ WW, w profilu QSO z Niemcami i strefą 14 na 20M, bez QSO z DL2XYZ
- **WHEN** cluster przysyła spot DL2XYZ na 14 025 kHz
- **THEN** komórka znaku jest wyróżniona, a wiersz nie

#### Scenario: Nowy mnożnik
- **GIVEN** zawody CQ WW, bez QSO z Japonią na 20M w profilu
- **WHEN** cluster przysyła spot JA1ABC na 14 025 kHz
- **THEN** cały wiersz jest wyróżniony

#### Scenario: Duplikat
- **GIVEN** zawody CQ WW, w profilu QSO z DL2XYZ na 20M
- **WHEN** cluster przysyła spot DL2XYZ na 14 030 kHz
- **THEN** ani znak, ani wiersz nie są wyróżnione

### Requirement: Mnożnik spotu
Mnożnik spotu w trybie Contest SHALL być oceniany ze znaku (kraj, kontynent, strefa z listy krajów DXCC) albo z wartości wymiany z wcześniejszego QSO z tą stacją w tych zawodach. Gdy wartości nie da się ustalić, wiersz MUST NOT być wyróżniony.

#### Scenario: Mnożnik z wcześniejszej wymiany
- **GIVEN** zawody ARRL DX dla stacji spoza USA i Kanady, QSO z W1AW na 40M z wymianą CT, bez QSO ze stanem CT na 20M
- **WHEN** cluster przysyła spot W1AW na 14 025 kHz
- **THEN** cały wiersz jest wyróżniony

#### Scenario: Nieznana wartość mnożnika
- **GIVEN** zawody ARRL DX dla stacji spoza USA i Kanady, bez QSO z K1XYZ
- **WHEN** cluster przysyła spot K1XYZ
- **THEN** komórka znaku jest wyróżniona, a wiersz nie, bo stan nie jest znany

#### Scenario: Klasyfikacja CQ WW w spocie
- **GIVEN** w aktywnym profilu CQ WW zaliczono Włochy na 20M, ale nie podmiot IG9/IH9
- **WHEN** Cluster otrzymuje spot stacji IG9 rozpoznanej jako podmiot IG9/IH9 na 20M
- **THEN** spot otrzymuje oznaczenie nowego mnożnika

#### Scenario: Nieznana wymiana IARU HF
- **GIVEN** w aktywnym profilu IARU HF brak wcześniejszej wymiany z daną stacją
- **WHEN** Cluster otrzymuje jej spot i ze znaku da się ustalić jedynie przybliżoną strefę ITU
- **THEN** program nie wyróżnia tła jako nowego mnożnika na podstawie samej podpowiedzi strefy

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

### Requirement: Spoty z WSJT-X
OxiLog SHALL wyświetlać w Clusterze nowe dekody odebrane na żywo z rozpoznawalnym znakiem nadającej stacji i znaną częstotliwością. Spot MUST pokazywać czas UTC, znak, częstotliwość sygnału, znaną emisję i treść dekodu. Kolumna Serwer MUST zawierać „WSJT-X”. Spoty SHALL podlegać obowiązującym filtrom pasma i limitom listy.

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

### Requirement: Widoczność spotów WSJT-X
Obok przełączników serwerów w oknie Cluster program SHALL udostępniać zapamiętywany przełącznik widoczności „WSJT-X”. Ukrycie źródła MUST wyłączyć z tabeli spoty pochodzące wyłącznie z WSJT-X. Wiersz mający widoczne źródło TCP pozostaje dostępny z nazwami widocznych źródeł. Przełącznik dotyczy wyłącznie widoku Cluster.

#### Scenario: Ukrycie spotów przy działającej integracji
- **GIVEN** w tabeli są spoty z WSJT-X i z serwera TCP
- **WHEN** operator wyłącza widoczność „WSJT-X”
- **THEN** znikają wiersze pochodzące tylko z WSJT-X, a odbiór wiadomości UDP, zapis QSO i odsyłanie wyróżnień działają dalej
