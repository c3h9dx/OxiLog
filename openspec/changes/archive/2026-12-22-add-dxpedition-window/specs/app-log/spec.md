# Spec Delta

## MODIFIED Requirements

### Requirement: Próby pobrania danych w Dzienniku
OxiLog SHALL dodawać wpis INFO z nazwą zbioru przed każdą próbą pobrania CTY, Big CTY, pogody kosmicznej i ekspedycji z ADXO, także przed ponowieniem po błędzie. Nieudana próba MUST dodać wpis WARN z przyczyną i czasem następnej próby. Przy wyłączonym pobieraniu danych z internetu wpisy o próbach MUST NOT powstawać. Wpisy MUST NOT zawierać danych użytkownika.

#### Scenario: Brak sieci
- **GIVEN** brak połączenia z internetem
- **WHEN** program próbuje pobrać CTY
- **THEN** Dziennik ma wpis INFO o próbie i wpis WARN z przyczyną błędu i czasem ponowienia, a kopia CTY pozostaje bez zmian

#### Scenario: Pobieranie wyłączone
- **GIVEN** wyłączone pobieranie danych z internetu
- **WHEN** program działa
- **THEN** Dziennik nie ma wpisów o próbach pobrania

#### Scenario: Nieudane pobranie ekspedycji
- **GIVEN** włączone pobieranie danych z internetu i niedostępny serwer ADXO
- **WHEN** program próbuje pobrać listę ekspedycji
- **THEN** Dziennik ma wpis INFO `Downloading: DXpeditions (ADXO)` i wpis WARN z przyczyną błędu i czasem ponowienia

### Requirement: Aktualizacja danych w Dzienniku
Udane pobranie SHALL dodać wpis INFO o aktualizacji. Dla CTY i Big CTY wpis MUST podać liczbę krajów i zapis kopii lokalnej, a dla Big CTY także identyfikator wydania. Dla pogody kosmicznej wpis MUST podać nowe wartości indeksów K i A oraz SFI z czasami, których dotyczą. Dla ekspedycji z ADXO wpis MUST podać liczbę odczytanych wpisów. Nieudany zapis kopii lokalnej MUST dodać wpis WARN.

#### Scenario: Aktualizacja Big CTY
- **GIVEN** włączone pobieranie danych z internetu i kopia Big CTY starsza niż 7 dni
- **WHEN** program pobiera nowe wydanie Big CTY
- **THEN** Dziennik i konsola pokazują wpis INFO o próbie pobrania Big CTY, a potem wpis INFO z identyfikatorem wydania, liczbą krajów i zapisem kopii

#### Scenario: Nowe wartości pogody kosmicznej
- **WHEN** program pobiera indeksy K i A oraz SFI
- **THEN** Dziennik ma wpis INFO o próbie i wpis INFO z nowymi wartościami, np. `K 1 (2026-12-18T18:00:00Z), A 6 (2026-12-20), SFI 86 (2026-12-17T22:00:00Z)`

#### Scenario: Aktualizacja ekspedycji
- **GIVEN** włączone pobieranie danych z internetu i kopia listy ekspedycji starsza niż 24 godziny
- **WHEN** program pobiera kanał ADXO z 62 czytelnymi wpisami
- **THEN** Dziennik ma wpis INFO `Updated DXpeditions (ADXO): 62 entries; copy saved`
