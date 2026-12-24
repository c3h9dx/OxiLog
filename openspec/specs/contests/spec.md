# contests Specification

## Purpose

Określa pracę w zawodach: definicje zawodów w plikach konfiguracyjnych, tryb pracy Standard/Contest, wybór zawodów i Profilu QSO, numerację łączności, duplikaty i mnożniki.

## Requirements

### Requirement: Definicje zawodów w plikach
Program SHALL czytać definicje zawodów wyłącznie z plików tekstowych, po jednym pliku na zawody, z paczki programu i z katalogu użytkownika. Program MUST NOT zawierać definicji zawodów w kodzie, MUST NOT zapisywać, zmieniać ani przywracać plików w żadnym z tych miejsc i MUST NOT pozwalać edytować definicji w interfejsie.

#### Scenario: Własne zawody
- **GIVEN** użytkownik dodał w katalogu `contests` plik z definicją zawodów „SP9 Sprint”
- **WHEN** użytkownik uruchamia program i wybiera tryb Contest
- **THEN** lista zawodów zawiera „SP9 Sprint”

#### Scenario: Usunięty plik
- **GIVEN** użytkownik usunął z katalogu `contests` plik „SP9 Sprint”, którego nie ma w paczce
- **WHEN** program startuje ponownie
- **THEN** zawodów „SP9 Sprint” nie ma na liście, a katalog nie dostaje żadnego pliku

### Requirement: Błędy i brak definicji
Plik definicji z błędem SHALL być pominięty, a program MUST pokazać jego nazwę i opis błędu i działać z pozostałymi definicjami. Brak katalogu z paczki albo katalogu użytkownika MUST NOT być błędem. Gdy żadne z tych miejsc nie zawiera poprawnej definicji, okno wyboru zawodów MUST pokazać ścieżkę katalogu użytkownika i informację, że definicje trzeba do niego skopiować, a program MUST zostać w trybie Standard.

#### Scenario: Błąd w pliku definicji
- **GIVEN** plik definicji z błędem składni
- **WHEN** program startuje
- **THEN** program pokazuje nazwę pliku i opis błędu, a pozostałe zawody są dostępne

#### Scenario: Brak definicji
- **GIVEN** program uruchomiony bez paczki i pusty albo nieistniejący katalog `contests`
- **WHEN** użytkownik przełącza na tryb Contest
- **THEN** okno pokazuje ścieżkę katalogu użytkownika i informację o kopiowaniu definicji, a program zostaje w trybie Standard

### Requirement: Definicje w repozytorium
Projekt SHALL zawierać pliki definicji SP DX, CQ WW DX (CW i SSB), ARRL International DX (CW i SSB), IARU HF Championship, PGA-TEST, PGA-DIGI, REF (CW i SSB) i UBA DX (CW i SSB), zgodne z aktualnymi regulaminami. Zawody obecne na liście `Contest_ID` w ADIF MUST mieć `CONTEST_ID` z tej listy. Te same pliki MUST trafiać do paczek programu i MUST dawać się skopiować do katalogu użytkownika `contests`, żeby je zmienić albo używać ich bez paczki.

#### Scenario: Skopiowane definicje
- **GIVEN** program uruchomiony bez paczki, a użytkownik skopiował pliki definicji z projektu do katalogu `contests`
- **WHEN** użytkownik przełącza na tryb Contest
- **THEN** lista zawodów zawiera SP DX, CQ WW DX CW, CQ WW DX SSB, ARRL DX CW, ARRL DX SSB, IARU HF, PGA-TEST, PGA-DIGI, REF CW, REF SSB, UBA DX CW i UBA DX SSB

#### Scenario: Identyfikator SP DX
- **WHEN** operator tworzy profil w zawodach SP DX, zapisuje QSO i eksportuje log do ADIF
- **THEN** QSO ma `CONTEST_ID` równy `SPDXContest` bez względu na wielkość liter

