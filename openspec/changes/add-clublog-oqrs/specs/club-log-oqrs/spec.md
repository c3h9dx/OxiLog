# Spec Delta

## Purpose

Określa pobieranie z Club Log zamówień OQRS, czyli kart QSL zamówionych przez operatora u innych stacji, i oznaczanie ich w QSO jako kart zamówionych.

## ADDED Requirements

### Requirement: Pobieranie zamówień OQRS
Gdy Club Log jest włączony i ma token, menu Log → Serwisy SHALL mieć polecenie „Pobierz zamówienia OQRS z Club Log”. Program SHALL pobrać zamówienia dla każdego znaku stacji występującego w QSO logu, wszystkie strony odpowiedzi, od daty ostatniego udanego pobrania, a przy pierwszym pobraniu wszystkie. Znak, którego nie ma na koncie Club Log, program SHALL pominąć i podać w raporcie, bez przerywania pobierania dla innych znaków.

#### Scenario: Pierwsze pobranie
- **GIVEN** log z QSO znaku stacji SP9ABC i bez wcześniejszego pobrania zamówień OQRS
- **WHEN** użytkownik wybiera „Pobierz zamówienia OQRS z Club Log”
- **THEN** program pobiera wszystkie zamówienia OQRS znaku SP9ABC, a następne pobranie zaczyna od daty tego pobrania

#### Scenario: Znak spoza konta
- **GIVEN** log z QSO znaków stacji SP9ABC i SP9ABC/P, z których tylko SP9ABC jest na koncie Club Log
- **WHEN** użytkownik pobiera zamówienia OQRS
- **THEN** program pobiera zamówienia znaku SP9ABC, a raport podaje SP9ABC/P jako znak spoza konta Club Log

### Requirement: Oznaczenie karty jako zamówionej
Zamówienie OQRS SHALL pasować do QSO tego samego znaku stacji według znaku korespondenta, pasma, grupy emisji i czasu, na tych samych zasadach co import potwierdzeń. Pasujące QSO z kartą nieotrzymaną MUST dostać stan karty „zamówiona”. QSO z kartą otrzymaną albo już zamówioną MUST NOT się zmienić. Pobranie MUST NOT tworzyć QSO ani zmieniać innych pól.

#### Scenario: Zamówiona karta od ekspedycji
- **GIVEN** QSO znaku stacji SP9ABC z J51A na 10M w SSB o 09:22 UTC 2026-03-07 bez karty
- **WHEN** Club Log zwraca zamówienie OQRS znaku SP9ABC u J51A na 10 m w SSB o 09:22:54 UTC 2026-03-07
- **THEN** QSO ma kartę QSL w stanie „zamówiona”

#### Scenario: Karta już otrzymana
- **GIVEN** QSO z otrzymaną kartą QSL
- **WHEN** Club Log zwraca pasujące zamówienie OQRS
- **THEN** QSO ma nadal kartę otrzymaną z tą samą datą

### Requirement: Raport z pobrania zamówień OQRS
Po pobraniu program SHALL pokazać raport z liczbą pobranych zamówień, liczbą QSO oznaczonych jako zamówione, liczbą zamówień bez zmian (karta już zamówiona albo otrzymana), listą zamówień bez pasującego QSO i listą znaków spoza konta Club Log.

#### Scenario: Zamówienie bez QSO
- **GIVEN** zamówienie OQRS u TJ1GD, którego QSO nie ma w logu
- **WHEN** użytkownik pobiera zamówienia OQRS
- **THEN** raport pokazuje TJ1GD na liście zamówień bez pasującego QSO, a log się nie zmienia

### Requirement: Błędy pobierania zamówień OQRS
Odrzucony token SHALL zablokować Club Log jak przy wysyłce. Przekroczony limit zapytań, błąd serwera albo sieci SHALL przerwać pobieranie z błędem na pasku stanu. Przy każdym błędzie przerywającym pobieranie program MUST NOT zmieniać QSO ani daty ostatniego pobrania.

#### Scenario: Limit zapytań w trakcie
- **GIVEN** dwa znaki stacji na koncie Club Log
- **WHEN** Club Log odpowiada na zapytanie o drugi znak przekroczeniem limitu zapytań
- **THEN** żadne QSO się nie zmienia, data ostatniego pobrania zostaje, a pasek stanu pokazuje błąd limitu

### Requirement: Wpisy pobierania OQRS w Dzienniku
OxiLog SHALL dodawać wpis DEBUG z całym zapytaniem każdej strony (adres z parametrami i nagłówki, z tokenem zastąpionym znacznikiem), wpis DEBUG z kodem HTTP, liczbą wierszy i obecnością następnej strony oraz wpis DEBUG o pominiętym znaku spoza konta. Podsumowanie i błędy SHALL trafiać do Dziennika jak przy innych działaniach serwisu. Wpisy MUST NOT zawierać tokenu.

#### Scenario: Strony w Dzienniku
- **GIVEN** uruchomienie z `--debug` i 4 zamówienia OQRS znaku SP9ABC na dwóch stronach
- **WHEN** użytkownik pobiera zamówienia OQRS
- **THEN** Dziennik ma dwa wpisy DEBUG z zapytaniem, z `Authorization: Bearer <hidden>`, i dwa wpisy DEBUG z kodem HTTP i liczbą wierszy, a żaden wpis nie zawiera tokenu
