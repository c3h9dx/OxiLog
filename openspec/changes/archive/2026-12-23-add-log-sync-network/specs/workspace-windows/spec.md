# Spec Delta

## MODIFIED Requirements

### Requirement: Kolejność menu programu
Na Windows i Linuksie menu SHALL występować w kolejności: Log, Synchronizacja, Operator, Contest, Dyplomy, Okno, Ustawienia, Pomoc. Na macOS menu systemowe SHALL mieć kolejność: OxiLog, Log, Synchronizacja, Operator, Contest, Dyplomy, Okno, Pomoc. Menu Contest MUST nazywać się „Contest” w obu językach interfejsu.

#### Scenario: Kolejność menu na Windows i Linuksie
- **GIVEN** program na Windows albo Linuksie z interfejsem po angielsku
- **WHEN** użytkownik patrzy na pasek menu okna głównego
- **THEN** menu występują w kolejności Log, Sync, Operator, Contest, Awards, Window, Settings, Help

#### Scenario: Kolejność menu na macOS
- **GIVEN** program na macOS z interfejsem po polsku
- **WHEN** użytkownik patrzy na menu systemowe
- **THEN** menu występują w kolejności OxiLog, Log, Synchronizacja, Operator, Contest, Dyplomy, Okno, Pomoc
