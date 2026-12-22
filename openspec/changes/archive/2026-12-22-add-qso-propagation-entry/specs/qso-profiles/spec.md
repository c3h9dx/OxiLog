# Spec Delta

## MODIFIED Requirements

### Requirement: Pola Profilu QSO
Profil QSO SHALL zawierać nazwę, znak stacji oraz pola stacji: lokator, lokatory graniczne (`MY_VUCC_GRIDS`), QTH, DXCC, strefę CQ, strefę ITU, województwo, powiat, szerokość i długość geograficzną, wysokość n.p.m., referencje SOTA, POTA, WWFF i IOTA, inny program dyplomowy (nazwa i referencja), sprzęt, antenę, moc i identyfikator zawodów (`CONTEST_ID`). Pola stacji MAY pozostać puste.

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

## ADDED Requirements

### Requirement: Lokatory graniczne w Profilu QSO
Lokatory graniczne profilu SHALL być puste albo wskazywać dwa pola o wspólnej krawędzi lub cztery o wspólnym narożniku. Program MUST zapisywać je wielkimi literami, po przecinku, bez spacji. Gdy profil ma też lokator, lista MUST zawierać jego pierwsze cztery znaki. W przeciwnym razie program MUST odmówić zapisu profilu i wskazać pole.

#### Scenario: Stacja na granicy pól
- **WHEN** użytkownik zapisuje Profil QSO z lokatorem KN09xm i lokatorami granicznymi „kn09, kn19”
- **THEN** profil ma lokatory graniczne KN09,KN19, a powiązane QSO bez nadpisania je dziedziczą

#### Scenario: Niesąsiadujące pola w profilu
- **WHEN** użytkownik próbuje zapisać Profil QSO z lokatorami granicznymi KN09,KN29
- **THEN** program odmawia zapisu i wskazuje pole lokatorów granicznych

#### Scenario: Lista bez lokatora profilu
- **WHEN** użytkownik próbuje zapisać Profil QSO z lokatorem JO90 i lokatorami granicznymi KN09,KN19
- **THEN** program odmawia zapisu i podaje, że lista nie zawiera lokatora profilu
