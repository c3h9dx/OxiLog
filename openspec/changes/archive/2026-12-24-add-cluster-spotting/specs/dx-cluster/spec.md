# Zmiana specyfikacji

## ADDED Requirements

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
