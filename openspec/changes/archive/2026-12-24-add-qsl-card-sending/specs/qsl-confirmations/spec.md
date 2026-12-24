# Zmiany specyfikacji

## ADDED Requirements

### Requirement: Stan własnej karty QSL
QSO SHALL przechowywać stan karty QSL wysyłanej do korespondenta: „niewysłana”, „poproszono o kartę”, „w kolejce do druku”, „wysłana” albo „nie wysyłać”. Data wysłania MUST być zapisana tylko przy „wysłana”. Nowe QSO, także zapisane z WSJT-X, MUST mieć stan „niewysłana”. Stan własnej karty MUST NOT wpływać na potwierdzenia QSO ani na stany wysłania do serwisów.

#### Scenario: Nowe QSO
- **WHEN** użytkownik zapisuje nowe QSO
- **THEN** QSO ma własną kartę „niewysłana”, bez daty, drogi i managera

#### Scenario: Wysłana karta nie potwierdza
- **GIVEN** jedyne QSO z krajem DXCC, bez otrzymanych potwierdzeń
- **WHEN** użytkownik ustawia własną kartę jako „wysłana”
- **THEN** kraj jest nadal niepotwierdzony

### Requirement: Droga wysłania i manager QSL
QSO SHALL przechowywać drogę wysłania własnej karty (biuro, direct albo elektronicznie) i managera QSL korespondenta jako tekst. Obie dane MAY być puste i MUST być niezależne od stanu karty.

#### Scenario: Droga przed wysłaniem
- **GIVEN** QSO z kartą „niewysłana”
- **WHEN** użytkownik ustawia drogę „biuro” i managera SP9ZZ, a potem zapisuje QSO
- **THEN** QSO ma drogę „biuro” i managera SP9ZZ, a karta jest nadal „niewysłana”

### Requirement: Edycja własnej karty QSL
W Edycji QSO użytkownik SHALL móc ustawić stan, datę wysłania, drogę i managera. Ustawienie „wysłana” bez daty MUST zapisać bieżącą datę UTC, a zmiana na inny stan MUST usunąć datę. Niepoprawna data MUST uniemożliwić zapis ze wskazaniem pola. Zapis innych pól MUST NOT zmieniać danych karty, których użytkownik nie zmienił.

#### Scenario: Karta do druku
- **GIVEN** QSO z kartą „niewysłana”
- **WHEN** użytkownik ustawia stan „w kolejce do druku” i zapisuje QSO
- **THEN** QSO ma stan „w kolejce do druku” bez daty

#### Scenario: Karta wysłana bez daty
- **GIVEN** QSO z kartą „w kolejce do druku”
- **WHEN** użytkownik ustawia stan „wysłana” bez daty i zapisuje QSO
- **THEN** QSO ma stan „wysłana” z dzisiejszą datą UTC

#### Scenario: Cofnięcie wysłania
- **GIVEN** QSO z kartą „wysłana” z datą 2026-12-01
- **WHEN** użytkownik ustawia stan „w kolejce do druku” i zapisuje QSO
- **THEN** QSO ma stan „w kolejce do druku” bez daty

#### Scenario: Edycja innego pola
- **GIVEN** zaimportowane QSO z kartą „wysłana” bez daty
- **WHEN** użytkownik zmienia raport odebrany i zapisuje QSO
- **THEN** karta jest nadal „wysłana” bez daty

### Requirement: Własna karta bez wpływu na stan Club Log
Dane własnej karty nie trafiają do Club Log i nie są polami łączności w rozumieniu stanu wysłania. Ich zmiana w Edycji QSO MUST NOT zmieniać stanu Club Log.

#### Scenario: Karta wysłana po wysyłce do Club Log
- **GIVEN** QSO ze stanem Club Log „wysłane”
- **WHEN** użytkownik ustawia własną kartę jako „wysłana” i zapisuje QSO
- **THEN** stan Club Log pozostaje „wysłane”
