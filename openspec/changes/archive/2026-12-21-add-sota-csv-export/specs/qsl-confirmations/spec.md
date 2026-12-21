## MODIFIED Requirements

### Requirement: Zmiana QSO po wysłaniu do Club Log
Gdy użytkownik zmieni w Edycji QSO którekolwiek pole łączności QSO ze stanem Club Log „wysłane”, program SHALL zapisać stan Club Log „zmienione po wysłaniu”. Zmiana pól łączności MUST NOT zmieniać stanów LoTW i eQSL ani stanu Club Log innego niż „wysłane”. Komentarz QSO nie jest polem łączności i nie trafia do Club Log, więc jego zmiana MUST NOT zmieniać stanu Club Log.

#### Scenario: Poprawka raportu po wysłaniu
- **GIVEN** QSO ze stanem Club Log „wysłane” i stanem LoTW „wysłane”
- **WHEN** użytkownik zmienia w Edycji QSO raport RST odebrany i zapisuje QSO
- **THEN** QSO ma stan Club Log „zmienione po wysłaniu” i stan LoTW „wysłane”

#### Scenario: Zmiana tylko potwierdzenia
- **GIVEN** QSO ze stanem Club Log „wysłane”
- **WHEN** użytkownik zaznacza w Edycji QSO otrzymaną kartę QSL i zapisuje QSO
- **THEN** stan Club Log pozostaje „wysłane”

#### Scenario: Zmiana komentarza po wysłaniu
- **GIVEN** QSO ze stanem Club Log „wysłane”
- **WHEN** użytkownik zmienia w Edycji QSO komentarz i zapisuje QSO
- **THEN** stan Club Log pozostaje „wysłane”
