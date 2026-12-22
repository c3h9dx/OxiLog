# Spec Delta

## ADDED Requirements

### Requirement: Propagacja i satelita w QSO
QSO SHALL móc zawierać propagację (ADIF `PROP_MODE`, kod z wyliczenia ADIF) i nazwę satelity (ADIF `SAT_NAME`, tekst bez spacji na początku i końcu). Oba pola są domyślnie puste. Edycja QSO MUST pozwalać wybrać propagację z listy oraz wpisać, zmienić i wyczyścić nazwę satelity.

#### Scenario: Oznaczenie łączności satelitarnej
- **GIVEN** zapisane QSO na 2M z lokatorem JO90, bez propagacji
- **WHEN** użytkownik ustawia w Edycji QSO propagację SAT i satelitę „RS-44 ” i zapisuje QSO
- **THEN** QSO ma propagację SAT i satelitę RS-44, a w VUCC liczy się w Satellite zamiast na 144 MHz

#### Scenario: Wyczyszczenie propagacji
- **GIVEN** zapisane QSO z propagacją ES
- **WHEN** użytkownik wybiera w Edycji QSO pustą propagację i zapisuje QSO
- **THEN** QSO nie ma propagacji, a eksport ADIF nie zawiera `PROP_MODE`

#### Scenario: Niepoprawna propagacja z importu
- **GIVEN** QSO z zachowanym polem dodatkowym `PROP_MODE` XYZ
- **WHEN** użytkownik ustawia w Edycji QSO propagację SAT i zapisuje QSO
- **THEN** QSO ma propagację SAT i nie ma pola dodatkowego `PROP_MODE`
