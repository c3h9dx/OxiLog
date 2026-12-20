# Spec Delta

## ADDED Requirements

### Requirement: Stan wysłania QSO do serwisów
QSO SHALL przechowywać osobny stan wysłania do LoTW, eQSL i Club Log: „do wysłania”, „wysłane” z datą wysłania albo „nie wysyłać”. Stan Club Log MAY być także „zmienione po wysłaniu”. Nowe QSO, także zapisane z WSJT-X, MUST mieć wszystkie stany „do wysłania”.

#### Scenario: Nowe QSO
- **WHEN** użytkownik zapisuje nowe QSO w New QSO
- **THEN** QSO ma stan „do wysłania” dla LoTW, eQSL i Club Log

### Requirement: Edycja stanu wysłania
W Edycji QSO użytkownik SHALL móc ustawić stan wysłania do każdego serwisu i datę wysłania. Ustawienie „wysłane” bez podanej daty MUST zapisać bieżącą datę UTC. Edycja QSO MUST NOT zmieniać stanu wysłania, którego użytkownik nie zmienił.

#### Scenario: Wyłączenie QSO z wysyłki
- **GIVEN** QSO ze stanem LoTW „do wysłania”
- **WHEN** użytkownik ustawia w Edycji QSO stan LoTW „nie wysyłać” i zapisuje QSO
- **THEN** QSO ma stan LoTW „nie wysyłać”, a stany eQSL i Club Log bez zmian

#### Scenario: Ręczne oznaczenie wysłania
- **GIVEN** QSO ze stanem eQSL „do wysłania”
- **WHEN** użytkownik ustawia w Edycji QSO stan eQSL „wysłane” bez daty i zapisuje QSO
- **THEN** QSO ma stan eQSL „wysłane” z dzisiejszą datą UTC

### Requirement: Zmiana QSO po wysłaniu do Club Log
Gdy użytkownik zmieni w Edycji QSO którekolwiek pole łączności QSO ze stanem Club Log „wysłane”, program SHALL zapisać stan Club Log „zmienione po wysłaniu”. Zmiana pól łączności MUST NOT zmieniać stanów LoTW i eQSL ani stanu Club Log innego niż „wysłane”.

#### Scenario: Poprawka raportu po wysłaniu
- **GIVEN** QSO ze stanem Club Log „wysłane” i stanem LoTW „wysłane”
- **WHEN** użytkownik zmienia w Edycji QSO raport RST odebrany i zapisuje QSO
- **THEN** QSO ma stan Club Log „zmienione po wysłaniu” i stan LoTW „wysłane”

#### Scenario: Zmiana tylko potwierdzenia
- **GIVEN** QSO ze stanem Club Log „wysłane”
- **WHEN** użytkownik zaznacza w Edycji QSO otrzymaną kartę QSL i zapisuje QSO
- **THEN** stan Club Log pozostaje „wysłane”

### Requirement: Wpis o zmianie QSO po wysłaniu
Gdy program zmieni stan Club Log na „zmienione po wysłaniu”, OxiLog SHALL dodać wpis INFO ze znakiem korespondenta i czasem QSO.

#### Scenario: Wpis po poprawce
- **GIVEN** QSO z DL1ABC o 12:34 UTC ze stanem Club Log „wysłane”
- **WHEN** użytkownik zmienia w Edycji QSO pasmo i zapisuje QSO
- **THEN** Dziennik ma wpis INFO, że QSO z DL1ABC z 12:34 UTC zostało zmienione po wysłaniu do Club Log
