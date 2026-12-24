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
- **THEN** program loguje się znakiem SP9ABC, a okno pokazuje przy tym serwerze ikonkę połączenia i zaczyna pokazywać spoty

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

### Requirement: Filtr pasm
Okno Cluster SHALL pozwalać ograniczyć listę do wybranych pasm albo do pasma ustawionego w New QSO. Ustawienie filtra MUST być zapamiętane lokalnie.

#### Scenario: Tylko bieżące pasmo
- **GIVEN** spoty na 20M i 40M, w New QSO pasmo 40M, filtr „bieżące pasmo”
- **WHEN** operator przestraja radio na 20M
- **THEN** lista pokazuje tylko spoty z 20M

### Requirement: Emisja spotu
Program SHALL ustalać emisję spotu z komentarza, gdy zawiera nazwę emisji (na przykład CW, SSB, FT8, FT4, RTTY), potem z emisji przyjętej z danych JSON serwera, a w przeciwnym razie z częstotliwości: najpierw według typowych częstotliwości FT8 i FT4, potem według segmentu pasma z karty Pasma i emisje. Gdy żadna z reguł nie daje emisji, emisja spotu MUST być pusta.

#### Scenario: FT8 z komentarza
- **WHEN** serwer przysyła spot na 14074,0 kHz z komentarzem „FT8 -12dB”
- **THEN** spot ma emisję FT8

#### Scenario: Emisja z części pasma
- **WHEN** serwer przysyła spot na 14205,0 kHz bez nazwy emisji w komentarzu
- **THEN** spot ma emisję SSB

#### Scenario: Pasmo spoza tabeli QRG
- **WHEN** serwer przysyła spot na 432 200,0 kHz bez nazwy emisji w komentarzu
- **THEN** emisja spotu jest pusta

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
Dwukrotne kliknięcie spotu (albo Enter na wybranym spocie) SHALL wpisać do New QSO znak, częstotliwość, pasmo, emisję (gdy znana) i referencję SOTA (gdy jest), czyszcząc pozostałe pola łączności. Gdy radio jest połączone, program MUST przestroić je na częstotliwość i emisję spotu. Spot z emisją DIGI MUST NOT zmieniać emisji w New QSO ani w radiu.

#### Scenario: Dwuklik w spot SOTA
- **GIVEN** połączone radio i spot OK1ABC/P, 14062,0 kHz, CW, OK/KR-001
- **WHEN** użytkownik klika spot dwukrotnie
- **THEN** New QSO ma znak OK1ABC/P, częstotliwość 14062,0 kHz, pasmo 20M, emisję CW i referencję SOTA korespondenta OK/KR-001, a radio stoi na 14 062,0 kHz w CW

#### Scenario: Dwuklik bez radia
- **GIVEN** sterowanie radiem wyłączone
- **WHEN** użytkownik klika spot dwukrotnie
- **THEN** pola New QSO są wypełnione, a program nie zgłasza błędu

#### Scenario: Spot z emisją DIGI
- **GIVEN** połączone radio, emisja RTTY w New QSO i spot DL1ABC na 14 085,0 kHz z emisją DIGI
- **WHEN** użytkownik klika spot dwukrotnie
- **THEN** New QSO ma znak DL1ABC, częstotliwość 14 085,0 kHz i emisję RTTY, a radio zmienia tylko częstotliwość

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
W trybie Contest okno Cluster SHALL zamiast oznaczeń nowości DXCC wyróżniać komórkę znaku, gdy stacja da punkty w aktywnym profilu zawodów, a cały wiersz, gdy łączność da nowy mnożnik. Oba oznaczenia MUST być niezależne: mnożnik wart 0 punktów wyróżnia tylko wiersz. Znak duplikatu według reguły aktywnych zawodów SHALL być szary, a jego wiersz MUST NOT być wyróżniony. Band Map SHALL używać tych samych oznaczeń: koloru podpisu dla punktów i duplikatu oraz ramki dla mnożnika.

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
- **THEN** znak DL2XYZ jest szary, pozostałe komórki mają zwykły kolor, a wiersz zwykłe tło

#### Scenario: Mnożnik bez punktów
- **GIVEN** zawody CQ WW, stacja z Polski, bez QSO z Polską na 20M w profilu
- **WHEN** cluster przysyła spot SP5XYZ na 14 025 kHz
- **THEN** wiersz jest wyróżniony, a znak ma zwykły kolor tekstu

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
W trybie Standard oznaczenia nowości SHALL wyróżniać tekst bez zmiany tła. W trybie Contest oznaczenie stacji dającej punkty SHALL zmieniać kolor tekstu znaku DX na czerwony, a nowy mnożnik SHALL zmieniać tło całego wiersza na zielone. Tło pozostałych spotów MUST wynikać ze zwykłego stylu tabeli i zaznaczenia. Zaznaczenie wiersza z mnożnikiem MUST pozostawać widoczne razem z oznaczeniem mnożnika.

#### Scenario: Oznaczenie nowości w trybie Standard
- **GIVEN** spot oznaczony jako nowy kraj DXCC albo nowa referencja SOTA
- **WHEN** operator przegląda tabelę w trybie Standard i zaznacza ten spot
- **THEN** oznaczenie nowości dotyczy tekstu, a tło reaguje na zaznaczenie tak jak dla zwykłego spotu

#### Scenario: Nowa stacja bez nowego mnożnika w trybie Contest
- **GIVEN** aktywny profil zawodów i spot nowej stacji, która da punkty, bez nowego mnożnika
- **WHEN** operator przegląda tabelę w trybie Contest
- **THEN** znak DX ma czerwony tekst, a wiersz ma zwykłe tło

#### Scenario: Zaznaczenie nowego mnożnika w trybie Contest
- **GIVEN** aktywny profil zawodów i spot, który da nowy mnożnik
- **WHEN** operator zaznacza spot w tabeli
- **THEN** cały wiersz ma tło oznaczające mnożnik, a zaznaczenie jest widoczne

#### Scenario: Zapis QSO z mnożnikiem
- **GIVEN** spot z tłem oznaczającym nowy mnożnik w aktywnym profilu zawodów
- **WHEN** operator zapisuje QSO, które zalicza ten mnożnik
- **THEN** wiersz traci tło mnożnika po ponownej ocenie spotu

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

### Requirement: Widoczność spotów WSJT-X
Obok przełączników serwerów w oknie Cluster program SHALL udostępniać zapamiętywany przełącznik widoczności „WSJT-X”. Ukrycie źródła MUST wyłączyć z tabeli spoty pochodzące wyłącznie z WSJT-X. Wiersz mający widoczne źródło TCP pozostaje dostępny z nazwami widocznych źródeł. Przełącznik dotyczy wyłącznie widoku Cluster.

#### Scenario: Ukrycie spotów przy działającej integracji
- **GIVEN** w tabeli są spoty z WSJT-X i z serwera TCP
- **WHEN** operator wyłącza widoczność „WSJT-X”
- **THEN** znikają wiersze pochodzące tylko z WSJT-X, a odbiór wiadomości UDP, zapis QSO i odsyłanie wyróżnień działają dalej

