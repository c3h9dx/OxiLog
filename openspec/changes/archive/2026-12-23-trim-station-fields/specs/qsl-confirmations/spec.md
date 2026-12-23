# Spec Delta

## MODIFIED Requirements

### Requirement: Pola bez wpływu na stan Club Log
Moc, propagacja, nazwa satelity, pasmo i częstotliwość odbioru oraz lokatory graniczne nie trafiają do Club Log i nie są polami łączności w rozumieniu stanu wysłania. Ich zmiana w Edycji QSO MUST NOT zmieniać stanu Club Log.

#### Scenario: Zmiana propagacji po wysłaniu
- **GIVEN** QSO ze stanem Club Log „wysłane”
- **WHEN** użytkownik zmienia w Edycji QSO propagację na SAT i zapisuje QSO
- **THEN** stan Club Log pozostaje „wysłane”

#### Scenario: Zmiana mocy po wysłaniu
- **GIVEN** QSO ze stanem Club Log „wysłane”
- **WHEN** użytkownik zmienia w Edycji QSO moc i zapisuje QSO
- **THEN** stan Club Log pozostaje „wysłane”