### Requirement: Pierwszeństwo definicji użytkownika
Program SHALL czytać definicje najpierw z paczki, a potem z katalogu użytkownika, i pokazywać je na jednej liście. Definicje MUST być rozpoznawane po nazwie pliku: poprawny plik użytkownika MUST w całości zastąpić definicję z paczki o tej samej nazwie pliku, a plik o innej nazwie MUST dodać osobne zawody. Plik użytkownika z błędem MUST NOT usuwać definicji z paczki o tej samej nazwie.

#### Scenario: Zmieniona definicja z paczki
- **GIVEN** paczka z plikiem `spdxcontest.ron` i plik `spdxcontest.ron` w katalogu użytkownika ze zmienioną nazwą zawodów „SP DX klubowy”
- **WHEN** użytkownik przełącza na tryb Contest
- **THEN** lista zawiera „SP DX klubowy” i nie zawiera SP DX z paczki, a pozostałe zawody z paczki są bez zmian

#### Scenario: Dodatkowe zawody
- **GIVEN** paczka z sześcioma definicjami i plik `sp9-sprint.ron` w katalogu użytkownika
- **WHEN** użytkownik przełącza na tryb Contest
- **THEN** lista zawiera siedem zawodów, w tym „SP9 Sprint”

#### Scenario: Błąd w pliku zastępującym
- **GIVEN** paczka z plikiem `spdxcontest.ron` i plik `spdxcontest.ron` z błędem składni w katalogu użytkownika
- **WHEN** program wczytuje definicje
- **THEN** program pokazuje nazwę pliku i opis błędu, a na liście jest SP DX z paczki

#### Scenario: Powrót do definicji z paczki
- **GIVEN** plik `spdxcontest.ron` użytkownika zastępuje definicję z paczki
- **WHEN** użytkownik usuwa ten plik i uruchamia program ponownie
- **THEN** lista zawiera SP DX z paczki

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

### Requirement: Katalog użytkownika z definicjami
Katalogiem użytkownika z definicjami zawodów SHALL być `contests` w katalogu danych programu, poza katalogiem `cache` z kopiami danych z internetu. Program MUST NOT czytać dawnego katalogu `cache/contests` ani zmieniać jego plików.

#### Scenario: Pliki w dawnym katalogu
- **GIVEN** plik „SP9 Sprint” jest tylko w `cache/contests`
- **WHEN** program startuje
- **THEN** zawodów „SP9 Sprint” nie ma na liście, a plik zostaje na miejscu bez zmian

### Requirement: Zawartość definicji
Definicja zawodów SHALL określać nazwę, wartość `CONTEST_ID` ADIF, opcjonalnie dozwolone emisje, pola wymiany nadawanej i odbieranej, regułę duplikatu (raz w zawodach, na paśmie albo na paśmie w każdej emisji) i mnożniki, których lista MAY być pusta. Pole wymiany MUST być jednym z rodzajów: RST, numer łączności, tekst. Pole tekstowe MAY wskazywać pole ADIF, do którego trafia też wartość (strefa CQ lub ITU, stan, lokator, powiat). Zestaw pól MAY zależeć od kraju DXCC stacji nadającej.

#### Scenario: Wymiana zależna od kraju
- **GIVEN** definicja SP DX: stacje z Polski nadają RST i województwo, pozostałe RST i numer
- **WHEN** stacja SP9ABC pracuje z DL1ABC
- **THEN** wymiana nadawana to RST i województwo, a odbierana to RST i numer

#### Scenario: Numer i lokator w wymianie
- **GIVEN** definicja, w której każda stacja nadaje RST, numer i lokator wskazujący pole ADIF lokatora
- **WHEN** program wczytuje definicję, a operator wchodzi w te zawody
- **THEN** grupa odebrana przyjmuje wpis „015 JO90AB” jako numer 15 i lokator JO90AB

### Requirement: Poprawność lokatora w wymianie
Definicja MAY określać, że pole wymiany jest lokatorem. Takie pole SHALL przyjmować wyłącznie poprawny lokator Maidenhead z 4, 6 albo 8 znakami, bez względu na wielkość liter. Pole wskazujące pole ADIF lokatora MUST być sprawdzane tak samo, także bez osobnej reguły. Niepoprawny lokator MUST wstrzymać zapis QSO ze wskazaniem grupy i składnika.

