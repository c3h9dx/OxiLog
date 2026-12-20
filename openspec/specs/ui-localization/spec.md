# ui-localization Specification

## Purpose

Określa, jak teksty interfejsu pochodzą z tłumaczeń, jak użytkownik wybiera język i co program robi, gdy tłumaczenia brakuje.

## Requirements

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

### Requirement: Wybór języka
Karta Ogólne w Ustawieniach SHALL pozwalać wybrać język interfejsu. Przy pierwszym uruchomieniu program MUST wybrać język systemu, jeśli jest dostępny, a w przeciwnym razie angielski.

#### Scenario: Zmiana języka w czasie pracy
- **GIVEN** interfejs po polsku
- **WHEN** użytkownik wybiera w Ustawieniach język angielski
- **THEN** wszystkie otwarte okna od razu pokazują teksty po angielsku

#### Scenario: Pierwsze uruchomienie w systemie po polsku
- **GIVEN** system ustawiony na język polski i brak zapisanych ustawień programu
- **WHEN** użytkownik uruchamia program pierwszy raz
- **THEN** interfejs jest po polsku

### Requirement: Liczebniki w tłumaczeniach
Komunikaty zawierające liczbę SHALL używać form gramatycznych właściwych dla tej liczby w wybranym języku.

#### Scenario: Polska forma liczby
- **GIVEN** interfejs po polsku
- **WHEN** program pokazuje liczbę znalezionych łączności w oknie Log dla 1, 2 i 5 wyników
- **THEN** teksty mają poprawne formy: „1 łączność”, „2 łączności”, „5 łączności”

### Requirement: Brakujące tłumaczenie
Jeśli w wybranym języku brakuje tekstu, program SHALL pokazać tekst angielski. Program MUST NOT pokazywać pustego miejsca zamiast tekstu.

#### Scenario: Niepełne tłumaczenie
- **GIVEN** wybrany język, w którym brakuje tekstu jednego przycisku
- **WHEN** użytkownik otwiera okno z tym przyciskiem
- **THEN** przycisk ma tekst angielski

### Requirement: Dane logu niezależne od języka
Wartości zapisywane w logu (znaki, emisje, pasma, czasy UTC, referencje) SHALL być niezależne od języka interfejsu.

#### Scenario: Ten sam log w dwóch językach
- **GIVEN** log z QSO zapisanym przy interfejsie polskim
- **WHEN** użytkownik otwiera ten log przy interfejsie angielskim
- **THEN** zapisane wartości QSO są takie same
