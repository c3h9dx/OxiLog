## ADDED Requirements

### Requirement: Pole COUNTRY w ADIF
Import pliku ADIF i zapis QSO z rekordu ADIF od WSJT-X SHALL pomijać pole `COUNTRY`, także powtórzone w rekordzie: MUST NOT zapisywać go w QSO ani w polach dodatkowych i MUST NOT wymieniać go w raporcie importu. `COUNTRY` MUST NOT wpływać na DXCC QSO. Eksport MUST NOT zapisywać pola `COUNTRY`; kraj korespondenta podaje pole `DXCC`, także dla numeru spoza listy krajów.

#### Scenario: Import i eksport rekordu z COUNTRY
- **GIVEN** plik z rekordem z `DXCC` 230 i `COUNTRY` GERMANY
- **WHEN** użytkownik importuje plik do pustego logu i eksportuje cały log
- **THEN** raport importu nie wymienia `COUNTRY`, a rekord w nowym pliku ma `DXCC` 230 i nie ma pola `COUNTRY`

#### Scenario: Rekord tylko z COUNTRY
- **WHEN** użytkownik importuje rekord z DL1ABC z `COUNTRY` GERMANY i bez pola `DXCC`
- **THEN** QSO nie ma numeru DXCC, a polecenie przeliczenia DXCC uzupełnia go ze znaku

#### Scenario: Kraj skreślony w eksporcie
- **GIVEN** QSO z DXCC 81, którego nie ma na liście krajów
- **WHEN** użytkownik eksportuje log
- **THEN** rekord ma `DXCC` 81 i nie ma pola `COUNTRY`

## MODIFIED Requirements

### Requirement: Wymiana bez utraty danych
Eksport logu, do którego zaimportowano plik ADIF, SHALL zawierać wszystkie pola tego pliku poza `COUNTRY`, z wartościami równymi pierwotnym, z wyjątkiem zapisu częstotliwości, pasma, emisji i czasu, które MUST mieć to samo znaczenie w zapisie kanonicznym ADIF. Czas `TIME_ON` MUST być zapisywany zawsze z sekundami (`HHMMSS`), także gdy w pliku miał postać `HHMM`.

#### Scenario: Import i eksport
- **GIVEN** plik z rekordem zawierającym `NAME` Hans i `COMMENT` tnx QSO
- **WHEN** użytkownik importuje plik do pustego logu i eksportuje cały log
- **THEN** rekord w nowym pliku ma `NAME` Hans i `COMMENT` tnx QSO

#### Scenario: Czas z sekundami w eksporcie
- **GIVEN** plik z rekordem z `TIME_ON` 1830
- **WHEN** użytkownik importuje plik i eksportuje log
- **THEN** rekord w nowym pliku ma `TIME_ON` 183000
