# qso-entry Specification

## Purpose

Określa okno New QSO w układzie Standard: pola wpisu łączności, pracę z klawiatury i dane stacji pochodzące z aktywnego Profilu QSO.

## Requirements

### Requirement: Układ Standard okna New QSO
Okno New QSO w układzie Standard SHALL zawierać wybór czasu QSO oraz pola: znak korespondenta, częstotliwość, pasmo, emisja, RST nadany, RST odebrany, lokator korespondenta, referencje korespondenta (SOTA, POTA, WWFF, IOTA), rozwijaną sekcję propagacji i odbioru oraz rozwijaną sekcję danych stacji z wszystkimi polami Profilu QSO i mocą.

#### Scenario: Pola okna New QSO
- **GIVEN** otwarty log i aktywny Profil QSO
- **WHEN** użytkownik otwiera okno New QSO
- **THEN** okno pokazuje włączony przełącznik „Czas teraz”, pola wpisu łączności, a w sekcji danych stacji wartości z aktywnego Profilu QSO i puste, edytowalne pole mocy

### Requirement: Wpis QSO z klawiatury
Użytkownik SHALL móc wpisać i zapisać QSO wyłącznie klawiaturą: Tab przechodzi między polami, Enter zapisuje QSO, Esc czyści pola łączności. Po zapisie kursor MUST wrócić do pola znaku korespondenta.

#### Scenario: Zapis Enterem
- **GIVEN** aktywny Profil QSO i kursor w polu znaku
- **WHEN** użytkownik wpisuje znak, przechodzi Tabem do kolejnych pól, wpisuje częstotliwość i naciska Enter
- **THEN** program zapisuje QSO, czyści znak i raporty, a kursor jest w polu znaku

### Requirement: Pola zachowywane między łącznościami
Po zapisie QSO pola częstotliwości, pasma, emisji, propagacji, satelity oraz częstotliwości i pasma odbioru SHALL zachować wartości, a pola znaku, raportów RST, lokatora korespondenta, lokatorów granicznych korespondenta, referencji korespondenta i mocy MUST zostać wyczyszczone.

#### Scenario: Kolejne QSO na tej samej częstotliwości
- **GIVEN** zapisane QSO na 14062 kHz w CW
- **WHEN** użytkownik wpisuje kolejny znak i zapisuje QSO
- **THEN** kolejne QSO ma częstotliwość 14062 kHz i emisję CW bez ponownego wpisywania

#### Scenario: Referencja nie przechodzi na kolejne QSO
- **GIVEN** zapisane QSO z referencją SOTA korespondenta OK/KR-001
- **WHEN** użytkownik wpisuje kolejny znak
- **THEN** pole referencji SOTA korespondenta jest puste

#### Scenario: Kolejne QSO przez tego samego satelitę
- **GIVEN** zapisane w New QSO QSO z propagacją SAT, satelitą RS-44, częstotliwością odbioru 435640 kHz, pasmem odbioru 70CM i lokatorami granicznymi korespondenta JO90,JO91
- **WHEN** użytkownik wpisuje kolejny znak i zapisuje QSO
- **THEN** kolejne QSO ma propagację SAT, satelitę RS-44, częstotliwość odbioru 435640 kHz i pasmo odbioru 70CM, a nie ma lokatorów granicznych korespondenta

### Requirement: Brak aktywnego Profilu QSO
Gdy nie ma aktywnego Profilu QSO, okno New QSO SHALL informować o tym i wskazywać, gdzie wybrać profil. Zapis QSO MUST być wtedy odrzucony.

#### Scenario: Próba zapisu bez profilu
- **GIVEN** brak aktywnego Profilu QSO
- **WHEN** użytkownik próbuje zapisać QSO
- **THEN** program odmawia zapisu i wskazuje kartę Profile QSO w Ustawieniach

### Requirement: Szybki wybór aktywnego Profilu QSO
Okno New QSO SHALL pozwalać wybrać aktywny Profil QSO z listy profili logu bez otwierania Ustawień.

#### Scenario: Zmiana profilu na SOTA
- **GIVEN** log z profilami „Domyślny” i „SOTA SP/BZ-001”
- **WHEN** użytkownik wybiera w New QSO profil „SOTA SP/BZ-001”
- **THEN** kolejne zapisane QSO są powiązane z profilem SOTA, a podpowiedzi danych stacji pokazują jego wartości

### Requirement: Azymut do korespondenta w New QSO
W układzie Standard okno New QSO SHALL pokazywać przy lokatorze azymut krótkiej drogi. W Contest nagłówek MUST pokazywać po lewej Profil QSO, po prawej azymuty SP i LP w stopniach oraz odległość SP w km. Dane MUST aktualizować się według pozycji używanych przez Mapę, również przy zamkniętej mapie. Pozycja przybliżona MUST być oznaczona „≈”. Gdy brakuje pozycji, program MUST ukryć wynik.

#### Scenario: Wpisanie lokatora
- **GIVEN** aktywny Profil QSO z lokatorem JO90, okno Mapa zamknięte
- **WHEN** użytkownik wpisuje w New QSO lokator korespondenta JO62
- **THEN** obok pola lokatora widać azymut około 300°

#### Scenario: Niepełny lokator
- **GIVEN** aktywny Profil QSO z lokatorem JO90
- **WHEN** użytkownik wpisuje w polu lokatora korespondenta tylko „JO6”
- **THEN** obok pola lokatora nie ma azymutu

#### Scenario: Nagłówek zawodów
- **GIVEN** Contest, profil z JO90 i korespondent z pozycją w środku JO62
- **WHEN** okno wyświetla trasę
- **THEN** po prawej są wartości około SP 300°, LP 120° i 471 km, a po lewej pozostaje nazwa profilu

### Requirement: Pasmo z częstotliwości
Gdy użytkownik wpisze w New QSO w układzie Standard częstotliwość leżącą w jednym z pasm krótkofalarskich, program SHALL ustawić pole pasma na to pasmo. Częstotliwość poza pasmami MUST zostawić pole pasma bez zmian.

#### Scenario: Wpis częstotliwości
- **GIVEN** puste pole pasma
- **WHEN** użytkownik wpisuje częstotliwość 7012,5 kHz
- **THEN** pole pasma pokazuje 40M

#### Scenario: Częstotliwość innego pasma niż wpisane
- **GIVEN** pole pasma 20M
- **WHEN** użytkownik wpisuje częstotliwość 3525 kHz
- **THEN** pole pasma pokazuje 80M

### Requirement: Wybór układu okna New QSO
Okno New QSO SHALL mieć dwa układy: Standard i Contest, przełączane z menu i skrótem klawiszowym. Wybór MUST być zapamiętany lokalnie. Przełączenie MUST zachować wpisane, niezapisane wartości pól wspólnych dla obu układów.

#### Scenario: Przełączenie z wpisanym znakiem
- **GIVEN** układ Standard, wpisany znak DL1ABC i RST nadany 579
- **WHEN** użytkownik przełącza okno na układ Contest
- **THEN** układ Contest pokazuje znak DL1ABC i RST nadany 579

#### Scenario: Układ po ponownym uruchomieniu
- **GIVEN** wybrany układ Contest
- **WHEN** użytkownik zamyka i ponownie uruchamia program
- **THEN** okno New QSO jest w układzie Contest

### Requirement: Układ Contest
New QSO w Contest SHALL pokazywać w drugim wierszu znak, RST nadany, grupę nadawaną, RST odebrany i grupę odebraną, w tej kolejności, z uwzględnieniem pól przewidzianych w zawodach. Trzeci wiersz MUST zawierać częstotliwość i emisję, czwarty przyciski radiowe Run i S&P oraz Zapisz i Spot, a piąty przyciski F1–F8 aktywnego trybu. Układ MUST NOT mieć pola pasma. Domyślne RST MUST wynosić 599 dla CW i emisji cyfrowych oraz 59 dla fonii i wracać do tych wartości po zapisie.

