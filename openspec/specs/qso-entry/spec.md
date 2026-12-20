# qso-entry Specification

## Purpose

Określa okno New QSO w układzie Standard: pola wpisu łączności, pracę z klawiatury i dane stacji pochodzące z aktywnego Profilu QSO.

## Requirements

### Requirement: Układ Standard okna New QSO
Okno New QSO w układzie Standard SHALL zawierać pola: znak korespondenta, częstotliwość, pasmo, emisja, RST nadany, RST odebrany, lokator korespondenta, referencje korespondenta (SOTA, POTA, WWFF, IOTA) oraz rozwijaną sekcję danych stacji z wszystkimi polami Profilu QSO.

#### Scenario: Pola okna New QSO
- **GIVEN** otwarty log i aktywny Profil QSO
- **WHEN** użytkownik otwiera okno New QSO
- **THEN** okno pokazuje pola wpisu łączności, a w sekcji danych stacji wartości z aktywnego Profilu QSO jako podpowiedzi

### Requirement: Wpis QSO z klawiatury
Użytkownik SHALL móc wpisać i zapisać QSO wyłącznie klawiaturą: Tab przechodzi między polami, Enter zapisuje QSO, Esc czyści pola łączności. Po zapisie kursor MUST wrócić do pola znaku korespondenta.

#### Scenario: Zapis Enterem
- **GIVEN** aktywny Profil QSO i kursor w polu znaku
- **WHEN** użytkownik wpisuje znak, przechodzi Tabem do kolejnych pól, wpisuje częstotliwość i naciska Enter
- **THEN** program zapisuje QSO, czyści znak i raporty, a kursor jest w polu znaku

### Requirement: Pola zachowywane między łącznościami
Po zapisie QSO pola częstotliwości, pasma i emisji SHALL zachować wartości, a pola znaku, raportów RST, lokatora korespondenta, referencji korespondenta i nadpisań danych stacji MUST zostać wyczyszczone.

#### Scenario: Kolejne QSO na tej samej częstotliwości
- **GIVEN** zapisane QSO na 14062 kHz w CW
- **WHEN** użytkownik wpisuje kolejny znak i zapisuje QSO
- **THEN** kolejne QSO ma częstotliwość 14062 kHz i emisję CW bez ponownego wpisywania

#### Scenario: Referencja nie przechodzi na kolejne QSO
- **GIVEN** zapisane QSO z referencją SOTA korespondenta OK/KR-001
- **WHEN** użytkownik wpisuje kolejny znak
- **THEN** pole referencji SOTA korespondenta jest puste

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
Okno New QSO SHALL pokazywać obok pola lokatora korespondenta azymut (w stopniach, od północy, krótką drogą) od własnej stacji do korespondenta, liczony z tych samych pozycji, które pokazuje okno Mapa. Azymut MUST nadążać za wpisywaniem lokatora; gdy którakolwiek pozycja jest nieznana, azymutu MUST NOT być. Azymut MUST być widoczny niezależnie od tego, czy okno Mapa jest otwarte.

#### Scenario: Wpisanie lokatora
- **GIVEN** aktywny Profil QSO z lokatorem JO90, okno Mapa zamknięte
- **WHEN** użytkownik wpisuje w New QSO lokator korespondenta JO62
- **THEN** obok pola lokatora widać azymut około 300°

#### Scenario: Niepełny lokator
- **GIVEN** aktywny Profil QSO z lokatorem JO90
- **WHEN** użytkownik wpisuje w polu lokatora korespondenta tylko „JO6”
- **THEN** obok pola lokatora nie ma azymutu

### Requirement: Pasmo z częstotliwości
Gdy użytkownik wpisze w New QSO częstotliwość leżącą w jednym z pasm krótkofalarskich, program SHALL ustawić pole pasma na to pasmo. Częstotliwość poza pasmami MUST zostawić pole pasma bez zmian.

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
Okno New QSO w układzie Contest SHALL mieć w jednej linii pola: znak korespondenta, RST nadany, RST odebrany i odebrana wymiana, a pod nimi częstotliwość, pasmo, emisję, tryb Run albo S&P i nadawaną wymianę. Pola RST MUST mieć domyślnie 599 dla CW i cyfrowych oraz 59 dla fonii i po zapisie QSO MUST wracać do wartości domyślnych.

