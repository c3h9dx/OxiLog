# Spec Delta

## ADDED Requirements

### Requirement: Korespondent z DXCC 0 w zawodach
QSO z DXCC 0 SHALL być w zawodach traktowane tak jak QSO bez ustalonego kraju: MUST NOT dawać mnożnika kraju DXCC, spełniać warunku „z podanych krajów” ani „spoza podanych krajów”, ani liczyć się jako ten sam kraj co inne QSO. Mnożniki niezależne od kraju, np. strefa CQ, MUST liczyć się jak zwykle.

#### Scenario: Mnożniki
- **GIVEN** definicja z mnożnikami kraju DXCC i strefy CQ
- **WHEN** w profilu zawodów jest jedno QSO z SP9ABC/MM z DXCC 0 i strefą CQ 14
- **THEN** zaliczony jest tylko mnożnik strefy 14

#### Scenario: Warunek spoza kraju
- **GIVEN** definicja, w której mnożnik kraju dotyczy tylko korespondentów spoza Polski
- **WHEN** w profilu zawodów jest QSO z DXCC 0
- **THEN** QSO nie daje tego mnożnika