### Requirement: Częstotliwości FT8 i FT4 spotów
Spot bez podanej emisji, leżący od typowej częstotliwości radia dla FT8 albo FT4 do 3 kHz powyżej, SHALL dostać tę emisję, także w segmencie fonii. Gdy pasuje kilka częstotliwości, MUST decydować najwyższa z nich, która nie przekracza częstotliwości spotu.

#### Scenario: FT8 w segmencie fonii
- **GIVEN** domyślne granice pasm
- **WHEN** serwer przysyła spot na 7 074,0 kHz bez nazwy emisji w komentarzu
- **THEN** spot ma emisję FT8

#### Scenario: Sąsiednie częstotliwości FT8 i FT4
- **WHEN** serwer przysyła bez nazwy emisji w komentarzu spoty na 3 574,0 kHz i 3 575,5 kHz
- **THEN** pierwszy ma emisję FT8, a drugi FT4

#### Scenario: Komentarz ważniejszy od częstotliwości
- **WHEN** serwer przysyła spot na 7 075,0 kHz z komentarzem „SSB 59”
- **THEN** spot ma emisję SSB

### Requirement: Emisja spotu z segmentu pasma
Spot, którego emisji nie podaje komentarz, przyjęte dane JSON serwera, WSJT-X ani typowa częstotliwość FT8 lub FT4, SHALL dostać emisję z segmentu pasma na karcie Pasma i emisje: CW, DIGI dla segmentu cyfrowego albo SSB dla fonii. Częstotliwość na granicy segmentów MUST należeć do wyższego niepustego segmentu, a koniec pasma do ostatniego niepustego. DIGI oznacza nieznaną emisję cyfrową. Zmiana granic MUST od razu zmieniać emisję spotów z listy.

#### Scenario: Trzy segmenty
- **GIVEN** domyślne granice pasm
- **WHEN** serwer przysyła bez nazwy emisji w komentarzu spoty na 7 039,9 kHz, 7 040,0 kHz i 7 060,0 kHz
- **THEN** mają kolejno emisje CW, DIGI i SSB

#### Scenario: Pusty segment
- **GIVEN** domyślne granice 30M bez segmentu fonii
- **WHEN** serwer przysyła spot na 10 150,0 kHz bez nazwy emisji w komentarzu
- **THEN** spot ma emisję DIGI

#### Scenario: Duplikat na częstotliwości bez nazwy emisji
- **GIVEN** zawody SP DX z regułą jednego QSO na paśmie i emisji, QSO z DL1ABC na 40M w SSB
- **WHEN** serwer przysyła spot DL1ABC na 7 199,0 kHz bez nazwy emisji w komentarzu
- **THEN** znak DL1ABC nie jest wyróżniony, a skok po stacjach Band Mapy go pomija

#### Scenario: Emisja cyfrowa w zawodach
- **GIVEN** zawody dopuszczające tylko RTTY, bez QSO z DL1ABC
- **WHEN** serwer przysyła spot DL1ABC na 14 085,0 kHz bez nazwy emisji w komentarzu
- **THEN** spot ma emisję DIGI i jest oznaczony jak nowa stacja w RTTY

### Requirement: Spoty poza granicami pasm
Okno Cluster SHALL ukrywać spoty z częstotliwością poza granicami pasma z karty Pasma i emisje, niezależnie od źródła. Spot dokładnie na początku albo końcu pasma MUST być widoczny. Ukryty spot MUST pozostać na liście programu do wygaśnięcia i pojawić się od razu po poszerzeniu granic. Spoty z pasm spoza tabeli MUST być widoczne zawsze.

#### Scenario: Spot powyżej końca pasma
- **GIVEN** domyślne granice 40M z końcem 7200
- **WHEN** serwer przysyła spoty na 7 200,0 kHz i 7 225,0 kHz
- **THEN** okno Cluster pokazuje tylko spot na 7 200,0 kHz

#### Scenario: Poszerzenie granic
- **GIVEN** spot K1ABC na 7 225,0 kHz sprzed 10 minut, ukryty przez koniec pasma 7200
- **WHEN** użytkownik ustawia koniec 40M na 7300
- **THEN** K1ABC jest od razu w oknie Cluster

#### Scenario: Zawężenie granic
- **GIVEN** spot DL1ABC na 3 790,0 kHz widoczny w oknie Cluster
- **WHEN** użytkownik ustawia koniec 80M na 3775
- **THEN** DL1ABC znika z okna Cluster

### Requirement: Punkty spotu
W trybie Contest stacja SHALL być oznaczona jako dająca punkty, gdy nie jest duplikatem według reguły zawodów dla pasma i emisji spotu, zawody dopuszczają tę łączność, a punktacja z definicji daje dla niej więcej niż 0 punktów. Gdy punktów nie da się ustalić, stacja spełniająca pozostałe warunki MUST być oznaczona jako dająca punkty.

#### Scenario: Własny kraj bez punktów
- **GIVEN** zawody CQ WW, stacja z Polski, w profilu zaliczona Polska i strefa 15 na 20M, bez QSO z SP5XYZ
- **WHEN** cluster przysyła spot SP5XYZ na 14 025 kHz
- **THEN** SP5XYZ nie ma żadnego oznaczenia

#### Scenario: Definicja bez punktacji
- **GIVEN** zawody, których definicja nie ma punktacji, bez QSO z DL1ABC
- **WHEN** cluster przysyła spot DL1ABC na dozwolonym paśmie i w dozwolonej emisji
- **THEN** DL1ABC jest oznaczony jako stacja dająca punkty

#### Scenario: Punkty zależne od nieznanej wymiany
- **GIVEN** zawody IARU HF i spot stacji, której odebrana wymiana nie jest znana
- **WHEN** punktów nie da się ustalić bez tej wymiany
- **THEN** stacja jest oznaczona jako dająca punkty

### Requirement: Czytelność znaku duplikatu
Szary kolor znaku duplikatu w oknie Cluster MUST być czytelny na zwykłym, naprzemiennym i zaznaczonym wierszu oraz MUST różnić się od zwykłego koloru tekstu, w jasnym i ciemnym wyglądzie.

#### Scenario: Zaznaczony duplikat
- **GIVEN** duplikat w tabeli w ciemnym wyglądzie
- **WHEN** operator zaznacza jego wiersz
- **THEN** szary znak stacji nadal jest czytelny, a zaznaczenie widoczne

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

### Requirement: Lista i pola serwera obok siebie
Karta Cluster SHALL mieć po lewej listę serwerów z nazwą i adresem oraz polecenie dodania serwera, a po prawej pola wybranego serwera i polecenie jego usunięcia. Lista i pola MUST przewijać się niezależnie, a polecenia MUST być widoczne bez przewijania. Wybór serwera na liście MUST NOT łączyć z nim ani go rozłączać.

#### Scenario: Wybór serwera
- **GIVEN** połączenie z pierwszym z dwóch serwerów na liście
- **WHEN** użytkownik klika na liście drugi serwer
- **THEN** po prawej są pola drugiego serwera, lista jest nadal widoczna, a połączenie z pierwszym trwa

