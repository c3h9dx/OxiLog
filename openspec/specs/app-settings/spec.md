# app-settings Specification

## Purpose

Określa okno Ustawień z kategoriami na kartach oraz ustawienia tej kopii programu, które są przechowywane lokalnie, a nie w logu.

## Requirements

### Requirement: Kategorie Ustawień na kartach
Okno Ustawień SHALL dzielić ustawienia na kategorie przełączane kartami u góry okna. Karty MUST być w kolejności: Ogólne, Profile QSO, CAT, Cluster, Pasma i emisje, Komunikaty, Serwisy. Nowe funkcje programu MAY dodawać własne karty, które działają tak samo jak pozostałe.

#### Scenario: Przełączenie kategorii
- **GIVEN** otwarte okno Ustawień na karcie Ogólne
- **WHEN** użytkownik wybiera kartę Profile QSO
- **THEN** okno pokazuje zarządzanie Profilami QSO, a karta Profile QSO jest oznaczona jako wybrana

#### Scenario: Pierwsze otwarcie Ustawień
- **WHEN** użytkownik pierwszy raz po uruchomieniu programu otwiera Ustawienia
- **THEN** okno ma siedem kart, a wybrana jest pierwsza z nich, Ogólne

### Requirement: Zarządzanie Profilami QSO w Ustawieniach
Tworzenie, edycja, blokada, przywracanie danych, usuwanie i wybór aktywnego Profilu QSO SHALL być dostępne na karcie Profile QSO okna Ustawień, bez otwierania osobnego okna edycji. Okna robocze (New QSO, Log, Last QSO) MUST NOT zawierać edytora Profilu QSO.

#### Scenario: Edycja profilu z Ustawień
- **GIVEN** otwarty log z Profilem QSO „Domyślny”
- **WHEN** użytkownik otwiera Ustawienia, wybiera kartę Profile QSO i zmienia lokator profilu
- **THEN** program stosuje zmianę według zasad edycji Profilu QSO, łącznie z ostrzeżeniem o powiązanych QSO

#### Scenario: Ustawienia bez otwartego logu
- **GIVEN** żaden log nie jest otwarty
- **WHEN** użytkownik wybiera kartę Profile QSO
- **THEN** karta informuje, że Profile QSO wymagają otwartego logu, a pozostałe karty działają normalnie

### Requirement: Ustawienia kopii programu przechowywane lokalnie
Wszystkie ustawienia z okna Ustawień poza Profilami QSO (między innymi tryb okien, język interfejsu, nazwa stanowiska, opcja multi-op, łączenie z internetem, ustawienia i dane logowania serwisów internetowych), układ okien, ostatnio używany log (ścieżka pliku albo dane połączenia z bazą) i ostatnio aktywny Profil QSO każdego logu SHALL być ustawieniami tej kopii programu. Program MUST przechowywać je lokalnie i MUST NOT zapisywać ich w logu.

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
Karta Ogólne SHALL pozwalać ustawić nazwę stanowiska (na przykład „RUN1”). Nazwa MAY być pusta; nazwa niepusta MUST mieć co najwyżej 32 znaki. Program MUST pokazywać nazwę stanowiska w pasku stanu okna głównego.

#### Scenario: Ustawienie nazwy stanowiska
- **WHEN** użytkownik wpisuje na karcie Ogólne nazwę RUN1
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

### Requirement: Emisje na karcie Pasma i emisje
Okno Ustawień SHALL mieć kartę „Pasma i emisje” z polem wyboru przy każdej emisji znanej programowi, w grupach CW, Fonia i Cyfrowe. Zaznaczone emisje MUST tworzyć listę emisji w New QSO w zawodach, których definicja nie podaje emisji, w tej samej kolejności co na karcie. Karta MUST NOT wpływać na filtr emisji Band Mapy. Domyślnie MUST być zaznaczone CW, SSB, AM, FM, FT8, FT4, RTTY, PSK31, JT65, Q65 i MSK144. Karta MUST działać bez otwartego logu.