#### Scenario: Lokator małymi literami
- **GIVEN** aktywne zawody z numerem i lokatorem w wymianie
- **WHEN** operator zapisuje QSO z odebraną grupą „015 jo90ab”
- **THEN** QSO zostaje zapisane z odebranym lokatorem JO90AB

#### Scenario: Litera O zamiast zera
- **GIVEN** aktywne zawody z numerem i lokatorem w wymianie
- **WHEN** operator próbuje zapisać QSO z odebraną grupą „015 JO9O”
- **THEN** program nie zapisuje QSO, zachowuje wpis i wskazuje niepoprawny lokator w grupie odebranej

#### Scenario: Lokator dwuznakowy
- **GIVEN** aktywne zawody z numerem i lokatorem w wymianie
- **WHEN** operator próbuje zapisać QSO z odebraną grupą „015 JO”
- **THEN** program nie zapisuje QSO i wskazuje niepoprawny lokator w grupie odebranej

### Requirement: Tryb pracy Standard i Contest
Program SHALL zapamiętywać tryb Standard/Contest wybierany poleceniem „Przełącz tryb Standard / Contest” w menu Contest i stosować jego układ w New QSO. Wejście w tryb Contest MUST wymagać wyboru zawodów i aktywować wybrany lub utworzony w tym oknie Profil QSO. Dla nowego profilu program MUST wypełnić `CONTEST_ID` z definicji. Wyjście z trybu Contest MUST przywracać wcześniej aktywny profil.

#### Scenario: Wejście w zawody
- **GIVEN** tryb Standard i aktywny profil „Dom”
- **WHEN** użytkownik przełącza na tryb Contest, wybiera CQ WW DX CW i tworzy profil „CQWW CW 2026” z danymi stacji z „Dom”
- **THEN** aktywny jest „CQWW CW 2026” z identyfikatorem CQ-WW-CW, New QSO ma układ Contest z polami CQ WW, a tytuł okna lub pasek stanu pokazuje nazwę zawodów

#### Scenario: Kontynuacja zawodów
- **GIVEN** profil „CQWW CW 2026” z 120 QSO z tych zawodów
- **WHEN** użytkownik po ponownym uruchomieniu programu wchodzi w tryb Contest i wybiera ten profil
- **THEN** następny numer łączności to 121, a duplikaty i mnożniki uwzględniają 120 QSO

#### Scenario: Powrót do trybu Standard
- **GIVEN** tryb Contest z profilem „CQWW CW 2026”, wcześniej aktywny „Dom”
- **WHEN** użytkownik przełącza na tryb Standard
- **THEN** aktywny jest „Dom”, a New QSO ma układ Standard

#### Scenario: Anulowanie wyboru
- **GIVEN** tryb Standard
- **WHEN** użytkownik przełącza na tryb Contest i zamyka okno wyboru zawodów bez wyboru
- **THEN** program zostaje w trybie Standard

#### Scenario: Tryb po ponownym uruchomieniu
- **GIVEN** tryb Contest z CQ WW DX CW i profilem „CQWW CW 2026”
- **WHEN** użytkownik zamyka i uruchamia program z tym samym logiem
- **THEN** program jest w trybie Contest z tymi zawodami i tym profilem

### Requirement: Numeracja łączności
Gdy definicja zawodów ma w wymianie nadawanej numer łączności, program SHALL proponować w New QSO numer o jeden większy od największego numeru nadanego w QSO aktywnego profilu zawodów (1 dla pustego). Po zapisie QSO numer MUST się zwiększyć. Użytkownik MAY zmienić proponowany numer przed zapisem.

#### Scenario: Kolejne numery
- **GIVEN** profil zawodów z numerem w wymianie i QSO z numerami nadanymi 1–14
- **WHEN** użytkownik zapisuje QSO
- **THEN** QSO ma numer nadany 15, a New QSO proponuje 16

#### Scenario: Usunięta ostatnia łączność
- **GIVEN** QSO z numerami nadanymi 1–15
- **WHEN** użytkownik usuwa QSO z numerem 15
- **THEN** New QSO proponuje 15