#### Scenario: Wiele serwerów
- **GIVEN** lista z 40 serwerami
- **WHEN** użytkownik przewija listę
- **THEN** pola i polecenia pozostają na miejscu

### Requirement: Serwer pokazany na karcie Cluster
Po pierwszym wejściu na kartę Cluster program SHALL pokazać pola pierwszego serwera z listy. Dodany serwer MUST być od razu wybrany, a po usunięciu MUST być wybrany sąsiedni. Gdy lista jest pusta, karta MUST zachęcać do dodania serwera.

#### Scenario: Wejście na kartę
- **WHEN** użytkownik po uruchomieniu programu otwiera kartę Cluster
- **THEN** pierwszy serwer jest wyróżniony na liście, a po prawej są jego pola

#### Scenario: Dodanie serwera na karcie
- **WHEN** użytkownik wybiera dodanie serwera
- **THEN** nowy serwer jest wyróżniony na liście, a po prawej są jego pola

#### Scenario: Usunięcie ostatniego serwera
- **GIVEN** lista z jednym serwerem
- **WHEN** użytkownik go usuwa
- **THEN** lista jest pusta, a karta zachęca do dodania serwera

### Requirement: Ikonka stanu serwera
Okno Cluster SHALL pokazywać stan włączonego serwera ikonką obok nazwy, o innym kształcie dla każdego stanu: połączony, łączenie, brak połączenia z ponawianiem. Dymek nad ikonką MUST podawać stan słowami. Wyłączony serwer MUST mieć tylko puste pole wyboru, bez ikonki. Zmiana stanu MUST NOT przesuwać pozostałych elementów paska.

#### Scenario: Przebieg łączenia
- **GIVEN** wyłączony serwer SOTA bez ikonki
- **WHEN** użytkownik zaznacza SOTA, a serwer przyjmuje połączenie
- **THEN** obok nazwy jest najpierw pusty pomarańczowy okrąg, a potem pełna zielona kropka, i żadna nazwa na pasku nie zmienia położenia

#### Scenario: Zerwane połączenie w pasku
- **GIVEN** połączone serwery SOTA i GB7DJK
- **WHEN** serwer SOTA zamyka połączenie
- **THEN** SOTA ma czerwony trójkąt z wykrzyknikiem, a GB7DJK nadal zieloną kropkę

#### Scenario: Stan słowami
- **GIVEN** serwer, z którym program ponawia łączenie
- **WHEN** użytkownik wskazuje jego ikonkę kursorem
- **THEN** dymek mówi, że połączenia brak i program je ponawia

### Requirement: Menu podręczne tabeli spotów
Naciśnięcie prawego przycisku myszy na tabeli spotów poza jej nagłówkiem, także na pustej tabeli, SHALL otwierać przy kursorze menu z poleceniem „Wyczyść wszystkie spoty”. Nagłówek tabeli MUST NOT otwierać menu. Menu MUST mieścić się w obszarze tabeli. Prawy przycisk MUST NOT zmieniać zaznaczenia spotu ani New QSO, ani przestrajać radia. Gdy program nie ma żadnego spotu, polecenie MUST być nieaktywne.

#### Scenario: Otwarcie menu na spocie
- **GIVEN** połączone radio, zaznaczony spot DL1ABC i spot OK1XYZ w tabeli
- **WHEN** operator naciska prawy przycisk na wierszu OK1XYZ
- **THEN** przy kursorze pojawia się menu z aktywnym poleceniem „Wyczyść wszystkie spoty”, zaznaczony zostaje DL1ABC, a radio i New QSO się nie zmieniają

#### Scenario: Nagłówek tabeli
- **WHEN** operator naciska prawy przycisk na nagłówku kolumny „Zgłaszający”
- **THEN** menu się nie otwiera

#### Scenario: Menu przy krawędzi tabeli
- **WHEN** operator naciska prawy przycisk w prawym dolnym rogu tabeli
- **THEN** całe menu jest widoczne

#### Scenario: Wszystkie spoty ukryte filtrem
- **GIVEN** spoty tylko na 40M i filtr pasm ustawiony na 20M, więc tabela jest pusta
- **WHEN** operator naciska prawy przycisk w miejscu tabeli
- **THEN** polecenie „Wyczyść wszystkie spoty” jest aktywne

#### Scenario: Brak spotów
- **GIVEN** program nie ma żadnego spotu
- **WHEN** operator otwiera menu
- **THEN** polecenie „Wyczyść wszystkie spoty” jest nieaktywne

### Requirement: Zamykanie menu tabeli spotów
Menu SHALL zamykać się po wybraniu polecenia, po kliknięciu poza nim w tabeli spotów i po naciśnięciu Esc w oknie, w którym jest Cluster. Zamknięcie bez wyboru polecenia MUST NOT usuwać spotów, zmieniać zaznaczenia ani New QSO.

#### Scenario: Kliknięcie obok menu
- **GIVEN** otwarte menu tabeli spotów
- **WHEN** operator klika inny wiersz tabeli
- **THEN** menu się zamyka, a spoty i zaznaczenie się nie zmieniają

#### Scenario: Esc przy wpisanym znaku
- **GIVEN** tryb jednookienkowy, znak DL1ABC w New QSO i otwarte menu tabeli spotów
- **WHEN** operator naciska Esc
- **THEN** menu się zamyka, a znak DL1ABC zostaje w New QSO

### Requirement: Czyszczenie wszystkich spotów
Polecenie „Wyczyść wszystkie spoty” SHALL usuwać z programu wszystkie spoty, które ma on w chwili wyboru, ze wszystkich pasm i źródeł, także ukryte filtrem lub granicami pasm. Spoty MUST zniknąć również z Band Mapy i z wyróżnień okna DX-pedition. Połączenia z serwerami, filtry i konsola MUST pozostać bez zmian.

#### Scenario: Czyszczenie przy włączonym filtrze
- **GIVEN** spoty na 20M i 40M, spot z WSJT-X i filtr pasm ustawiony na 20M
- **WHEN** operator wybiera „Wyczyść wszystkie spoty”, a potem ustawia filtr na wszystkie pasma
- **THEN** tabela jest pusta, a filtr pasm i połączenia z serwerami działają jak przedtem

#### Scenario: Inne okna po czyszczeniu
- **GIVEN** spot 5X7W na skali Band Mapy i ekspedycja 5X7W wyróżniona w oknie DX-pedition
- **WHEN** operator wybiera „Wyczyść wszystkie spoty”
- **THEN** 5X7W znika ze skali, a ekspedycja traci wyróżnienie spotu

### Requirement: Spoty po czyszczeniu
Spoty odebrane po czyszczeniu SHALL trafiać na listę tak jak na początku pracy programu. Spot usunięty czyszczeniem i przysłany ponownie MUST wrócić na listę, jeśli nie jest starszy niż 60 minut. Tabela MUST pokazywać nowe spoty od góry, niezależnie od przewinięcia sprzed czyszczenia.

