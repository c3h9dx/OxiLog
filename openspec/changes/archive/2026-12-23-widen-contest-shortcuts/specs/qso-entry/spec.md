# Spec Delta

## ADDED Requirements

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

## MODIFIED Requirements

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
