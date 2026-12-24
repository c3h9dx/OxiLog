# Zmiany specyfikacji

## RENAMED Requirements

- FROM: `### Requirement: Polecenia serwisów w menu Log`
- TO: `### Requirement: Polecenia serwisów w menu`

## MODIFIED Requirements

### Requirement: Polecenia serwisów w menu
Polecenia wysyłki i pobierania LoTW i eQSL SHALL być w menu QSL, a Club Log w menu Synchronizacja, pod kreską po poleceniach sieciowych, także w natywnym menu macOS. Polecenia MUST być widoczne zawsze, także przy wyłączonym serwisie. Polecenie MUST być niedostępne, gdy serwis jest wyłączony albo nie ma danych logowania, żaden log nie jest otwarty, trwa inne działanie tego samego serwisu albo serwis nie może teraz wykonać tego polecenia.

#### Scenario: Brak otwartego logu
- **GIVEN** włączony Club Log i żaden otwarty log
- **WHEN** użytkownik otwiera menu Synchronizacja
- **THEN** polecenie Club Log jest widoczne i niedostępne

#### Scenario: Wyłączony serwis
- **GIVEN** otwarty log, wyłączony LoTW i włączony eQSL z danymi logowania
- **WHEN** użytkownik otwiera menu QSL
- **THEN** wysyłka i pobieranie LoTW są widoczne i niedostępne, a wysyłka i pobieranie eQSL są dostępne

#### Scenario: Włączenie serwisu
- **GIVEN** otwarty log i wyłączony eQSL z zapisanymi danymi logowania
- **WHEN** użytkownik włącza eQSL w Ustawieniach i otwiera menu QSL
- **THEN** wysyłka i pobieranie eQSL są dostępne bez ponownego uruchomienia programu

#### Scenario: LoTW bez TQSL
- **GIVEN** otwarty log, włączony LoTW z danymi logowania i brak TQSL w systemie
- **WHEN** użytkownik otwiera menu QSL
- **THEN** „Wyślij oczekujące do LoTW” jest widoczne i niedostępne, a „Pobierz potwierdzenia z LoTW” jest dostępne

#### Scenario: Działanie w toku
- **GIVEN** otwarty log, włączone LoTW i eQSL z danymi logowania i trwające pobieranie z eQSL
- **WHEN** użytkownik otwiera menu QSL
- **THEN** wysyłka i pobieranie eQSL są niedostępne, a pobieranie z LoTW jest dostępne

#### Scenario: Club Log w menu Synchronizacja
- **GIVEN** otwarty log i wyłączony Club Log
- **WHEN** użytkownik otwiera menu Synchronizacja
- **THEN** menu ma kolejno: „Udostępnij log”, „Logi w sieci…”, kreskę i niedostępne „Wyślij oczekujące do Club Log”

#### Scenario: Menu Log bez serwisów
- **GIVEN** otwarty log i włączone LoTW, eQSL i Club Log
- **WHEN** użytkownik otwiera menu Log
- **THEN** menu nie ma podmenu „Serwisy” ani poleceń serwisów