#### Scenario: Odtworzenie listy przez sh/dx
- **GIVEN** spot DL1ABC sprzed 10 minut usunięty poleceniem „Wyczyść wszystkie spoty”
- **WHEN** odpowiedź na `sh/dx` przynosi ten sam spot
- **THEN** DL1ABC jest w tabeli z wiekiem „10 min”

#### Scenario: Przewinięta lista
- **GIVEN** lista 200 spotów przewinięta na sam dół
- **WHEN** operator wybiera „Wyczyść wszystkie spoty”, a potem cluster przysyła 100 spotów
- **THEN** tabela pokazuje od góry najnowsze spoty, bez pustego miejsca

### Requirement: Okno Spot
Program SHALL wysyłać spot wyłącznie z okna Spot, po wybraniu „Wyślij” albo naciśnięciu Entera. Okno MUST pokazywać znak, częstotliwość i komentarz, które można poprawić, oraz serwer i znak zgłaszającego. Esc i „Anuluj” MUST zamykać okno bez wysłania. Późniejsza zmiana New QSO albo częstotliwości radia MUST NOT zmieniać danych w otwartym oknie.

#### Scenario: Wysłanie po podglądzie
- **GIVEN** serwer GB7DJK gotowy do przyjęcia spotu i okno Spot ze znakiem OK1ABC/P, częstotliwością 14062,0 kHz i komentarzem „CW SOTA OK/KR-001”
- **WHEN** operator naciska Enter
- **THEN** serwer dostaje linię `dx 14062.0 OK1ABC/P CW SOTA OK/KR-001`, okno się zamyka, a pasek stanu podaje znak i serwer, do którego wysłano spot

#### Scenario: Rezygnacja
- **GIVEN** otwarte okno Spot
- **WHEN** operator naciska Esc
- **THEN** okno się zamyka, żaden serwer nie dostaje spotu, a wpis w New QSO się nie zmienia

#### Scenario: Zmiana częstotliwości radia
- **GIVEN** otwarte okno Spot z częstotliwością 14062,0 kHz i połączone radio
- **WHEN** operator przestraja radio na 14070,0 kHz
- **THEN** okno Spot nadal pokazuje 14062,0 kHz

### Requirement: Komentarz spotu
Program SHALL podpowiadać w oknie Spot komentarz złożony z emisji i referencji korespondenta SOTA, POTA, WWFF i IOTA, z nazwą programu przed każdą referencją. Komentarz z QSO MUST NOT trafiać do podpowiedzi.

#### Scenario: Emisja i dwie referencje
- **GIVEN** wpis z emisją SSB, referencją SOTA SP/BZ-001, referencją POTA PL-0001 i komentarzem QSO „spotkany w Krakowie”
- **WHEN** operator otwiera okno Spot
- **THEN** komentarz spotu to „SSB SOTA SP/BZ-001 POTA PL-0001”

### Requirement: Sprawdzenie spotu przed wysłaniem
Program SHALL blokować wysłanie i wskazywać przyczynę, gdy znak jest pusty albo niepoprawny, częstotliwość nie leży w paśmie krótkofalarskim albo komentarz zawiera znaki inne niż drukowalne ASCII. Pusty komentarz MUST być dozwolony.

#### Scenario: Częstotliwość poza pasmem
- **WHEN** operator wpisuje w oknie Spot częstotliwość 14500 kHz
- **THEN** „Wyślij” jest nieaktywne, Enter niczego nie wysyła, a okno wskazuje częstotliwość

#### Scenario: Polskie litery w komentarzu
- **WHEN** operator wpisuje komentarz „głośno”
- **THEN** „Wyślij” jest nieaktywne, a okno wskazuje komentarz

### Requirement: Serwer do spotów
Program SHALL wysyłać spot do jednego serwera: wskazanego ręcznie, a gdy ten nie może przyjąć spotu, do pierwszego z listy, który może. Serwer może przyjąć spot, gdy program wysłał mu po połączeniu znak logowania i serwer nie ma opcji „Nie wysyłaj spotów”. Zmiana serwera MUST następować bez pytania, także przy otwartym oknie Spot.

#### Scenario: Pierwszy z listy
- **GIVEN** połączone serwery SOTA z opcją „Nie wysyłaj spotów”, GB7DJK i trzeci, w tej kolejności, bez wyboru ręcznego
- **WHEN** operator otwiera okno Spot
- **THEN** okno pokazuje serwer GB7DJK

#### Scenario: Rozłączenie przy otwartym oknie
- **GIVEN** okno Spot z serwerem GB7DJK i drugi serwer, który może przyjąć spot
- **WHEN** GB7DJK zamyka połączenie
- **THEN** okno pokazuje drugi serwer i jego znak logowania, a „Wyślij” wysyła spot do niego

#### Scenario: Połączenie przed zalogowaniem
- **GIVEN** jedyny serwer przyjął połączenie, a program nie wysłał mu jeszcze znaku logowania
- **WHEN** operator otwiera okno Spot
- **THEN** wysłanie jest zablokowane, a po wysłaniu znaku logowania staje się możliwe

### Requirement: Brak serwera do spotów
Gdy żaden serwer nie może przyjąć spotu, program SHALL zablokować wysłanie i podać przyczynę. Program MUST NOT odkładać spotu do późniejszego wysłania.

#### Scenario: Ostatni serwer rozłączony
- **GIVEN** otwarte okno Spot i jedyny serwer, który mógł przyjąć spot
- **WHEN** serwer się rozłącza
- **THEN** „Wyślij” jest nieaktywne, a okno podaje, że brak serwera do spotów; po ponownym zalogowaniu wysłanie znów jest możliwe, ale nic nie wychodzi samo

### Requirement: Nieudane wysłanie spotu
Gdy spotu nie udało się przekazać serwerowi, program SHALL zostawić okno Spot otwarte z niezmienionymi danymi i pokazać błąd. Program MUST NOT zgłaszać takiego spotu jako wysłanego ani ponawiać wysłania bez polecenia operatora.

#### Scenario: Zerwane połączenie przy wysyłaniu
- **GIVEN** okno Spot z wypełnionymi polami
- **WHEN** operator wybiera „Wyślij”, a połączenie zrywa się przed przekazaniem spotu
- **THEN** okno pokazuje błąd i te same dane, a operator może wysłać spot ponownie do serwera aktywnego w tej chwili

### Requirement: Spot w konsoli serwera
Program SHALL pokazywać wysłane polecenie spotu w konsoli serwera, do którego trafiło, razem z późniejszą odpowiedzią tego serwera.

#### Scenario: Odmowa serwera
- **GIVEN** spot wysłany do GB7DJK
- **WHEN** serwer odpowiada, że to duplikat
- **THEN** konsola GB7DJK pokazuje polecenie `dx` i odpowiedź

### Requirement: Oznaczenie serwera do spotów
Okno Cluster SHALL pogrubiać nazwę serwera, do którego trafi spot, a dymek nad nią MUST to wyjaśniać. Gdy żaden serwer nie może przyjąć spotu, żadna nazwa MUST NOT być pogrubiona. Zmiana oznaczenia MUST NOT przesuwać pozostałych elementów paska.