#### Scenario: Pierwsze uruchomienie
- **GIVEN** plik ustawień bez listy emisji
- **WHEN** operator otwiera w Ustawieniach kartę Pasma i emisje
- **THEN** zaznaczone są emisje domyślne, a pozostałe, np. USB, LSB i JT9, są niezaznaczone

#### Scenario: Zaznaczenie emisji
- **GIVEN** aktywne zawody bez podanych emisji i niezaznaczona emisja JT9
- **WHEN** operator zaznacza JT9 na karcie Pasma i emisje
- **THEN** JT9 jest od razu na liście emisji w New QSO, także po ponownym uruchomieniu programu

#### Scenario: Karta bez otwartego logu
- **GIVEN** żaden log nie jest otwarty
- **WHEN** operator odznacza PSK31 na karcie Pasma i emisje
- **THEN** zmiana jest zapisana, a PSK31 nie ma na liście emisji

#### Scenario: Filtr Band Mapy bez zmian
- **GIVEN** filtr Band Mapy ustawiony na CW
- **WHEN** operator odznacza CW na karcie Pasma i emisje
- **THEN** filtr Band Mapy nadal pokazuje CW

### Requirement: Zasięg listy emisji
Lista z karty Pasma i emisje SHALL wyznaczać tylko to, co program proponuje do wyboru. Odznaczenie emisji MUST NOT zmieniać zapisanych QSO, ustalania emisji spotów, importu ani eksportu, ani blokować zapisu QSO w tej emisji.

#### Scenario: QSO w odznaczonej emisji
- **GIVEN** odznaczona emisja RTTY i log z QSO w RTTY
- **WHEN** operator wpisuje w New QSO emisję RTTY i zapisuje kolejne QSO
- **THEN** QSO jest zapisane w RTTY, a wcześniejsze QSO się nie zmieniają

### Requirement: Granice pasm na karcie Pasma i emisje
Karta Pasma i emisje SHALL mieć pod emisjami tabelę pasm od 160M do 2M. Każde pasmo MUST mieć cztery częstotliwości w kHz: początek pasma, koniec CW i zarazem początek emisji cyfrowych, koniec emisji cyfrowych i zarazem początek fonii oraz koniec pasma. Poprawna zmiana MUST działać od razu i zostać po ponownym uruchomieniu programu. Karta MUST działać bez otwartego logu.

#### Scenario: Zmiana końca pasma
- **GIVEN** domyślne granice 40M i spot K1ABC na 7 225,0 kHz, którego okno Cluster nie pokazuje
- **WHEN** użytkownik wpisuje na karcie Pasma i emisje koniec pasma 40M 7300
- **THEN** K1ABC od razu pojawia się w oknie Cluster, a po ponownym uruchomieniu programu koniec 40M to nadal 7300

#### Scenario: Zmiana końca segmentu
- **GIVEN** domyślne granice 40M i spot DL1ABC na 7 055,0 kHz bez nazwy emisji w komentarzu, z emisją DIGI
- **WHEN** użytkownik wpisuje na karcie Pasma i emisje koniec emisji cyfrowych 40M 7050
- **THEN** spot DL1ABC ma od razu emisję SSB

#### Scenario: Karta bez otwartego logu
- **GIVEN** żaden log nie jest otwarty
- **WHEN** użytkownik zmienia na karcie Pasma i emisje koniec pasma 80M na 3775
- **THEN** zmiana jest zapisana

### Requirement: Domyślne granice pasm
Bez zmian użytkownika granice pasm SHALL odpowiadać planowi 1. Regionu IARU, z końcem 40M równym 7200 kHz. Pasmo MAY nie mieć któregoś segmentu: dwie sąsiednie częstotliwości są wtedy równe.

#### Scenario: Pierwsze uruchomienie
- **GIVEN** plik ustawień bez granic pasm
- **WHEN** użytkownik otwiera kartę Pasma i emisje
- **THEN** wiersz 40M ma wartości 7000, 7040, 7060 i 7200, a wiersz 20M 14000, 14070, 14112 i 14350

#### Scenario: Pasmo bez fonii
- **GIVEN** domyślne granice pasm
- **WHEN** użytkownik patrzy na wiersz 30M
- **THEN** koniec emisji cyfrowych i koniec pasma mają tę samą wartość 10150

