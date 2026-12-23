# Zmiana specyfikacji

## ADDED Requirements

### Requirement: Miejsce ustawień WSJT-X
Włączenie integracji, port UDP i stan nasłuchu SHALL być na karcie Ogólne w Ustawieniach i MUST NOT być na karcie Cluster. Sekcja MUST działać bez otwartego logu i przy wyłączonym łączeniu z internetem.

#### Scenario: Włączenie na karcie Ogólne
- **GIVEN** żaden log nie jest otwarty, a łączenie z internetem jest wyłączone
- **WHEN** operator włącza odbiór WSJT-X na karcie Ogólne, a port jest wolny
- **THEN** karta pokazuje nasłuch na ustawionym porcie

#### Scenario: Zajęty port na karcie Ogólne
- **GIVEN** inny program zajmuje port 2237
- **WHEN** operator włącza odbiór WSJT-X
- **THEN** karta Ogólne pokazuje błąd, a po zmianie portu na wolny pokazuje nasłuch
