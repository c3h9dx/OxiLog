# Spec Delta

## ADDED Requirements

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
W trybie Contest Alt+Q (Option+Q na macOS) w S&P SHALL przełączać New QSO na Run i przestrajać połączone radio na zapamiętaną częstotliwość i emisję Run, a bez połączonego radia ustawiać je tylko w New QSO. Program MUST przy tym przerwać nadawany komunikat CW, wyczyścić pola łączności i ustawić kursor w polu znaku. Bez zapamiętanego miejsca skrót MUST zmienić tylko tryb. W trybie Run skrót MUST NOT niczego zmieniać.

#### Scenario: Powrót po skoku
- **GIVEN** skok z Run na 14 025,0 kHz w CW do stacji DL1ABC na 14 027,0 kHz
- **WHEN** operator naciska Alt+Q
- **THEN** New QSO jest w trybie Run z pustym znakiem i częstotliwością 14 025,0 kHz, a radio stoi na 14 025,0 kHz w CW

#### Scenario: Powrót z innego pasma
- **GIVEN** zapamiętane miejsce Run 14 025,0 kHz, tryb S&P i radio na 7 010,0 kHz
- **WHEN** operator naciska Alt+Q
- **THEN** New QSO ma pasmo 20M i 14 025,0 kHz, a radio stoi na 14 025,0 kHz

#### Scenario: Brak zapamiętanego miejsca
- **GIVEN** program uruchomiony ponownie, tryb S&P, znak DL1ABC w New QSO i radio na 14 027,0 kHz
- **WHEN** operator naciska Alt+Q
- **THEN** New QSO przechodzi na Run, a znak i częstotliwość się nie zmieniają

#### Scenario: Skrót w trybie Run
- **GIVEN** tryb Run na 14 040,0 kHz i wcześniej zapamiętane miejsce 14 025,0 kHz
- **WHEN** operator naciska Alt+Q
- **THEN** radio zostaje na 14 040,0 kHz, a New QSO się nie zmienia

### Requirement: Przełączanie Run i S&P skrótem Alt+U
W trybie Contest Alt+U (Option+U na macOS) SHALL przełączać Run i S&P tak samo jak przyciski w oknie. Skrót MUST NOT zmieniać częstotliwości, emisji ani pól łączności. Ctrl+R MUST NOT przełączać trybu.

#### Scenario: Przejście na S&P i z powrotem
- **GIVEN** tryb Run, znak DL1ABC w New QSO i radio na 14 025,0 kHz
- **WHEN** operator naciska Alt+U, a potem jeszcze raz Alt+U
- **THEN** okno pokazuje najpierw S&P, potem Run, a znak i częstotliwość się nie zmieniają

#### Scenario: Dawny skrót
- **GIVEN** tryb Run w układzie Contest
- **WHEN** operator naciska Ctrl+R
- **THEN** New QSO zostaje w trybie Run

### Requirement: Skróty Alt a pola tekstowe
Alt+Q i Alt+U w New QSO w trybie Contest MUST NOT wpisywać żadnego znaku do pól, niezależnie od układu klawiatury. Skróty MUST NOT działać w trybie Standard ani przy otwartym oknie dialogowym. AltGr z tymi literami MUST NOT uruchamiać skrótów.

#### Scenario: Kursor w polu znaku
- **GIVEN** tryb Contest i kursor za znakiem DL1ABC w polu znaku
- **WHEN** operator naciska Alt+U (na macOS Option+U)
- **THEN** zmienia się tryb, a pole nadal zawiera dokładnie DL1ABC

#### Scenario: Tryb Standard
- **GIVEN** tryb Standard po wcześniejszej pracy Run w zawodach
- **WHEN** operator naciska Alt+Q
- **THEN** częstotliwość radia i New QSO się nie zmienia
