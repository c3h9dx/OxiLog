# wsjt-x-integration Specification

## Purpose

Umożliwia wymianę danych między OxiLog a lokalnymi instancjami WSJT-X przez protokół UDP.

## Requirements

### Requirement: Lokalna sesja UDP z WSJT-X
OxiLog SHALL udostępniać zapamiętywane ustawienie włączenia integracji i portu UDP. Domyślna konfiguracja MUST mieć integrację wyłączoną i port 2237. Po włączeniu OxiLog MUST nasłuchiwać lokalnie oraz utrzymywać oddzielny stan każdej instancji WSJT-X. Błąd nasłuchu MUST być widoczny w ustawieniach.

#### Scenario: Włączenie integracji
- **GIVEN** port 2237 jest dostępny i WSJT-X wysyła UDP na adres lokalny OxiLog
- **WHEN** operator włącza integrację
- **THEN** OxiLog przyjmuje komunikaty WSJT-X na tym porcie również przy zamkniętym oknie Cluster

#### Scenario: Zajęty port
- **GIVEN** inny program zajmuje skonfigurowany port
- **WHEN** OxiLog próbuje rozpocząć nasłuch
- **THEN** ustawienia pokazują błąd i umożliwiają zmianę portu

### Requirement: Wyróżnianie nowego podmiotu DXCC w WSJT-X
OxiLog SHALL odsyłać `HighlightCallsign` z rozpoznanym znakiem do instancji, która wysłała wiarygodny bieżący dekod, jeśli jej korespondent reprezentuje podmiot DXCC bez zaliczonego QSO w otwartym logu. Wysłanie MUST wymagać wczytanej listy krajów i gotowego stanu DXCC logu.

#### Scenario: Nowy podmiot
- **GIVEN** DXCC Japonii jest rozpoznawane, a w otwartym logu nie ma QSO z Japonią
- **WHEN** WSJT-X przysyła nowy wiarygodny dekod nadany przez JA1ABC
- **THEN** OxiLog odsyła do tej instancji żądanie wyróżnienia JA1ABC

#### Scenario: Podmiot wcześniej zaliczony
- **GIVEN** w otwartym logu jest zapisane choć jedno QSO z Japonią
- **WHEN** WSJT-X przysyła kolejny dekod JA1ABC
- **THEN** OxiLog nie wysyła żądania wyróżnienia JA1ABC jako nowego podmiotu

#### Scenario: Brak gotowych danych DXCC
- **GIVEN** lista krajów jest niedostępna lub trwa wczytywanie danych otwartego logu
- **WHEN** WSJT-X przysyła dekod
- **THEN** OxiLog powstrzymuje się od wyróżnienia do czasu uzyskania danych potrzebnych do oceny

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