#### Scenario: Raporty po zapisie
- **GIVEN** układ Contest, emisja CW, RST odebrany zmieniony na 579
- **WHEN** użytkownik zapisuje QSO
- **THEN** pola RST pokazują 599 i 599, a kursor jest w polu znaku

#### Scenario: Wiersze formularza
- **WHEN** operator otwiera New QSO w trybie Contest
- **THEN** pod wierszem z częstotliwością i emisją jest wiersz z Run, S&P, Zapisz i Spot, a pod nim przyciski F1–F8, a formularz nie ma pola pasma

### Requirement: Spacja w układzie Contest
Spacja w znaku SHALL przenosić fokus bezpośrednio do grupy odebranej, również przy pustym RST. W obu grupach spacja MUST wpisywać odstęp. Tab MUST przechodzić po widocznych polach drugiego wiersza w kolejności od lewej do prawej, a z ostatniego wracać do znaku.

#### Scenario: Przejście do wymiany
- **GIVEN** układ Contest, kursor w polu znaku z wpisanym DL1ABC
- **WHEN** użytkownik naciska Spację
- **THEN** kursor przechodzi do pola odebranej wymiany, niezależnie od wartości RST odebranego

#### Scenario: Wpis całej grupy
- **WHEN** operator przechodzi ze znaku spacją, wpisuje „MA 001” w grupie odebranej i naciska Tab
- **THEN** całe „MA 001” pozostaje w jednym polu, fokus wraca do znaku, a QSO nadal czeka na zapis

### Requirement: Tryby Run i S&P
Układ Contest SHALL mieć tryb Run (operator woła CQ) i tryb S&P (operator szuka stacji), przełączane skrótem klawiszowym i widoczne w oknie. Każdy tryb MUST mieć własny zestaw komunikatów F1–F8.

#### Scenario: Zmiana trybu
- **GIVEN** układ Contest w trybie Run
- **WHEN** użytkownik przełącza tryb skrótem
- **THEN** okno pokazuje tryb S&P, a F1 wysyła komunikat F1 z zestawu S&P

### Requirement: Klawisze F i makra komunikatów
W układzie Contest klawisze F1–F8 SHALL wysyłać komunikaty bieżącego trybu. Komunikat MUST mieć rozwinięte makra: `{MYCALL}` (znak stacji aktywnego Profilu QSO), `{CALL}` (znak z pola znaku), `{RST}` (RST nadany), `{EXCH}` (nadawana wymiana). Nieznane makro MUST pozostać dosłowne przy rozwijaniu. Jeśli wynik zawiera znak spoza alfabetu obsługiwanego przez CW, program MUST odrzucić cały komunikat, wskazać błąd i niezależnie wykonać zapis QSO przewidziany przez ESM.

#### Scenario: Komunikat z wymianą
- **GIVEN** komunikat F2 „{CALL} {RST} {EXCH}”, znak DL1ABC, RST nadany 599, nadawana wymiana KN09
- **WHEN** użytkownik naciska F2
- **THEN** program wysyła tekst „DL1ABC 599 KN09”

### Requirement: Karta Komunikaty w Ustawieniach
Okno Ustawień SHALL mieć kartę Komunikaty z edycją etykiety i treści komunikatów F1–F8 osobno dla trybów Run i S&P. Komunikaty MUST być przechowywane lokalnie i MUST mieć wartości domyślne (wołanie CQ, wymiana, podziękowanie, mój znak, jego znak, powtórzenie).

#### Scenario: Zmiana komunikatu CQ
- **WHEN** użytkownik zmienia na karcie Komunikaty treść F1 trybu Run na „CQ TEST {MYCALL}”
- **THEN** F1 w trybie Run wysyła „CQ TEST” ze znakiem stacji aktywnego profilu

### Requirement: Enter Sends Message
W układzie Contest Enter SHALL wysyłać komunikat zależny od trybu i pól, a w ostatnim kroku zapisywać QSO. W trybie Run: pusty znak → F1 (CQ); znak bez odebranej wymiany → F5 (jego znak) i F2 (wymiana), kursor do pola wymiany; znak z wymianą → F3 (podziękowanie) i zapis QSO. W trybie S&P: znak bez wymiany → F4 (mój znak), kursor do pola wymiany; znak z wymianą → F2 i zapis QSO.

#### Scenario: Pełne QSO w trybie Run
- **GIVEN** tryb Run, puste pola
- **WHEN** użytkownik naciska Enter, wpisuje DL1ABC, naciska Enter, wpisuje wymianę 15 i naciska Enter
- **THEN** program wysyła kolejno F1, F5 z F2, F3, a QSO z DL1ABC i odebraną wymianą 15 jest zapisane

#### Scenario: S&P
- **GIVEN** tryb S&P, wpisany znak DL1ABC, pusta odebrana wymiana
- **WHEN** użytkownik naciska Enter
- **THEN** program wysyła F4 (mój znak), a kursor przechodzi do pola odebranej wymiany

### Requirement: Duplikaty
Program SHALL oznaczać wpisany znak jako duplikat, gdy w logu jest już QSO z tym znakiem na tym samym paśmie, w tej samej grupie emisji i z tym samym aktywnym Profilem QSO. Oznaczenie MUST pojawić się podczas wpisywania znaku, w obu układach. Zapis duplikatu MUST być możliwy.

#### Scenario: Ten sam znak na tym samym paśmie
- **GIVEN** zapisane QSO z DL1ABC na 20M w CW z aktywnym profilem
- **WHEN** użytkownik wpisuje DL1ABC przy paśmie 20M i emisji CW
- **THEN** okno oznacza znak jako duplikat

#### Scenario: Inne pasmo
- **GIVEN** zapisane QSO z DL1ABC na 20M w CW
- **WHEN** użytkownik wpisuje DL1ABC przy paśmie 40M i emisji CW
- **THEN** okno nie oznacza znaku jako duplikatu

### Requirement: Pola wymiany według definicji zawodów
Każdy kierunek wymiany SHALL mieć jedno edytowalne pole grupy obejmujące składniki poza RST w kolejności z definicji zawodów dla danej stacji. Własna grupa MUST pobierać wartości z pól profilu wskazanych w definicji i kolejny numer tylko dla składnika Serial. Operator MAY poprawić podpowiedź. Brak lub błąd składnika MUST wstrzymać zapis i wskazać grupę oraz składnik. Podpowiedź strefy odbieranej MAY pochodzić z rozpoznania znaku.

#### Scenario: Pola CQ WW
- **GIVEN** tryb Contest w CQ WW DX CW
- **WHEN** użytkownik wpisuje znak JA1ABC
- **THEN** w drugim wierszu ostatnia jest grupa odebrana z edytowalną podpowiedzią 25

#### Scenario: Brak wymiany
- **GIVEN** tryb Contest w SP DX dla stacji spoza Polski, wpisany znak SP9ABC i puste województwo
- **WHEN** użytkownik próbuje zapisać QSO
- **THEN** program nie zapisuje QSO i wskazuje brak województwa w grupie odebranej

#### Scenario: Wymiana IARU HF zamiast podpowiedzi strefy
- **GIVEN** tryb Contest w IARU HF i podpowiedź strefy 28 dla niemieckiego znaku
- **WHEN** operator wpisuje odebrany skrót DARC i zapisuje QSO
- **THEN** QSO zostaje zapisane z wymianą DARC, a oznaczenie mnożnika wynika z DARC

#### Scenario: Grupa z profilu i licznika
- **GIVEN** definicja wymaga regionu i numeru w tej kolejności, profil ma region MA, a największy nadany numer to 14
- **WHEN** operator zaczyna QSO
- **THEN** jedno pole nadawane zawiera „MA 015”; po poprawnym zapisie następne QSO otrzymuje „MA 016”