### Requirement: Duplikaty i mnożniki w zawodach
W trybie Contest program SHALL oceniać duplikat według reguły duplikatu z definicji, a mnożniki według definicji. Pod uwagę MUST brać wyłącznie QSO aktywnego profilu zawodów. Mnożnik MAY liczyć się raz w zawodach albo osobno na każdym paśmie. Rodzaje mnożników: kraj DXCC, strefa CQ, strefa ITU, kontynent, prefiks znaku, wartość pola tekstowego wymiany (np. województwo, stan, centrala IARU).

#### Scenario: Nowa strefa na paśmie
- **GIVEN** zawody CQ WW (mnożniki: kraje i strefy CQ na każdym paśmie), w profilu QSO ze strefą 14 tylko na 40M
- **WHEN** użytkownik wpisuje w New QSO stację ze strefy 14 na 20M
- **THEN** New QSO pokazuje, że łączność da mnożnik strefy 14

### Requirement: Wymiana i mnożniki IARU HF
Definicja IARU HF SHALL przyjmować jako wymianę strefę ITU 1–90, skrót organizacji HQ (w tym IARU) albo kod AC, R1, R2 lub R3. Każda poprawna wartość MUST zaliczać odpowiedni mnożnik raz na paśmie, niezależnie od emisji. Wymiana HQ lub funkcyjna MUST NOT zaliczać strefy ITU.

#### Scenario: HQ i strefa z tego samego kraju
- **GIVEN** w profilu IARU HF zaliczono strefę ITU 28 na 20M
- **WHEN** operator zapisuje QSO na 20M z niemiecką stacją HQ nadającą DARC
- **THEN** QSO zalicza mnożnik DARC na 20M

#### Scenario: Kod funkcyjny na dwóch emisjach
- **GIVEN** w profilu IARU HF zaliczono R1 na 20M w CW
- **WHEN** operator zapisuje kolejne poprawne QSO z wymianą R1 na 20M w SSB
- **THEN** R1 pozostaje jednym mnożnikiem na 20M

### Requirement: Podmioty krajowe CQ WW
Definicje CQ WW CW i SSB SHALL liczyć mnożniki krajowe na każdym paśmie według zbioru podmiotów CQ WW obejmującego DXCC, dodatkowe podmioty WAE oraz IG9/IH9. Program MUST stosować tę samą klasyfikację dla zapisanych QSO i nowych kandydatów.

#### Scenario: Sycylia jako dodatkowy podmiot
- **GIVEN** na 20M zaliczono Włochy, ale w profilu CQ WW nie zaliczono Sycylii
- **WHEN** program ocenia stację IT9 z Sycylii na 20M
- **THEN** Sycylia jest nowym mnożnikiem krajowym, także gdy strefa CQ została już zaliczona

### Requirement: Automatyczny wybór zawodów z aktywnego profilu
Przy przełączeniu ze Standard na Contest program SHALL porównać niepusty `CONTEST_ID` aktywnego Profilu QSO z identyfikatorami w dostępnych definicjach, bez rozróżniania wielkości liter. Gdy pasuje dokładnie jedna definicja, program MUST wejść w te zawody z aktywnym profilem bez otwierania okna „Zawody”. W pozostałych przypadkach MUST otworzyć to okno i pozostać w trybie Standard do zatwierdzenia wyboru.

#### Scenario: Jedna pasująca definicja
- **GIVEN** aktywny profil ma identyfikator CQ-WW-CW, a jedna dostępna definicja podaje `cq-ww-cw`
- **WHEN** użytkownik przełącza na Contest
- **THEN** program wchodzi w CQ WW CW z tym samym profilem i bez okna wyboru

#### Scenario: Brak dopasowania
- **GIVEN** aktywny profil nie ma identyfikatora lub żadna dostępna definicja do niego nie pasuje
- **WHEN** użytkownik przełącza na Contest
- **THEN** program pokazuje okno „Zawody” i zachowuje tryb Standard do zatwierdzenia wyboru

