## MODIFIED Requirements

### Requirement: Raport importu
Po imporcie program SHALL pokazać raport: liczbę zaimportowanych QSO, duplikatów, rekordów odrzuconych (z numerami i powodami) oraz nazwy pól zachowanych jako dodatkowe z liczbą wystąpień. Import MUST być wykonany w całości albo wcale: błąd zapisu w trakcie MUST zostawić log bez QSO z tego importu.

#### Scenario: Pola dodatkowe w raporcie
- **GIVEN** plik, którego rekordy mają pola `NOTES` i `QSL_VIA`
- **WHEN** użytkownik importuje plik
- **THEN** raport wymienia `NOTES` i `QSL_VIA` jako pola zachowane w QSO

## ADDED Requirements

### Requirement: Komentarz w ADIF
Import SHALL przyjmować `COMMENT` jako komentarz QSO, a eksport MUST zapisywać `COMMENT` z komentarza QSO, gdy nie jest pusty. `COMMENT` MUST NOT być wymieniany w raporcie importu jako pole dodatkowe ani zapisywany w polach dodatkowych QSO.

#### Scenario: Import komentarza
- **WHEN** użytkownik importuje rekord z `COMMENT` „PSE QSL direct”
- **THEN** QSO ma komentarz „PSE QSL direct”, a raport importu nie wymienia `COMMENT` jako pola dodatkowego

#### Scenario: Eksport komentarza
- **GIVEN** QSO z komentarzem „tnx” wpisanym w Edycji QSO
- **WHEN** użytkownik eksportuje log
- **THEN** rekord ma jedno pole `COMMENT` z wartością tnx