#### Scenario: Błąd w drugim składniku
- **WHEN** operator wpisuje „MA XYZ” przy definicji wymagającej regionu i numeru, a następnie próbuje zapisać QSO
- **THEN** formularz zachowuje wpis, wskazuje niepoprawny numer w grupie i nie zużywa numeru nadawanego

### Requirement: Przyciski makr CW w New QSO
W trybie Contest okno New QSO SHALL pokazywać przyciski F1–F8 bezpośrednio pod kontrolkami formularza. Każdy przycisk MUST pokazywać numer klawisza i skonfigurowaną etykietę aktywnego zestawu Run lub S&P. Przycisk MUST być aktywny tylko wtedy, gdy emisja w New QSO to CW, a treść komunikatu nie jest pusta. Kliknięcie aktywnego przycisku MUST wysłać ten sam komunikat CW co odpowiadający mu klawisz i MUST NOT zapisywać QSO.

#### Scenario: Wysłanie makra z bieżącego zestawu
- **GIVEN** tryb Contest, emisja CW i ustawione różne etykiety oraz treści F1 dla Run i S&P
- **WHEN** operator przełącza na S&P i klika przycisk F1
- **THEN** przycisk pokazuje etykietę S&P, a program wysyła komunikat z tego zestawu

#### Scenario: Emisja inna niż CW
- **GIVEN** tryb Contest i ustawione treści F1–F8
- **WHEN** emisja w New QSO zmienia się z CW na SSB, także po przestrojeniu radia
- **THEN** wszystkie przyciski F1–F8 są nieaktywne, a po powrocie na CW znów aktywne

#### Scenario: Puste makro
- **GIVEN** emisja CW, treść F7 złożona z samych odstępów w zestawie Run i ustawiona w zestawie S&P
- **WHEN** operator przełącza Run i S&P
- **THEN** przycisk F7 jest nieaktywny w Run, także z ustawioną etykietą, i aktywny w S&P

#### Scenario: Klawisz przy innej emisji
- **GIVEN** tryb Contest i emisja SSB
- **WHEN** operator naciska klawisz F1
- **THEN** program niczego nie nadaje i pokazuje, że komunikaty wymagają emisji CW

### Requirement: Imię i QTH w New QSO
Okno New QSO w układzie Standard SHALL mieć pola imienia i QTH korespondenta, po polu lokatora korespondenta, w kolejności przechodzenia Tabem. Po zapisie QSO oba pola MUST zostać wyczyszczone, tak jak pole znaku.

#### Scenario: Zapis z imieniem
- **GIVEN** aktywny Profil QSO i układ Standard
- **WHEN** użytkownik wpisuje znak DL1ABC, imię „Hans”, QTH „Berlin” i zapisuje QSO
- **THEN** QSO ma imię „Hans” i QTH „Berlin”, a pola imienia i QTH w New QSO są puste

### Requirement: Rozdzielenie numeru i tekstu wymiany przy zapisie QSO

Z każdej grupy program SHALL zapisać składnik typu Serial jako liczbę w kolumnie `stx` dla nadanej lub `srx` dla odebranej. Pozostałe składniki grupy MUST trafić w kolejności z definicji, oddzielone spacjami, do odpowiedniej kolumny `stx_string` lub `srx_string`. RST jest osobnym raportem. Brak składników danego rodzaju MUST dać NULL w odpowiedniej kolumnie.

#### Scenario: Region i numer w obie strony
- **GIVEN** definicja przewiduje region i numer w obu kierunkach
- **WHEN** operator zapisuje nadaną grupę „MA 015” i odebraną „CA 007”
- **THEN** rekord QSO zawiera `stx=15`, `stx_string='MA'`, `srx=7`, `srx_string='CA'`

#### Scenario: Numer nadany i strefa odebrana
- **GIVEN** definicja wymaga nadania numeru i odebrania strefy
- **WHEN** operator zapisuje grupę nadaną „015” i odebraną „25”
- **THEN** rekord QSO zawiera `stx=15`, `stx_string=NULL`, `srx=NULL`, `srx_string='25'`

### Requirement: Komentarz w New QSO
Okno New QSO w układzie Standard SHALL mieć pole komentarza po polu QTH, w kolejności przechodzenia Tabem. Układ Contest MUST NOT mieć tego pola. Po zapisie QSO pole komentarza MUST zostać wyczyszczone, tak jak pole znaku.

#### Scenario: Zapis z komentarzem
- **GIVEN** aktywny Profil QSO i układ Standard
- **WHEN** użytkownik wpisuje znak DL1ABC, komentarz „PSE QSL direct” i zapisuje QSO
- **THEN** QSO ma komentarz „PSE QSL direct”, a pole komentarza w New QSO jest puste

### Requirement: Wpis grupy bez odstępu
We wszystkich zawodach, w których grupa zaczyna się albo kończy numerem łączności, obie grupy SHALL przyjmować wpis bez odstępu między numerem a sąsiednim składnikiem, z zerami na początku numeru lub bez nich. Numerem MUST być cały nieprzerwany ciąg cyfr z tej strony grupy. Wpis z odstępem MUST działać jak dotychczas. Program MUST NOT zgadywać podziału między innymi składnikami.

#### Scenario: Numer i sekcja
- **GIVEN** zawody bez zapisu łącznego, z numerem i sekcją ACC w grupie odebranej
- **WHEN** operator zapisuje QSO z wpisem `004ACC`, `4ACC`, `004 ACC` albo `4 acc`
- **THEN** w każdym przypadku QSO ma numer odebrany 4 i tekst wymiany odebranej ACC

#### Scenario: Numer na końcu grupy
- **GIVEN** zawody z regionem i numerem w tej kolejności
- **WHEN** operator zapisuje QSO z odebraną grupą `MA015`
- **THEN** QSO ma numer odebrany 15 i tekst wymiany odebranej MA

#### Scenario: Niepełny kod
- **GIVEN** aktywne zawody PGA-TEST
- **WHEN** operator próbuje zapisać QSO z odebraną grupą `001KS1`
- **THEN** program nie zapisuje QSO, zachowuje wpis i wskazuje niepoprawny kod gminy w grupie odebranej

#### Scenario: Sam numer zamiast numeru i strefy
- **GIVEN** zawody z numerem i strefą CQ w grupie odebranej
- **WHEN** operator próbuje zapisać QSO z wpisem `0015`
- **THEN** program nie dzieli cyfr, nie zapisuje QSO i wskazuje brak strefy

### Requirement: Zapis własnej grupy
We wszystkich zawodach pole grupy nadawanej SHALL pokazywać proponowaną grupę w tej samej postaci, którą nadaje `{EXCH}`: z numerem dopełnionym zerami do trzech cyfr i ze składnikami oddzielonymi odstępem albo połączonymi, zależnie od definicji. Poprawka operatora MUST pozostać w polu tak, jak ją wpisał, a `{EXCH}` MUST nadać ją w zapisie zawodów.

#### Scenario: Zapis łączny
- **GIVEN** aktywne zawody PGA-TEST, powiat w profilu `EL09` i największy nadany numer 3
- **WHEN** operator zaczyna QSO i wysyła komunikat „{CALL} {RST} {EXCH}” do SP8OOB
- **THEN** pole grupy nadawanej zawiera `004EL09`, a program wysyła „SP8OOB 599 004EL09”

#### Scenario: Zapis z odstępem
- **GIVEN** zawody z numerem i sekcją bez zapisu łącznego, sekcja ACC i największy nadany numer 3
- **WHEN** operator zaczyna QSO i wysyła `{EXCH}`
- **THEN** pole grupy nadawanej zawiera `004 ACC`, a program wysyła „004 ACC”

#### Scenario: Poprawka operatora
- **GIVEN** zawody z numerem i sekcją bez zapisu łącznego
- **WHEN** operator wpisuje w grupie nadawanej `7ACC` i wysyła `{EXCH}`
- **THEN** pole nadal zawiera `7ACC`, a program wysyła „007 ACC”

