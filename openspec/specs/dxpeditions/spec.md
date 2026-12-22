# dxpeditions Specification

## Purpose

Określa okno DX-pedition: listę trwających i nadchodzących ekspedycji DX z ADXO oraz wskazywanie tych, które trwają i których znak pojawił się w spotach.

## Requirements

### Requirement: Okno DX-pedition
Program SHALL udostępniać okno „DX-pedition”, które MUST dać się otworzyć i zamknąć z menu Okno i które MUST działać w trybie jednookienkowym i wielookienkowym tak jak pozostałe okna robocze. Nazwa okna MUST być taka sama w obu językach interfejsu.

#### Scenario: Otwarcie okna z menu
- **GIVEN** otwarty log i zamknięte okno DX-pedition
- **WHEN** użytkownik wybiera DX-pedition z menu Okno
- **THEN** program pokazuje okno DX-pedition, a po ponownym uruchomieniu okno jest otwarte w tym samym miejscu

### Requirement: Tabela ekspedycji
Okno SHALL pokazywać ekspedycje w tabeli z kolumnami: podmiot, znak i zakres dat. Każdy wpis źródła MUST mieć osobny wiersz. Podmiot MUST mieć nazwę podaną przez źródło, a daty MUST mieć postać `RRRR-MM-DD – RRRR-MM-DD`. Pod tabelą MUST NOT być żadnych informacji, w tym legendy, źródła danych i czasu ich pobrania.

#### Scenario: Wiersz ekspedycji
- **GIVEN** dzień 2026-12-22 UTC i wpis ADXO „Tanzania: Dec 23, 2026-Jan 6, 2027 -- 5H1RK”
- **WHEN** użytkownik otwiera okno DX-pedition
- **THEN** tabela ma wiersz z podmiotem Tanzania, znakiem 5H1RK i datami 2026-12-23 – 2027-01-06

#### Scenario: Dwa pobyty z tym samym znakiem
- **GIVEN** wpisy 3D2GE na 2026-12-26 – 2027-01-01 i 2027-01-07 – 2027-01-09
- **WHEN** użytkownik patrzy na tabelę 2026-12-22
- **THEN** tabela ma dwa wiersze 3D2GE

### Requirement: Zakres i kolejność listy
Tabela SHALL zawierać ekspedycje, które trwają albo zaczynają się najpóźniej 60 dni od bieżącego dnia UTC. Zakończone oraz trwające bez znanego pełnego znaku MUST NOT być widoczne. Wiersze MUST być ułożone od najwcześniejszej daty rozpoczęcia, a przy tej samej dacie od najwcześniejszej daty zakończenia. Po zmianie dnia UTC otwarte okno MUST zaktualizować listę bez działania użytkownika.

#### Scenario: Granica 60 dni
- **GIVEN** dzień 2026-12-22 UTC oraz ekspedycje zaczynające się 2027-02-20 i 2027-02-21
- **WHEN** użytkownik patrzy na tabelę
- **THEN** tabela zawiera pierwszą z nich, a drugiej nie

#### Scenario: Kolejność
- **GIVEN** ekspedycje zaczynające się 2027-01-09, 2026-11-08 (trwa) i 2026-12-26
- **WHEN** użytkownik patrzy na tabelę 2026-12-22
- **THEN** wiersze są w kolejności 2026-11-08, 2026-12-26, 2027-01-09

#### Scenario: Trwająca ekspedycja bez znaku
- **GIVEN** ekspedycja Sri Lanka 2026-12-17 – 2026-12-26 bez znanego znaku
- **WHEN** użytkownik patrzy na tabelę 2026-12-16, a potem 2026-12-17
- **THEN** pierwszego dnia tabela zawiera tę ekspedycję, a drugiego już nie

#### Scenario: Koniec ekspedycji o północy
- **GIVEN** otwarte okno i ekspedycja kończąca się 2026-12-22
- **WHEN** zaczyna się 2026-12-23 UTC
- **THEN** ekspedycja znika z tabeli najpóźniej po minucie

### Requirement: Znaki ekspedycji
Kolumna znaku SHALL zawierać wszystkie pełne znaki ekspedycji, które program odczytał z wpisu źródła, także z jego linku i opisu. Gdy wpis podaje tylko prefiks i nie ma w nim pełnego znaku, kolumna MUST być pusta. Znaki operatorów, menedżerów QSL i stacji goszczących MUST NOT być pokazywane jako znaki ekspedycji.

