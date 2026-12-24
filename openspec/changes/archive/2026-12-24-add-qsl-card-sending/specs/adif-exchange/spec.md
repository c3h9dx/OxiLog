# Zmiany specyfikacji

## ADDED Requirements

### Requirement: Własna karta QSL w imporcie ADIF
Import SHALL odczytywać stan własnej karty z `QSL_SENT`: N albo brak pola to „niewysłana”, R „poproszono o kartę”, Q „w kolejce do druku”, Y „wysłana”, I „nie wysyłać”, bez rozróżniania wielkości liter. `QSLSDATE` MUST być datą wysłania tylko przy Y. `QSL_SENT_VIA` B, D i E to droga, a `QSL_VIA` to manager. Inna wartość lub data przy innym stanie MUST zostać polem dodatkowym.

#### Scenario: Import wysłanej karty
- **WHEN** użytkownik importuje rekord z `QSL_SENT` Y, `QSLSDATE` 20261201, `QSL_SENT_VIA` B i `QSL_VIA` SP9ZZ
- **THEN** QSO ma kartę „wysłana” z datą 2026-12-01, drogę „biuro” i managera SP9ZZ, a raport importu nie wymienia tych pól jako dodatkowych

#### Scenario: Wysłana bez daty
- **WHEN** użytkownik importuje rekord z `QSL_SENT` Y bez `QSLSDATE`
- **THEN** QSO ma kartę „wysłana” bez daty

#### Scenario: Niepoprawny stan karty
- **WHEN** użytkownik importuje rekord z `QSL_SENT` X i `QSL_SENT_VIA` M
- **THEN** QSO ma kartę „niewysłana” bez drogi, a oba pola są zachowane jako dodatkowe i wymienione w raporcie importu

#### Scenario: Data przy karcie w kolejce
- **WHEN** użytkownik importuje rekord z `QSL_SENT` Q i `QSLSDATE` 20261201
- **THEN** QSO ma kartę „w kolejce do druku” bez daty, a `QSLSDATE` jest zachowane jako pole dodatkowe

### Requirement: Własna karta QSL w eksporcie ADIF
Eksport SHALL zapisywać stan własnej karty w `QSL_SENT`, datę wysłania w `QSLSDATE`, drogę w `QSL_SENT_VIA` i managera w `QSL_VIA`, gdy nie są puste. Stan „niewysłana” MUST być zapisany przez brak pola `QSL_SENT`. Wartość z pliku zastąpiona w Edycji QSO MUST NOT wrócić w eksporcie.

#### Scenario: Eksport wysłanej karty
- **GIVEN** QSO z kartą „wysłana” z datą 2026-12-01 i drogą „direct”, bez managera
- **WHEN** użytkownik eksportuje log
- **THEN** rekord ma `QSL_SENT` Y, `QSLSDATE` 20261201 i `QSL_SENT_VIA` D i nie ma pola `QSL_VIA`

#### Scenario: Stan poprawiony po imporcie
- **GIVEN** zaimportowane QSO z `QSL_SENT` X w polach dodatkowych
- **WHEN** użytkownik ustawia kartę „wysłana”, zapisuje QSO, potem ustawia „niewysłana”, zapisuje i eksportuje log
- **THEN** rekord nie ma pól `QSL_SENT` i `QSLSDATE`

## MODIFIED Requirements

### Requirement: Raport importu
Po imporcie program SHALL pokazać raport: liczbę zaimportowanych QSO, duplikatów i rekordów odrzuconych oraz nazwy pól zachowanych jako dodatkowe z liczbą wystąpień. Pojedynczych duplikatów i rekordów odrzuconych raport MUST NOT wymieniać: są problematycznymi wpisami. Import MUST być wykonany w całości albo wcale: błąd zapisu w trakcie MUST zostawić log bez QSO z tego importu.

#### Scenario: Pola dodatkowe w raporcie
- **GIVEN** plik, którego rekordy mają pola `NOTES` i `MY_RIG`
- **WHEN** użytkownik importuje plik
- **THEN** raport wymienia `NOTES` i `MY_RIG` jako pola zachowane w QSO

#### Scenario: Liczby bez listy wpisów
- **WHEN** import odrzuca 2 rekordy i pomija 48 duplikatów
- **THEN** raport podaje 2 odrzucone i 48 duplikatów, bez znaków i numerów tych rekordów

### Requirement: Wymiana bez utraty danych
Eksport logu, do którego zaimportowano plik ADIF, SHALL zawierać wszystkie pola tego pliku poza `COUNTRY`, `APP_OXILOG_PROFILE_NAME` oraz `QSL_SENT` i `QSL_RCVD` o domyślnej wartości N, z wartościami równymi pierwotnym, z wyjątkiem zapisu częstotliwości, pasma, emisji i czasu, które MUST mieć to samo znaczenie w zapisie kanonicznym ADIF. Czas `TIME_ON` MUST być zapisywany zawsze z sekundami (`HHMMSS`), także gdy w pliku miał postać `HHMM`.

#### Scenario: Import i eksport
- **GIVEN** plik z rekordem zawierającym `NAME` Hans i `COMMENT` tnx QSO
- **WHEN** użytkownik importuje plik do pustego logu i eksportuje cały log
- **THEN** rekord w nowym pliku ma `NAME` Hans i `COMMENT` tnx QSO

#### Scenario: Czas z sekundami w eksporcie
- **GIVEN** plik z rekordem z `TIME_ON` 1830
- **WHEN** użytkownik importuje plik i eksportuje log
- **THEN** rekord w nowym pliku ma `TIME_ON` 183000

#### Scenario: Domyślne stany karty
- **GIVEN** plik z rekordem z `QSL_SENT` N i `QSL_RCVD` N
- **WHEN** użytkownik importuje plik i eksportuje log
- **THEN** rekord w nowym pliku nie ma pól `QSL_SENT` i `QSL_RCVD`, a raport importu nie wymienia ich jako dodatkowych