### Requirement: Sekcja propagacji i odbioru w New QSO
W układzie Standard New QSO SHALL mieć rozwijaną sekcję z polami: propagacja, satelita, częstotliwość odbioru, pasmo odbioru i lokatory graniczne korespondenta. Propagację MUST dać się wybrać z listy kodów ADIF z opisem albo wpisać jako kod z klawiatury. Pola MUST być dostępne Tabem, a Enter w każdym z nich MUST zapisywać QSO. Wszystkie MAY pozostać puste.

#### Scenario: Zapis łączności satelitarnej
- **GIVEN** aktywny Profil QSO i układ Standard
- **WHEN** użytkownik wpisuje znak DL1ABC, częstotliwość 145950, rozwija sekcję, wpisuje propagację `sat`, satelitę RS-44 i częstotliwość odbioru 435640, po czym naciska Enter
- **THEN** QSO ma propagację SAT, satelitę RS-44, częstotliwość odbioru 435640 kHz i pasmo odbioru 70CM

#### Scenario: Nieznany kod propagacji
- **WHEN** użytkownik wpisuje propagację XYZ i próbuje zapisać QSO
- **THEN** program odmawia zapisu, zachowuje wpisane wartości i wskazuje pole propagacji na pasku stanu i we wpisie ERROR w Dzienniku

### Requirement: Podsumowanie zwiniętej sekcji propagacji i odbioru
Gdy w sekcji propagacji i odbioru jest niepusta wartość, nagłówek zwiniętej sekcji SHALL ją pokazywać. Stan zwinięcia MUST NOT wpływać na zapisywane wartości i MUST pozostać bez zmian po zapisie QSO.

#### Scenario: Zachowana propagacja przy zwiniętej sekcji
- **GIVEN** po zapisie QSO zostały propagacja SAT, satelita RS-44 i pasmo odbioru 70CM
- **WHEN** użytkownik zwija sekcję
- **THEN** nagłówek sekcji pokazuje SAT, RS-44 i 70CM

### Requirement: Pasmo odbioru z częstotliwości odbioru
Gdy użytkownik wpisze w New QSO częstotliwość odbioru leżącą w jednym z pasm krótkofalarskich, program SHALL ustawić pasmo odbioru na to pasmo. Częstotliwość odbioru poza pasmami MUST zostawić pasmo odbioru bez zmian. Wpis MUST NOT zmieniać częstotliwości ani pasma nadawania.

#### Scenario: Wpis częstotliwości odbioru
- **GIVEN** częstotliwość 145950 kHz, pasmo 2M i puste pasmo odbioru
- **WHEN** użytkownik wpisuje częstotliwość odbioru 435640 kHz
- **THEN** pasmo odbioru pokazuje 70CM, a pasmo nadawania 2M

### Requirement: Propagacja i odbiór po wybraniu spotu
Przeniesienie spotu do New QSO SHALL wyczyścić propagację, satelitę, częstotliwość odbioru, pasmo odbioru i lokatory graniczne korespondenta.

#### Scenario: Spot po pracy przez satelitę
- **GIVEN** w New QSO zostały propagacja SAT, satelita RS-44 i pasmo odbioru 70CM
- **WHEN** użytkownik przenosi do New QSO spot JA1ABC na 14025 kHz i zapisuje QSO
- **THEN** QSO nie ma propagacji, satelity ani danych odbioru

### Requirement: Propagacja i odbiór poza układem Contest
Układ Contest MUST NOT pokazywać sekcji propagacji i odbioru. QSO zapisane w układzie Contest MUST NOT dostać wartości, które zostały w tej sekcji w układzie Standard.

#### Scenario: Zawody po pracy przez satelitę
- **GIVEN** w układzie Standard zostały propagacja SAT i satelita RS-44
- **WHEN** użytkownik przełącza okno na układ Contest i zapisuje QSO
- **THEN** QSO nie ma propagacji ani satelity

### Requirement: Zapamiętana częstotliwość Run
W trybie Contest każde przejście z Run na S&P (skokiem po stacjach Band Mapy, skrótem albo przyciskiem) SHALL zapamiętywać częstotliwość i emisję z New QSO jako miejsce Run. Zmiany częstotliwości w S&P MUST NOT zmieniać tego miejsca. Zmiana zawodów, zmiana logu, wyjście z trybu Contest i zamknięcie programu MUST je kasować.

#### Scenario: Kilka skoków z Run
- **GIVEN** tryb Run na 14 025,0 kHz w CW i stacje na 14 027,0 oraz 14 031,0 kHz na Band Mapie
- **WHEN** operator skacze dwa razy w górę, a potem naciska Alt+Q
- **THEN** radio wraca na 14 025,0 kHz

#### Scenario: Nowe miejsce Run
- **GIVEN** zapamiętane miejsce Run 14 025,0 kHz, tryb S&P i radio na 14 040,0 kHz
- **WHEN** operator przełącza na Run skrótem Alt+U, a później skacze do stacji na 14 045,0 kHz i naciska Alt+Q
- **THEN** radio wraca na 14 040,0 kHz

### Requirement: Powrót do Run
W trybie Contest Alt+Q (Option+Q na macOS) w S&P SHALL przełączać New QSO na Run, przerywać nadawany komunikat CW, czyścić pola łączności i przestrajać połączone radio na zapamiętaną częstotliwość i emisję Run. Bez połączonego radia MUST ustawić je tylko w New QSO, a bez zapamiętanego miejsca MUST zostawić bieżące. W trybie Run skrót MUST NOT zmieniać trybu, pól ani częstotliwości. Kursor MUST zawsze przejść do pola znaku, także z innego okna programu.

#### Scenario: Powrót po skoku
- **GIVEN** skok z Run na 14 025,0 kHz w CW do stacji DL1ABC na 14 027,0 kHz
- **WHEN** operator naciska Alt+Q
- **THEN** New QSO jest w trybie Run z pustym znakiem i częstotliwością 14 025,0 kHz, a radio stoi na 14 025,0 kHz w CW

#### Scenario: Powrót z innego pasma
- **GIVEN** zapamiętane miejsce Run 14 025,0 kHz, tryb S&P i radio na 7 010,0 kHz
- **WHEN** operator naciska Alt+Q
- **THEN** New QSO ma pasmo 20M i 14 025,0 kHz, a radio stoi na 14 025,0 kHz

#### Scenario: Powrót z innego okna
- **GIVEN** tryb wielookienkowy, zapamiętane miejsce Run 14 025,0 kHz, tryb S&P i aktywne okno Log
- **WHEN** operator naciska Alt+Q
- **THEN** radio wraca na 14 025,0 kHz, okno z New QSO staje się aktywne, a kursor jest w polu znaku

#### Scenario: Brak zapamiętanego miejsca
- **GIVEN** tryb S&P bez zapamiętanego miejsca Run, znak DL1ABC w New QSO i radio na 14 027,0 kHz
- **WHEN** operator naciska Alt+Q
- **THEN** New QSO przechodzi na Run z pustym znakiem, a częstotliwość 14 027,0 kHz się nie zmienia

#### Scenario: Skrót w trybie Run
- **GIVEN** tryb Run na 14 040,0 kHz, wcześniej zapamiętane miejsce 14 025,0 kHz, znak DL1ABC i kursor w grupie odebranej
- **WHEN** operator naciska Alt+Q
- **THEN** radio zostaje na 14 040,0 kHz, znak DL1ABC się nie zmienia, a kursor przechodzi do pola znaku

