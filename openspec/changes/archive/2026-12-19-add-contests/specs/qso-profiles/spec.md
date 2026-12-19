# Spec Delta

## MODIFIED Requirements

### Requirement: Pola Profilu QSO
Profil QSO SHALL zawierać nazwę, znak stacji oraz pola stacji: lokator, QTH, DXCC, strefę CQ, strefę ITU, województwo, powiat, szerokość i długość geograficzną, wysokość n.p.m., referencje SOTA, POTA, WWFF i IOTA, inny program dyplomowy (nazwa i referencja), sprzęt, antenę, moc i identyfikator zawodów (`CONTEST_ID`). Pola stacji MAY pozostać puste.

#### Scenario: Utworzenie Profilu QSO aktywacji
- **WHEN** użytkownik tworzy Profil QSO o nazwie „SOTA SP/BZ-001” ze znakiem SP9XYZ/P, lokatorem KN09ab, referencją SOTA SP/BZ-001 i mocą 5 W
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