### Requirement: Kontrola granic pasm
Karta Pasma i emisje SHALL przyjmować wiersz tylko wtedy, gdy wszystkie cztery wartości są liczbami z zakresu tego pasma w ADIF, żadna nie jest mniejsza od poprzedniej, a początek pasma jest mniejszy od końca. W przeciwnym razie karta MUST wskazać błędne pole czerwoną ramką i podać przyczynę, a program MUST używać ostatnich poprawnych granic tego pasma. Niepoprawny wpis MUST przepaść po opuszczeniu karty.

#### Scenario: Zła kolejność
- **GIVEN** domyślne granice 20M
- **WHEN** użytkownik wpisuje koniec CW 14120, czyli więcej niż koniec emisji cyfrowych 14112
- **THEN** karta wskazuje błąd w wierszu 20M, a spot bez nazwy emisji na 14 115,0 kHz ma nadal emisję SSB

#### Scenario: Częstotliwość spoza pasma
- **WHEN** użytkownik wpisuje koniec pasma 40M 7350
- **THEN** karta wskazuje, że wartość jest poza pasmem 40M, a granica 7200 nadal obowiązuje

#### Scenario: Opuszczenie karty z błędem
- **GIVEN** wiersz 40M z niepoprawnym wpisem
- **WHEN** użytkownik przechodzi na inną kartę i wraca na kartę Pasma i emisje
- **THEN** wiersz 40M pokazuje ostatnie poprawne wartości bez komunikatu o błędzie

### Requirement: Przywracanie domyślnych granic pasm
Karta Pasma i emisje SHALL mieć przycisk przywracający domyślne granice wszystkich pasm. Gdy wszystkie granice są domyślne i żaden wiersz nie ma niepoprawnego wpisu, przycisk MUST być nieaktywny.

#### Scenario: Przywrócenie
- **GIVEN** zmieniony koniec 40M 7300 i koniec 80M 3775
- **WHEN** użytkownik wybiera przywrócenie wartości domyślnych
- **THEN** koniec 40M to 7200, koniec 80M to 3800, a przycisk jest nieaktywny

### Requirement: Zasięg granic pasm
Granice z karty Pasma i emisje SHALL dotyczyć tylko spotów i Band Mapy. MUST NOT zmieniać pasma ani blokować zapisu QSO, importu, eksportu, sterowania radiem ani reguł zawodów. Pasma spoza tabeli MUST działać bez granic.

#### Scenario: QSO poza granicami
- **GIVEN** domyślne granice 40M z końcem 7200
- **WHEN** operator zapisuje w New QSO łączność na 7 225,0 kHz
- **THEN** QSO jest zapisane z pasmem 40M i częstotliwością 7 225,0 kHz

#### Scenario: Pasmo spoza tabeli
- **WHEN** cluster przysyła spot DL1ABC na 432 200,0 kHz
- **THEN** spot jest widoczny w oknie Cluster

### Requirement: Granice pasm w Dzienniku
Po zmianie granic program SHALL zapisać w Dzienniku jeden wpis INFO na zmienione pasmo, z nowymi wartościami, gdy użytkownik opuszcza kartę Pasma i emisje, zamyka Ustawienia albo program. Przywrócenie wartości domyślnych MUST mieć własny wpis INFO. Niepoprawne granice w pliku ustawień MUST dać przy starcie wpis WARN z nazwą pasma i wartości domyślne tego pasma, bez utraty pozostałych ustawień.

#### Scenario: Wpis po zmianie
- **GIVEN** otwarta karta Pasma i emisje
- **WHEN** użytkownik zmienia koniec 40M na 7300, wpisując go cyfra po cyfrze, i zamyka Ustawienia
- **THEN** Dziennik ma jeden nowy wpis INFO z pasmem 40M i granicami 7000, 7040, 7060 i 7300 kHz

#### Scenario: Karta bez zmian
- **WHEN** użytkownik otwiera kartę Pasma i emisje i zamyka Ustawienia bez zmiany wartości
- **THEN** Dziennik nie ma nowego wpisu o granicach pasm