### Requirement: Przełączanie Run i S&P skrótem Alt+U
W trybie Contest Alt+U (Option+U na macOS) SHALL przełączać Run i S&P tak samo jak przyciski w oknie i ustawiać kursor w polu znaku, także gdy aktywne było inne okno programu. Skrót MUST NOT zmieniać częstotliwości ani emisji. Pola łączności MUST zostać bez zmian przy przejściu na S&P, a przy przejściu na Run MUST zostać wyczyszczone. Ctrl+R MUST NOT przełączać trybu.

#### Scenario: Przejście na S&P i z powrotem
- **GIVEN** tryb Run, znak DL1ABC w New QSO, kursor w grupie odebranej i radio na 14 025,0 kHz
- **WHEN** operator naciska Alt+U, a potem jeszcze raz Alt+U
- **THEN** po pierwszym naciśnięciu okno pokazuje S&P ze znakiem DL1ABC i kursorem w polu znaku, po drugim Run z pustym znakiem, a częstotliwość się nie zmienia

#### Scenario: Pusty RST odebrany
- **GIVEN** tryb Run, znak DL1ABC i skasowany RST odebrany
- **WHEN** operator naciska Alt+U
- **THEN** okno pokazuje S&P, a RST odebrany nadal jest pusty

#### Scenario: Dawny skrót
- **GIVEN** tryb Run w układzie Contest
- **WHEN** operator naciska Ctrl+R
- **THEN** New QSO zostaje w trybie Run

### Requirement: Skróty Alt a pola tekstowe
Alt+Q i Alt+U w trybie Contest MUST NOT wpisywać żadnego znaku do pól w żadnym oknie, w którym te skróty działają, niezależnie od układu klawiatury. Skróty MUST NOT działać w trybie Standard ani przy otwartym oknie dialogowym. AltGr z tymi literami MUST NOT uruchamiać skrótów.

#### Scenario: Kursor w polu znaku
- **GIVEN** tryb Contest i kursor za znakiem DL1ABC w polu znaku
- **WHEN** operator naciska w trybie Run Alt+U (na macOS Option+U)
- **THEN** zmienia się tryb, a pole nadal zawiera dokładnie DL1ABC

#### Scenario: Tryb Standard
- **GIVEN** tryb Standard po wcześniejszej pracy Run w zawodach
- **WHEN** operator naciska Alt+Q
- **THEN** częstotliwość radia i New QSO się nie zmienia

### Requirement: Zasięg skrótów zawodów
W trybie Contest skok po stacjach Band Mapy, Alt+Q, Alt+U, F1–F8 i przerywanie nadawania CW klawiszem Esc SHALL tworzyć jedną grupę o wspólnym zasięgu i działać niezależnie od tego, które okno albo która ramka programu jest aktywna. Skróty MUST NOT działać przy otwartym oknie dialogowym, w oknach Ustawienia i Edycja QSO, w trybie Standard ani wtedy, gdy aktywny jest inny program. F1–F8 i Esc przerywający nadawanie MUST NOT przenosić kursora ani zmieniać aktywnego okna.

#### Scenario: Aktywna inna ramka
- **GIVEN** aktywne zawody w trybie jednookienkowym i tryb Run
- **WHEN** operator klika w ramkę Log, a potem naciska Alt+U
- **THEN** New QSO przechodzi na S&P

#### Scenario: Aktywne osobne okno
- **GIVEN** aktywne zawody w trybie wielookienkowym, połączone radio, emisja CW i aktywne okno Mapa
- **WHEN** operator naciska F1
- **THEN** radio nadaje komunikat F1, a okno Mapa pozostaje aktywne

#### Scenario: Kursor w filtrze logu
- **GIVEN** aktywne zawody i kursor w polu wyszukiwania okna Log z tekstem „DL”
- **WHEN** operator naciska Alt+U
- **THEN** zmienia się tryb Run/S&P, a pole wyszukiwania nadal zawiera dokładnie „DL”

#### Scenario: Ustawienia w osobnym oknie
- **GIVEN** aktywne zawody w trybie wielookienkowym, tryb S&P i aktywne okno Ustawienia
- **WHEN** operator naciska Alt+Q, a potem F1
- **THEN** tryb, New QSO i częstotliwość radia się nie zmieniają, a radio nic nie nadaje

### Requirement: Czyszczenie pól przy przejściu na Run
W trybie Contest każde przejście z S&P na Run (Alt+Q, Alt+U albo przycisk Run) SHALL czyścić pola łączności, w tym grupę odebraną, tak samo jak Esc, i ustawiać kursor w polu znaku. Częstotliwość, pasmo i emisja MUST zostać, chyba że Alt+Q przywraca zapamiętane miejsce Run. Kliknięcie przycisku Run w trybie Run i przejście z Run na S&P MUST NOT czyścić pól.

#### Scenario: Przycisk Run
- **GIVEN** tryb S&P, znak DL1ABC i wpisana grupa odebrana, częstotliwość 14 027,0 kHz
- **WHEN** operator klika przycisk Run
- **THEN** znak i grupa odebrana są puste, częstotliwość to nadal 14 027,0 kHz, a kursor jest w polu znaku

#### Scenario: Przycisk Run w trybie Run
- **GIVEN** tryb Run i znak DL1ABC w New QSO
- **WHEN** operator klika przycisk Run
- **THEN** znak DL1ABC zostaje w polu

#### Scenario: Przejście na S&P
- **GIVEN** tryb Run i znak DL1ABC w New QSO
- **WHEN** operator klika przycisk S&P
- **THEN** znak DL1ABC zostaje w polu

### Requirement: Lista emisji w układzie Contest
W układzie Contest emisję SHALL wybierać się z listy zawierającej emisje z definicji zawodów w kolejności z definicji, a po każdej z nich znane programowi emisje, które się do niej zaliczają. Żadna emisja MUST NOT powtarzać się na liście. Gdy definicja nie podaje emisji, lista MUST zawierać emisje zaznaczone na karcie Emisje w Ustawieniach. Pole MUST pokazywać bieżącą emisję także wtedy, gdy nie ma jej na liście, np. ustawioną przez radio.

#### Scenario: Emisje zawodów
- **GIVEN** aktywne zawody SP DX z emisjami CW i SSB, na karcie Emisje zaznaczone także FT8 i RTTY, a USB i LSB niezaznaczone
- **WHEN** operator rozwija listę emisji w New QSO
- **THEN** lista ma kolejno pozycje CW, SSB, USB i LSB

#### Scenario: Podtryby PSK
- **GIVEN** aktywne zawody PGA-DIGI z emisjami RTTY i PSK
- **WHEN** operator rozwija listę emisji w New QSO
- **THEN** lista ma kolejno pozycje RTTY, PSK, PSK31, PSK63 i PSK125

#### Scenario: Zawody tylko na CW
- **GIVEN** aktywne zawody CQ WW DX CW
- **WHEN** operator rozwija listę emisji w New QSO
- **THEN** lista ma tylko pozycję CW

#### Scenario: Wybór wstęgi
- **GIVEN** aktywne zawody SP DX, połączone radio na 7 150 kHz w LSB
- **WHEN** operator wybiera w New QSO emisję USB
- **THEN** radio przechodzi na USB i zostaje na 7 150 kHz, a zapisane QSO ma emisję USB i liczy się do wyniku

#### Scenario: Zawody bez podanych emisji
- **GIVEN** aktywne zawody, których definicja nie podaje emisji, a na karcie Emisje zaznaczone tylko CW, SSB i FT8
- **WHEN** operator rozwija listę emisji w New QSO
- **THEN** lista ma pozycje CW, SSB i FT8

#### Scenario: Wstęga z radia
- **GIVEN** aktywne zawody SP DX i emisja CW w New QSO
- **WHEN** operator przełącza połączone radio na USB
- **THEN** pole emisji pokazuje USB, a USB jest wybraną pozycją listy

