## MODIFIED Requirements

### Requirement: Teksty interfejsu z tłumaczeń
Wszystkie teksty interfejsu (menu, okna, etykiety pól, przyciski, komunikaty, w tym komunikaty błędów) SHALL pochodzić z tłumaczeń dla wybranego języka. Wyjątkiem jest treść wpisów, które trafiają tylko do Dziennika: jest po angielsku bez względu na wybrany język. Program MUST udostępniać co najmniej język polski i angielski.

#### Scenario: Interfejs po angielsku
- **GIVEN** wybrany język angielski
- **WHEN** użytkownik otwiera okno New QSO i próbuje zapisać QSO bez znaku korespondenta
- **THEN** etykiety pól i komunikat o brakującym polu są po angielsku

#### Scenario: Okno Dziennik przy polskim interfejsie
- **GIVEN** wybrany język polski
- **WHEN** użytkownik otwiera okno Dziennik
- **THEN** tytuł okna, filtr poziomu i przyciski są po polsku, a treść wpisów tylko do Dziennika jest po angielsku
