# Zmiany specyfikacji

## ADDED Requirements

### Requirement: Rekordy bez pasującego QSO jako problematyczne wpisy
Rekordy bez pasującego QSO SHALL być problematycznymi wpisami (`adif-exchange`), w kolejności z pliku, po imporcie z pliku i po pobraniu z serwisu. Rekordy już wcześniej potwierdzone i rekordy LoTW bez potwierdzenia MUST NOT być problematycznymi wpisami.

#### Scenario: Komentarz i rekord
- **GIVEN** plik eQSL z potwierdzeniem od OK1XYZ, którego nie ma w logu
- **WHEN** użytkownik importuje plik i otwiera problematyczne wpisy
- **THEN** okno ma rekord OK1XYZ ze wszystkimi polami z pliku i komentarz o braku pasującego QSO

#### Scenario: Pobranie z serwisu
- **GIVEN** skrzynka eQSL z potwierdzeniem od OK1XYZ, którego nie ma w logu
- **WHEN** użytkownik pobiera potwierdzenia z eQSL
- **THEN** podsumowanie ma przycisk „Pokaż problematyczne (1)”

#### Scenario: Rekord LoTW bez potwierdzenia
- **WHEN** plik LoTW ma rekord z `QSL_RCVD` N
- **THEN** raport liczy go jako pominięty, a problematyczne wpisy go nie zawierają

## MODIFIED Requirements

### Requirement: Raport z importu
Po imporcie program SHALL pokazać liczbę rekordów w pliku, liczbę potwierdzonych QSO, liczbę rekordów już wcześniej potwierdzonych i liczbę rekordów bez pasującego QSO, a przy imporcie LoTW także liczbę QSO ze zmienionymi danymi korespondenta. Import MUST NOT tworzyć nowych QSO ani zmieniać pól innych niż potwierdzenie danego rodzaju i dane korespondenta z potwierdzeń LoTW. Zmiana danych korespondenta MUST NOT zmieniać stanów wysłania do serwisów.

#### Scenario: Rekord bez pasującego QSO
- **GIVEN** plik eQSL z potwierdzeniem od OK1XYZ, którego nie ma w logu
- **WHEN** użytkownik importuje plik
- **THEN** raport podaje 1 rekord bez pasującego QSO, a log nie zmienia się

#### Scenario: Dane z LoTW w raporcie
- **GIVEN** dwa niepotwierdzone QSO bez lokatora, oba ze stanem Club Log „wysłane”
- **WHEN** użytkownik importuje plik LoTW z potwierdzeniami obu QSO, z których jedno ma `GRIDSQUARE` FK93
- **THEN** raport pokazuje 2 potwierdzone QSO i 1 QSO ze zmienionymi danymi korespondenta, a oba QSO mają nadal stan Club Log „wysłane”
