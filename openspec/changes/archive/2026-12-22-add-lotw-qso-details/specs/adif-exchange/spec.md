## ADDED Requirements

### Requirement: Hrabstwo korespondenta w ADIF
Import SHALL przyjmować `CNTY` jako hrabstwo korespondenta w QSO, a eksport MUST zapisywać `CNTY` z wartości QSO, gdy nie jest pusta. Pole `CNTY` MUST NOT być wymieniane w raporcie importu jako pole dodatkowe.

#### Scenario: Import hrabstwa
- **WHEN** użytkownik importuje rekord z `CNTY` CT,HARTFORD
- **THEN** QSO ma hrabstwo CT,HARTFORD, a raport importu nie wymienia `CNTY` jako pola dodatkowego

#### Scenario: Eksport hrabstwa
- **GIVEN** QSO z hrabstwem CT,HARTFORD i drugie QSO bez hrabstwa
- **WHEN** użytkownik eksportuje log
- **THEN** pierwszy rekord ma `CNTY` CT,HARTFORD, a drugi nie ma pola `CNTY`