### Requirement: Emisja z New QSO w filtrze Band Mapy
Wybór emisji z listy w układzie Contest SHALL ustawiać w filtrze emisji Band Mapy jej grupę (CW, DIGI albo PHONE), także przy zamkniętym oknie Band Map i przy ponownym wyborze tej samej emisji. Zmiana emisji przez radio, spot albo wejście w zawody MUST NOT zmieniać filtra.

#### Scenario: Wybór emisji
- **GIVEN** aktywne zawody SP DX, filtr Band Mapy „Wszystkie emisje”, na skali spoty w CW i SSB
- **WHEN** operator wybiera w New QSO emisję CW
- **THEN** filtr Band Mapy pokazuje CW, a spoty w SSB znikają ze skali

#### Scenario: Wybór wstęgi
- **GIVEN** aktywne zawody SP DX i filtr „Wszystkie emisje”
- **WHEN** operator wybiera w New QSO emisję SSB, USB albo LSB
- **THEN** filtr Band Mapy pokazuje PHONE, a na skali są spoty w SSB

#### Scenario: Emisja cyfrowa
- **GIVEN** aktywne zawody PGA-DIGI i spot SP1ABC na 3 585,0 kHz z emisją DIGI
- **WHEN** operator wybiera w New QSO emisję RTTY
- **THEN** filtr Band Mapy pokazuje DIGI, a SP1ABC jest na skali

#### Scenario: Zmiana emisji w radiu
- **GIVEN** aktywne zawody SP DX i filtr Band Mapy ustawiony na CW
- **WHEN** operator przełącza połączone radio na USB
- **THEN** New QSO ma emisję USB, a filtr Band Mapy nadal pokazuje CW

#### Scenario: Kliknięcie spotu
- **GIVEN** aktywne zawody SP DX i filtr „Wszystkie emisje”
- **WHEN** operator klika na Band Mapie spot w SSB
- **THEN** New QSO ma emisję SSB, a filtr nadal pokazuje „Wszystkie emisje”

### Requirement: RST po zmianie emisji w układzie Contest
Gdy w układzie Contest emisja zmieni się między fonią a CW lub emisją cyfrową, pole RST z domyślną wartością poprzedniej emisji SHALL dostać domyślną wartość nowej: 59 dla fonii, 599 dla pozostałych. Dotyczy to zmiany z listy i z radia. Inna wartość wpisana przez operatora MUST pozostać bez zmian, a pusty RST MUST pozostać pusty.

#### Scenario: Przejście z CW na SSB
- **GIVEN** aktywne zawody SP DX, emisja CW, oba RST 599, wpisany znak i grupa odebrana
- **WHEN** operator wybiera z listy SSB
- **THEN** oba RST pokazują 59, a znak i grupa odebrana się nie zmieniają

#### Scenario: Raport wpisany ręcznie
- **GIVEN** aktywne zawody SP DX, emisja CW, RST nadany 599, RST odebrany zmieniony na 579
- **WHEN** operator wybiera z listy SSB
- **THEN** RST nadany pokazuje 59, a RST odebrany nadal 579

#### Scenario: Zmiana emisji w radiu
- **GIVEN** aktywne zawody SP DX, emisja USB, oba RST 59
- **WHEN** operator przełącza połączone radio na CW
- **THEN** oba RST pokazują 599

#### Scenario: Zmiana wstęgi
- **GIVEN** aktywne zawody SP DX, emisja USB i oba RST 59
- **WHEN** emisja zmienia się na LSB
- **THEN** oba RST nadal pokazują 59

### Requirement: Pasmo w układzie Contest
W układzie Contest pasmo QSO, sprawdzenie duplikatu i mnożniki SHALL wynikać wyłącznie z częstotliwości w New QSO. Częstotliwość pusta albo poza pasmami MUST oznaczać brak pasma, a nie poprzednie pasmo. Próba zapisu bez częstotliwości MUST NOT zapisać QSO i MUST wskazać brak częstotliwości na pasku stanu i we wpisie ERROR w Dzienniku.

#### Scenario: Pasmo zapisanego QSO
- **GIVEN** aktywne zawody SP DX, wcześniejsze QSO na 20M
- **WHEN** operator wpisuje częstotliwość 7012,5 kHz i zapisuje poprawne QSO
- **THEN** QSO ma pasmo 40M

#### Scenario: Skasowana częstotliwość
- **GIVEN** aktywne zawody SP DX, poprzednie QSO na 20M, wpisany znak i poprawna wymiana
- **WHEN** operator kasuje częstotliwość i próbuje zapisać QSO
- **THEN** program nie zapisuje QSO, zachowuje wpis i podaje, że częstotliwość jest wymagana

#### Scenario: Pasmo wpisane w układzie Standard
- **GIVEN** w układzie Standard wpisane pasmo 40M i pusta częstotliwość
- **WHEN** operator przechodzi do trybu Contest, wpisuje znak z wymianą i próbuje zapisać QSO
- **THEN** program nie zapisuje QSO na 40M i podaje, że częstotliwość jest wymagana

### Requirement: Czerwona ramka błędnego pola w układzie Contest
W układzie Contest New QSO SHALL pokazywać czerwoną ramkę wokół pola z błędem, w jasnym i ciemnym wyglądzie, także gdy pole ma fokus. Dotyczy to znaku, RST nadanego i odebranego, grupy nadawanej i odebranej, częstotliwości i listy emisji. Ramka MUST NOT zmieniać rozmiaru ani położenia pól. Układ Standard MUST NOT pokazywać tych ramek.

#### Scenario: Ramka w polu z fokusem
- **GIVEN** układ Contest, zawody z regionem i numerem, kursor w grupie odebranej z wpisem „MA XYZ”
- **WHEN** operator naciska Enter
- **THEN** grupa odebrana ma czerwoną ramkę mimo fokusu, a pola formularza nie zmieniają położenia

#### Scenario: Przejście do układu Standard
- **GIVEN** częstotliwość oznaczona czerwoną ramką w układzie Contest
- **WHEN** operator przełącza program na tryb Standard
- **THEN** żadne pole New QSO nie ma czerwonej ramki, także po powrocie do trybu Contest

### Requirement: Oznaczenie błędów przy próbie zapisu
Próba zapisu QSO w układzie Contest SHALL oznaczać jednocześnie wszystkie błędne pola, w tym puste pola wymagane. Częstotliwość pusta, błędna albo spoza pasm zawodów MUST oznaczać pole częstotliwości, niedozwolona emisja listę emisji, a niedozwolony kraj korespondenta znak. Komunikat na pasku stanu i wpis w Dzienniku MUST pozostać takie jak dotychczas. Błąd, którego nie da się przypisać do widocznego pola, MUST NOT oznaczać żadnego pola.

#### Scenario: Kilka błędów naraz
- **GIVEN** zawody CW z regionem i numerem, emisja USB ustawiona przez radio, znak DL1ABC, grupa odebrana „MA XYZ”
- **WHEN** operator próbuje zapisać QSO
- **THEN** czerwoną ramkę mają lista emisji i grupa odebrana, pozostałe pola jej nie mają, a QSO nie jest zapisane

#### Scenario: Niewłaściwy kraj
- **GIVEN** SP DX, stacja spoza Polski, wczytana lista krajów, znak DL1ABC, poprawne pozostałe pola
- **WHEN** operator próbuje zapisać QSO
- **THEN** czerwoną ramkę ma tylko pole znaku

#### Scenario: Pusty znak i przycisk Zapisz
- **GIVEN** układ Contest, pusty znak, poprawne pozostałe pola
- **WHEN** operator klika Zapisz
- **THEN** czerwoną ramkę ma tylko pole znaku

#### Scenario: Pusta częstotliwość
- **GIVEN** układ Contest, skasowana częstotliwość, poprawne pozostałe pola
- **WHEN** operator próbuje zapisać QSO
- **THEN** czerwoną ramkę ma tylko pole częstotliwości

