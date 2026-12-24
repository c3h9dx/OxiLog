# Zmiana specyfikacji

## ADDED Requirements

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

## MODIFIED Requirements

### Requirement: Układ Contest
New QSO w Contest SHALL pokazywać w drugim wierszu znak, RST nadany, grupę nadawaną, RST odebrany i grupę odebraną, w tej kolejności, z uwzględnieniem pól przewidzianych w zawodach. Trzeci wiersz MUST zawierać częstotliwość i emisję, czwarty przyciski radiowe Run i S&P oraz Zapisz i Spot, a piąty przyciski F1–F8 aktywnego trybu. Układ MUST NOT mieć pola pasma. Domyślne RST MUST wynosić 599 dla CW i emisji cyfrowych oraz 59 dla fonii i wracać do tych wartości po zapisie.

#### Scenario: Raporty po zapisie
- **GIVEN** układ Contest, emisja CW, RST odebrany zmieniony na 579
- **WHEN** użytkownik zapisuje QSO
- **THEN** pola RST pokazują 599 i 599, a kursor jest w polu znaku

#### Scenario: Wiersze formularza
- **WHEN** operator otwiera New QSO w trybie Contest
- **THEN** pod wierszem z częstotliwością i emisją jest wiersz z Run, S&P, Zapisz i Spot, a pod nim przyciski F1–F8, a formularz nie ma pola pasma
