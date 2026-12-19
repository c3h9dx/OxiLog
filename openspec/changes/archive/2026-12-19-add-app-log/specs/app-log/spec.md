# Delta specyfikacji

## Purpose

Zbiera komunikaty programu z bieżącej sesji w dzienniku dostępnym na konsoli i w osobnym oknie, z filtrem poziomu.

## ADDED Requirements

### Requirement: Dziennik programu
HLog SHALL prowadzić dziennik bieżącej sesji programu. Wpis MUST mieć czas UTC, poziom (DEBUG, INFO, WARN albo ERROR), źródło i treść. Dziennik MUST być przechowywany wyłącznie w pamięci, z limitem liczby wpisów, po którego przekroczeniu najstarsze wpisy są usuwane. Program MUST NOT zapisywać dziennika w żadnym pliku. Do dziennika trafiają tylko wpisy HLog, bez komunikatów używanych bibliotek.

#### Scenario: Nowa sesja
- **GIVEN** program działał i dziennik miał wpisy
- **WHEN** operator zamyka program i uruchamia go ponownie
- **THEN** dziennik nie zawiera wpisów z poprzedniej sesji, a na dysku nie powstał plik dziennika

#### Scenario: Przekroczony limit
- **WHEN** liczba wpisów przekracza limit dziennika
- **THEN** najstarsze wpisy znikają, a najnowsze zostają

### Requirement: Wpisy na konsoli
Każdy wpis dodany do dziennika SHALL zostać wypisany na standardowe wyjście błędów z czasem, poziomem, źródłem i treścią.

#### Scenario: Ostrzeżenie na konsoli
- **WHEN** program dodaje do dziennika wpis WARN
- **THEN** ten sam wpis pojawia się na standardowym wyjściu błędów

### Requirement: Komunikaty paska stanu w dzienniku
Każdy komunikat pokazany na pasku stanu SHALL zostać dodany do dziennika: błąd jako ERROR, informacja jako INFO. Pasek stanu MUST nadal pokazywać ostatni komunikat tak jak przed wprowadzeniem dziennika.

#### Scenario: Błąd zapisu
- **WHEN** zapis QSO kończy się błędem
- **THEN** pasek stanu pokazuje błąd jak dotychczas, a dziennik ma wpis ERROR z tą samą treścią

#### Scenario: Kolejny komunikat
- **GIVEN** pasek stanu pokazuje błąd
- **WHEN** pojawia się nowa informacja
- **THEN** pasek stanu pokazuje nową informację, a błąd pozostaje w dzienniku

### Requirement: Poziom DEBUG
Wpisy DEBUG SHALL powstawać tylko wtedy, gdy program uruchomiono z argumentem `--debug`. Argument MUST działać w dowolnym miejscu wywołania. Pierwszy argument niezaczynający się od `--` MUST pozostać ścieżką logu do otwarcia.

#### Scenario: Uruchomienie z --debug
- **WHEN** operator uruchamia `hlog log.hlog --debug` przy włączonym sterowaniu radiem
- **THEN** program otwiera `log.hlog`, a odczyty stanu radia trafiają do dziennika i na konsolę jako wpisy DEBUG

#### Scenario: Uruchomienie bez --debug
- **WHEN** operator uruchamia program bez `--debug`
- **THEN** dziennik nie zawiera wpisów DEBUG

### Requirement: Okno Dziennik
Program SHALL udostępniać okno „Dziennik” w menu Okno. Okno MUST być zawsze osobnym oknem systemowym, także w trybie jednookienkowym, i MUST działać bez otwartego logu. Okno SHALL pokazywać wpisy od najstarszego do najnowszego, dopisywać nowe w trakcie pracy i mieć filtr progu poziomu DEBUG, INFO, WARN lub ERROR, który pokazuje wpisy na wybranym poziomie i wyższych.

#### Scenario: Okno w trybie jednookienkowym
- **GIVEN** program działa w trybie jednookienkowym
- **WHEN** operator wybiera Okno → Dziennik
- **THEN** dziennik otwiera się w osobnym oknie systemowym, a nie jako ramka okna głównego

#### Scenario: Filtr progu
- **GIVEN** dziennik ma wpisy INFO, WARN i ERROR
- **WHEN** operator wybiera próg WARN
- **THEN** okno pokazuje tylko wpisy WARN i ERROR
