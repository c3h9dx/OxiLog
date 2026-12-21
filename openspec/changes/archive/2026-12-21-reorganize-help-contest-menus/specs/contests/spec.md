## MODIFIED Requirements

### Requirement: Tryb pracy Standard i Contest
Program SHALL zapamiętywać tryb Standard/Contest wybierany poleceniem „Przełącz tryb Standard / Contest” w menu Contest i stosować jego układ w New QSO. Wejście w tryb Contest MUST wymagać wyboru zawodów i aktywować wybrany lub utworzony w tym oknie Profil QSO. Dla nowego profilu program MUST wypełnić `CONTEST_ID` z definicji. Wyjście z trybu Contest MUST przywracać wcześniej aktywny profil.

#### Scenario: Wejście w zawody
- **GIVEN** tryb Standard i aktywny profil „Dom”
- **WHEN** użytkownik przełącza na tryb Contest, wybiera CQ WW DX CW i tworzy profil „CQWW CW 2026” z danymi stacji z „Dom”
- **THEN** aktywny jest „CQWW CW 2026” z identyfikatorem CQ-WW-CW, New QSO ma układ Contest z polami CQ WW, a tytuł okna lub pasek stanu pokazuje nazwę zawodów

#### Scenario: Kontynuacja zawodów
- **GIVEN** profil „CQWW CW 2026” z 120 QSO z tych zawodów
- **WHEN** użytkownik po ponownym uruchomieniu programu wchodzi w tryb Contest i wybiera ten profil
- **THEN** następny numer łączności to 121, a duplikaty i mnożniki uwzględniają 120 QSO

#### Scenario: Powrót do trybu Standard
- **GIVEN** tryb Contest z profilem „CQWW CW 2026”, wcześniej aktywny „Dom”
- **WHEN** użytkownik przełącza na tryb Standard
- **THEN** aktywny jest „Dom”, a New QSO ma układ Standard

#### Scenario: Anulowanie wyboru
- **GIVEN** tryb Standard
- **WHEN** użytkownik przełącza na tryb Contest i zamyka okno wyboru zawodów bez wyboru
- **THEN** program zostaje w trybie Standard

#### Scenario: Tryb po ponownym uruchomieniu
- **GIVEN** tryb Contest z CQ WW DX CW i profilem „CQWW CW 2026”
- **WHEN** użytkownik zamyka i uruchamia program z tym samym logiem
- **THEN** program jest w trybie Contest z tymi zawodami i tym profilem

## ADDED Requirements

### Requirement: Polecenie przełączania trybu w menu Contest
Polecenie „Przełącz tryb Standard / Contest” SHALL być w menu Contest ze skrótem Ctrl+L (Cmd+L na macOS) i MUST być aktywne tylko przy otwartym logu. Menu Okno MUST NOT zawierać tego polecenia.

#### Scenario: Polecenie w menu Contest
- **GIVEN** otwarty log
- **WHEN** operator otwiera menu Contest
- **THEN** menu zawiera aktywne polecenie „Przełącz tryb Standard / Contest” ze skrótem Ctrl+L (Cmd+L na macOS), a menu Okno go nie zawiera

#### Scenario: Polecenie bez otwartego logu
- **GIVEN** program bez otwartego logu
- **WHEN** operator otwiera menu Contest
- **THEN** polecenie „Przełącz tryb Standard / Contest” jest nieaktywne, a skrót Ctrl+L nie zmienia trybu