#### Scenario: Przejście na drugi serwer
- **GIVEN** pogrubiony GB7DJK i drugi serwer, który może przyjąć spot
- **WHEN** operator rozłącza GB7DJK
- **THEN** pogrubiona jest nazwa drugiego serwera i żadna nazwa na pasku nie zmienia położenia

### Requirement: Ręczny wybór serwera do spotów
Prawy przycisk myszy na nazwie serwera w oknie Cluster SHALL otwierać menu z poleceniem „Wysyłaj spoty tutaj”, nieaktywnym, gdy serwer nie może przyjąć spotu. Kliknięcie MUST NOT łączyć ani rozłączać serwera. Program MUST pamiętać wybór po rozłączeniu serwera i po ponownym uruchomieniu, a po usunięciu serwera MUST go skasować.

#### Scenario: Wskazanie drugiego serwera
- **GIVEN** dwa serwery, które mogą przyjąć spot, i pogrubiony pierwszy
- **WHEN** operator wybiera „Wysyłaj spoty tutaj” w menu drugiego
- **THEN** pogrubiony jest drugi, a następny spot trafia do niego

#### Scenario: Powrót wskazanego serwera
- **GIVEN** ręcznie wskazany drugi serwer, po którego rozłączeniu spoty przejął pierwszy
- **WHEN** drugi serwer łączy się ponownie i dostaje znak logowania
- **THEN** pogrubiony jest znów drugi

#### Scenario: Serwer z zakazem
- **GIVEN** połączony serwer SOTA z opcją „Nie wysyłaj spotów”
- **WHEN** operator klika jego nazwę prawym przyciskiem myszy
- **THEN** polecenie „Wysyłaj spoty tutaj” jest nieaktywne

### Requirement: Zamykanie menu serwera
Menu serwera SHALL zamykać się po wybraniu polecenia, po kliknięciu poza nim i po naciśnięciu Esc. Esc MUST NOT przy tym czyścić New QSO. Naraz MUST być otwarte najwyżej jedno menu podręczne okna Cluster.

#### Scenario: Esc przy otwartym menu
- **GIVEN** znak DL1ABC w New QSO i otwarte menu serwera
- **WHEN** operator naciska Esc
- **THEN** menu się zamyka, a znak zostaje w New QSO

### Requirement: Opcja „Nie wysyłaj spotów”
Karta Cluster SHALL mieć przy każdym serwerze opcję „Nie wysyłaj spotów”, działającą od razu, domyślnie wyłączoną dla dodawanych serwerów. Na nowej instalacji MUST być włączona dla serwera SOTA. Opcja MUST NOT wpływać na połączenie, odbiór spotów ani polecenia z konsoli.

#### Scenario: Nowa instalacja
- **WHEN** operator otwiera kartę Cluster przy pierwszym uruchomieniu programu
- **THEN** serwer SOTA ma włączoną opcję „Nie wysyłaj spotów”, a GB7DJK wyłączoną

#### Scenario: Włączenie dla aktywnego serwera
- **GIVEN** połączony i pogrubiony GB7DJK, jedyny serwer mogący przyjąć spot
- **WHEN** operator włącza przy nim „Nie wysyłaj spotów”
- **THEN** żadna nazwa nie jest pogrubiona, a GB7DJK pozostaje połączony i nadal przysyła spoty

### Requirement: Spoty w formacie CC11
Program SHALL dodawać do tabeli spoty przysłane w formacie CC11, z pełnym komentarzem oraz datą i godziną z linii. Emisję, referencję SOTA i powtórzenia MUST ustalać tak samo jak dla spotów w zwykłym tekście. Oba formaty MUST być czytane przez cały czas połączenia. Linia CC11, której nie da się odczytać, MUST trafić tylko do konsoli.

#### Scenario: Spot z długim komentarzem
- **GIVEN** połączenie z serwerem 24 grudnia 2026 o 12:35 UTC
- **WHEN** serwer przysyła linię `CC11^14062.0^OK1ABC/P^24-Dec-2026^1234Z^CW SOTA OK/KR-001 POTA OK-0012^SP9ABC^503^269^W1NODE^28^15^28^15^^^Czech Republic^Poland^JN89^KN09`
- **THEN** tabela ma spot OK1ABC/P na 14062,0 kHz od SP9ABC z 12:34 UTC, z emisją CW, referencją SOTA OK/KR-001 i komentarzem „CW SOTA OK/KR-001 POTA OK-0012”

#### Scenario: Ten sam spot w dwóch formatach
- **GIVEN** połączenie z dwoma serwerami, z których jeden wysyła zwykły tekst, a drugi CC11
- **WHEN** oba przysyłają ten sam spot, a w CC11 zgłaszający ma postać SP9ABC-2 zamiast SP9ABC
- **THEN** w tabeli jest jeden wiersz z nazwami obu serwerów

#### Scenario: Zmiana formatu w trakcie połączenia
- **GIVEN** serwer wysyłający zwykły tekst
- **WHEN** operator wysyła z konsoli `set/ve7cc`, a serwer przechodzi na CC11
- **THEN** kolejne spoty nadal trafiają do tabeli

#### Scenario: Uszkodzona linia
- **WHEN** serwer przysyła linię `CC11^14062.0^OK1ABC/P`
- **THEN** linia jest w konsoli, a tabela się nie zmienia

### Requirement: Polecenia po zalogowaniu
Karta Cluster SHALL mieć przy każdym serwerze pole „Polecenia po zalogowaniu”. Program MUST wysłać je w podanej kolejności raz po każdym połączeniu, także ponownym, po poleceniu włączającym wybrany format spotów, i pokazać w konsoli serwera. Dosłowny zapis `\n` MUST rozdzielać polecenia, a puste polecenia MUST być pomijane. Zmiana pola MUST NOT przerywać połączenia i MUST działać od następnego.

#### Scenario: Dwa polecenia
- **GIVEN** serwer z formatem CC11 i polem `sh/dx 5\nsh/wwv`
- **WHEN** program łączy się z nim i loguje
- **THEN** serwer dostaje po znaku osobne linie `set/ve7cc`, `sh/dx 5` i `sh/wwv`, w tej kolejności, a konsola pokazuje wszystkie trzy

#### Scenario: Ponowne połączenie
- **GIVEN** połączony serwer z niepustym polem poleceń
- **WHEN** połączenie się zrywa, a program łączy się ponownie
- **THEN** serwer dostaje te same polecenia jeszcze raz

#### Scenario: Puste pole
- **GIVEN** serwer z formatem DX i pustym polem poleceń
- **WHEN** program łączy się z nim i loguje
- **THEN** serwer dostaje tylko znak

#### Scenario: Zmiana pola przy połączeniu
- **GIVEN** połączony serwer
- **WHEN** operator zmienia jego polecenia na karcie Cluster
- **THEN** połączenie trwa, a serwer nie dostaje niczego aż do następnego połączenia

### Requirement: Domyślne polecenia po zalogowaniu
Pole „Polecenia po zalogowaniu” SHALL mieć domyślną wartość `sh/dx 5` przy serwerach z listy początkowej, serwerach dodawanych oraz serwerach z ustawień zapisanych przed wprowadzeniem pola. Zapisana wartość pola MUST pozostać bez zmian, a pole wyczyszczone przez operatora MUST pozostać puste po ponownym uruchomieniu.

