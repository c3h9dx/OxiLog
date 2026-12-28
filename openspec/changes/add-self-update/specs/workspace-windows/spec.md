# Spec Delta

## MODIFIED Requirements

### Requirement: Zawartość menu Pomoc i Okno
Menu Pomoc SHALL zawierać kolejno polecenia „Pomoc”, „Lista zmian” i „Sprawdź aktualizacje…”, a po nich „Dziennik”; na Windows i Linuksie przed „Dziennikiem” jest także „O programie OxiLog”, które na macOS pozostaje w menu OxiLog. Menu Okno MUST zawierać okna robocze, tryb okien i wygląd, bez poleceń „Pomoc”, „Lista zmian”, „Sprawdź aktualizacje…”, „Dziennik” i „Przełącz tryb Standard / Contest”.

#### Scenario: Menu Pomoc na Windows i Linuksie
- **GIVEN** program na Windows albo Linuksie z interfejsem po angielsku
- **WHEN** użytkownik otwiera menu Help
- **THEN** menu zawiera kolejno „Help”, „Changelog”, „Check for updates…”, „About OxiLog” i „Program log”

#### Scenario: Menu Pomoc na macOS
- **GIVEN** program na macOS
- **WHEN** użytkownik otwiera menu Pomoc
- **THEN** menu zawiera kolejno „Pomoc”, „Lista zmian”, „Sprawdź aktualizacje…” i „Dziennik”, a „O programie OxiLog” jest w menu OxiLog