#### Scenario: Kilka definicji o wspólnym identyfikatorze
- **GIVEN** dwie dostępne definicje mają identyfikator aktywnego profilu
- **WHEN** użytkownik przełącza na Contest
- **THEN** program pokazuje obie definicje do ręcznego wyboru

### Requirement: Filtrowanie profili w oknie zawodów
Po wybraniu zawodów w oknie „Zawody” lista istniejących Profili QSO SHALL zawierać wyłącznie profile z pasującym `CONTEST_ID`, bez rozróżniania wielkości liter. Program MUST sprawdzić zgodność także przy zatwierdzeniu istniejącego profilu. Opcja „Nowy profil” MUST być dostępna dla wybranych zawodów.

#### Scenario: Profile dla wybranych zawodów
- **GIVEN** log ma profile z identyfikatorami CQ-WW-CW, CQ-WW-SSB i profil z pustym identyfikatorem
- **WHEN** użytkownik wybiera CQ WW CW w oknie „Zawody”
- **THEN** lista pokazuje profile z CQ-WW-CW oraz opcję „Nowy profil”

#### Scenario: Zmiana zawodów unieważnia wybrany profil
- **GIVEN** w oknie „Zawody” wybrano CQ WW CW i pasujący profil
- **WHEN** użytkownik wybiera CQ WW SSB
- **THEN** lista pokazuje profile z CQ-WW-SSB, a profil CQ-WW-CW przestaje być zaznaczony i dostępny

#### Scenario: Brak pasujących profili
- **GIVEN** żaden profil w logu nie ma identyfikatora wybranych zawodów
- **WHEN** użytkownik rozwija listę profili
- **THEN** może wybrać utworzenie nowego profilu, który otrzyma identyfikator tych zawodów

### Requirement: Emisja ogólna w dozwolonych emisjach zawodów
Emisja QSO SHALL spełniać listę dozwolonych emisji zawodów, gdy lista zawiera tę emisję albo jej emisję ogólną ADIF (`MODE`). USB i LSB MUST liczyć się jako SSB, a podtryby, np. FT4, jako ich emisja ogólna. Ta sama zasada MUST obowiązywać przy zapisie QSO w trybie Contest, w wyniku zawodów, przy wejściu w tryb Contest i w eksporcie Cabrillo.

#### Scenario: USB w zawodach SSB
- **GIVEN** tryb Contest z CQ WW DX SSB i radio na USB
- **WHEN** operator zapisuje QSO z DL1ABC na 14,2 MHz
- **THEN** QSO zapisuje się z emisją USB i liczy do wyniku zawodów

#### Scenario: Wejście w zawody z wstęgą
- **GIVEN** tryb Standard z emisją LSB w New QSO
- **WHEN** operator wchodzi w zawody CQ WW DX SSB
- **THEN** New QSO zachowuje emisję LSB

#### Scenario: Emisja spoza zawodów
- **GIVEN** tryb Contest z CQ WW DX SSB
- **WHEN** operator zapisuje QSO z emisją FT8
- **THEN** program odmawia zapisu, bo FT8 nie jest dozwolone w tych zawodach

### Requirement: Polecenie przełączania trybu w menu Contest
Polecenie „Przełącz tryb Standard / Contest” SHALL być w menu Contest ze skrótem Ctrl+L (Cmd+L na macOS) i MUST być aktywne tylko przy otwartym logu. Menu Okno MUST NOT zawierać tego polecenia.

#### Scenario: Polecenie w menu Contest
- **GIVEN** otwarty log
- **WHEN** operator otwiera menu Contest
- **THEN** menu zawiera aktywne polecenie „Przełącz tryb Standard / Contest” ze skrótem Ctrl+L (Cmd+L na macOS), a menu Okno go nie zawiera

#### Scenario: Polecenie bez otwartego logu
- **GIVEN** program bez otwartego logu
- **WHEN** operator otwiera menu Contest
- **THEN** polecenie „Przełącz tryb Standard / Contest” jest nieaktywne, a skrót Ctrl+L nie zmienia trybu

