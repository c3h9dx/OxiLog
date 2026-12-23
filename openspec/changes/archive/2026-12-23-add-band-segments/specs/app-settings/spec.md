# Spec Delta

## ADDED Requirements

### Requirement: Karta QRG
Okno Ustawień SHALL mieć kartę „QRG” z tabelą pasm od 160M do 2M. Każde pasmo MUST mieć cztery częstotliwości w kHz: początek pasma, koniec CW i zarazem początek emisji cyfrowych, koniec emisji cyfrowych i zarazem początek fonii oraz koniec pasma. Poprawna zmiana MUST działać od razu i zostać po ponownym uruchomieniu programu. Karta MUST działać bez otwartego logu.

#### Scenario: Zmiana końca pasma
- **GIVEN** domyślne granice 40M i spot K1ABC na 7 225,0 kHz, którego okno Cluster nie pokazuje
- **WHEN** użytkownik wpisuje na karcie QRG koniec pasma 40M 7300
- **THEN** K1ABC od razu pojawia się w oknie Cluster, a po ponownym uruchomieniu programu koniec 40M to nadal 7300

#### Scenario: Zmiana końca segmentu
- **GIVEN** domyślne granice 40M i spot DL1ABC na 7 055,0 kHz bez nazwy emisji w komentarzu, z emisją DIGI
- **WHEN** użytkownik wpisuje na karcie QRG koniec emisji cyfrowych 40M 7050
- **THEN** spot DL1ABC ma od razu emisję SSB

#### Scenario: Karta bez otwartego logu
- **GIVEN** żaden log nie jest otwarty
- **WHEN** użytkownik zmienia na karcie QRG koniec pasma 80M na 3775
- **THEN** zmiana jest zapisana

### Requirement: Domyślne granice pasm
Bez zmian użytkownika granice pasm SHALL odpowiadać planowi 1. Regionu IARU, z końcem 40M równym 7200 kHz. Pasmo MAY nie mieć któregoś segmentu: dwie sąsiednie częstotliwości są wtedy równe.

#### Scenario: Pierwsze uruchomienie
- **GIVEN** plik ustawień bez granic pasm
- **WHEN** użytkownik otwiera kartę QRG
- **THEN** wiersz 40M ma wartości 7000, 7040, 7060 i 7200, a wiersz 20M 14000, 14070, 14112 i 14350

#### Scenario: Pasmo bez fonii
- **GIVEN** domyślne granice pasm
- **WHEN** użytkownik patrzy na wiersz 30M
- **THEN** koniec emisji cyfrowych i koniec pasma mają tę samą wartość 10150

### Requirement: Kontrola granic pasm
Karta QRG SHALL przyjmować wiersz tylko wtedy, gdy wszystkie cztery wartości są liczbami z zakresu tego pasma w ADIF, żadna nie jest mniejsza od poprzedniej, a początek pasma jest mniejszy od końca. W przeciwnym razie karta MUST wskazać błędne pole czerwoną ramką i podać przyczynę, a program MUST używać ostatnich poprawnych granic tego pasma. Niepoprawny wpis MUST przepaść po opuszczeniu karty.

#### Scenario: Zła kolejność
- **GIVEN** domyślne granice 20M
- **WHEN** użytkownik wpisuje koniec CW 14120, czyli więcej niż koniec emisji cyfrowych 14112
- **THEN** karta wskazuje błąd w wierszu 20M, a spot bez nazwy emisji na 14 115,0 kHz ma nadal emisję SSB

#### Scenario: Częstotliwość spoza pasma
- **WHEN** użytkownik wpisuje koniec pasma 40M 7350
- **THEN** karta wskazuje, że wartość jest poza pasmem 40M, a granica 7200 nadal obowiązuje

#### Scenario: Opuszczenie karty z błędem
- **GIVEN** wiersz 40M z niepoprawnym wpisem
- **WHEN** użytkownik przechodzi na inną kartę i wraca na kartę QRG
- **THEN** wiersz 40M pokazuje ostatnie poprawne wartości bez komunikatu o błędzie

### Requirement: Przywracanie domyślnych granic pasm
Karta QRG SHALL mieć przycisk przywracający domyślne granice wszystkich pasm. Gdy wszystkie granice są domyślne i żaden wiersz nie ma niepoprawnego wpisu, przycisk MUST być nieaktywny.

#### Scenario: Przywrócenie
- **GIVEN** zmieniony koniec 40M 7300 i koniec 80M 3775
- **WHEN** użytkownik wybiera przywrócenie wartości domyślnych
- **THEN** koniec 40M to 7200, koniec 80M to 3800, a przycisk jest nieaktywny

### Requirement: Zasięg granic pasm
Granice z karty QRG SHALL dotyczyć tylko spotów i Band Mapy. MUST NOT zmieniać pasma ani blokować zapisu QSO, importu, eksportu, sterowania radiem ani reguł zawodów. Pasma spoza tabeli MUST działać bez granic.

#### Scenario: QSO poza granicami
- **GIVEN** domyślne granice 40M z końcem 7200
- **WHEN** operator zapisuje w New QSO łączność na 7 225,0 kHz
- **THEN** QSO jest zapisane z pasmem 40M i częstotliwością 7 225,0 kHz

#### Scenario: Pasmo spoza tabeli
- **WHEN** cluster przysyła spot DL1ABC na 432 200,0 kHz
- **THEN** spot jest widoczny w oknie Cluster

### Requirement: Granice pasm w Dzienniku
Po zmianie granic program SHALL zapisać w Dzienniku jeden wpis INFO na zmienione pasmo, z nowymi wartościami, gdy użytkownik opuszcza kartę QRG, zamyka Ustawienia albo program. Przywrócenie wartości domyślnych MUST mieć własny wpis INFO. Niepoprawne granice w pliku ustawień MUST dać przy starcie wpis WARN z nazwą pasma i wartości domyślne tego pasma, bez utraty pozostałych ustawień.

#### Scenario: Wpis po zmianie
- **GIVEN** otwarta karta QRG
- **WHEN** użytkownik zmienia koniec 40M na 7300, wpisując go cyfra po cyfrze, i zamyka Ustawienia
- **THEN** Dziennik ma jeden nowy wpis INFO z pasmem 40M i granicami 7000, 7040, 7060 i 7300 kHz

#### Scenario: Karta bez zmian
- **WHEN** użytkownik otwiera kartę QRG i zamyka Ustawienia bez zmiany wartości
- **THEN** Dziennik nie ma nowego wpisu o granicach pasm

#### Scenario: Przywrócenie wartości domyślnych
- **GIVEN** zmieniony koniec 40M
- **WHEN** użytkownik wybiera przywrócenie wartości domyślnych
- **THEN** Dziennik ma wpis INFO o przywróceniu domyślnych granic pasm

#### Scenario: Błąd w pliku ustawień
- **GIVEN** plik ustawień z nazwą stanowiska RUN1 i końcem 40M mniejszym od początku
- **WHEN** program startuje
- **THEN** 40M ma granice domyślne, Dziennik ma wpis WARN z pasmem 40M, a nazwa stanowiska to nadal RUN1
