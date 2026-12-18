# Spec Delta

## ADDED Requirements

### Requirement: Oznaczenia spotów w trybie Contest
W trybie Contest okno Cluster SHALL zamiast oznaczeń nowości DXCC wyróżniać komórkę znaku, gdy z tą stacją nie ma QSO w aktywnym profilu zawodów według reguły duplikatu z definicji (dla pasma i emisji spotu), a cały wiersz, gdy łączność da nowy mnożnik. Band Map SHALL używać tych samych oznaczeń w kolorze podpisu.

#### Scenario: Nowa stacja bez mnożnika
- **GIVEN** zawody CQ WW, w profilu QSO z Niemcami i strefą 14 na 20M, bez QSO z DL2XYZ
- **WHEN** cluster przysyła spot DL2XYZ na 14 025 kHz
- **THEN** komórka znaku jest wyróżniona, a wiersz nie

#### Scenario: Nowy mnożnik
- **GIVEN** zawody CQ WW, bez QSO z Japonią na 20M w profilu
- **WHEN** cluster przysyła spot JA1ABC na 14 025 kHz
- **THEN** cały wiersz jest wyróżniony

#### Scenario: Duplikat
- **GIVEN** zawody CQ WW, w profilu QSO z DL2XYZ na 20M
- **WHEN** cluster przysyła spot DL2XYZ na 14 030 kHz
- **THEN** ani znak, ani wiersz nie są wyróżnione

### Requirement: Mnożnik spotu
Mnożnik spotu w trybie Contest SHALL być oceniany ze znaku (kraj, kontynent, strefa z listy krajów DXCC) albo z wartości wymiany z wcześniejszego QSO z tą stacją w tych zawodach. Gdy wartości nie da się ustalić, wiersz MUST NOT być wyróżniony.

#### Scenario: Mnożnik z wcześniejszej wymiany
- **GIVEN** zawody ARRL DX dla stacji spoza USA i Kanady, QSO z W1AW na 40M z wymianą CT, bez QSO ze stanem CT na 20M
- **WHEN** cluster przysyła spot W1AW na 14 025 kHz
- **THEN** cały wiersz jest wyróżniony

#### Scenario: Nieznana wartość mnożnika
- **GIVEN** zawody ARRL DX dla stacji spoza USA i Kanady, bez QSO z K1XYZ
- **WHEN** cluster przysyła spot K1XYZ
- **THEN** komórka znaku jest wyróżniona, a wiersz nie, bo stan nie jest znany