#### Scenario: Przywrócenie wartości domyślnych
- **GIVEN** zmieniony koniec 40M
- **WHEN** użytkownik wybiera przywrócenie wartości domyślnych
- **THEN** Dziennik ma wpis INFO o przywróceniu domyślnych granic pasm

#### Scenario: Błąd w pliku ustawień
- **GIVEN** plik ustawień z nazwą stanowiska RUN1 i końcem 40M mniejszym od początku
- **WHEN** program startuje
- **THEN** 40M ma granice domyślne, Dziennik ma wpis WARN z pasmem 40M, a nazwa stanowiska to nadal RUN1

### Requirement: Wygląd zakładek Ustawień
Zakładki kart SHALL być w jednym rzędzie, bez tła, z podkreśloną wybraną zakładką. W domyślnym rozmiarze okna wszystkie MUST być widoczne w całości, w każdym języku interfejsu. Gdy okno jest za wąskie, rząd MUST przewijać się w poziomie, a nie zawijać.

#### Scenario: Wybrana zakładka
- **WHEN** użytkownik wybiera kartę CAT
- **THEN** podkreślona jest tylko zakładka CAT

#### Scenario: Zwężone okno
- **GIVEN** osobne okno Ustawień węższe niż rząd zakładek
- **WHEN** użytkownik przewija rząd w poziomie
- **THEN** może wybrać kartę Serwisy, a zakładki są nadal w jednym rzędzie

### Requirement: Lista i pola Profilu QSO obok siebie
Karta Profile QSO SHALL mieć po lewej listę Profili QSO i polecenie nowego profilu, a po prawej pola wybranego profilu. Wybór na liście MUST NOT zmieniać aktywnego Profilu QSO, który ma osobny znacznik. Lista i pola MUST przewijać się niezależnie, a przyciski zapisu, blokady, przywracania i usuwania MUST być widoczne bez przewijania.

#### Scenario: Wybór profilu do edycji
- **GIVEN** aktywny profil „Dom” i profil „SOTA”
- **WHEN** użytkownik klika na liście „SOTA”
- **THEN** po prawej są pola profilu „SOTA”, lista jest nadal widoczna, a aktywny pozostaje „Dom”

#### Scenario: Zmiana aktywnego profilu
- **GIVEN** po prawej pola profilu „SOTA”
- **WHEN** użytkownik zaznacza „Dom” jako aktywny
- **THEN** aktywny jest „Dom”, a po prawej nadal są pola profilu „SOTA”

#### Scenario: Wiele profili
- **GIVEN** log z 40 Profilami QSO
- **WHEN** użytkownik przewija listę
- **THEN** pola i przyciski po prawej pozostają na miejscu

### Requirement: Profil pokazany na karcie Profile QSO
Po wejściu na kartę Profile QSO program SHALL pokazać pola aktywnego profilu, a gdy go nie ma, pierwszego z listy. Bez żadnego profilu MUST pokazać pusty formularz nowego. Po zapisaniu albo utworzeniu profilu jego pola MUST pozostać na karcie.

#### Scenario: Wejście na kartę
- **GIVEN** aktywny profil „Dom”
- **WHEN** użytkownik otwiera Ustawienia i wybiera kartę Profile QSO
- **THEN** po prawej są pola profilu „Dom”

#### Scenario: Pusty log
- **GIVEN** log bez Profili QSO
- **WHEN** użytkownik wybiera kartę Profile QSO
- **THEN** po prawej jest pusty formularz nowego profilu

#### Scenario: Utworzenie profilu
- **WHEN** użytkownik wybiera nowy profil, wpisuje nazwę „SOTA” i znak SP9XYZ/P i zapisuje
- **THEN** „SOTA” jest na liście i jest wybrany, a po prawej są jego zapisane pola

#### Scenario: Usunięcie pokazanego profilu
- **GIVEN** aktywny profil „Dom” i po prawej pola profilu „SOTA”
- **WHEN** użytkownik usuwa „SOTA” i potwierdza
- **THEN** „SOTA” znika z listy, a po prawej są pola profilu „Dom”

