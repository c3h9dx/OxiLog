# Spec Delta

## ADDED Requirements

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
