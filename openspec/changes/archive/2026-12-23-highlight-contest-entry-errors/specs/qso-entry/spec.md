# Spec Delta

## ADDED Requirements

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