#### Scenario: Znak łamany z opisu
- **GIVEN** wpis Canary Is ze znakiem „EA8” i opisem „By M9WHU as EA8/M9WHU fm Caleta de Fuste”
- **WHEN** użytkownik patrzy na tabelę
- **THEN** wiersz ma znak EA8/M9WHU, bez M9WHU

#### Scenario: Kilka znaków jednej ekspedycji
- **GIVEN** wpis St Kitts and Nevis ze znakiem „V4” i opisem „By K0YA as V47YA and W5RCX as V47RCX”
- **WHEN** użytkownik patrzy na tabelę
- **THEN** wiersz ma znaki V47YA i V47RCX

#### Scenario: Znak jeszcze nieznany
- **GIVEN** wpis Sri Lanka na 2026-12-17 – 2026-12-26 ze znakiem „4S6” i opisem „By OE3GEA as TBA; HF; CW”
- **WHEN** użytkownik patrzy na tabelę 2026-12-16
- **THEN** wiersz ma podmiot i daty, a kolumna znaku jest pusta

### Requirement: Zaznaczenie trwających ekspedycji
Ekspedycja SHALL być zaznaczona jako trwająca, gdy bieżący dzień UTC mieści się w jej zakresie dat, razem z dniem rozpoczęcia i zakończenia. Zaznaczenie MUST obejmować tło całego wiersza i MUST być czytelne w jasnym i ciemnym wyglądzie. Gdy znak ekspedycji ma spot, tło wyróżnienia ze spotem MUST je zastąpić.

#### Scenario: Pierwszy dzień ekspedycji
- **GIVEN** ekspedycja 2026-12-22 – 2027-01-03
- **WHEN** jest 2026-12-22 UTC
- **THEN** jej wiersz jest zaznaczony jako trwający

#### Scenario: Ekspedycja nadchodząca
- **GIVEN** ekspedycja 2026-12-23 – 2027-01-06
- **WHEN** jest 2026-12-22 UTC
- **THEN** jej wiersz nie jest zaznaczony jako trwający

### Requirement: Wyróżnienie ekspedycji ze spotem
Ekspedycja, której znak ma spot na liście Clustera, SHALL być dodatkowo wyróżniona, dopóki ten spot jest na liście. Liczą się spoty ze wszystkich źródeł, także ukryte filtrem pasma albo widoczności źródła. Wyróżnienie MUST obejmować zielone tło całego wiersza, inne niż tło trwającej ekspedycji, oraz pogrubiony znak z symbolem `●`. Ekspedycja nadchodząca MUST być wyróżniana tak samo.

#### Scenario: Spot trwającej ekspedycji
- **GIVEN** trwająca ekspedycja 5X7W
- **WHEN** cluster przysyła spot 5X7W
- **THEN** cały wiersz 5X7W ma zielone tło, a jego znak jest pogrubiony i poprzedzony symbolem `●`

#### Scenario: Spot wygasa
- **GIVEN** wyróżniona ekspedycja 5X7W z jednym spotem
- **WHEN** spot znika z listy Clustera po 60 minutach
- **THEN** wiersz traci wyróżnienie i ma znów tło trwającej ekspedycji

#### Scenario: Spot ukryty filtrem pasma
- **GIVEN** filtr Clustera ustawiony na 20M i ekspedycja VP8TAA
- **WHEN** cluster przysyła spot VP8TAA na 15M
- **THEN** wiersz VP8TAA jest wyróżniony

#### Scenario: Ekspedycja zaczęła wcześniej
- **GIVEN** ekspedycja 5H1RK zaczynająca się 2026-12-23
- **WHEN** 2026-12-22 cluster przysyła spot 5H1RK
- **THEN** cały wiersz 5H1RK ma zielone tło, choć ekspedycja jeszcze nie trwa

### Requirement: Dopasowanie znaku spotu do ekspedycji
Program SHALL porównywać pełny znak spotu ze znakami ekspedycji bez względu na kolejność części znaku łamanego i z pominięciem dodatków `/P`, `/M` i `/QRP`. Sam wspólny prefiks albo sam znak domowy operatora MUST NOT dawać dopasowania. Gdy znak należy do kilku wierszy, program MUST wyróżnić tylko trwający, a gdy żaden nie trwa, ten z najwcześniejszą datą rozpoczęcia.

