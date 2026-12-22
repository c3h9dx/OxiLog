## ADDED Requirements

### Requirement: Zawężenie mnożnika
Definicja MAY ograniczyć mnożnik do korespondentów z podanych krajów DXCC albo spoza nich oraz podać wartości pola wymiany, które nie są mnożnikiem. QSO niespełniające ograniczenia MUST nadal dawać punkty według punktacji. Stacja o nieustalonym kraju MUST NOT dawać mnożnika z ograniczeniem do krajów. Pominięte wartości przy mnożniku innym niż pole wymiany i nieznana nazwa w opisie mnożnika MUST powodować odrzucenie definicji.

#### Scenario: Kraj spoza listy
- **GIVEN** definicja, w której mnożnikiem są kraje DXCC ograniczone do Niemiec i Francji
- **WHEN** operator zapisuje pierwsze QSO z K1ABC, a potem z DL1ABC
- **THEN** oba QSO dają punkty, a mnożnikiem są tylko Niemcy

#### Scenario: Literówka w opisie mnożnika
- **GIVEN** plik użytkownika, w którym nazwa ograniczenia mnożnika zawiera literówkę
- **WHEN** program wczytuje definicje
- **THEN** program pomija ten plik i podaje jego nazwę z opisem błędu w oknie wyboru zawodów i we wpisie WARN w Dzienniku

### Requirement: Prefiks znaku jako mnożnik
Mnożnik prefiksowy SHALL liczyć prefiks według zasad WPX: początek znaku do ostatniej cyfry włącznie. Dopisany do znaku prefiks innego kraju MUST zastąpić prefiks znaku, a prefiks bez cyfry MUST dostać na końcu 0. Pojedyncza cyfra po ukośniku MUST zastąpić cyfrę prefiksu. Dopiski takie jak `/P`, `/M`, `/A`, `/MM`, `/AM` i `/QRP` MUST NOT zmieniać prefiksu.

#### Scenario: Prefiksy znaków
- **WHEN** program ustala prefiksy znaków ON4UN, OR5EU, OP4K, ON4UN/P, ON4UN/5, ON/DL1ABC i OR70UBA
- **THEN** są to kolejno ON4, OR5, OP4, ON4, ON5, ON0 i OR70

#### Scenario: Prefiks przed zapisem QSO
- **GIVEN** zawody UBA DX CW i zaliczony na 20M prefiks ON4
- **WHEN** operator wpisuje w New QSO na 20M znak OP4K
- **THEN** New QSO pokazuje mnożnik OP4

### Requirement: Zawody REF
W zawodach REF CW i REF SSB stacja z Francji, Korsyki i francuskich terytoriów zamorskich SHALL nadawać RST i departament, `00` (F6REF) albo prefiks terytorium, a pozostałe RST i numer. Stacje spoza Francji MUST pracować tylko z francuskimi, a stację zalicza się raz na paśmie. Mnożnikami MUST być na każdym paśmie odebrane departamenty, `00` i prefiksy, a dla stacji francuskich także pozostałe kraje DXCC. Odebrany departament MUST trafiać do `STATE`.

#### Scenario: Stacja z Polski
- **GIVEN** SP9ABC w zawodach REF CW na 20M
- **WHEN** zapisuje QSO z F6KQV z odebranym 67 i z FM5XX z odebranym FM
- **THEN** punkty to 1 i 3, mnożniki to 67 i FM, wynik wynosi 8, a QSO z F6KQV ma `STATE` 67

#### Scenario: Stacja z Francji
- **GIVEN** F5ABC z departamentu 75 w zawodach REF CW na 20M
- **WHEN** zapisuje QSO z F6KQV (67), FM5XX (FM), SP9ABC (001) i K1ABC (002)
- **THEN** punkty to 6, 15, 1 i 2, mnożniki to 67, FM, Polska i USA, a wynik wynosi 96

#### Scenario: Nieistniejący departament
- **WHEN** operator próbuje zapisać QSO z F6KQV z odebraną grupą 96
- **THEN** program nie zapisuje QSO i wskazuje niepoprawny departament w grupie odebranej

#### Scenario: Stacja spoza Francji
- **GIVEN** SP9ABC w zawodach REF CW
- **WHEN** próbuje zapisać QSO z DL1ABC
- **THEN** program nie zapisuje QSO i informuje, że łączność nie pasuje do zawodów

### Requirement: Zawody UBA DX
W zawodach UBA DX CW i UBA DX SSB stacja z Belgii SHALL nadawać RST, numer i sekcję UBA, a pozostałe RST i numer. Stację zalicza się raz na paśmie. Punkty i mnożniki MUST odpowiadać regulaminowi osobno dla stacji z Belgii i spoza niej. Sekcja `XXX` MUST NOT być mnożnikiem. QSO z Rosją i Białorusią MUST dawać 0 punktów i żadnego mnożnika. Wynik MUST NOT zawierać premii procentowej, którą dolicza organizator.

