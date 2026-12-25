# Spec Delta

## Purpose

Określa pobieranie z Club Log kart QSL zamówionych przez operatora u innych stacji przez OQRS i oznaczanie ich w QSO jako zamówionych.

## ADDED Requirements

### Requirement: Pobieranie zamówień OQRS
Polecenie „Pobierz zamówienia OQRS z Club Log” SHALL pobrać wszystkie strony zamówień dla każdego znaku stacji występującego w QSO logu. Każde pobranie MUST obejmować całą listę, niezależnie od wcześniejszych pobrań. Znak, którego nie ma na koncie Club Log, program SHALL pominąć i podać w raporcie, bez przerywania pobierania dla innych znaków.

#### Scenario: QSO dodane po poprzednim pobraniu
- **GIVEN** zamówienie OQRS u J51A, które przy poprzednim pobraniu nie miało QSO w logu
- **WHEN** użytkownik dodaje to QSO do logu i ponownie pobiera zamówienia
- **THEN** QSO ma kartę „zamówiona”

#### Scenario: Znak spoza konta
- **GIVEN** log z QSO znaków stacji SP9ABC i SP9ABC/P, z których tylko SP9ABC jest na koncie Club Log
- **WHEN** użytkownik pobiera zamówienia OQRS
- **THEN** program oznacza zamówienia znaku SP9ABC, a raport podaje SP9ABC/P jako znak spoza konta Club Log

### Requirement: Dopasowanie zamówienia do QSO
Zamówienie SHALL pasować tylko do QSO, którego efektywny znak stacji jest znakiem z zamówienia. Pozostałe zasady MUST być takie jak przy imporcie potwierdzeń: znak korespondenta, pasmo, grupa emisji i czas ±30 min. Zamówienie podane przez Club Log dla innego znaku niż ten z zapytania MUST zostać pominięte.

#### Scenario: Zamówione jedno z dwóch QSO
- **GIVEN** QSO z 3D2USU na 15M w FT8 o 10:27:45 UTC i na 17M w FT8 o 11:50:45 UTC, oba bez karty
- **WHEN** Club Log zwraca zamówienie u 3D2USU na 15 m w FT8 o 10:26 UTC tego dnia
- **THEN** kartę „zamówiona” ma tylko QSO na 15M

#### Scenario: Wiersz dla innego znaku
- **GIVEN** QSO znaku stacji SP9ABC z DL1ABC bez karty
- **WHEN** odpowiedź na zapytanie o SP9ABC ma wiersz ze znakiem SP9ABC jako stacją zamawianą i DL1ABC jako zamawiającym
- **THEN** QSO się nie zmienia, a raport podaje 1 pominięty wiersz

### Requirement: Oznaczenie karty jako zamówionej
Pasujące QSO z kartą nieotrzymaną MUST dostać kartę „zamówiona” bez daty. Karta zamówiona, otrzymana i pomijana MUST zostać bez zmian. Pobranie MUST NOT tworzyć QSO ani zmieniać innych pól, w tym stanu i drogi własnej karty oraz stanów wysłania do serwisów.

#### Scenario: Zamówiona karta od ekspedycji
- **GIVEN** QSO znaku stacji SP9ABC z J51A na 10M w USB o 09:22:19 UTC 2026-03-07 bez karty, z własną kartą „poproszono o kartę”
- **WHEN** Club Log zwraca zamówienie znaku SP9ABC u J51A na 10 m w SSB o 09:22:54 UTC 2026-03-07
- **THEN** karta od J51A jest „zamówiona”, a własna karta nadal „poproszono o kartę”

#### Scenario: Karta już otrzymana
- **GIVEN** QSO z otrzymaną kartą QSL z datą 2026-05-01
- **WHEN** Club Log zwraca pasujące zamówienie
- **THEN** karta jest nadal otrzymana z datą 2026-05-01

### Requirement: Raport z pobrania zamówień OQRS
Po pobraniu program SHALL pokazać liczby: pobranych zamówień, QSO oznaczonych jako zamówione, zamówień bez zmian, wierszy pominiętych jako zamówienia innego znaku i zamówień bez pasującego QSO, a także listę znaków spoza konta Club Log. Zamówienia bez pasującego QSO MUST być problematycznymi wpisami (`adif-exchange`).

#### Scenario: Zamówienie bez QSO
- **GIVEN** zamówienie u TJ1GD, którego QSO nie ma w logu
- **WHEN** użytkownik pobiera zamówienia OQRS
- **THEN** log się nie zmienia, a raport ma przycisk „Pokaż problematyczne (1)”

### Requirement: Błędy pobierania zamówień OQRS
Odrzucony token SHALL zablokować Club Log jak przy wysyłce. Przekroczony limit zapytań, błąd serwera albo sieci i nieczytelna odpowiedź SHALL przerwać pobieranie z błędem na pasku stanu. Przy każdym błędzie przerywającym pobieranie program MUST NOT zmieniać żadnego QSO.

#### Scenario: Limit zapytań w trakcie
- **GIVEN** dwa znaki stacji na koncie Club Log, z zamówieniami dla pierwszego
- **WHEN** Club Log odpowiada na zapytanie o drugi znak przekroczeniem limitu zapytań
- **THEN** żadne QSO się nie zmienia, a pasek stanu pokazuje błąd limitu

### Requirement: Wpisy pobierania OQRS w Dzienniku
OxiLog SHALL dodawać wpis DEBUG z zapytaniem każdej strony (adres i nagłówki, z tokenem zastąpionym znacznikiem), wpis DEBUG z kodem HTTP, liczbą wierszy i obecnością następnej strony, wpis DEBUG o znaku spoza konta oraz wpis WARN o wierszach innego znaku. Podsumowanie SHALL być wpisem INFO, a błąd przerywający pobieranie wpisem ERROR. Wpisy MUST NOT zawierać tokenu.

#### Scenario: Strony w Dzienniku
- **GIVEN** uruchomienie z `--debug` i zamówienia znaku SP9ABC na dwóch stronach
- **WHEN** użytkownik pobiera zamówienia OQRS
- **THEN** Dziennik ma dwa wpisy DEBUG z zapytaniem, z `Authorization: Bearer <hidden>`, dwa wpisy DEBUG z kodem HTTP i liczbą wierszy oraz wpis INFO z podsumowaniem, a żaden nie zawiera tokenu

#### Scenario: Wiersz innego znaku w Dzienniku
- **WHEN** odpowiedź dla SP9ABC ma jeden wiersz innego znaku
- **THEN** Dziennik ma wpis WARN `Club Log: OQRS SP9ABC: 1 row(s) for another callsign skipped`
