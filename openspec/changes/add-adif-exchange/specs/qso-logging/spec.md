# Spec Delta

## ADDED Requirements

### Requirement: Dodatkowe pola ADIF w QSO
QSO SHALL móc zawierać dodatkowe pola ADIF, których program nie obsługuje albo których wartości nie dało się przyjąć przy imporcie, z nazwami i wartościami takimi jak w pliku. Pola dodatkowe MUST NOT być edytowalne w programie, a Edycja QSO MUST je zachowywać bez zmian.

#### Scenario: Edycja QSO z polami dodatkowymi
- **GIVEN** zaimportowane QSO z polem dodatkowym `NAME` Hans
- **WHEN** użytkownik zmienia w Edycji QSO raport odebrany i zapisuje QSO
- **THEN** QSO nadal ma pole dodatkowe `NAME` Hans

#### Scenario: Niepoprawny lokator z pliku
- **GIVEN** plik z rekordem, którego `GRIDSQUARE` ma wartość JO9
- **WHEN** użytkownik importuje plik
- **THEN** QSO nie ma lokatora korespondenta, a wartość JO9 jest zachowana jako pole dodatkowe `GRIDSQUARE`
