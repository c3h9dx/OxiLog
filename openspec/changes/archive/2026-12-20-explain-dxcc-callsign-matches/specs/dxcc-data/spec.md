# Spec Delta

## MODIFIED Requirements

### Requirement: Znaki z prefiksem i przyrostkiem
Dla znaku z ukośnikiem program SHALL ustalać kraj według części, która jest prefiksem kraju (na przykład `DL/SP9ABC` → Niemcy, `SP9ABC/DL` → Niemcy). Przyrostki `/P`, `/M`, `/A`, `/QRP` i pojedyncza cyfra MUST NOT zmieniać kraju. Dla przyrostka `/MM` (morski) i `/AM` (lotniczy) program MUST NOT przypisywać kraju DXCC, również gdy Country Files zawiera dokładny wpis dla pełnego znaku.

#### Scenario: Praca z zagranicy
- **WHEN** program ustala kraj dla znaku DL/SP9ABC
- **THEN** wynikiem są Niemcy

#### Scenario: Praca terenowa
- **WHEN** program ustala kraj dla znaku SP9ABC/P
- **THEN** wynikiem jest Polska

#### Scenario: Stacja morska
- **WHEN** program ustala kraj dla znaku SP9ABC/MM
- **THEN** program nie przypisuje kraju DXCC

#### Scenario: Dokładny wpis stacji morskiej
- **GIVEN** Country Files zawiera dokładny wpis `=RA0LQ/MM` z podmiotem azjatyckiej Rosji
- **WHEN** program ustala DXCC dla RA0LQ/MM
- **THEN** program nie przypisuje kraju DXCC

### Requirement: DXCC zapisywane w QSO
Przy zapisie QSO program SHALL zapisywać w nim kraj DXCC, kontynent i strefy CQ i ITU korespondenta, ustalone ze znaku według listy krajów obowiązującej w chwili zapisu. Dla tego samego znaku i tej samej wersji listy zapisywane dane MUST odpowiadać podglądowi w oknie DXCC. Późniejsze zmiany listy krajów MUST NOT zmieniać zapisanych QSO.

#### Scenario: Zapis QSO
- **GIVEN** dostępna lista krajów
- **WHEN** użytkownik zapisuje QSO z DL1ABC
- **THEN** QSO ma kraj DXCC 230 (Niemcy), kontynent EU, strefę CQ 14 i strefę ITU 28

#### Scenario: Dokładne wpisy KL7 z Country Files
- **GIVEN** lista zawiera prefiks KL przypisany Alasce (DXCC 6) oraz pod USA (DXCC 291) wpisy `=KL7S(3)[6]` i `=KL7AR(4)[7]`
- **WHEN** operator kolejno zapisuje QSO z KL7S i KL7AR z New QSO
- **THEN** oba rekordy mają DXCC 291 i kontynent NA, a ich pary CQ/ITU to odpowiednio 3/6 i 4/7
- **AND** zapisane wartości każdego QSO zgadzają się z podglądem pełnego znaku
