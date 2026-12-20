# Spec Delta

## ADDED Requirements

### Requirement: Próby pobrania danych w Dzienniku
HLog SHALL dodawać wpis INFO z nazwą zbioru przed każdą próbą pobrania CTY, Big CTY i pogody kosmicznej, także przed ponowieniem po błędzie. Nieudana próba MUST dodać wpis WARN z przyczyną i czasem następnej próby. Przy wyłączonym pobieraniu danych z internetu wpisy o próbach MUST NOT powstawać. Wpisy MUST NOT zawierać danych użytkownika.

#### Scenario: Brak sieci
- **GIVEN** brak połączenia z internetem
- **WHEN** program próbuje pobrać CTY
- **THEN** Dziennik ma wpis INFO o próbie i wpis WARN z przyczyną błędu i czasem ponowienia, a kopia CTY pozostaje bez zmian

#### Scenario: Pobieranie wyłączone
- **GIVEN** wyłączone pobieranie danych z internetu
- **WHEN** program działa
- **THEN** Dziennik nie ma wpisów o próbach pobrania

### Requirement: Aktualizacja danych w Dzienniku
Udane pobranie SHALL dodać wpis INFO o aktualizacji. Dla CTY i Big CTY wpis MUST podać liczbę krajów i zapis kopii lokalnej, a dla Big CTY także identyfikator wydania. Dla pogody kosmicznej wpis MUST podać nowe wartości indeksu K i SFI. Nieudany zapis kopii lokalnej MUST dodać wpis WARN.

#### Scenario: Aktualizacja Big CTY
- **GIVEN** włączone pobieranie danych z internetu i kopia Big CTY starsza niż 7 dni
- **WHEN** program pobiera nowe wydanie Big CTY
- **THEN** Dziennik i konsola pokazują wpis INFO o próbie pobrania Big CTY, a potem wpis INFO z identyfikatorem wydania, liczbą krajów i zapisem kopii

#### Scenario: Nowe wartości pogody kosmicznej
- **WHEN** program pobiera indeks K i SFI
- **THEN** Dziennik ma wpis INFO o próbie i wpis INFO z nowymi wartościami K i SFI

### Requirement: Kopie lokalne przy starcie w Dzienniku
Przy starcie HLog SHALL dodać dla każdego zbioru jeden wpis: INFO z datą pobrania wczytanej kopii, INFO o braku kopii albo WARN o kopii nieczytelnej.

#### Scenario: Start z kopią lokalną
- **GIVEN** kopia CTY pobrana 2 dni wcześniej
- **WHEN** operator uruchamia program
- **THEN** Dziennik ma jeden wpis INFO o wczytaniu kopii CTY z datą jej pobrania, bez wpisu o próbie pobrania CTY
