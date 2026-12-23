# app-settings Specification

## Purpose

Określa okno Ustawień z kategoriami na kartach oraz ustawienia tej kopii programu, które są przechowywane lokalnie, a nie w logu.

## Requirements

### Requirement: Kategorie Ustawień na kartach
Okno Ustawień SHALL dzielić ustawienia na kategorie przełączane kartami u góry okna. Kategoriami są co najmniej: Profile QSO, Stanowisko, Ogólne; funkcje programu MAY dodawać własne karty (na przykład Radio albo Cluster), które działają tak samo jak pozostałe.

#### Scenario: Przełączenie kategorii
- **GIVEN** otwarte okno Ustawień na karcie Ogólne
- **WHEN** użytkownik wybiera kartę Profile QSO
- **THEN** okno pokazuje zarządzanie Profilami QSO, a karta Profile QSO jest oznaczona jako wybrana

### Requirement: Zarządzanie Profilami QSO w Ustawieniach
Tworzenie, edycja, blokada, przywracanie danych, usuwanie i wybór aktywnego Profilu QSO SHALL być dostępne na karcie Profile QSO okna Ustawień. Okna robocze (New QSO, Log, Last QSO) MUST NOT zawierać edytora Profilu QSO.

#### Scenario: Edycja profilu z Ustawień
- **GIVEN** otwarty log z Profilem QSO „Domyślny”
- **WHEN** użytkownik otwiera Ustawienia, wybiera kartę Profile QSO i zmienia lokator profilu
- **THEN** program stosuje zmianę według zasad edycji Profilu QSO, łącznie z ostrzeżeniem o powiązanych QSO

#### Scenario: Ustawienia bez otwartego logu
- **GIVEN** żaden log nie jest otwarty
- **WHEN** użytkownik wybiera kartę Profile QSO
- **THEN** karta informuje, że Profile QSO wymagają otwartego logu, a pozostałe karty działają normalnie

### Requirement: Ustawienia kopii programu przechowywane lokalnie
Wszystkie ustawienia z okna Ustawień poza Profilami QSO (między innymi tryb okien, język interfejsu, nazwa stanowiska, opcja multi-op, łączenie z internetem, ustawienia i dane logowania serwisów internetowych), układ okien, ścieżka ostatnio używanego logu i ostatnio aktywny Profil QSO każdego logu SHALL być ustawieniami tej kopii programu. Program MUST przechowywać je lokalnie i MUST NOT zapisywać ich w logu.

#### Scenario: Dwie kopie programu na jednym logu
- **GIVEN** dwie kopie programu pracujące na tym samym logu
- **WHEN** użytkownik zmienia język w pierwszej kopii
- **THEN** w drugiej kopii język pozostaje bez zmian

#### Scenario: Wyłączenie pobierania w jednej kopii
- **GIVEN** dwie kopie programu pracujące na tym samym logu
- **WHEN** użytkownik wyłącza łączenie z internetem w pierwszej kopii
- **THEN** druga kopia nadal pobiera dane

#### Scenario: Różne profile w dwóch kopiach
- **GIVEN** dwie kopie programu pracujące na tym samym logu
- **WHEN** w pierwszej kopii użytkownik wybiera Profil QSO „RUN”, a w drugiej „MULT”, i obie kopie są uruchamiane ponownie
- **THEN** pierwsza kopia ma aktywny „RUN”, a druga „MULT”

### Requirement: Plik ustawień czytelny dla człowieka
Program SHALL przechowywać wszystkie ustawienia tej kopii programu w jednym pliku tekstowym z nazwami ustawień, jedną wartością lub sekcją na wiersz i wcięciami. Hasła i klucze API MUST być w tym pliku zaszyfrowane; pozostałe wartości są zapisane jawnie. Plik, w którym brakuje części ustawień (np. z wcześniejszej wersji programu), MUST dawać dla nich wartości domyślne bez utraty pozostałych.

#### Scenario: Ręczna zmiana ustawienia
- **WHEN** użytkownik zmienia w pliku ustawień edytorem tekstu nazwę stanowiska na RUN1 i uruchamia program
- **THEN** pasek stanu pokazuje stanowisko RUN1

#### Scenario: Plik z wcześniejszej wersji
- **GIVEN** plik ustawień bez zapamiętanych Profili QSO, z językiem angielskim
- **WHEN** program startuje
- **THEN** interfejs jest po angielsku, a logi otwierają się bez aktywnego profilu

