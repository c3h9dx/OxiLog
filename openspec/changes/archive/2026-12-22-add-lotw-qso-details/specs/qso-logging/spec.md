## ADDED Requirements

### Requirement: Hrabstwo korespondenta
QSO SHALL mieć pole hrabstwa korespondenta (ADIF `CNTY`), domyślnie puste. Edycja QSO MUST pozwalać je wpisać, zmienić i wyczyścić; wartość zapisuje się bez spacji na początku i końcu, a pusta oznacza brak hrabstwa.

#### Scenario: Wpisanie hrabstwa
- **GIVEN** zapisane QSO z W1AW bez hrabstwa
- **WHEN** użytkownik wpisuje w Edycji QSO hrabstwo „CT,Hartford ” i zapisuje QSO
- **THEN** QSO ma hrabstwo CT,Hartford

#### Scenario: Wyczyszczenie hrabstwa
- **GIVEN** zapisane QSO z hrabstwem CT,HARTFORD
- **WHEN** użytkownik czyści w Edycji QSO hrabstwo i zapisuje QSO
- **THEN** QSO nie ma hrabstwa
