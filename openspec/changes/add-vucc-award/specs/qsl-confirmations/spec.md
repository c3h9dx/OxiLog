# Spec Delta

## MODIFIED Requirements

### Requirement: Raport z importu
Po imporcie program SHALL pokazać liczbę rekordów w pliku, liczbę potwierdzonych QSO, liczbę rekordów już wcześniej potwierdzonych i listę rekordów bez pasującego QSO. Import MUST NOT tworzyć nowych QSO ani zmieniać pól innych niż potwierdzenie danego rodzaju. Lokatory pobrane z LoTW należą do potwierdzenia LoTW i MUST być zachowane osobno od lokatorów wpisanych w logu.

#### Scenario: Rekord bez pasującego QSO
- **GIVEN** plik eQSL z potwierdzeniem od OK1XYZ, którego nie ma w logu
- **WHEN** użytkownik importuje plik
- **THEN** raport pokazuje OK1XYZ na liście rekordów bez pasującego QSO, a log nie zmienia się

## ADDED Requirements

### Requirement: Lokatory z potwierdzenia LoTW
Import potwierdzeń LoTW SHALL zachować poprawne `GRIDSQUARE` lub `VUCC_GRIDS` z raportu dla dopasowanego QSO, także gdy QSO jest już oznaczone jako potwierdzone. Późniejszy import z poprawnymi danymi SHALL zastąpić wcześniejsze lokatory LoTW. Rekord bez lokatora lub z nieprawidłowym lokatorem MUST zachować wcześniej zapisane poprawne dane.

#### Scenario: Uzupełnienie wcześniejszego potwierdzenia
- **GIVEN** potwierdzone QSO w OxiLog z własnym zapisem lokatora korespondenta JO90 i bez lokatora z LoTW
- **WHEN** operator importuje raport LoTW z poprawnym `VUCC_GRIDS` JO90,JO91
- **THEN** oba pola są dostępne jako dane potwierdzenia LoTW i lokator wpisany w QSO nadal jest JO90
