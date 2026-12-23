# Spec Delta

## MODIFIED Requirements

### Requirement: Pola Profilu QSO
Profil QSO SHALL zawierać nazwę, znak stacji oraz pola stacji: lokator, lokatory graniczne (`MY_VUCC_GRIDS`), QTH, DXCC, strefę CQ, strefę ITU, województwo, powiat, referencje SOTA, POTA, WWFF i IOTA, inny program lub wydarzenie (`MY_SIG`) z referencją (`MY_SIG_INFO`) i identyfikator zawodów (`CONTEST_ID`). Profil MUST NOT zawierać mocy, sprzętu, anteny, współrzędnych ani wysokości n.p.m. Pola stacji MAY pozostać puste.

#### Scenario: Utworzenie Profilu QSO aktywacji
- **WHEN** użytkownik tworzy Profil QSO o nazwie „SOTA SP/BZ-001” ze znakiem SP9XYZ/P, lokatorem KN09ab i referencją SOTA SP/BZ-001
- **THEN** program zapisuje Profil QSO z tymi wartościami i pokazuje go na liście Profili QSO

#### Scenario: Profil QSO nie zawiera operatora
- **WHEN** użytkownik tworzy albo edytuje Profil QSO
- **THEN** program nie pokazuje pola operatora, a wybór Profilu QSO nie zmienia operatora sesji

#### Scenario: Brak znaku stacji
- **WHEN** użytkownik próbuje zapisać Profil QSO bez znaku stacji
- **THEN** program odmawia zapisu i wskazuje brakujące pole

#### Scenario: Identyfikator zawodów jak pozostałe pola profilu
- **GIVEN** profil z identyfikatorem CQ-WW-CW i dwa powiązane QSO, z których jedno nadpisuje identyfikator na SP-DX
- **WHEN** użytkownik zmienia identyfikator profilu na ARRL-DX-CW i potwierdza zmianę
- **THEN** QSO dziedziczące ma identyfikator ARRL-DX-CW, a QSO z nadpisaniem zachowuje SP-DX
