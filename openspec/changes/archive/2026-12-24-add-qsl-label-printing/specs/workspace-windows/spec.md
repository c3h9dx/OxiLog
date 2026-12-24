# Zmiany specyfikacji

## ADDED Requirements

### Requirement: Zawartość menu QSL
Menu QSL SHALL zawierać kolejno polecenia „Drukuj karty…” i „Importuj potwierdzenia…”. Oba MUST być aktywne tylko przy otwartym logu. Menu Log MUST NOT zawierać polecenia „Importuj potwierdzenia…”.

#### Scenario: Import potwierdzeń w menu QSL
- **GIVEN** otwarty log
- **WHEN** użytkownik wybiera QSL → Importuj potwierdzenia…
- **THEN** program pyta o rodzaj potwierdzeń i plik tak jak wcześniej z menu Log

#### Scenario: Menu Log bez importu potwierdzeń
- **GIVEN** otwarty log
- **WHEN** użytkownik otwiera menu Log
- **THEN** menu ma polecenia importu i eksportu ADIF, a nie ma „Importuj potwierdzenia…”

## MODIFIED Requirements

### Requirement: Kolejność menu programu
Na Windows i Linuksie menu SHALL występować w kolejności: Log, Synchronizacja, Operator, Contest, Dyplomy, QSL, Okno, Ustawienia, Pomoc. Na macOS menu systemowe SHALL mieć kolejność: OxiLog, Log, Synchronizacja, Operator, Contest, Dyplomy, QSL, Okno, Pomoc. Menu Contest i QSL MUST nazywać się „Contest” i „QSL” w obu językach interfejsu.

#### Scenario: Kolejność menu na Windows i Linuksie
- **GIVEN** program na Windows albo Linuksie z interfejsem po angielsku
- **WHEN** użytkownik patrzy na pasek menu okna głównego
- **THEN** menu występują w kolejności Log, Sync, Operator, Contest, Awards, QSL, Window, Settings, Help

#### Scenario: Kolejność menu na macOS
- **GIVEN** program na macOS z interfejsem po polsku
- **WHEN** użytkownik patrzy na menu systemowe
- **THEN** menu występują w kolejności OxiLog, Log, Synchronizacja, Operator, Contest, Dyplomy, QSL, Okno, Pomoc