### Requirement: Niezapisane zmiany Profilu QSO
Przed wyborem innego profilu, rozpoczęciem nowego i zamknięciem Ustawień program SHALL zapytać, czy odrzucić niezapisane zmiany profilu, z odpowiedziami „Tak” i „Nie”. „Nie”, także klawiszem Esc, MUST zostawić zmiany i pokazany profil. Przejście na inną kartę MUST zachować zmiany bez pytania. Bez zmian program MUST NOT pytać.

#### Scenario: Odrzucenie zmian
- **GIVEN** zmieniony i niezapisany lokator profilu „Dom”
- **WHEN** użytkownik klika na liście „SOTA” i odpowiada „Tak”
- **THEN** po prawej są pola profilu „SOTA”, a „Dom” ma poprzedni lokator

#### Scenario: Powrót do edycji
- **GIVEN** zmieniony i niezapisany lokator profilu „Dom”
- **WHEN** użytkownik zamyka Ustawienia i odpowiada „Nie”
- **THEN** Ustawienia pozostają otwarte, a pole ma wpisany lokator

#### Scenario: Inna karta
- **GIVEN** zmieniony i niezapisany lokator profilu „Dom”
- **WHEN** użytkownik przechodzi na kartę CAT i wraca
- **THEN** program nie pyta, a pole ma wpisany lokator

#### Scenario: Cofnięta zmiana
- **GIVEN** pole lokatora zmienione i przywrócone ręcznie do zapisanej wartości
- **WHEN** użytkownik klika na liście inny profil
- **THEN** program pokazuje ten profil bez pytania

### Requirement: Polecenia profilu przy niezapisanych zmianach
Gdy pokazany profil ma niezapisane zmiany, blokada i przywracanie danych z profilu SHALL być niedostępne do czasu zapisania albo odrzucenia zmian.

#### Scenario: Blokada po zapisie
- **GIVEN** zmieniony i niezapisany profil „Dom”, którego nie można zablokować
- **WHEN** użytkownik zapisuje zmiany
- **THEN** blokada profilu „Dom” jest dostępna

### Requirement: Osobne okno Ustawień
W trybie wielookienkowym okno Ustawień SHALL mieć po bokach i na dole taki sam margines treści jak okno dialogowe. Na Windows pasek tytułu MUST NOT mieć działających przycisków minimalizacji i powiększania. Na macOS MUST NOT mieć działającego przycisku minimalizacji, a przycisk powiększania MAY działać. Na Linuksie oba MAY działać. Rozmiar okna MUST dać się zmieniać.

#### Scenario: Pasek tytułu
- **GIVEN** tryb wielookienkowy na Windows
- **WHEN** użytkownik otwiera Ustawienia
- **THEN** okno można zamknąć i zmienić jego rozmiar, ale nie można go zminimalizować ani powiększyć przyciskiem

### Requirement: Zapamiętane połączenie z bazą logu
Po udanym otwarciu albo utworzeniu logu PostgreSQL program SHALL zapamiętać dane połączenia, a hasło MUST zapisać w postaci zaszyfrowanej, jak hasła serwisów. Nieudane połączenie MUST NOT zmieniać zapamiętanych danych. Otwarcie logu z pliku MUST NOT usuwać zapamiętanego połączenia.

#### Scenario: Hasło w pliku ustawień
- **GIVEN** otwarty log PostgreSQL z hasłem
- **WHEN** użytkownik otwiera plik ustawień edytorem tekstu
- **THEN** serwer, baza i użytkownik są zapisane jawnie, a hasło w postaci zaszyfrowanej

#### Scenario: Hasła nie da się odczytać
- **GIVEN** ostatnio używany log PostgreSQL i hasło, którego program nie może odszyfrować
- **WHEN** użytkownik uruchamia program
- **THEN** program nie łączy się, a ekran wyboru logu prosi o ponowne wpisanie hasła

#### Scenario: Nieudana próba innego połączenia
- **GIVEN** zapamiętane połączenie z bazą `sp9abc_dom`
- **WHEN** użytkownik próbuje bez powodzenia połączyć się z bazą `test`
- **THEN** zapamiętane pozostaje połączenie z `sp9abc_dom`
