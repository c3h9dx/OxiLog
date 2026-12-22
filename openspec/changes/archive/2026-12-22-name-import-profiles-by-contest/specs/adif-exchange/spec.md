# Spec Delta

## ADDED Requirements

### Requirement: Nazwa profilu tworzonego w trybie Auto
Profil tworzony przez Auto dla QSO z `CONTEST_ID` SHALL dostać nazwę zawodów z jedynej wczytanej definicji o tym identyfikatorze, bez rozróżniania wielkości liter. Gdy takiej definicji nie ma albo jest ich kilka, nazwą MUST być sam identyfikator. Profil dla QSO bez `CONTEST_ID` MUST dostać nazwę ze znaku stacji i lokatora. Nazwa MUST NOT wpływać na dopasowanie profilu.

#### Scenario: Zawody ze znaną definicją
- **GIVEN** wczytana definicja „CQ WW DX CW” z identyfikatorem CQ-WW-CW i log bez profili
- **WHEN** użytkownik importuje w Auto QSO z `CONTEST_ID` cq-ww-cw
- **THEN** powstaje profil „CQ WW DX CW” z identyfikatorem CQ-WW-CW

#### Scenario: Zawody bez definicji
- **GIVEN** żadna wczytana definicja nie ma identyfikatora SAC-CW
- **WHEN** użytkownik importuje w Auto QSO z `CONTEST_ID` SAC-CW
- **THEN** powstaje profil „SAC-CW”

#### Scenario: QSO spoza zawodów
- **WHEN** użytkownik importuje w Auto QSO bez `CONTEST_ID`, ze znakiem SP9ABC i lokatorem JO90
- **THEN** nowy profil ma nazwę „SP9ABC JO90”

### Requirement: Zajęta nazwa profilu w trybie Auto
Gdy nazwa zawodów jest zajęta, Auto SHALL dopisać do niej znak stacji i lokator. Gdy zajęta jest nazwa ze znakiem i lokatorem, program MUST dopisać kolejny wolny numer od 2. Import MUST NOT zmieniać nazw istniejących profili.

#### Scenario: Te same zawody z innego miejsca
- **GIVEN** log z profilem „CQ WW DX CW”
- **WHEN** użytkownik importuje w Auto QSO z tych zawodów ze znakiem SP9ABC/P i lokatorem JO91, które nie pasują do tego profilu
- **THEN** powstaje profil „CQ WW DX CW SP9ABC/P JO91”

#### Scenario: Zajęta także nazwa ze znakiem i lokatorem
- **GIVEN** log z profilami „CQ WW DX CW” i „CQ WW DX CW SP9ABC JO90”
- **WHEN** Auto tworzy kolejny profil tych zawodów dla znaku SP9ABC i lokatora JO90
- **THEN** profil ma nazwę „CQ WW DX CW SP9ABC JO90 2”
