# Zmiana specyfikacji

## ADDED Requirements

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

## MODIFIED Requirements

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
