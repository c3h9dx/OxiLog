# eqsl Specification

## Purpose

Określa współpracę OxiLog z eQSL.cc: konto eQSL w Ustawieniach, wysyłkę QSO do eQSL, odczyt wyniku dla każdego rekordu i pobieranie potwierdzeń ze skrzynki odbiorczej eQSL.

## Requirements

### Requirement: Konto eQSL
Karta Serwisy w Ustawieniach SHALL mieć sekcję eQSL z przełącznikiem, loginem, hasłem i opcjonalnym QTH Nickname. Login eQSL MUST być znakiem stacji konta. Gdy QTH Nickname jest podany, program MUST używać go przy wysyłce i pobieraniu.

#### Scenario: Znak stacji konta
- **GIVEN** konto eQSL z loginem sp9abc
- **WHEN** użytkownik wysyła oczekujące QSO do eQSL
- **THEN** program wysyła QSO ze znakiem stacji SP9ABC

### Requirement: Zawartość wysyłki do eQSL
Wysyłany rekord SHALL zawierać znak korespondenta, datę i czas UTC, pasmo, emisję (z `SUBMODE` tam, gdzie ADIF go wymaga) i RST nadany, a gdy są w QSO, także częstotliwość i `PROP_MODE`. Rekord MUST NOT zawierać innych danych z logu.

#### Scenario: QSO w FT4
- **GIVEN** QSO z DL1ABC w FT4 na 20M
- **WHEN** program wysyła je do eQSL
- **THEN** rekord ma `MODE` MFSK i `SUBMODE` FT4

### Requirement: Wynik wysyłki do eQSL
Program SHALL odczytać z odpowiedzi eQSL wynik każdego rekordu: rekord dodany jest „przyjęty”, rekord zgłoszony jako duplikat jest „już obecny”, a rekord z błędem jest „odrzucony” z treścią błędu z eQSL. Gdy odpowiedzi nie da się odczytać, wszystkie wysyłane QSO MUST zachować stan „do wysłania”.

#### Scenario: Duplikat w eQSL
- **GIVEN** QSO do wysłania, które jest już w eQSL
- **WHEN** eQSL odpowiada, że rekord jest duplikatem
- **THEN** QSO ma stan eQSL „wysłane”, a raport liczy je jako już obecne

#### Scenario: Nieczytelna odpowiedź
- **GIVEN** 5 QSO do wysłania
- **WHEN** eQSL zwraca stronę, z której nie da się odczytać wyniku
- **THEN** wszystkie 5 QSO ma nadal stan „do wysłania”, a program pokazuje, że wynik wysyłki jest nieznany

### Requirement: Odrzucone logowanie do eQSL
Gdy eQSL odpowie, że login albo hasło są błędne, program SHALL potraktować to jako odrzucone dane logowania serwisu i MUST NOT zmieniać stanu żadnego QSO.

#### Scenario: Błędne hasło eQSL
- **GIVEN** konto eQSL z błędnym hasłem
- **WHEN** użytkownik wysyła oczekujące QSO do eQSL
- **THEN** program pokazuje, że dane logowania zostały odrzucone, a stany QSO się nie zmieniają

### Requirement: Pobieranie skrzynki eQSL
Polecenie „Pobierz potwierdzenia z eQSL” SHALL pobrać ze skrzynki odbiorczej eQSL potwierdzenia otrzymane od dnia ostatniego udanego pobrania (przy pierwszym pobraniu: wszystkie) i zastosować je jako import potwierdzeń eQSL. Pusta skrzynka MUST dać raport z zerem rekordów, bez błędu.

#### Scenario: Nowe potwierdzenia w skrzynce
- **GIVEN** niepotwierdzone QSO z OK1XYZ na 40M w SSB i skrzynka eQSL z potwierdzeniem tego QSO
- **WHEN** użytkownik pobiera potwierdzenia z eQSL
- **THEN** QSO ma potwierdzenie eQSL z datą z eQSL, a raport pokazuje 1 potwierdzone QSO

#### Scenario: Pusta skrzynka
- **GIVEN** brak nowych potwierdzeń w eQSL od ostatniego pobrania
- **WHEN** użytkownik pobiera potwierdzenia z eQSL
- **THEN** raport pokazuje 0 rekordów, a data ostatniego pobrania jest aktualizowana

### Requirement: Wpisy eQSL w Dzienniku
OxiLog SHALL dodawać wpis DEBUG z liczbą rekordów wysłanych i liczbą rekordów w pobranym pliku skrzynki oraz wpis WARN, gdy odpowiedzi eQSL nie da się odczytać, z krótkim fragmentem odpowiedzi bez danych logowania.

#### Scenario: Nieczytelna odpowiedź w Dzienniku
- **WHEN** eQSL zwraca stronę, z której nie da się odczytać wyniku wysyłki
- **THEN** Dziennik ma wpis WARN z nazwą eQSL i fragmentem odpowiedzi, bez hasła
