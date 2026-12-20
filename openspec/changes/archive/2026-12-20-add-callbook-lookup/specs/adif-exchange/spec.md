# Spec Delta

## ADDED Requirements

### Requirement: Imię i QTH w ADIF
Import SHALL przyjmować `NAME` i `QTH` jako pola QSO, a eksport MUST zapisywać je z wartości QSO, gdy nie są puste. Pola te MUST NOT być wymieniane w raporcie importu jako pola dodatkowe.

#### Scenario: Import imienia
- **WHEN** użytkownik importuje rekord z `NAME` Hans i `QTH` Berlin
- **THEN** QSO ma imię „Hans” i QTH „Berlin”, a raport importu nie wymienia `NAME` ani `QTH` jako pól dodatkowych

#### Scenario: Eksport imienia
- **GIVEN** QSO z imieniem „Hans” i bez QTH
- **WHEN** użytkownik eksportuje log
- **THEN** rekord ma `NAME` Hans i nie ma pola `QTH`

## MODIFIED Requirements

### Requirement: Raport importu
Po imporcie program SHALL pokazać raport: liczbę zaimportowanych QSO, duplikatów, rekordów odrzuconych (z numerami i powodami) oraz nazwy pól zachowanych jako dodatkowe z liczbą wystąpień. Import MUST być wykonany w całości albo wcale: błąd zapisu w trakcie MUST zostawić log bez QSO z tego importu.

#### Scenario: Pola dodatkowe w raporcie
- **GIVEN** plik, którego rekordy mają pola `COMMENT` i `QSL_VIA`
- **WHEN** użytkownik importuje plik
- **THEN** raport wymienia `COMMENT` i `QSL_VIA` jako pola zachowane w QSO
