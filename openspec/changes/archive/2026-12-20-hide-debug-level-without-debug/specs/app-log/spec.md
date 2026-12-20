## MODIFIED Requirements

### Requirement: Okno Dziennik
Program SHALL udostępniać okno „Dziennik” w menu Okno. Okno MUST być zawsze osobnym oknem systemowym, także w trybie jednookienkowym, i MUST działać bez otwartego logu. Okno SHALL pokazywać wpisy od najstarszego do najnowszego, dopisywać nowe w trakcie pracy i mieć filtr progu poziomu, który pokazuje wpisy na wybranym poziomie i wyższych. Dostępne progi określa wymaganie „Progi filtra Dziennika”.

#### Scenario: Okno w trybie jednookienkowym
- **GIVEN** program działa w trybie jednookienkowym
- **WHEN** operator wybiera Okno → Dziennik
- **THEN** dziennik otwiera się w osobnym oknie systemowym, a nie jako ramka okna głównego

#### Scenario: Filtr progu
- **GIVEN** dziennik ma wpisy INFO, WARN i ERROR
- **WHEN** operator wybiera próg WARN
- **THEN** okno pokazuje tylko wpisy WARN i ERROR

## ADDED Requirements

### Requirement: Progi filtra Dziennika
Gdy program uruchomiono z argumentem `--debug`, filtr progu w oknie Dziennik SHALL oferować DEBUG, INFO, WARN i ERROR, z domyślnym progiem DEBUG. Bez `--debug` filtr MUST oferować tylko INFO, WARN i ERROR, z domyślnym progiem INFO.

#### Scenario: Filtr bez DEBUG
- **GIVEN** program uruchomiono bez argumentu `--debug`
- **WHEN** operator rozwija filtr progu w oknie Dziennik
- **THEN** lista zawiera INFO, WARN i ERROR, bez DEBUG, a wybrany jest próg INFO

#### Scenario: Filtr z DEBUG
- **GIVEN** program uruchomiono z argumentem `--debug`
- **WHEN** operator rozwija filtr progu w oknie Dziennik
- **THEN** lista zawiera DEBUG, INFO, WARN i ERROR, a wybrany jest próg DEBUG