#### Scenario: Odwrotna kolejność części znaku
- **GIVEN** ekspedycja ze znakiem JG8NQJ/JD1
- **WHEN** cluster przysyła spot JD1/JG8NQJ
- **THEN** wiersz tej ekspedycji jest wyróżniony

#### Scenario: Znak domowy operatora
- **GIVEN** ekspedycja ze znakiem EA8/M9WHU
- **WHEN** cluster przysyła spoty M9WHU i EA8ABC
- **THEN** wiersz tej ekspedycji nie jest wyróżniony

#### Scenario: Ten sam znak w dwóch wierszach
- **GIVEN** ekspedycje 3D2GE na 2026-12-26 – 2027-01-01 i 2027-01-07 – 2027-01-09
- **WHEN** 2027-01-08 cluster przysyła spot 3D2GE
- **THEN** wyróżniony jest tylko wiersz 2027-01-07 – 2027-01-09

### Requirement: Dane o ekspedycjach z ADXO
Program SHALL pobierać listę ekspedycji z kanału RSS ADXO (NG3K) co 24 godziny, także przy zamkniętym oknie, według zasad pobierania danych w tle. Przy wyłączonym „Łącz się z internetem” MUST NOT jej pobierać i MUST korzystać z lokalnej kopii.

#### Scenario: Łączenie z internetem wyłączone
- **GIVEN** wyłączone „Łącz się z internetem” i kopia listy sprzed 3 dni
- **WHEN** użytkownik otwiera okno DX-pedition
- **THEN** okno pokazuje ekspedycje z kopii, a program nie łączy się z ADXO

#### Scenario: Włączenie łączenia z internetem
- **GIVEN** wyłączone „Łącz się z internetem” i brak kopii listy
- **WHEN** użytkownik włącza to ustawienie
- **THEN** program pobiera listę, a otwarte okno pokazuje ekspedycje bez ponownego uruchamiania

#### Scenario: Nieudane pobranie
- **GIVEN** kopia listy z wczoraj
- **WHEN** serwer ADXO zwraca błąd
- **THEN** okno nadal pokazuje listę z wczoraj

### Requirement: Brak ekspedycji do pokazania
Gdy nie ma pobranej listy, okno SHALL pokazywać informację o braku danych, a przy wyłączonym „Łącz się z internetem” MUST wskazać to ustawienie jako przyczynę. Gdy lista jest, ale żadna ekspedycja nie mieści się w zakresie, okno MUST pokazać osobną informację o braku ekspedycji.

#### Scenario: Pierwsze uruchomienie bez zgody na internet
- **GIVEN** brak kopii listy i wyłączone „Łącz się z internetem”
- **WHEN** użytkownik otwiera okno DX-pedition
- **THEN** okno informuje, że nie ma danych, bo łączenie z internetem jest wyłączone

#### Scenario: Pusty zakres
- **GIVEN** kopia listy, w której wszystkie ekspedycje już się skończyły
- **WHEN** użytkownik otwiera okno DX-pedition
- **THEN** okno informuje o braku ekspedycji w najbliższych 60 dniach

### Requirement: Nieczytelne wpisy ADXO
Wpis źródła, z którego nie da się odczytać podmiotu albo zakresu dat, program SHALL pominąć i zachować pozostałe. Pominięcie MUST dodać jeden wpis WARN na pobranie z liczbą pominiętych i wszystkich wpisów, np. `ADXO: skipped 2 of 62 unreadable entries`. Odpowiedź bez żadnego czytelnego wpisu MUST być traktowana jak nieudane pobranie.

#### Scenario: Jeden błędny wpis
- **GIVEN** kanał z 62 wpisami, z których jeden nie ma dat
- **WHEN** program pobiera kanał
- **THEN** lista ma 61 ekspedycji, a Dziennik wpis WARN `ADXO: skipped 1 of 62 unreadable entries`

#### Scenario: Zmieniony format kanału
- **GIVEN** poprawna kopia listy
- **WHEN** serwer zwraca stronę HTML zamiast kanału RSS
- **THEN** program zachowuje kopię, a Dziennik ma wpis WARN o nieudanym pobraniu z czasem następnej próby