#### Scenario: Raporty po zapisie
- **GIVEN** układ Contest, emisja CW, RST odebrany zmieniony na 579
- **WHEN** użytkownik zapisuje QSO
- **THEN** pola RST pokazują 599 i 599, a kursor jest w polu znaku

### Requirement: Spacja w układzie Contest
W układzie Contest Spacja w polu znaku SHALL przenosić kursor do pierwszego niewypełnionego pola wymiany (RST odebrany, a gdy wypełniony, odebrana wymiana), a Spacja w polu wymiany MUST przenosić kursor z powrotem do pola znaku.

#### Scenario: Przejście do wymiany
- **GIVEN** układ Contest, kursor w polu znaku z wpisanym DL1ABC
- **WHEN** użytkownik naciska Spację
- **THEN** kursor przechodzi do pola odebranej wymiany, bo RST odebrany ma wartość domyślną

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
W trybie Contest okno New QSO SHALL pokazywać w linii pól, po znaku korespondenta, pola wymiany odbieranej z definicji zawodów, a w wierszu pod spodem wymianę nadawaną z numerem łączności. Zapis QSO MUST być odrzucony, gdy pole odbierane jest puste albo ma niepoprawną wartość (numer niebędący liczbą, strefa spoza zakresu). Program MUST wskazać to pole. Pole strefy MAY być wypełnione podpowiedzią ze znaku (strefa z listy krajów DXCC), którą użytkownik może zmienić.

#### Scenario: Pola CQ WW
- **GIVEN** tryb Contest w CQ WW DX CW
- **WHEN** użytkownik wpisuje znak JA1ABC
- **THEN** linia pól ma znak, RST nadany, RST odebrany i strefę z podpowiedzią 25

#### Scenario: Brak wymiany
- **GIVEN** tryb Contest w SP DX dla stacji spoza Polski, wpisany znak SP9ABC i puste województwo
- **WHEN** użytkownik próbuje zapisać QSO
- **THEN** program nie zapisuje QSO i wskazuje pole województwa

#### Scenario: Wymiana IARU HF zamiast podpowiedzi strefy
- **GIVEN** tryb Contest w IARU HF i podpowiedź strefy 28 dla niemieckiego znaku
- **WHEN** operator wpisuje odebrany skrót DARC i zapisuje QSO
- **THEN** QSO zostaje zapisane z wymianą DARC, a oznaczenie mnożnika wynika z DARC

### Requirement: Przyciski makr CW w New QSO
W trybie Contest okno New QSO SHALL pokazywać przyciski F1–F8 bezpośrednio pod kontrolkami formularza. Każdy przycisk MUST pokazywać numer klawisza i skonfigurowaną etykietę aktywnego zestawu Run lub S&P. Kliknięcie MUST wysłać ten sam komunikat CW co odpowiadający mu klawisz. Kliknięcie MUST NOT zapisywać QSO.

#### Scenario: Wysłanie makra z bieżącego zestawu
- **GIVEN** tryb Contest i ustawione różne etykiety oraz treści F1 dla Run i S&P
- **WHEN** operator przełącza na S&P i klika przycisk F1
- **THEN** przycisk pokazuje etykietę S&P, a program wysyła komunikat z tego zestawu

### Requirement: Imię i QTH w New QSO
Okno New QSO w układzie Standard SHALL mieć pola imienia i QTH korespondenta, po polu lokatora korespondenta, w kolejności przechodzenia Tabem. Po zapisie QSO oba pola MUST zostać wyczyszczone, tak jak pole znaku.

#### Scenario: Zapis z imieniem
- **GIVEN** aktywny Profil QSO i układ Standard
- **WHEN** użytkownik wpisuje znak DL1ABC, imię „Hans”, QTH „Berlin” i zapisuje QSO
- **THEN** QSO ma imię „Hans” i QTH „Berlin”, a pola imienia i QTH w New QSO są puste
