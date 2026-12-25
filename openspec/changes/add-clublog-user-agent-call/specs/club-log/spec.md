# Spec Delta

## ADDED Requirements

### Requirement: Znak właściciela tokenu w zapytaniach
Każde zapytanie do Club Log SHALL mieć nagłówek `User-Agent` w postaci `OxiLog/<wersja> (<znak>)`, ze znakiem właściciela tokenu z Ustawień wielkimi literami, niezależnie od znaków stacji QSO. Program MUST NOT wysyłać do Club Log żadnego zapytania bez tego znaku. Zapytania do innych serwisów MUST NOT zawierać tego znaku w `User-Agent`.

#### Scenario: Wysyłka QSO innego znaku stacji
- **GIVEN** znak właściciela tokenu `sp9abc` i QSO do wysłania ze znakiem stacji SP9ABC/P
- **WHEN** użytkownik wysyła oczekujące QSO do Club Log
- **THEN** zapytanie ma `User-Agent` `OxiLog/<wersja> (SP9ABC)`, a QSO trafia do logu SP9ABC/P

#### Scenario: Znak w Dzienniku
- **GIVEN** uruchomienie z `--debug` i znak właściciela tokenu SP9ABC
- **WHEN** użytkownik wysyła oczekujące QSO do Club Log
- **THEN** wpis DEBUG z zapytaniem ma `User-Agent: OxiLog/<wersja> (SP9ABC)` i `Authorization: Bearer <hidden>`

#### Scenario: Inny serwis
- **GIVEN** włączone Club Log i eQSL oraz znak właściciela tokenu SP9ABC
- **WHEN** program łączy się z eQSL
- **THEN** zapytanie ma `User-Agent` `OxiLog/<wersja>`

## MODIFIED Requirements

### Requirement: Konto Club Log
Karta Serwisy w Ustawieniach SHALL mieć sekcję Club Log z przełącznikiem, tokenem API i znakiem właściciela tokenu. Token jest sekretem. Gdy brakuje tokenu albo poprawnego znaku, polecenia Club Log MUST być niedostępne, a sekcja SHALL wskazać, czego brakuje. Poprawny znak MUST mieć co najmniej 3 znaki, tylko litery A–Z, cyfry i `/`, w tym literę i cyfrę. Program MUST NOT prosić o hasło konta Club Log ani o znak logu.

#### Scenario: Brak tokenu
- **GIVEN** włączony Club Log bez tokenu
- **WHEN** użytkownik otwiera menu Synchronizacja
- **THEN** polecenie „Wyślij oczekujące do Club Log” jest niedostępne, a sekcja Club Log wskazuje brak tokenu

#### Scenario: Brak znaku właściciela
- **GIVEN** otwarty log i włączony Club Log z tokenem, bez znaku właściciela
- **WHEN** użytkownik otwiera menu Synchronizacja
- **THEN** polecenia Club Log są niedostępne, a sekcja Club Log wskazuje brak znaku

#### Scenario: Wpisanie znaku
- **GIVEN** otwarty log i włączony Club Log z tokenem, bez znaku właściciela
- **WHEN** użytkownik wpisuje w Ustawieniach znak SP9ABC
- **THEN** polecenia Club Log są dostępne bez ponownego uruchomienia programu

#### Scenario: Niepoprawny znak
- **GIVEN** włączony Club Log z tokenem
- **WHEN** użytkownik wpisuje jako znak właściciela `SP9ABC (dom)`
- **THEN** polecenia Club Log są niedostępne, a sekcja Club Log wskazuje niepoprawny znak