### Requirement: Grupa kontrolna pisana łącznie
Definicja MAY określać, że składniki grupy kontrolnej poza RST pisze się łącznie. Program SHALL wtedy łączyć je bez odstępu we własnej grupie, w komunikatach CW i w Cabrillo. Bez tego ustawienia składniki MUST być oddzielone odstępem. Ustawienie MUST NOT wpływać na to, jakie wpisy operatora program przyjmuje, ani na sposób zapisu wymiany w QSO.

#### Scenario: Dwie definicje z numerem i kodem
- **GIVEN** definicja z grupą pisaną łącznie i druga bez tego ustawienia, obie z numerem i kodem w wymianie
- **WHEN** operator zapisuje i eksportuje w każdej z nich QSO z odebraną grupą `001KS01`
- **THEN** oba QSO mają `SRX` 1 i `SRX_STRING` KS01, a w Cabrillo pierwsze ma `001KS01`, a drugie `001 KS01`

### Requirement: Wzór wartości w wymianie
Definicja MAY określać wzór pola tekstowego wymiany, w którym `A` oznacza literę A–Z, a `9` cyfrę. Pole SHALL przyjmować wyłącznie wartości o tej samej długości co wzór i zgodne z nim znak po znaku, bez względu na wielkość liter. Wzór pusty albo z innym znakiem MUST powodować odrzucenie definicji.

#### Scenario: Kod gminy
- **GIVEN** pole ze wzorem `AA99`
- **WHEN** operator wpisuje `el09`
- **THEN** program przyjmuje wartość EL09

#### Scenario: Litera O zamiast zera
- **GIVEN** pole ze wzorem `AA99`
- **WHEN** operator wpisuje `ELO9`
- **THEN** program odrzuca wartość i wskazuje niepoprawny składnik

### Requirement: Zawody PGA-TEST i PGA-DIGI
W PGA-TEST i PGA-DIGI stacja z Polski SHALL nadawać RST, numer i kod gminy pisane łącznie, a stacja zagraniczna RST i numer. PGA-TEST MUST dopuszczać 80M, CW i SSB, i zaliczać stację raz na każdej emisji. PGA-DIGI MUST dopuszczać 80M, RTTY i PSK, i zaliczać stację raz w zawodach niezależnie od emisji. Każde zaliczone QSO daje 1 punkt, bez mnożników.

#### Scenario: Ta sama stacja na dwóch emisjach w PGA-TEST
- **GIVEN** w profilu PGA-TEST jest QSO z SP8OOB na CW
- **WHEN** operator zapisuje QSO z SP8OOB na SSB
- **THEN** wynik wynosi 2 punkty i nie ma duplikatu

#### Scenario: Ta sama stacja na dwóch emisjach w PGA-DIGI
- **GIVEN** w profilu PGA-DIGI jest QSO z SP8OOB na RTTY
- **WHEN** operator zapisuje QSO z SP8OOB na PSK63
- **THEN** drugie QSO jest duplikatem, a wynik wynosi 1 punkt

#### Scenario: Stacja zagraniczna
- **GIVEN** aktywne zawody PGA-TEST
- **WHEN** operator zapisuje QSO z DL8UAA z odebraną grupą `031`
- **THEN** QSO zostaje zapisane z numerem odebranym 31 bez kodu gminy

#### Scenario: Profil bez kodu gminy
- **GIVEN** aktywne zawody PGA-TEST, a powiat w profilu stacji to `LN`
- **WHEN** operator próbuje zapisać QSO
- **THEN** program nie zapisuje QSO i wskazuje niepoprawny kod gminy w grupie nadawanej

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

### Requirement: Definicja bez listy emisji
Definicja zawodów MAY nie podawać dozwolonych emisji albo podawać pustą listę. Program SHALL wtedy dopuszczać każdą emisję przy zapisie QSO, w wyniku zawodów i w eksporcie Cabrillo, a przy wejściu w zawody MUST zachować emisję z New QSO. Zapis QSO bez emisji MUST pozostać niemożliwy.

#### Scenario: Zapis w dowolnej emisji
- **GIVEN** definicja bez pola emisji i aktywne zawody z tej definicji
- **WHEN** operator zapisuje poprawne QSO w CW, a potem w FT8
- **THEN** oba QSO są zapisane i liczą się do wyniku zawodów

