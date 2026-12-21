## MODIFIED Requirements

### Requirement: Menu i pasek stanu okna głównego
Okno główne SHALL mieć pasek stanu w obu trybach i na wszystkich systemach. Na Windows i Linuksie okno główne MUST mieć pasek menu programu; na macOS menu programu jest menu systemowym. Zestaw i kolejność menu określa wymaganie „Kolejność menu programu”.

#### Scenario: Pasek stanu w trybie wielookienkowym
- **GIVEN** tryb wielookienkowy i otwarty log
- **WHEN** użytkownik patrzy na okno New QSO
- **THEN** okno New QSO ma pasek stanu z backendem logu, aktywnym Profilem QSO, operatorem i liczbą QSO

## ADDED Requirements

### Requirement: Kolejność menu programu
Na Windows i Linuksie menu SHALL występować w kolejności: Log, Operator, Contest, Dyplomy, Okno, Ustawienia, Pomoc. Na macOS menu systemowe SHALL mieć kolejność: OxiLog, Log, Operator, Contest, Dyplomy, Okno, Pomoc. Menu Contest MUST nazywać się „Contest” w obu językach interfejsu.

#### Scenario: Kolejność menu na Windows i Linuksie
- **GIVEN** program na Windows albo Linuksie z interfejsem po angielsku
- **WHEN** użytkownik patrzy na pasek menu okna głównego
- **THEN** menu występują w kolejności Log, Operator, Contest, Awards, Window, Settings, Help

#### Scenario: Kolejność menu na macOS
- **GIVEN** program na macOS z interfejsem po polsku
- **WHEN** użytkownik patrzy na menu systemowe
- **THEN** menu występują w kolejności OxiLog, Log, Operator, Contest, Dyplomy, Okno, Pomoc

### Requirement: Zawartość menu Pomoc i Okno
Menu Pomoc SHALL zawierać polecenie „Dziennik”, a na Windows i Linuksie także „O programie OxiLog”, które na macOS pozostaje w menu OxiLog. Menu Okno MUST zawierać okna robocze, tryb okien i wygląd, bez poleceń „Dziennik” i „Przełącz tryb Standard / Contest”.

#### Scenario: Menu Pomoc na Windows i Linuksie
- **GIVEN** program na Windows albo Linuksie z interfejsem po angielsku
- **WHEN** użytkownik otwiera menu Help
- **THEN** menu zawiera „About OxiLog” i „Program log”

#### Scenario: Menu Pomoc na macOS
- **GIVEN** program na macOS
- **WHEN** użytkownik otwiera menu Pomoc
- **THEN** menu zawiera „Dziennik”, a „O programie OxiLog” jest w menu OxiLog