#### Scenario: Stacja z Polski
- **GIVEN** SP9ABC w zawodach UBA DX CW na 20M
- **WHEN** zapisuje QSO z ON4UN (`001ACC`), DL1ABC (`002`), K1ABC (`003`) i UA3ABC (`004`)
- **THEN** punkty to 10, 3, 1 i 0, mnożniki to sekcja ACC, prefiks ON4 i Niemcy, a wynik wynosi 42

#### Scenario: Stacja z Belgii
- **GIVEN** ON4UN w zawodach UBA DX CW na 20M
- **WHEN** zapisuje QSO z ON5AZ (`001ACC`), DL1ABC (`002`), K1ABC (`003`) i UA3ABC (`004`)
- **THEN** punkty to 1, 2, 3 i 0, mnożniki to sekcja ACC, Belgia, Niemcy i USA, a wynik wynosi 24

#### Scenario: Stacja bez członkostwa w UBA
- **GIVEN** SP9ABC w zawodach UBA DX CW na 20M, bez wcześniejszych QSO
- **WHEN** zapisuje QSO z ON4ABC z odebraną grupą `001XXX`
- **THEN** QSO daje 10 punktów i jeden mnożnik, prefiks ON4

## MODIFIED Requirements

### Requirement: Definicje w repozytorium
Projekt SHALL zawierać pliki definicji SP DX, CQ WW DX (CW i SSB), ARRL International DX (CW i SSB), IARU HF Championship, PGA-TEST, PGA-DIGI, REF (CW i SSB) i UBA DX (CW i SSB), zgodne z aktualnymi regulaminami. Zawody obecne na liście `Contest_ID` w ADIF MUST mieć `CONTEST_ID` z tej listy. Te same pliki MUST trafiać do paczek programu i MUST dawać się skopiować do katalogu użytkownika `contests`, żeby je zmienić albo używać ich bez paczki.

#### Scenario: Skopiowane definicje
- **GIVEN** program uruchomiony bez paczki, a użytkownik skopiował pliki definicji z projektu do katalogu `contests`
- **WHEN** użytkownik przełącza na tryb Contest
- **THEN** lista zawodów zawiera SP DX, CQ WW DX CW, CQ WW DX SSB, ARRL DX CW, ARRL DX SSB, IARU HF, PGA-TEST, PGA-DIGI, REF CW, REF SSB, UBA DX CW i UBA DX SSB

#### Scenario: Identyfikator SP DX
- **WHEN** operator tworzy profil w zawodach SP DX, zapisuje QSO i eksportuje log do ADIF
- **THEN** QSO ma `CONTEST_ID` równy `SPDXContest` bez względu na wielkość liter

### Requirement: Definicje w paczkach programu
Każda paczka programu (`OxiLog.app` dla macOS, AppImage dla Linuksa oraz `.zip` i `.msi` dla Windows) SHALL zawierać wszystkie pliki definicji zawodów z repozytorium. Program MUST szukać ich w miejscu wyznaczonym względem własnego pliku, niezależnie od bieżącego katalogu. Budowanie w GitHub Actions MUST kończyć się błędem, gdy w paczce brakuje którejkolwiek definicji.

#### Scenario: Pierwsze uruchomienie z paczki
- **GIVEN** pobrana paczka i komputer bez katalogu danych OxiLog
- **WHEN** użytkownik otwiera log i przełącza na tryb Contest
- **THEN** lista zawodów zawiera SP DX, CQ WW DX CW, CQ WW DX SSB, ARRL DX CW, ARRL DX SSB, IARU HF, PGA-TEST, PGA-DIGI, REF CW, REF SSB, UBA DX CW i UBA DX SSB

#### Scenario: Uruchomienie z innego katalogu
- **GIVEN** rozpakowane archiwum `.zip` dla Windows
- **WHEN** użytkownik uruchamia `oxilog.exe`, gdy bieżącym katalogiem jest katalog domowy
- **THEN** lista zawodów zawiera definicje z archiwum

#### Scenario: Nowa definicja w repozytorium
- **GIVEN** do repozytorium dodano plik kolejnych zawodów
- **WHEN** GitHub Actions buduje paczki
- **THEN** każda paczka zawiera ten plik bez zmiany konfiguracji pakowania

### Requirement: Duplikaty i mnożniki w zawodach
W trybie Contest program SHALL oceniać duplikat według reguły duplikatu z definicji, a mnożniki według definicji. Pod uwagę MUST brać wyłącznie QSO aktywnego profilu zawodów. Mnożnik MAY liczyć się raz w zawodach albo osobno na każdym paśmie. Rodzaje mnożników: kraj DXCC, strefa CQ, strefa ITU, kontynent, prefiks znaku, wartość pola tekstowego wymiany (np. województwo, stan, centrala IARU).

#### Scenario: Nowa strefa na paśmie
- **GIVEN** zawody CQ WW (mnożniki: kraje i strefy CQ na każdym paśmie), w profilu QSO ze strefą 14 tylko na 40M
- **WHEN** użytkownik wpisuje w New QSO stację ze strefy 14 na 20M
- **THEN** New QSO pokazuje, że łączność da mnożnik strefy 14
