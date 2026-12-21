## MODIFIED Requirements

### Requirement: Okno Dziennik
Program SHALL udostępniać okno „Dziennik” w menu Pomoc. Okno MUST być zawsze osobnym oknem systemowym, także w trybie jednookienkowym, i MUST działać bez otwartego logu. Okno SHALL pokazywać wpisy od najstarszego do najnowszego, dopisywać nowe w trakcie pracy i mieć filtr progu poziomu, który pokazuje wpisy na wybranym poziomie i wyższych. Dostępne progi określa wymaganie „Progi filtra Dziennika”.

#### Scenario: Okno w trybie jednookienkowym
- **GIVEN** program działa w trybie jednookienkowym
- **WHEN** operator wybiera Pomoc → Dziennik
- **THEN** dziennik otwiera się w osobnym oknie systemowym, a nie jako ramka okna głównego

#### Scenario: Filtr progu
- **GIVEN** dziennik ma wpisy INFO, WARN i ERROR
- **WHEN** operator wybiera próg WARN
- **THEN** okno pokazuje tylko wpisy WARN i ERROR

## ADDED Requirements

### Requirement: Pozycja Dziennika w menu
Pozycja „Dziennik” w menu Pomoc SHALL mieć znacznik otwartego okna i MUST być aktywna także bez otwartego logu. Menu Okno MUST NOT zawierać tej pozycji.

#### Scenario: Dziennik bez otwartego logu
- **GIVEN** program bez otwartego logu
- **WHEN** operator otwiera menu Pomoc
- **THEN** pozycja „Dziennik” jest aktywna, a po otwarciu okna ma znacznik

#### Scenario: Brak Dziennika w menu Okno
- **WHEN** operator otwiera menu Okno
- **THEN** menu nie zawiera pozycji „Dziennik”
