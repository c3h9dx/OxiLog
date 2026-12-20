# Spec Delta

## ADDED Requirements

### Requirement: Imię i QTH korespondenta
QSO SHALL móc zawierać imię korespondenta (odpowiednik pola `NAME` w ADIF) i jego QTH (odpowiednik `QTH`) jako dowolny tekst. Pola są opcjonalne. Program MUST usuwać spacje z początku i końca wartości. Edycja QSO SHALL pozwalać zmienić oba pola.

#### Scenario: Poprawka imienia
- **GIVEN** zapisane QSO z imieniem „Jon”
- **WHEN** użytkownik zmienia w Edycji QSO imię na „John” i zapisuje QSO
- **THEN** QSO ma imię „John”, a Log pokazuje nową wartość
