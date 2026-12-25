# Spec Delta

## MODIFIED Requirements

### Requirement: Układ Standard okna New QSO
Okno New QSO w układzie Standard SHALL zawierać wybór czasu QSO oraz pola: znak korespondenta, częstotliwość, pasmo, emisja, RST nadany, RST odebrany, lokator korespondenta, referencje korespondenta (SOTA, POTA, WWFF, IOTA), rozwijaną sekcję propagacji i odbioru oraz rozwijaną sekcję danych stacji z wszystkimi polami Profilu QSO i mocą.

#### Scenario: Pola okna New QSO
- **GIVEN** otwarty log i aktywny Profil QSO
- **WHEN** użytkownik otwiera okno New QSO
- **THEN** okno pokazuje włączony przełącznik „Czas teraz”, pola wpisu łączności, a w sekcji danych stacji wartości z aktywnego Profilu QSO i puste, edytowalne pole mocy

## ADDED Requirements

### Requirement: Wybór czasu QSO w New QSO
W układzie Standard okno New QSO SHALL mieć przełącznik „Czas teraz”, włączony po każdym otwarciu logu. Przy włączonym okno MUST pokazywać bieżący czas UTC tylko do odczytu, a QSO MUST dostać czas chwili zapisu. Po wyłączeniu operator SHALL móc zmienić datę i czas UTC, wypełnione bieżącymi, a QSO MUST dostać podany czas.

#### Scenario: Zapis z czasem bieżącym
- **GIVEN** włączone „Czas teraz”
- **WHEN** operator wpisuje znak i zapisuje QSO
- **THEN** QSO ma czas UTC chwili zapisu

#### Scenario: Zapis z ręcznym czasem
- **GIVEN** wyłączone „Czas teraz”, data 2026-12-20 i czas 18:45
- **WHEN** operator zapisuje QSO z DL1ABC
- **THEN** QSO ma czas 2026-12-20 18:45:00 UTC

#### Scenario: Ponowne otwarcie logu
- **GIVEN** ustawiony ręczny czas
- **WHEN** operator zamyka log i otwiera go ponownie
- **THEN** „Czas teraz” jest włączone

### Requirement: Trwałość ręcznego czasu
Ręczny czas SHALL pozostać bez zmian po zapisie QSO, po wyczyszczeniu pól klawiszem Esc i po wybraniu spotu, aż operator go zmieni albo włączy „Czas teraz”. Włączenie MUST od razu przywrócić zapis z czasem bieżącym.

#### Scenario: Kilka QSO z papieru
- **GIVEN** ręczny czas 2026-12-20 18:45 i zapisane z nim QSO
- **WHEN** operator zmienia czas na 18:52, wpisuje kolejny znak i zapisuje QSO
- **THEN** drugie QSO ma czas 2026-12-20 18:52:00 UTC, a data nie wymagała ponownego wpisania

#### Scenario: Esc
- **GIVEN** ręczny czas i wpisany znak
- **WHEN** operator naciska Esc
- **THEN** znak jest pusty, a ręczny czas bez zmian

#### Scenario: Powrót do czasu bieżącego
- **GIVEN** ręczny czas 2026-12-20 18:45
- **WHEN** operator włącza „Czas teraz” i zapisuje QSO
- **THEN** QSO ma czas UTC chwili zapisu

### Requirement: Wyróżnienie ręcznego czasu
Przy ręcznym czasie układ Standard SHALL stale pokazywać obok pól czasu tekst ostrzeżenia, że QSO zapisze się z czasem ręcznym.

#### Scenario: Ostrzeżenie po zapisie
- **GIVEN** ręczny czas
- **WHEN** operator zapisuje QSO
- **THEN** ostrzeżenie jest nadal widoczne

### Requirement: Błędny ręczny czas
Data MUST mieć postać RRRR-MM-DD, a czas GG:MM albo GG:MM:SS; brak sekund oznacza 00. Pusta albo niepoprawna wartość oraz czas późniejszy niż bieżący o więcej niż 5 minut MUST uniemożliwić zapis, z podaniem przyczyny i czerwoną ramką błędnego pola. Wpisane dane łączności MUST pozostać w formularzu.

#### Scenario: Nieistniejąca data
- **GIVEN** ręczny czas z datą 2026-02-30 i wpisany znak DL1ABC
- **WHEN** operator zapisuje QSO
- **THEN** QSO nie jest zapisane, pole daty ma czerwoną ramkę, a znak DL1ABC jest nadal w formularzu

#### Scenario: Czas z przyszłości
- **GIVEN** bieżący czas 14:30 UTC i ręczny czas 15:30 tego samego dnia
- **WHEN** operator zapisuje QSO
- **THEN** QSO nie jest zapisane, a program informuje, że czas QSO jest z przyszłości

#### Scenario: Spóźniony zegar komputera
- **GIVEN** bieżący czas 14:30 UTC według komputera i ręczny czas 14:34 tego samego dnia
- **WHEN** operator zapisuje QSO
- **THEN** QSO ma czas 14:34:00 UTC

### Requirement: Czas QSO w układzie Contest
Układ Contest MUST NOT pokazywać wyboru czasu i MUST zapisywać QSO z czasem chwili zapisu. Ręczny czas ustawiony w układzie Standard MUST obowiązywać ponownie po powrocie do niego.

#### Scenario: Zawody przy ustawionym ręcznym czasie
- **GIVEN** ręczny czas 2026-12-20 18:45 ustawiony w układzie Standard
- **WHEN** operator przełącza okno na Contest, zapisuje QSO i wraca do układu Standard
- **THEN** QSO ma czas UTC chwili zapisu, a układ Standard pokazuje ręczny czas 2026-12-20 18:45
