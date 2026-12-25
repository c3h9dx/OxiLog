# Spec Delta

## MODIFIED Requirements

### Requirement: Zawartość menu QSL
Menu QSL SHALL zawierać trzy grupy oddzielone kreskami: własne karty („Drukuj karty…”, „Importuj prośby o karty z Club Log…”), polecenia LoTW i polecenia eQSL. Grupa serwisu SHALL zawierać kolejno wysyłkę oczekujących QSO, pobranie potwierdzeń i ich import z pliku ADIF. „Drukuj karty…” i wszystkie importy MUST być aktywne zawsze przy otwartym logu i tylko wtedy. Menu Log MUST NOT zawierać importu potwierdzeń.

#### Scenario: Układ menu QSL
- **GIVEN** interfejs po polsku
- **WHEN** użytkownik otwiera menu QSL
- **THEN** menu ma kolejno: „Drukuj karty…”, „Importuj prośby o karty z Club Log…”, kreskę, „Wyślij oczekujące do LoTW”, „Pobierz potwierdzenia z LoTW”, „Importuj potwierdzenia LoTW z ADIF…”, kreskę, „Wyślij oczekujące do eQSL”, „Pobierz potwierdzenia z eQSL”, „Importuj potwierdzenia eQSL z ADIF…”

#### Scenario: Import potwierdzeń w menu QSL
- **GIVEN** otwarty log
- **WHEN** użytkownik wybiera QSL → Importuj potwierdzenia eQSL z ADIF… i wskazuje plik
- **THEN** program importuje plik jako potwierdzenia eQSL, bez pytania o rodzaj potwierdzeń

#### Scenario: Rezygnacja z wyboru pliku
- **GIVEN** otwarty log
- **WHEN** użytkownik wybiera import potwierdzeń LoTW i zamyka okno wyboru pliku bez wskazania pliku
- **THEN** log nie zmienia się, a program nie pokazuje żadnego okna

#### Scenario: Import przy wyłączonym serwisie
- **GIVEN** otwarty log i wyłączony LoTW
- **WHEN** użytkownik otwiera menu QSL
- **THEN** „Importuj potwierdzenia LoTW z ADIF…” jest aktywne

#### Scenario: Menu QSL bez logu
- **GIVEN** włączone LoTW i eQSL i żaden otwarty log
- **WHEN** użytkownik otwiera menu QSL
- **THEN** wszystkie pozycje są widoczne i nieaktywne

#### Scenario: Menu Log bez importu potwierdzeń
- **GIVEN** otwarty log
- **WHEN** użytkownik otwiera menu Log
- **THEN** menu ma polecenia importu i eksportu ADIF, a nie ma importu potwierdzeń LoTW ani eQSL