#### Scenario: Serwer z wcześniejszych ustawień
- **GIVEN** zapisane ustawienia z serwerem bez pola poleceń
- **WHEN** operator uruchamia program i otwiera kartę Cluster
- **THEN** pole tego serwera ma wartość `sh/dx 5`

#### Scenario: Wyczyszczone pole
- **GIVEN** operator wyczyścił pole poleceń serwera
- **WHEN** uruchamia program ponownie
- **THEN** pole jest puste

### Requirement: Moment wysłania poleceń po zalogowaniu
Program SHALL wysłać polecenie włączające format spotów i polecenia z pola dopiero po znaku logowania, gdy serwer na niego odpowie, a przy braku odpowiedzi po 3 sekundach. Gdy serwer czeka na znak albo hasło, program MUST NOT wysłać żadnego z nich, dopóki to pytanie trwa.

#### Scenario: Pytanie o hasło
- **GIVEN** serwer, który po znaku pyta `password:`
- **WHEN** operator po 10 sekundach wpisuje hasło w konsoli, a serwer odpowiada powitaniem
- **THEN** serwer dostaje polecenia dopiero po powitaniu

#### Scenario: Serwer bez odpowiedzi
- **GIVEN** serwer, który po znaku nic nie przysyła
- **WHEN** mijają 3 sekundy od wysłania znaku
- **THEN** program wysyła polecenia

### Requirement: Format spotów w dymku serwera
Dymek nad nazwą połączonego serwera w oknie Cluster SHALL podawać format spotów: zwykły tekst, CC11 albo JSON, według ostatniego spotu odebranego w tym połączeniu, także z odpowiedzi `sh/dx`, a nie według wyboru na karcie Cluster. Przed pierwszym spotem dymek MUST podawać, że format jest jeszcze nieznany. Przy serwerze do spotów dymek MUST nadal wyjaśniać także pogrubienie.

#### Scenario: Przejście na CC11
- **GIVEN** połączony serwer, którego ostatni spot przyszedł w zwykłym tekście
- **WHEN** przychodzi od niego spot CC11
- **THEN** dymek nad nazwą podaje CC11

#### Scenario: Spoty JSON
- **WHEN** połączony serwer przysyła spot JSON, a operator wskazuje jego nazwę kursorem
- **THEN** dymek podaje JSON

#### Scenario: Serwer bez CC11
- **GIVEN** serwer, który na `set/ve7cc` odpowiada błędem i przysyła spoty `DX de`
- **WHEN** operator wskazuje jego nazwę kursorem
- **THEN** dymek podaje zwykły tekst

#### Scenario: Serwer bez wybranego formatu
- **GIVEN** serwer z wybranym JSON, który odpowiada na polecenie błędem i przysyła spoty `DX de`
- **WHEN** operator wskazuje jego nazwę kursorem
- **THEN** dymek podaje zwykły tekst

#### Scenario: Nowe połączenie
- **GIVEN** serwer, który przed zerwaniem połączenia wysyłał CC11
- **WHEN** program łączy się z nim ponownie, a żaden spot jeszcze nie przyszedł
- **THEN** dymek podaje, że format jest jeszcze nieznany

#### Scenario: Serwer do spotów
- **GIVEN** pogrubiony serwer wysyłający CC11
- **WHEN** operator wskazuje jego nazwę kursorem
- **THEN** dymek podaje CC11 oraz to, że do tego serwera trafiają spoty operatora

### Requirement: Dymek spotu
Po zatrzymaniu kursora na wierszu tabeli spotów program SHALL pokazać dymek z danymi tego spotu, bez komentarza, niezależnie od formatu i źródła, także z WSJT-X. Brakujące dane MUST być pominięte razem z podpisem. Dymek MUST zawsze opisywać wiersz pod kursorem, mieścić się w oknie i MUST NOT przeszkadzać w kliknięciu, dwukliku, przewijaniu ani menu podręcznym.

#### Scenario: Spot w zwykłym tekście
- **GIVEN** lista krajów DXCC i spot z linii `DX de IU1IMC:    14335.0  IU1PZX/P     SSB 59                         1607Z`
- **WHEN** operator zatrzymuje kursor na jego wierszu
- **THEN** dymek podaje IU1PZX/P, 14335,0 kHz, 20M, SSB, datę i godzinę 16:07 UTC, wiek, kraj, kontynent i strefy obu stacji oraz serwer, a nie ma komentarza ani podpisów lokatora i stanu

#### Scenario: Nowy spot pod nieruchomym kursorem
- **GIVEN** dymek otwarty nad pierwszym wierszem tabeli
- **WHEN** przychodzi nowy spot i zajmuje pierwszy wiersz
- **THEN** dymek opisuje nowy spot

#### Scenario: Menu podręczne
- **GIVEN** otwarty dymek spotu
- **WHEN** operator klika wiersz prawym przyciskiem myszy
- **THEN** otwiera się menu tabeli, a dymek znika do jego zamknięcia

### Requirement: Kraj i strefy w dymku spotu
Dymek spotu SHALL podawać kraj, kontynent oraz strefy CQ i ITU stacji DX i zgłaszającego według listy krajów DXCC programu, a gdy jej nie ma, według danych z CC11 albo JSON. Stan i lokator stacji MUST pochodzić z danych serwera.

#### Scenario: Brak listy krajów
- **GIVEN** brak listy krajów DXCC i spot CC11 z krajem Czech Republic i strefami ITU 28 i CQ 15
- **WHEN** operator zatrzymuje kursor na jego wierszu
- **THEN** dymek podaje Czech Republic oraz strefy ITU 28 i CQ 15

#### Scenario: Lokator zgłaszającego w zwykłym tekście
- **WHEN** serwer przysyła linię `DX de SP9XYZ:    14025.0  DL1ABC       CW up 1                        1234Z JO90`
- **THEN** dymek tego spotu podaje lokator zgłaszającego JO90

#### Scenario: Lokator wyliczony w JSON
- **WHEN** serwer przysyła spot JSON z lokatorem DX CN87 oznaczonym jako wyliczony
- **THEN** dymek podaje ten lokator z „≈”

### Requirement: Kierunek i odległość w dymku spotu
Gdy znana jest własna pozycja, dymek spotu SHALL podawać azymut krótkiej drogi i odległość do stacji DX: do jej lokatora, a bez niego do środka kraju. Wynik ze środka kraju albo z lokatora wyliczonego przez serwer MUST być oznaczony „≈”. Bez jednej z pozycji dymek MUST pominąć azymut i odległość.

#### Scenario: Lokator w CC11
- **GIVEN** własny lokator KN09 i spot CC11 z lokatorem DX JN89
- **WHEN** operator zatrzymuje kursor na jego wierszu
- **THEN** dymek podaje azymut i odległość od KN09 do JN89 bez „≈”

