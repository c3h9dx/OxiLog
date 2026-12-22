## ADDED Requirements

### Requirement: Biblioteka Hamlib dołączona do programu
Program w paczce i w artefakcie z budowania SHALL mieć własną bibliotekę Hamlib, tak że połączenie bezpośrednie działa bez instalowania Hamlib w systemie:
- na macOS paczka `.app`, także jako artefakt budowania;
- na Windows instalator `.msi` i archiwum `.zip` z budowania;
- na Linuksie AppImage, także jako artefakt budowania.

Wpis INFO `Hamlib library loaded: <wersja> (<ścieżka>)` MUST podawać ścieżkę biblioteki, którą program faktycznie załadował.

#### Scenario: Windows z instalatora
- **GIVEN** Windows bez zainstalowanej Hamlib i OxiLog zainstalowany z `.msi`
- **WHEN** użytkownik wybiera na karcie Radio połączenie bezpośrednie z modelem Dummy i włącza sterowanie radiem
- **THEN** program łączy się z radiem, a Dziennik ma wpis INFO `Hamlib library loaded: Hamlib 4.7.2 (…\libhamlib-4.dll)` ze ścieżką w katalogu programu

#### Scenario: Linux z AppImage
- **GIVEN** Linux z systemową Hamlib 4.3.1 (Ubuntu 22.04) albo bez Hamlib, OxiLog uruchomiony z AppImage
- **WHEN** użytkownik wybiera połączenie bezpośrednie z modelem Dummy i włącza sterowanie radiem
- **THEN** program łączy się z radiem przez Hamlib dołączoną do AppImage, a wpis `Hamlib library loaded` podaje jej ścieżkę wewnątrz AppImage

### Requirement: Kolejność szukania biblioteki Hamlib
Program SHALL używać biblioteki dołączonej do programu przed biblioteką systemową. Gdy dołączonej nie ma, MUST szukać biblioteki systemowej. Zmienna środowiska `OXILOG_HAMLIB` MUST wskazywać jedyną ścieżkę, z której program ładuje bibliotekę.

#### Scenario: Program bez dołączonej biblioteki
- **GIVEN** program uruchomiony bez dołączonej biblioteki (np. `cargo run`) na Linuksie z systemową Hamlib 4.5 lub nowszą
- **WHEN** użytkownik otwiera kartę Radio
- **THEN** połączenie bezpośrednie jest dostępne, a wpis `Hamlib library loaded` podaje bibliotekę systemową

#### Scenario: Za stara biblioteka systemowa
- **GIVEN** program bez dołączonej biblioteki na systemie z Hamlib 4.3.1
- **WHEN** użytkownik otwiera kartę Radio
- **THEN** połączenie bezpośrednie jest niedostępne z opisem, że Hamlib 4.3.1 jest za stara i potrzebna jest 4.5 lub nowsza

### Requirement: Podpowiedź portów szeregowych
Karta Radio SHALL podpowiadać przy połączeniu bezpośrednim porty szeregowe dostępne w systemie, w postaci, którą przyjmuje Hamlib na danym systemie:
- na Windows nazwy `COM` (np. `COM3`);
- na Linuksie `/dev/ttyUSB*`, `/dev/ttyACM*` i stałe nazwy z `/dev/serial/by-id`;
- na macOS `/dev/cu.*`.

Przykład w pustym polu „Port albo adres” MUST pasować do systemu. Odświeżenie listy MUST pokazywać porty podłączone po otwarciu karty.

#### Scenario: Port USB na Windows
- **GIVEN** Windows z radiem podłączonym przez USB jako `COM5`
- **WHEN** użytkownik otwiera kartę Radio z połączeniem bezpośrednim
- **THEN** podpowiedź portów zawiera `COM5`, a jego wybór wpisuje `COM5` w pole „Port albo adres”

#### Scenario: Stała nazwa portu na Linuksie
- **GIVEN** Linux z interfejsem USB widocznym jako `/dev/ttyUSB0` i `/dev/serial/by-id/usb-Silicon_Labs_CP2102-if00-port0`
- **WHEN** użytkownik otwiera kartę Radio z połączeniem bezpośrednim
- **THEN** podpowiedź portów zawiera obie nazwy

#### Scenario: Port podłączony później
- **GIVEN** otwarta karta Radio bez podłączonego radia
- **WHEN** użytkownik podłącza radio przez USB i odświeża listę portów
- **THEN** podpowiedź zawiera nowy port