#### Scenario: Zawody jeszcze się wczytują
- **GIVEN** aktywne zawody, których dane program dopiero wczytuje, i poprawne pola
- **WHEN** operator próbuje zapisać QSO
- **THEN** pasek stanu mówi o wczytywaniu danych, a żadne pole nie ma czerwonej ramki

### Requirement: Oznaczenie błędu po wyjściu z pola
Wyjście z pola układu Contest po zmianie jego treści SHALL oznaczać to pole, gdy jest wypełnione i błędne. Wyjściem MUST być przejście Tabem, Shift+Tab, spacją albo Enterem do innego pola oraz kliknięcie poza polem w tym samym oknie. Puste pole MUST NOT dostać ramki przed próbą zapisu. Oznaczenie po wyjściu MUST NOT zmieniać komunikatu na pasku stanu ani dodawać wpisu w Dzienniku.

#### Scenario: Wyjście Tabem
- **GIVEN** zawody z regionem i numerem, wpis „MA XYZ” w grupie odebranej
- **WHEN** operator naciska Tab
- **THEN** grupa odebrana ma czerwoną ramkę, kursor jest w polu znaku, a pasek stanu się nie zmienia

#### Scenario: Kliknięcie w inne miejsce
- **GIVEN** zawody bez pasma 30M i wpisana częstotliwość 10115
- **WHEN** operator klika pole znaku
- **THEN** pole częstotliwości ma czerwoną ramkę

#### Scenario: Wpis w trakcie pisania
- **GIVEN** zawody PGA-TEST i kursor w grupie odebranej
- **WHEN** operator wpisuje kolejno znaki „001KS01”
- **THEN** pole w żadnej chwili nie ma czerwonej ramki

#### Scenario: Puste pole
- **GIVEN** pusta grupa odebrana, której treść operator skasował
- **WHEN** operator przechodzi do innego pola
- **THEN** grupa odebrana nie ma czerwonej ramki

### Requirement: Oznaczenie niepełnej wymiany po Enterze
Gdy Enter w układzie Contest nie zapisuje QSO, bo odebrana wymiana jest niepełna, a grupa odebrana nie jest pusta, program SHALL oznaczyć błędne pola odebranej wymiany. Wysłane komunikaty i przejście kursora MUST pozostać zgodne z Enter Sends Message. Pusta grupa odebrana MUST NOT dostać wtedy ramki.

#### Scenario: Zaczęta grupa
- **GIVEN** tryb Run, zawody z regionem i numerem, znak DL1ABC, grupa odebrana „MA”
- **WHEN** operator naciska Enter
- **THEN** program wysyła F5 i F2, kursor jest w grupie odebranej, a grupa ma czerwoną ramkę

#### Scenario: Skasowany RST odebrany
- **GIVEN** tryb S&P, znak DL1ABC, poprawna grupa odebrana i pusty RST odebrany
- **WHEN** operator naciska Enter
- **THEN** czerwoną ramkę ma RST odebrany, a grupa odebrana jej nie ma

#### Scenario: Wymiana jeszcze nieodebrana
- **GIVEN** tryb Run, znak DL1ABC i pusta grupa odebrana
- **WHEN** operator naciska Enter
- **THEN** program wysyła F5 i F2, a żadne pole nie ma czerwonej ramki

### Requirement: Zniknięcie czerwonej ramki
Zmiana treści pola albo wybór z listy przez operatora SHALL od razu usuwać ramkę tego pola do następnego wyjścia z niego albo próby zapisu. Ramka MUST zniknąć również wtedy, gdy wartość stanie się poprawna bez udziału operatora. Zapis QSO, Esc czyszczący formularz, wybór spotu oraz zmiana lub zakończenie zawodów MUST usuwać wszystkie ramki.

#### Scenario: Poprawianie grupy
- **GIVEN** po próbie zapisu czerwone ramki mają lista emisji i grupa odebrana
- **WHEN** operator zmienia jeden znak w grupie odebranej
- **THEN** grupa odebrana nie ma ramki, a lista emisji nadal ją ma

#### Scenario: Wybór dozwolonej emisji
- **GIVEN** po próbie zapisu w zawodach CW czerwoną ramkę ma lista emisji z wartością USB
- **WHEN** operator wybiera z listy CW
- **THEN** lista emisji pokazuje CW i nie ma czerwonej ramki

#### Scenario: Przestrojenie radia
- **GIVEN** połączone radio i pole częstotliwości oznaczone, bo 10 115 kHz leży poza pasmami zawodów
- **WHEN** operator przestraja radio na 14 025 kHz
- **THEN** pole częstotliwości pokazuje 14025 i nie ma czerwonej ramki

#### Scenario: Następna łączność
- **GIVEN** formularz z czerwoną ramką w grupie odebranej
- **WHEN** operator poprawia grupę i zapisuje QSO
- **THEN** pusty formularz następnej łączności nie ma żadnej czerwonej ramki

### Requirement: Przejście do definicji makra
Kliknięcie prawym przyciskiem myszy przycisku F1–F8 SHALL otworzyć Ustawienia na karcie Komunikaty, na wierzchu, z kursorem w widocznym polu treści tego komunikatu w zestawie Run albo S&P, który pokazuje New QSO. MUST działać z ustawioną i pustą treścią, przy każdej emisji i w obu trybach okien, także gdy Ustawienia są już otwarte, i MUST NOT niczego nadawać.

#### Scenario: Puste makro S&P
- **GIVEN** tryb Contest, S&P i pusta treść F7 w zestawie S&P
- **WHEN** operator klika przycisk F7 prawym przyciskiem myszy i wpisuje „AGN”
- **THEN** otwarta jest karta Komunikaty, wiersz F7 zestawu S&P jest widoczny, a jego treść to „AGN”
- **AND** po powrocie do New QSO przy emisji CW przycisk F7 jest aktywny

#### Scenario: Ustawienia otwarte na innej karcie
- **GIVEN** tryb wielookienkowy i okno Ustawienia na karcie CAT, zasłonięte przez okno główne
- **WHEN** operator klika prawym przyciskiem myszy przycisk F8 bez treści
- **THEN** okno Ustawienia jest na wierzchu na karcie Komunikaty, z kursorem w treści F8

#### Scenario: Makro z treścią
- **GIVEN** emisja CW, Run i ustawiona treść F1
- **WHEN** operator klika przycisk F1 prawym przyciskiem myszy
- **THEN** otwarta jest karta Komunikaty z kursorem w treści F1 zestawu Run, a program niczego nie nadaje

### Requirement: Moc w układzie Contest
Układ Contest nie ma pola mocy, więc QSO zapisane w tym układzie MUST NOT mieć mocy (`TX_PWR`), także wpisanej wcześniej w układzie Standard. Moc podana w grupie nadawanej MUST trafiać tylko do wymiany.

#### Scenario: Moc wpisana przed wejściem w zawody
- **GIVEN** moc 100 wpisana w New QSO w układzie Standard, bez zapisu QSO
- **WHEN** użytkownik przechodzi do układu Contest i zapisuje QSO
- **THEN** QSO nie ma mocy

#### Scenario: Moc w wymianie
- **GIVEN** aktywne zawody ARRL DX CW dla stacji z Polski
- **WHEN** operator zapisuje QSO z grupą nadawaną 100
- **THEN** QSO ma `STX_STRING` 100 i nie ma `TX_PWR`

### Requirement: Polecenie Spot
Program SHALL otwierać okno Spot przyciskiem „Spot” w New QSO, w układach Standard i Contest, poleceniem „Wyślij spot…” w menu Log i skrótem Ctrl+P (Cmd+P na macOS), także z kursorem w polu tekstowym. Bez otwartego logu polecenie MUST być nieaktywne. Przy innym otwartym oknie dialogowym polecenie MUST NOT nic zmieniać. Otwarcie okna MUST NOT zapisywać QSO ani zmieniać wpisu.