#### Scenario: Zwykły tekst bez lokatora
- **GIVEN** własny lokator KN09, lista krajów DXCC i spot IU1PZX/P bez lokatora
- **WHEN** operator zatrzymuje kursor na jego wierszu
- **THEN** dymek podaje azymut i odległość do środka Włoch z „≈”

### Requirement: Oznaczenia wiersza w dymku spotu
Dymek spotu SHALL opisywać słowami oznaczenia, które wiersz ma w tabeli: w trybie Standard nowość kraju, pasma, emisji i szczytu SOTA ze stopniem (brak QSO albo brak potwierdzenia), a w Contest punkty, nowy mnożnik i duplikat. Bez oznaczeń dymek MUST pominąć tę część.

#### Scenario: Nowy kraj
- **GIVEN** tryb Standard, log bez QSO z Japonią i spot JA1ABC z czerwonym znakiem
- **WHEN** operator zatrzymuje kursor na jego wierszu
- **THEN** dymek podaje, że kraj jest nowy

### Requirement: Łączenie danych spotu z kilku serwerów
Gdy ten sam spot przychodzi ponownie, program SHALL uzupełnić w istniejącym wierszu brakujące dane, także dostępne tylko w JSON. Komentarz MUST zastąpić dłuższym, gdy dotychczasowy jest jego początkiem, i ustalić z niego emisję, referencję SOTA oraz oznaczenia wiersza. Inny komentarz MUST NOT zastąpić dotychczasowego. Kolejność nadejścia MUST NOT zmieniać wyniku uzupełnienia.

#### Scenario: Najpierw zwykły tekst, potem CC11
- **GIVEN** spot OK1ABC/P w zwykłym tekście z komentarzem „QRP portable up 5 SOTA OK/KR-0”, bez referencji SOTA w tabeli
- **WHEN** drugi serwer przysyła ten sam spot w CC11 z komentarzem „QRP portable up 5 SOTA OK/KR-001” i lokatorem JN89
- **THEN** w tabeli jest jeden wiersz z referencją SOTA OK/KR-001 i jej oznaczeniem, z pełnym komentarzem, a dymek podaje lokator JN89

#### Scenario: Najpierw CC11, potem zwykły tekst
- **GIVEN** spot OK1ABC/P w CC11 z pełnym komentarzem i lokatorem JN89
- **WHEN** drugi serwer przysyła ten sam spot w zwykłym tekście ze skróconym komentarzem
- **THEN** wiersz zachowuje pełny komentarz i lokator, a dymek podaje nazwy obu serwerów

### Requirement: Wybór formatu spotów
Karta Cluster SHALL mieć przy każdym serwerze wybór jednego z formatów spotów: DX, CC11 albo JSON. Domyślny MUST być CC11, także przy serwerach z ustawień zapisanych przed wprowadzeniem wyboru. Po każdym zalogowaniu, przed poleceniami z pola „Polecenia po zalogowaniu”, program MUST wysłać `set/ve7cc` dla CC11, `SET JSON ON VERSION 1` dla JSON, a dla DX nic, i pokazać wysłane polecenie w konsoli. Zmiana wyboru MUST NOT przerywać połączenia i MUST działać od następnego.

#### Scenario: Domyślny format
- **GIVEN** zapisane ustawienia z serwerem bez wybranego formatu i polem `sh/dx 5`
- **WHEN** program łączy się z nim i loguje
- **THEN** karta Cluster ma przy nim zaznaczone CC11, a serwer dostaje po znaku kolejno `set/ve7cc` i `sh/dx 5`

#### Scenario: JSON
- **GIVEN** serwer z formatem JSON i polem `sh/dx 5`
- **WHEN** program łączy się z nim ponownie po zerwaniu połączenia
- **THEN** serwer dostaje po znaku kolejno `SET JSON ON VERSION 1` i `sh/dx 5`

#### Scenario: DX
- **GIVEN** serwer z formatem DX i polem `sh/dx 5`
- **WHEN** program łączy się z nim i loguje
- **THEN** serwer dostaje po znaku tylko `sh/dx 5`

#### Scenario: Zmiana przy połączeniu
- **GIVEN** połączony serwer wysyłający CC11
- **WHEN** operator zaznacza przy nim JSON
- **THEN** połączenie trwa, a serwer nie dostaje niczego aż do następnego połączenia

#### Scenario: Serwer bez JSON
- **GIVEN** serwer DXSpider z formatem JSON
- **WHEN** program łączy się z nim, a serwer odpowiada błędem na polecenie JSON
- **THEN** błąd jest w konsoli, program nie wysyła `set/ve7cc`, a spoty w zwykłym tekście trafiają do tabeli

### Requirement: Spoty w formacie JSON
Program SHALL dodawać do tabeli spoty JSON z GoClustera, bieżące i z odpowiedzi `sh/dx`, także gdy wybrany jest inny format. Położenie danych MUST ustalać z opisu układu, który serwer przysyła, a bez niego przyjąć układ wersji 2. Nieznane rekordy i dodatkowe pola MUST NOT przerywać odbioru. Rekord spotu bez czasu, znaku DX, zgłaszającego albo częstotliwości MUST trafić tylko do konsoli. Powtórzenia i referencję SOTA program MUST ustalać tak samo jak w pozostałych formatach.

#### Scenario: Bieżący spot
- **GIVEN** połączenie w trybie JSON i lista spotów bez W1AW
- **WHEN** serwer przysyła rekord `s` z W1AW na 14025,00 kHz, emisją CW, komentarzem „CQ”, raportem 18 i zgłaszającym K1ABC
- **THEN** tabela ma spot W1AW na 14025,0 kHz od K1ABC z emisją CW i komentarzem „CQ”, z czasem z rekordu

#### Scenario: Ostatnie spoty
- **GIVEN** połączenie w trybie JSON
- **WHEN** serwer odpowiada na `sh/dx 5` pięcioma rekordami `h`
- **THEN** tabela ma pięć spotów, bez powtórzeń spotów już widocznych

#### Scenario: Inna kolejność pól
- **GIVEN** serwer, którego opis układu ma nowe pole przed znakiem DX
- **WHEN** przysyła spot w tym układzie
- **THEN** spot w tabeli ma właściwy znak, zgłaszającego i częstotliwość

#### Scenario: Ten sam spot w JSON i w zwykłym tekście
- **GIVEN** połączenie z dwoma serwerami, z których jeden wysyła JSON, a drugi zwykły tekst
- **WHEN** oba przysyłają ten sam spot
- **THEN** w tabeli jest jeden wiersz z nazwami obu serwerów

#### Scenario: Uszkodzony rekord
- **WHEN** serwer przysyła linię `["s",42,"17`
- **THEN** linia jest w konsoli, tabela się nie zmienia, a następny poprawny spot trafia do tabeli

### Requirement: Emisja spotu w formacie JSON
Dla spotu JSON program SHALL przyjąć emisję serwera, gdy serwer podaje, że pochodzi ze źródła spotu, z komentarza albo z niedawnych spotów. Emisji, którą serwer ustalił z częstotliwości lub podziału pasma, MUST NOT przyjąć: takiemu spotowi emisję ustala program, jak spotowi bez nazwy emisji. Emisja cyfrowa, której program nie zna z nazwy, MUST być pokazana jako DIGI.