#### Scenario: Hasło w pliku ustawień
- **GIVEN** serwis z wpisanym hasłem
- **WHEN** użytkownik otwiera plik ustawień edytorem tekstu
- **THEN** login serwisu jest zapisany jawnie, a hasło w postaci zaszyfrowanej

### Requirement: Nazwa stanowiska
Karta Stanowisko SHALL pozwalać ustawić nazwę stanowiska (na przykład „RUN1”). Nazwa MAY być pusta; nazwa niepusta MUST mieć co najwyżej 32 znaki. Program MUST pokazywać nazwę stanowiska w pasku stanu okna głównego.

#### Scenario: Ustawienie nazwy stanowiska
- **WHEN** użytkownik wpisuje na karcie Stanowisko nazwę RUN1
- **THEN** pasek stanu okna głównego pokazuje stanowisko RUN1, a po ponownym uruchomieniu programu nazwa jest zachowana

#### Scenario: Zbyt długa nazwa
- **WHEN** użytkownik wpisuje nazwę stanowiska dłuższą niż 32 znaki
- **THEN** program nie zapisuje nazwy i wskazuje limit długości

### Requirement: Zmiany ustawień działają od razu
Zmiana ustawienia w oknie Ustawień SHALL działać od razu, bez ponownego uruchamiania programu i bez osobnego przycisku zapisu.

#### Scenario: Zmiana trybu okien z Ustawień
- **GIVEN** tryb jednookienkowy
- **WHEN** użytkownik wybiera tryb wielookienkowy na karcie Ogólne
- **THEN** program od razu przełącza tryb okien

### Requirement: Karta Serwisy
Okno Ustawień SHALL mieć kartę „Serwisy” z sekcją dla każdego serwisu internetowego obsługiwanego przez program. Pola haseł i kluczy na tej karcie podlegają zasadom maskowania i szyfrowania serwisów internetowych. Karta MUST działać bez otwartego logu.

#### Scenario: Karta bez otwartego logu
- **GIVEN** żaden log nie jest otwarty
- **WHEN** użytkownik wybiera w Ustawieniach kartę Serwisy
- **THEN** karta pokazuje sekcje serwisów, a zmiany są zapisywane od razu

### Requirement: Karta Emisje
Okno Ustawień SHALL mieć kartę „Emisje” z polem wyboru przy każdej emisji znanej programowi, w grupach CW, Fonia i Cyfrowe. Zaznaczone emisje MUST tworzyć listę emisji w New QSO w zawodach, których definicja nie podaje emisji, w tej samej kolejności co na karcie. Karta MUST NOT wpływać na filtr emisji Band Mapy. Domyślnie MUST być zaznaczone CW, SSB, AM, FM, FT8, FT4, RTTY, PSK31, JT65, Q65 i MSK144. Karta MUST działać bez otwartego logu.

#### Scenario: Pierwsze uruchomienie
- **GIVEN** plik ustawień bez listy emisji
- **WHEN** operator otwiera w Ustawieniach kartę Emisje
- **THEN** zaznaczone są emisje domyślne, a pozostałe, np. USB, LSB i JT9, są niezaznaczone

#### Scenario: Zaznaczenie emisji
- **GIVEN** aktywne zawody bez podanych emisji i niezaznaczona emisja JT9
- **WHEN** operator zaznacza JT9 na karcie Emisje
- **THEN** JT9 jest od razu na liście emisji w New QSO, także po ponownym uruchomieniu programu

#### Scenario: Karta bez otwartego logu
- **GIVEN** żaden log nie jest otwarty
- **WHEN** operator odznacza PSK31 na karcie Emisje
- **THEN** zmiana jest zapisana, a PSK31 nie ma na liście emisji

#### Scenario: Filtr Band Mapy bez zmian
- **GIVEN** filtr Band Mapy ustawiony na CW
- **WHEN** operator odznacza CW na karcie Emisje
- **THEN** filtr Band Mapy nadal pokazuje CW

### Requirement: Zasięg listy emisji
Lista z karty Emisje SHALL wyznaczać tylko to, co program proponuje do wyboru. Odznaczenie emisji MUST NOT zmieniać zapisanych QSO, ustalania emisji spotów, importu ani eksportu, ani blokować zapisu QSO w tej emisji.

#### Scenario: QSO w odznaczonej emisji
- **GIVEN** odznaczona emisja RTTY i log z QSO w RTTY
- **WHEN** operator wpisuje w New QSO emisję RTTY i zapisuje kolejne QSO
- **THEN** QSO jest zapisane w RTTY, a wcześniejsze QSO się nie zmieniają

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