#### Scenario: Wejście w zawody
- **GIVEN** tryb Standard z emisją RTTY w New QSO
- **WHEN** operator wchodzi w zawody, których definicja nie podaje emisji
- **THEN** New QSO zachowuje emisję RTTY

### Requirement: Moc w grupie nadawanej
W zawodach, w których stacja nadaje moc, program SHALL zostawić ten składnik grupy nadawanej pusty, dopóki operator go nie wpisze. Po zapisie QSO wpisana wartość MUST zostać na kolejne QSO do wyjścia z zawodów, wejścia w nie ponownie, zmiany zawodów albo zamknięcia programu.

#### Scenario: Pierwsze QSO w ARRL DX
- **GIVEN** stacja z Polski, aktywne zawody ARRL DX CW, grupa nadawana jeszcze niewpisana
- **WHEN** operator otwiera New QSO
- **THEN** pole grupy nadawanej jest puste

#### Scenario: Kolejne QSO
- **GIVEN** zapisane QSO w ARRL DX CW z grupą nadawaną 100
- **WHEN** operator wpisuje kolejny znak
- **THEN** pole grupy nadawanej zawiera 100

### Requirement: Korespondent z DXCC 0 w zawodach
QSO z DXCC 0 SHALL być w zawodach traktowane tak jak QSO bez ustalonego kraju: MUST NOT dawać mnożnika kraju DXCC, spełniać warunku „z podanych krajów” ani „spoza podanych krajów”, ani liczyć się jako ten sam kraj co inne QSO. Mnożniki niezależne od kraju, np. strefa CQ, MUST liczyć się jak zwykle.

#### Scenario: Mnożniki
- **GIVEN** definicja z mnożnikami kraju DXCC i strefy CQ
- **WHEN** w profilu zawodów jest jedno QSO z SP9ABC/MM z DXCC 0 i strefą CQ 14
- **THEN** zaliczony jest tylko mnożnik strefy 14

#### Scenario: Warunek spoza kraju
- **GIVEN** definicja, w której mnożnik kraju dotyczy tylko korespondentów spoza Polski
- **WHEN** w profilu zawodów jest QSO z DXCC 0
- **THEN** QSO nie daje tego mnożnika

### Requirement: Polecenie „Nowe zawody…” w menu Contest
Menu Contest SHALL zawierać pozycję „Nowe zawody…” bezpośrednio pod przełącznikiem trybu, aktywną tylko przy otwartym logu. Polecenie MUST otwierać okno „Nowe zawody” z listą zawodów w trybie Standard i w trybie Contest, bez automatycznego wyboru zawodów z aktywnego profilu.

#### Scenario: Aktywny profil pasuje do zawodów
- **GIVEN** tryb Standard i aktywny profil z identyfikatorem CQ-WW-CW
- **WHEN** operator wybiera „Nowe zawody…”
- **THEN** program pokazuje okno „Nowe zawody” bez wybranych zawodów i zostaje w trybie Standard

#### Scenario: Polecenie bez otwartego logu
- **GIVEN** program bez otwartego logu
- **WHEN** operator otwiera menu Contest
- **THEN** pozycja „Nowe zawody…” jest nieaktywna

#### Scenario: Brak definicji
- **GIVEN** nie ma żadnej poprawnej definicji zawodów
- **WHEN** operator wybiera „Nowe zawody…”
- **THEN** okno podaje ścieżkę katalogu użytkownika na definicje, a tryb pracy się nie zmienia

### Requirement: Nowy profil dla nowych zawodów
Zatwierdzenie okna „Nowe zawody” SHALL zawsze tworzyć nowy Profil QSO, aktywować go i włączać tryb Contest z wybranymi zawodami. Okno MUST NOT pokazywać istniejących profili. Profil MUST dostać dane stacji z aktywnego profilu i `CONTEST_ID` z definicji. Bez aktywnego profilu okno MUST wymagać znaku stacji.

