# Spec Delta

## ADDED Requirements

### Requirement: Czytelność znaku duplikatu
Szary kolor znaku duplikatu w oknie Cluster MUST być czytelny na zwykłym, naprzemiennym i zaznaczonym wierszu oraz MUST różnić się od zwykłego koloru tekstu, w jasnym i ciemnym wyglądzie.

#### Scenario: Zaznaczony duplikat
- **GIVEN** duplikat w tabeli w ciemnym wyglądzie
- **WHEN** operator zaznacza jego wiersz
- **THEN** szary znak stacji nadal jest czytelny, a zaznaczenie widoczne

## MODIFIED Requirements

### Requirement: Oznaczenia spotów w trybie Contest
W trybie Contest okno Cluster SHALL zamiast oznaczeń nowości DXCC wyróżniać komórkę znaku, gdy stacja da punkty w aktywnym profilu zawodów, a cały wiersz, gdy łączność da nowy mnożnik. Oba oznaczenia MUST być niezależne: mnożnik wart 0 punktów wyróżnia tylko wiersz. Znak duplikatu według reguły aktywnych zawodów SHALL być szary, a jego wiersz MUST NOT być wyróżniony. Band Map SHALL używać tych samych oznaczeń: koloru podpisu dla punktów i duplikatu oraz ramki dla mnożnika.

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
- **THEN** znak DL2XYZ jest szary, pozostałe komórki mają zwykły kolor, a wiersz zwykłe tło

#### Scenario: Mnożnik bez punktów
- **GIVEN** zawody CQ WW, stacja z Polski, bez QSO z Polską na 20M w profilu
- **WHEN** cluster przysyła spot SP5XYZ na 14 025 kHz
- **THEN** wiersz jest wyróżniony, a znak ma zwykły kolor tekstu