#### Scenario: Emisja podana
- **GIVEN** segment CW do 14 070 kHz na karcie Pasma i emisje
- **WHEN** przychodzi spot JSON na 14 050,0 kHz z emisją RTTY pochodzącą z komentarza
- **THEN** spot ma emisję RTTY

#### Scenario: Emisja zgadnięta przez serwer
- **GIVEN** segment cyfrowy obejmujący na karcie Pasma i emisje 14 105,0 kHz
- **WHEN** przychodzi spot JSON na 14 105,0 kHz z emisją USB, którą serwer przyjął z podziału pasma
- **THEN** spot ma emisję DIGI, a po przesunięciu początku fonii na 14 100 kHz od razu SSB

### Requirement: Emisja JSON bez podanego pochodzenia
Gdy serwer nie podaje, skąd zna emisję spotu JSON, jak w odpowiedzi `sh/dx`, program SHALL przyjąć emisję spotu z automatu oraz każdą inną niż CW i fonia, a w pozostałych spotach ustalić ją sam, jak w spocie bez nazwy emisji.

#### Scenario: Przyjęta emisja
- **WHEN** `sh/dx` w trybie JSON zwraca spot z automatu na 14 025,0 kHz z emisją CW i spot człowieka na 14 090,0 kHz z emisją FT8, oba bez pochodzenia emisji
- **THEN** spoty mają kolejno emisje CW i FT8

#### Scenario: Fonia od człowieka
- **GIVEN** segment cyfrowy obejmujący na karcie Pasma i emisje 14 105,0 kHz
- **WHEN** `sh/dx` w trybie JSON zwraca spot człowieka na 14 105,0 kHz z emisją USB bez pochodzenia
- **THEN** spot ma emisję DIGI

### Requirement: Konsola w trybie JSON
Gdy serwer wysyła JSON, konsola SHALL pokazywać jego odpowiedzi, powiadomienia i komunikaty (np. WWV) jako zwykły tekst, a spot jako jedną czytelną linię ze zgłaszającym, częstotliwością, znakiem DX, emisją, raportem, komentarzem i godziną. Rekordy techniczne (powitanie, opis układu, podtrzymanie połączenia, granice udanej odpowiedzi `sh/dx`) MUST być pominięte. Rekord, którego program nie rozpoznaje albo nie może odczytać, MUST być pokazany w całości.

#### Scenario: Odpowiedź na polecenie
- **GIVEN** konsola serwera w trybie JSON
- **WHEN** serwer przysyła rekord `["text","JSON          On"]`
- **THEN** konsola pokazuje `JSON          On`

#### Scenario: Komunikat WWV
- **WHEN** serwer przysyła rekord `["bulletin","WWV","1700000000000000000","W1AW","WWV de W1AW <00> : SFI=150"]`
- **THEN** konsola pokazuje `WWV de W1AW <00> : SFI=150`

#### Scenario: Odmowa przy wysyłaniu spotu
- **GIVEN** okno Spot i serwer do spotów w trybie JSON
- **WHEN** operator wysyła spot, a serwer odpowiada rekordem `text` z powodem odmowy
- **THEN** powód jest w konsoli jako zwykły tekst

#### Scenario: Podtrzymanie połączenia
- **WHEN** serwer przysyła rekord `["keepalive"]`
- **THEN** konsola się nie zmienia

#### Scenario: Nieznany rekord
- **WHEN** serwer przysyła rekord `["nowosc",1]`
- **THEN** konsola pokazuje `["nowosc",1]`

### Requirement: Dane z JSON w dymku spotu
Dymek spotu SHALL pokazywać, gdy serwer je podał: rodzaj zgłoszenia (człowiek albo automat, z nazwą źródła), radiolatarnię, raport, prędkość CW, pewność znaku słowami, ocenę propagacji między operatorem a stacją DX, programy (np. POTA), częstotliwość zmierzoną, gdy różni się od podanej, oraz miejsce na liście poszukiwanych Club Log. Brakujące dane MUST być pominięte razem z podpisem, a ocena „za mało danych” MUST być traktowana jak ich brak.

#### Scenario: Spot z automatu
- **GIVEN** spot JSON ze źródła RBN z raportem 18 dB i prędkością 24 WPM
- **WHEN** operator zatrzymuje kursor na jego wierszu
- **THEN** dymek podaje automat RBN, 18 dB i 24 WPM, a nie ma podpisu radiolatarni ani programu

#### Scenario: Spot człowieka z oceną
- **GIVEN** spot JSON od człowieka z emisją z niedawnych spotów, pewnością `V`, propagacją `HIGH` i programem POTA
- **WHEN** operator zatrzymuje kursor na jego wierszu
- **THEN** dymek podaje słowami, że emisja jest z niedawnych spotów, znak jest dobrze potwierdzony, a propagacja dobra, oraz POTA

#### Scenario: Spot z sh/dx
- **GIVEN** spot JSON z odpowiedzi `sh/dx`, bez pochodzenia emisji i oceny propagacji
- **WHEN** operator zatrzymuje kursor na jego wierszu
- **THEN** dymek nie ma podpisów pochodzenia emisji ani propagacji

#### Scenario: Spot w innym formacie
- **GIVEN** spot z CC11
- **WHEN** operator zatrzymuje kursor na jego wierszu
- **THEN** dymek nie ma żadnej z danych dostępnych tylko w JSON

### Requirement: Pochodzenie emisji w dymku spotu
Dymek spotu SHALL podawać przy emisji, że pochodzi z niedawnych spotów, od źródła spotu albo z częstotliwości. Emisja z komentarza i emisja bez podanego pochodzenia MUST być bez dopisku.

#### Scenario: Emisja pominięta na rzecz częstotliwości
- **GIVEN** spot JSON na 14 205,0 kHz z emisją USB, którą serwer przyjął z podziału pasma
- **WHEN** operator zatrzymuje kursor na jego wierszu
- **THEN** dymek podaje SSB z dopiskiem, że emisja jest z częstotliwości

#### Scenario: Emisja z niedawnych spotów
- **GIVEN** spot JSON z emisją CW z niedawnych spotów
- **WHEN** operator zatrzymuje kursor na jego wierszu
- **THEN** dymek podaje CW z dopiskiem o niedawnych spotach

### Requirement: Emisja spotu z kilku serwerów
Gdy ten sam spot przychodzi ponownie, emisja ustalona z częstotliwości SHALL ustąpić emisji podanej w powtórzeniu. Emisja podana MUST NOT zmienić się na emisję z częstotliwości. Kolejność nadejścia MUST NOT zmieniać wyniku.

#### Scenario: Emisja z drugiego serwera
- **GIVEN** spot DL1ABC na 14 050,0 kHz w zwykłym tekście z komentarzem „tnx” i emisją CW z częstotliwości
- **WHEN** drugi serwer przysyła ten sam spot w JSON z emisją RTTY z niedawnych spotów
- **THEN** wiersz ma emisję RTTY i odpowiadające jej oznaczenie, tak samo jak przy odwrotnej kolejności