#### Scenario: Te same zawody drugi raz
- **GIVEN** log z profilem „CQ WW DX CW 2026”, który ma 120 QSO, i zapamiętaną sesją tych zawodów
- **WHEN** operator wybiera „Nowe zawody…”, wskazuje CQ WW DX CW i zatwierdza
- **THEN** powstaje drugi profil z identyfikatorem CQ-WW-CW, numeracja zaczyna się od 1, a dotychczasowy profil i jego QSO się nie zmieniają

#### Scenario: Bez aktywnego profilu
- **GIVEN** log bez aktywnego Profilu QSO
- **WHEN** operator wybiera zawody w oknie „Nowe zawody”
- **THEN** okno pokazuje pole znaku stacji, a „Rozpocznij” jest nieaktywne, dopóki znak jest pusty

#### Scenario: Anulowanie
- **GIVEN** tryb Contest z profilem „CQ WW DX CW 2026”
- **WHEN** operator otwiera okno „Nowe zawody” i je anuluje
- **THEN** program zostaje w tych samych zawodach z tym samym profilem i nie tworzy nowego

#### Scenario: Błąd utworzenia profilu
- **GIVEN** tryb Contest i otwarte okno „Nowe zawody”
- **WHEN** zapis nowego profilu się nie udaje
- **THEN** program pokazuje błąd, okno pozostaje otwarte, a dotychczasowe zawody trwają

### Requirement: Proponowana nazwa nowego profilu zawodów
Po wybraniu zawodów program SHALL proponować dla nowego profilu nazwę złożoną z nazwy zawodów i bieżącego roku UTC. Gdy profil o tej nazwie już istnieje, program MUST dodać pierwszy wolny numer, począwszy od 2. Operator MUST móc zmienić nazwę.

#### Scenario: Nazwa zajęta
- **GIVEN** rok 2026 i log z profilem „CQ WW DX CW 2026”
- **WHEN** operator wybiera CQ WW DX CW w oknie „Nowe zawody”
- **THEN** proponowana nazwa to „CQ WW DX CW 2026 2”

### Requirement: Przejście między zawodami bez trybu Standard
Rozpoczęcie nowych zawodów w trybie Contest SHALL zastąpić dotychczasowe zawody bez przechodzenia przez tryb Standard. Późniejsze wyjście z trybu Contest MUST przywrócić profil, filtry i sortowanie sprzed wejścia w pierwsze z tych zawodów.

#### Scenario: Drugie zawody i powrót
- **GIVEN** operator wszedł z profilu „Dom”, z filtrem pasma 40M w oknie Log, w zawody CQ WW DX CW
- **WHEN** poleceniem „Nowe zawody…” rozpoczyna SP DX Contest, a potem przełącza na tryb Standard
- **THEN** aktywny jest profil „Dom”, a okno Log ma filtr pasma 40M bez filtra profilu zawodów

#### Scenario: Okno Log po zmianie zawodów
- **GIVEN** tryb Contest z zawodami CQ WW DX CW
- **WHEN** operator rozpoczyna SP DX Contest poleceniem „Nowe zawody…”
- **THEN** okno Log filtruje po nowym profilu, a wynik, duplikaty i mnożniki dotyczą SP DX Contest

### Requirement: Jedno okno wyboru zawodów
Program SHALL mieć najwyżej jedno okno wyboru zawodów. „Nowe zawody…” przy otwartym oknie MUST przenieść je na wierzch jako okno „Nowe zawody” z zachowanym wyborem zawodów. Przełącznik trybu przy otwartym oknie MUST tylko przenieść je na wierzch, bez zmiany trybu. W trakcie tworzenia profilu okno MUST NOT zmieniać rodzaju.

#### Scenario: Skrót przy otwartym oknie
- **GIVEN** tryb Contest i otwarte okno „Nowe zawody”
- **WHEN** operator naciska Ctrl+L
- **THEN** okno jest na wierzchu, a program zostaje w trybie Contest

#### Scenario: Zmiana rodzaju okna
- **GIVEN** okno „Zawody” z wybranym CQ WW DX CW i istniejącym profilem
- **WHEN** operator wybiera „Nowe zawody…”
- **THEN** okno ma tytuł „Nowe zawody”, nadal wybrane CQ WW DX CW i nie pokazuje istniejących profili
