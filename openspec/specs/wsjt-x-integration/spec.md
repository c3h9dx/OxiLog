# wsjt-x-integration Specification

## Purpose

Umożliwia wymianę danych między HLog a lokalnymi instancjami WSJT-X przez protokół UDP.

## Requirements

### Requirement: Lokalna sesja UDP z WSJT-X
HLog SHALL udostępniać zapamiętywane ustawienie włączenia integracji i portu UDP. Domyślna konfiguracja MUST mieć integrację wyłączoną i port 2237. Po włączeniu HLog MUST nasłuchiwać lokalnie oraz utrzymywać oddzielny stan każdej instancji WSJT-X. Błąd nasłuchu MUST być widoczny w ustawieniach.

#### Scenario: Włączenie integracji
- **GIVEN** port 2237 jest dostępny i WSJT-X wysyła UDP na adres lokalny HLog
- **WHEN** operator włącza integrację
- **THEN** HLog przyjmuje komunikaty WSJT-X na tym porcie również przy zamkniętym oknie Cluster

#### Scenario: Zajęty port
- **GIVEN** inny program zajmuje skonfigurowany port
- **WHEN** HLog próbuje rozpocząć nasłuch
- **THEN** ustawienia pokazują błąd i umożliwiają zmianę portu

### Requirement: Wyróżnianie nowego podmiotu DXCC w WSJT-X
HLog SHALL odsyłać `HighlightCallsign` z rozpoznanym znakiem do instancji, która wysłała wiarygodny bieżący dekod, jeśli jej korespondent reprezentuje podmiot DXCC bez zaliczonego QSO w otwartym logu. Wysłanie MUST wymagać wczytanej listy krajów i gotowego stanu DXCC logu.

#### Scenario: Nowy podmiot
- **GIVEN** DXCC Japonii jest rozpoznawane, a w otwartym logu nie ma QSO z Japonią
- **WHEN** WSJT-X przysyła nowy wiarygodny dekod nadany przez JA1ABC
- **THEN** HLog odsyła do tej instancji żądanie wyróżnienia JA1ABC

#### Scenario: Podmiot wcześniej zaliczony
- **GIVEN** w otwartym logu jest zapisane choć jedno QSO z Japonią
- **WHEN** WSJT-X przysyła kolejny dekod JA1ABC
- **THEN** HLog nie wysyła żądania wyróżnienia JA1ABC jako nowego podmiotu

#### Scenario: Brak gotowych danych DXCC
- **GIVEN** lista krajów jest niedostępna lub trwa wczytywanie danych otwartego logu
- **WHEN** WSJT-X przysyła dekod
- **THEN** HLog powstrzymuje się od wyróżnienia do czasu uzyskania danych potrzebnych do oceny
