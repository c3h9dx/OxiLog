# Spec Delta

## ADDED Requirements

### Requirement: Tryb offline w Dzienniku
OxiLog SHALL dodawać po angielsku wpis WARN przy przejściu w tryb offline i wpis INFO przy powrocie do pracy z serwerem, z nazwą bazy. Nieudane próby połączenia w trybie offline MUST być wpisami DEBUG. Otwarcie logu z lokalnej kopii MUST być wpisem WARN z czasem ostatniej aktualizacji kopii.

#### Scenario: Przerwa w pracy
- **WHEN** program traci połączenie z `sp9abc_dom`, trzy próby się nie udają, a czwarta się udaje
- **THEN** Dziennik ma jeden wpis WARN `PostgreSQL: working offline with sp9abc_dom` i jeden wpis INFO `PostgreSQL: back online with sp9abc_dom`

### Requirement: Wysyłka bufora w Dzienniku
Po wysłaniu bufora OxiLog SHALL dodać wpis INFO z liczbą wysłanych i odrzuconych QSO. Każde odrzucone QSO MUST mieć wpis WARN ze znakiem, czasem i przyczyną, a odtworzony Profil QSO wpis WARN z nazwą. Zapis QSO do bufora MUST być wpisem DEBUG, a błąd zapisu bufora na dysku wpisem ERROR.

#### Scenario: Częściowo odrzucony bufor
- **GIVEN** 3 czekające QSO, z których serwer odrzuca QSO z DL1ABC
- **WHEN** program wysyła bufor
- **THEN** Dziennik ma wpis INFO `PostgreSQL: sent 2 buffered QSO(s), 1 rejected` i wpis WARN z DL1ABC i przyczyną

### Requirement: Cudze zmiany w Dzienniku
Odebrane zmiany innych stacji SHALL dawać wpisy DEBUG z liczbą i rodzajem zmian, a wczytanie całego logu od nowa wpis DEBUG z przyczyną. Zwykłe zmiany innych stacji MUST NOT dawać wpisów na wyższym poziomie.

#### Scenario: QSO drugiej stacji
- **GIVEN** uruchomienie bez `--debug`
- **WHEN** inna stacja zapisuje 50 QSO
- **THEN** Dziennik nie ma nowych wpisów o tych QSO
