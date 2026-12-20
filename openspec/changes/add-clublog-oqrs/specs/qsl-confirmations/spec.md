# Spec Delta

## MODIFIED Requirements

### Requirement: Potwierdzenia w QSO
QSO SHALL przechowywać trzy niezależne potwierdzenia otrzymane od korespondenta: LoTW, eQSL i kartę QSL, każde jako „otrzymane” albo „nieotrzymane”, z datą otrzymania. Karta QSL MAY mieć też stan „zamówiona”, bez daty. Nowe QSO MUST mieć wszystkie potwierdzenia nieotrzymane. Tylko potwierdzenie otrzymane MUST liczyć się jako potwierdzenie QSO.

#### Scenario: Nowe QSO
- **WHEN** użytkownik zapisuje nowe QSO
- **THEN** QSO nie ma żadnego otrzymanego potwierdzenia

#### Scenario: Zamówiona karta nie potwierdza
- **GIVEN** jedyne QSO z krajem DXCC, z kartą QSL w stanie „zamówiona”
- **WHEN** użytkownik otwiera okno DXCC
- **THEN** kraj jest zrobiony, ale niepotwierdzony

### Requirement: Edycja potwierdzeń
W Edycji QSO użytkownik SHALL móc oznaczyć każde potwierdzenie jako otrzymane albo nieotrzymane i ustawić datę otrzymania, a kartę QSL także jako zamówioną. Oznaczenie jako otrzymane bez podanej daty MUST zapisać bieżącą datę UTC.

#### Scenario: Otrzymana karta QSL
- **GIVEN** QSO bez potwierdzeń
- **WHEN** użytkownik zaznacza w Edycji QSO otrzymaną kartę QSL i zapisuje QSO
- **THEN** QSO ma potwierdzenie kartą z dzisiejszą datą

#### Scenario: Zamówiona karta otrzymana
- **GIVEN** QSO z kartą QSL w stanie „zamówiona”
- **WHEN** użytkownik ustawia w Edycji QSO kartę jako otrzymaną bez daty i zapisuje QSO
- **THEN** QSO ma potwierdzenie kartą z dzisiejszą datą

## ADDED Requirements

### Requirement: Zamówiona karta w ADIF
Import ADIF SHALL zapisywać `QSL_RCVD` R jako kartę w stanie „zamówiona”, a nie jako pole dodatkowe. Eksport ADIF SHALL zapisywać kartę zamówioną jako `QSL_RCVD` R bez `QSLRDATE`.

#### Scenario: Import i eksport zamówionej karty
- **WHEN** użytkownik importuje rekord z `QSL_RCVD` R, a potem eksportuje log
- **THEN** QSO ma kartę w stanie „zamówiona”, raport importu nie wymienia `QSL_RCVD` jako pola dodatkowego, a rekord eksportu ma `QSL_RCVD` R
