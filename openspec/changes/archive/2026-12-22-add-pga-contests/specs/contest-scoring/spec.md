## MODIFIED Requirements

### Requirement: Punktacja i zaliczanie QSO
Program SHALL stosować reguły punktacji i mnożników aktywnej definicji do poprawnych QSO na wszystkich pasmach i emisjach dopuszczonych przez definicję. Zalicza pierwsze kwalifikujące się QSO zgodnie z regułą duplikatu. Duplikaty MUST NOT dodawać punktów ani mnożników. Dla CQ WW, ARRL DX, SP DX i IARU HF wynik MUST być iloczynem sumy punktów QSO i sumy zdobytych mnożników. Gdy definicja nie ma mnożników, wynik MUST być sumą punktów QSO.

#### Scenario: Duplikat
- **GIVEN** w ARRL DX zaliczono już QSO z tą samą stacją na tym samym paśmie
- **WHEN** zostaje zapisane kolejne kwalifikujące się QSO z tą stacją na tym paśmie
- **THEN** licznik duplikatów rośnie, a punkty, lista mnożników i wynik pozostają takie same

#### Scenario: QSO za zero punktów z mnożnikiem
- **GIVEN** w CQ WW operator nawiązuje pierwszą kwalifikującą się łączność na paśmie ze stacją z własnego kraju i zdobywa nowy mnożnik
- **WHEN** QSO zostaje zapisane
- **THEN** punkty QSO się nie zwiększają, a zdobyty mnożnik zostaje zaliczony

#### Scenario: Zawody bez mnożników
- **GIVEN** definicja z 1 punktem za QSO i pustą listą mnożników
- **WHEN** w profilu są 3 zaliczone QSO
- **THEN** okno „Contest” pokazuje 3 punkty i wynik 3

#### Scenario: Mnożniki jeszcze niezdobyte
- **GIVEN** definicja z mnożnikami i 3 punkty za QSO bez żadnego mnożnika
- **WHEN** operator otwiera okno „Contest”
- **THEN** wynik wynosi 0
