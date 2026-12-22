## ADDED Requirements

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

## MODIFIED Requirements

### Requirement: Zawartość definicji
Definicja zawodów SHALL określać nazwę, wartość `CONTEST_ID` ADIF, dozwolone emisje, pola wymiany nadawanej i odbieranej, regułę duplikatu (raz w zawodach, raz na paśmie albo raz na paśmie w każdej emisji) i mnożniki, których lista MAY być pusta. Pole wymiany MUST być jednym z rodzajów: RST, numer łączności, tekst. Pole tekstowe MAY wskazywać pole ADIF, do którego trafia też jego wartość (strefa CQ, strefa ITU, stan, lokator, powiat). Zestaw pól MAY zależeć od kraju DXCC stacji nadającej.

#### Scenario: Wymiana zależna od kraju
- **GIVEN** definicja SP DX: stacje z Polski nadają RST i województwo, pozostałe RST i numer
- **WHEN** stacja SP9ABC pracuje z DL1ABC
- **THEN** wymiana nadawana to RST i województwo, a odbierana to RST i numer

#### Scenario: Numer i lokator w wymianie
- **GIVEN** definicja, w której każda stacja nadaje RST, numer i lokator wskazujący pole ADIF lokatora
- **WHEN** program wczytuje definicję, a operator wchodzi w te zawody
- **THEN** grupa odebrana przyjmuje wpis „015 JO90AB” jako numer 15 i lokator JO90AB

### Requirement: Definicje w repozytorium
Projekt SHALL zawierać pliki definicji SP DX, CQ WW DX (CW i SSB), ARRL International DX (CW i SSB), IARU HF Championship, PGA-TEST i PGA-DIGI, zgodne z aktualnymi regulaminami. Zawody obecne na liście `Contest_ID` w ADIF MUST mieć `CONTEST_ID` z tej listy. Te same pliki MUST trafiać do paczek programu i MUST dawać się skopiować do katalogu użytkownika `contests`, żeby je zmienić albo używać ich bez paczki.

#### Scenario: Skopiowane definicje
- **GIVEN** program uruchomiony bez paczki, a użytkownik skopiował pliki definicji z projektu do katalogu `contests`
- **WHEN** użytkownik przełącza na tryb Contest
- **THEN** lista zawodów zawiera SP DX, CQ WW DX CW, CQ WW DX SSB, ARRL DX CW, ARRL DX SSB, IARU HF, PGA-TEST i PGA-DIGI

#### Scenario: Identyfikator SP DX
- **WHEN** operator tworzy profil w zawodach SP DX, zapisuje QSO i eksportuje log do ADIF
- **THEN** QSO ma `CONTEST_ID` równy `SPDXContest` bez względu na wielkość liter

### Requirement: Definicje w paczkach programu
Każda paczka programu (`OxiLog.app` dla macOS, AppImage dla Linuksa oraz `.zip` i `.msi` dla Windows) SHALL zawierać wszystkie pliki definicji zawodów z repozytorium. Program MUST szukać ich w miejscu wyznaczonym względem własnego pliku, niezależnie od bieżącego katalogu. Budowanie w GitHub Actions MUST kończyć się błędem, gdy w paczce brakuje którejkolwiek definicji.

#### Scenario: Pierwsze uruchomienie z paczki
- **GIVEN** pobrana paczka i komputer bez katalogu danych OxiLog
- **WHEN** użytkownik otwiera log i przełącza na tryb Contest
- **THEN** lista zawodów zawiera SP DX, CQ WW DX CW, CQ WW DX SSB, ARRL DX CW, ARRL DX SSB, IARU HF, PGA-TEST i PGA-DIGI

#### Scenario: Uruchomienie z innego katalogu
- **GIVEN** rozpakowane archiwum `.zip` dla Windows
- **WHEN** użytkownik uruchamia `oxilog.exe`, gdy bieżącym katalogiem jest katalog domowy
- **THEN** lista zawodów zawiera definicje z archiwum

#### Scenario: Nowa definicja w repozytorium
- **GIVEN** do repozytorium dodano plik kolejnych zawodów
- **WHEN** GitHub Actions buduje paczki
- **THEN** każda paczka zawiera ten plik bez zmiany konfiguracji pakowania