#### Scenario: Skrót z pola znaku
- **GIVEN** serwer, który może przyjąć spot, i kursor w polu znaku z wpisanym DL1ABC
- **WHEN** operator naciska Ctrl+P
- **THEN** otwiera się okno Spot ze znakiem DL1ABC i kursorem w komentarzu, a wpis w New QSO się nie zmienia

#### Scenario: Tryb Contest
- **GIVEN** aktywne zawody, serwer, który może przyjąć spot, i wpisany znak DL1ABC
- **WHEN** operator wybiera przycisk „Spot”
- **THEN** otwiera się okno Spot, a program nie wysyła spotu ani komunikatu CW

### Requirement: Polecenie Spot bez serwera
Gdy żaden serwer nie może przyjąć spotu, przycisk „Spot” SHALL być nieaktywny z przyczyną w dymku, a skrót i polecenie menu MUST podać ją na pasku stanu bez otwierania okna.

#### Scenario: Brak połączenia
- **GIVEN** żaden serwer DX Cluster nie jest połączony
- **WHEN** operator naciska Ctrl+P
- **THEN** okno Spot się nie otwiera, a pasek stanu podaje, że brak serwera do spotów

### Requirement: Dane spotu z New QSO
Okno Spot SHALL brać znak, częstotliwość, emisję i referencje z bieżącego wpisu, a gdy pole znaku jest puste, z ostatniego QSO zapisanego w New QSO od otwarcia logu. Gdy nie ma takiego QSO, okno MUST otworzyć się z pustym znakiem i danymi wpisu. QSO z importu, synchronizacji i WSJT-X MUST NOT być podpowiadane.

#### Scenario: Stacja bez QSO
- **GIVEN** zapisane wcześniej QSO z DL1ABC i wpisany teraz znak OK1ABC/P na 14062 kHz
- **WHEN** operator otwiera okno Spot
- **THEN** okno pokazuje OK1ABC/P i 14062,0 kHz

#### Scenario: Spot po zapisie QSO
- **GIVEN** zapisane w New QSO QSO z OK1ABC/P na 14062 kHz w CW z referencją SOTA OK/KR-001 i puste pole znaku
- **WHEN** operator otwiera okno Spot
- **THEN** okno pokazuje OK1ABC/P, 14062,0 kHz i komentarz „CW SOTA OK/KR-001”

#### Scenario: Pierwszy spot po otwarciu logu
- **GIVEN** świeżo otwarty log z wieloma QSO, puste pole znaku i częstotliwość 7030 kHz
- **WHEN** operator otwiera okno Spot
- **THEN** okno ma pusty znak i częstotliwość 7030,0 kHz, a „Wyślij” jest nieaktywne

### Requirement: Częstotliwość spotu przy pracy split
Gdy źródłowy wpis albo QSO ma częstotliwość odbioru, okno Spot SHALL podpowiadać częstotliwość odbioru, a w przeciwnym razie częstotliwość nadawania operatora.

#### Scenario: Split
- **GIVEN** wpis ze znakiem 3Y0J, częstotliwością 14030 kHz i częstotliwością odbioru 14025 kHz
- **WHEN** operator otwiera okno Spot
- **THEN** okno pokazuje częstotliwość 14025,0 kHz

### Requirement: Wybór czasu QSO w New QSO
W układzie Standard okno New QSO SHALL mieć przełącznik „Czas teraz”, włączony po każdym otwarciu logu. Przy włączonym okno MUST pokazywać bieżący czas UTC tylko do odczytu, a QSO MUST dostać czas chwili zapisu. Po wyłączeniu operator SHALL móc zmienić datę i czas UTC, wypełnione bieżącymi, a QSO MUST dostać podany czas.

#### Scenario: Zapis z czasem bieżącym
- **GIVEN** włączone „Czas teraz”
- **WHEN** operator wpisuje znak i zapisuje QSO
- **THEN** QSO ma czas UTC chwili zapisu

#### Scenario: Zapis z ręcznym czasem
- **GIVEN** wyłączone „Czas teraz”, data 2026-12-20 i czas 18:45
- **WHEN** operator zapisuje QSO z DL1ABC
- **THEN** QSO ma czas 2026-12-20 18:45:00 UTC

#### Scenario: Ponowne otwarcie logu
- **GIVEN** ustawiony ręczny czas
- **WHEN** operator zamyka log i otwiera go ponownie
- **THEN** „Czas teraz” jest włączone

### Requirement: Trwałość ręcznego czasu
Ręczny czas SHALL pozostać bez zmian po zapisie QSO, po wyczyszczeniu pól klawiszem Esc i po wybraniu spotu, aż operator go zmieni albo włączy „Czas teraz”. Włączenie MUST od razu przywrócić zapis z czasem bieżącym.

#### Scenario: Kilka QSO z papieru
- **GIVEN** ręczny czas 2026-12-20 18:45 i zapisane z nim QSO
- **WHEN** operator zmienia czas na 18:52, wpisuje kolejny znak i zapisuje QSO
- **THEN** drugie QSO ma czas 2026-12-20 18:52:00 UTC, a data nie wymagała ponownego wpisania

#### Scenario: Esc
- **GIVEN** ręczny czas i wpisany znak
- **WHEN** operator naciska Esc
- **THEN** znak jest pusty, a ręczny czas bez zmian

#### Scenario: Powrót do czasu bieżącego
- **GIVEN** ręczny czas 2026-12-20 18:45
- **WHEN** operator włącza „Czas teraz” i zapisuje QSO
- **THEN** QSO ma czas UTC chwili zapisu

### Requirement: Wyróżnienie ręcznego czasu
Przy ręcznym czasie układ Standard SHALL stale pokazywać obok pól czasu tekst ostrzeżenia, że QSO zapisze się z czasem ręcznym.

#### Scenario: Ostrzeżenie po zapisie
- **GIVEN** ręczny czas
- **WHEN** operator zapisuje QSO
- **THEN** ostrzeżenie jest nadal widoczne

### Requirement: Błędny ręczny czas
Data MUST mieć postać RRRR-MM-DD, a czas GG:MM albo GG:MM:SS; brak sekund oznacza 00. Pusta albo niepoprawna wartość oraz czas późniejszy niż bieżący o więcej niż 5 minut MUST uniemożliwić zapis, z podaniem przyczyny i czerwoną ramką błędnego pola. Wpisane dane łączności MUST pozostać w formularzu.

#### Scenario: Nieistniejąca data
- **GIVEN** ręczny czas z datą 2026-02-30 i wpisany znak DL1ABC
- **WHEN** operator zapisuje QSO
- **THEN** QSO nie jest zapisane, pole daty ma czerwoną ramkę, a znak DL1ABC jest nadal w formularzu

#### Scenario: Czas z przyszłości
- **GIVEN** bieżący czas 14:30 UTC i ręczny czas 15:30 tego samego dnia
- **WHEN** operator zapisuje QSO
- **THEN** QSO nie jest zapisane, a program informuje, że czas QSO jest z przyszłości

#### Scenario: Spóźniony zegar komputera
- **GIVEN** bieżący czas 14:30 UTC według komputera i ręczny czas 14:34 tego samego dnia
- **WHEN** operator zapisuje QSO
- **THEN** QSO ma czas 14:34:00 UTC

### Requirement: Czas QSO w układzie Contest
Układ Contest MUST NOT pokazywać wyboru czasu i MUST zapisywać QSO z czasem chwili zapisu. Ręczny czas ustawiony w układzie Standard MUST obowiązywać ponownie po powrocie do niego.

#### Scenario: Zawody przy ustawionym ręcznym czasie
- **GIVEN** ręczny czas 2026-12-20 18:45 ustawiony w układzie Standard
- **WHEN** operator przełącza okno na Contest, zapisuje QSO i wraca do układu Standard
- **THEN** QSO ma czas UTC chwili zapisu, a układ Standard pokazuje ręczny czas 2026-12-20 18:45
