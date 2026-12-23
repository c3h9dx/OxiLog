# Spec Delta

## ADDED Requirements

### Requirement: Duplikat na Band Mapie
W trybie Contest podpis duplikatu według reguły aktywnych zawodów SHALL być szary i mieć „✓” za znakiem stacji. Oznaczenie MUST dotyczyć tych samych stacji, które pomija skok po stacjach, i MUST zmieniać się po zapisie, edycji i usunięciu QSO bez nowego spotu. „✓” MUST być widoczne także przy spocie zaznaczonym i starszym niż 15 minut. W trybie Standard Band Mapa MUST NOT używać tego oznaczenia.

#### Scenario: Ta sama stacja na innym paśmie
- **GIVEN** zawody CQ WW i QSO z DL2XYZ tylko na 20M w profilu
- **WHEN** cluster przysyła spot DL2XYZ na 7 025 kHz
- **THEN** podpis DL2XYZ na 40M nie jest szary i nie ma „✓”

#### Scenario: Stacja bez punktów spoza logu
- **GIVEN** zawody SP DX Contest, stacja z Polski, bez QSO z SP5XYZ w profilu
- **WHEN** cluster przysyła spot SP5XYZ na 7 165 kHz
- **THEN** podpis SP5XYZ ma zwykły kolor i nie ma „✓”

#### Scenario: Oznaczenie po zapisie i usunięciu QSO
- **GIVEN** czerwony podpis DL2XYZ na Band Mapie
- **WHEN** operator zapisuje QSO z DL2XYZ, a potem je usuwa
- **THEN** po zapisie podpis jest szary z „✓”, a po usunięciu znowu czerwony, bez nowego spotu

#### Scenario: Stary i zaznaczony duplikat
- **GIVEN** spot DL2XYZ sprzed 20 minut, który jest duplikatem
- **WHEN** operator patrzy na skalę, a potem wybiera ten spot
- **THEN** podpis jest najpierw blady, a potem w kolorze zaznaczenia, i cały czas ma „✓”

#### Scenario: Tryb Standard
- **GIVEN** tryb Standard i QSO z DL2XYZ na 20M w logu
- **WHEN** cluster przysyła spot DL2XYZ na 14 030 kHz
- **THEN** podpis ma kolor według nowości DXCC i nie ma „✓”

## MODIFIED Requirements

### Requirement: Kolory Band Mapy w trybie Contest
W trybie Contest podpis stacji, która da punkty, SHALL być czerwony, a podpis stacji dającej nowy mnożnik SHALL mieć zieloną ramkę. Duplikat SHALL mieć oznaczenie z wymagania „Duplikat na Band Mapie” i MUST NOT mieć ramki. Oznaczenia MUST być te same co w oknie Cluster, a pomarańczowy MUST NOT być używany. Ramka MUST być widoczna także przy zaznaczonym spocie i przy spocie starszym niż 15 minut, w jasnym i ciemnym wyglądzie. Podpis bez oznaczeń MUST mieć zwykły kolor.

#### Scenario: Nowy mnożnik z punktami
- **GIVEN** zawody CQ WW, stacja z Polski, bez QSO z Japonią na 20M w profilu
- **WHEN** cluster przysyła spot JA1ABC na 14 025 kHz
- **THEN** podpis JA1ABC jest czerwony i ma zieloną ramkę

#### Scenario: Stacja z punktami bez mnożnika
- **GIVEN** zawody CQ WW, stacja z Polski, w profilu Niemcy i strefa 14 na 20M, bez QSO z DL2XYZ
- **WHEN** cluster przysyła spot DL2XYZ na 14 025 kHz
- **THEN** podpis DL2XYZ jest czerwony i nie ma ramki

#### Scenario: Mnożnik bez punktów
- **GIVEN** zawody CQ WW, stacja z Polski, bez QSO z Polską na 20M w profilu
- **WHEN** cluster przysyła spot SP5XYZ na 14 025 kHz
- **THEN** podpis SP5XYZ ma zwykły kolor i zieloną ramkę

#### Scenario: Duplikat
- **GIVEN** zawody CQ WW i QSO z DL2XYZ na 20M w profilu
- **WHEN** cluster przysyła spot DL2XYZ na 14 030 kHz
- **THEN** podpis ma postać „DL2XYZ ✓”, jest szary i nie ma ramki

#### Scenario: Stary i zaznaczony mnożnik
- **GIVEN** spot JA1ABC sprzed 20 minut, który da nowy mnożnik
- **WHEN** operator patrzy na skalę, a potem wybiera ten spot
- **THEN** podpis jest najpierw blady, a potem w kolorze zaznaczenia, i cały czas ma zieloną ramkę
