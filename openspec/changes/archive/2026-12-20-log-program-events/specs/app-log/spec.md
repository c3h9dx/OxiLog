# Spec Delta

## ADDED Requirements

### Requirement: Start i zamknięcie programu w Dzienniku
Przy starcie HLog SHALL dodać wpis INFO z wersją programu, katalogiem danych i trybem pracy. Przy zamknięciu programu HLog SHALL dodać wpis INFO.

#### Scenario: Start programu
- **WHEN** operator uruchamia HLog
- **THEN** pierwszy wpis programu w Dzienniku podaje wersję, katalog danych i tryb pracy

### Requirement: Połączenia z serwerami i urządzeniami w Dzienniku
HLog SHALL dodawać wpisy o zmianach stanu połączeń z DX Clusterem, radiem przez rigctld i nasłuchu WSJT-X. Łączenie, połączenie i rozłączenie przez operatora MUST być wpisem INFO z nazwą lub adresem i portem. Utrata połączenia, nieudane połączenie i odrzucone polecenie radia MUST być wpisem WARN, a nieudany nasłuch WSJT-X wpisem ERROR z przyczyną. Ponowienia bez zmiany stanu MUST NOT dodawać wpisów.

#### Scenario: Utrata połączenia z clusterem
- **GIVEN** HLog jest połączony z serwerem clustera
- **WHEN** serwer zamyka połączenie
- **THEN** Dziennik ma wpis WARN o utracie połączenia z nazwą serwera, a po ponownym połączeniu wpis INFO

#### Scenario: Radio niedostępne
- **GIVEN** włączone sterowanie radiem i rigctld nie działa
- **WHEN** program próbuje się połączyć kilka razy
- **THEN** Dziennik ma jeden wpis WARN o nieudanym połączeniu z adresem i portem, a nie wpis po każdej próbie

#### Scenario: Zajęty port WSJT-X
- **GIVEN** inny program używa portu UDP ustawionego dla WSJT-X
- **WHEN** operator włącza integrację z WSJT-X
- **THEN** Dziennik ma wpis ERROR z numerem portu i przyczyną

### Requirement: Tryb pracy, profil i operator w Dzienniku
HLog SHALL dodawać wpis INFO przy zmianie trybu pracy (z nazwą zawodów przy wejściu w Contest), aktywnego Profilu QSO (z nazwą profilu) i operatora sesji (ze znakiem albo informacją o braku operatora). Nieudane przywrócenie sesji zawodów, po którym program wraca do trybu Standard, MUST być wpisem WARN.

#### Scenario: Wejście w zawody
- **WHEN** operator wchodzi w zawody CQ WW CW z profilem „CQ WW”
- **THEN** Dziennik ma wpis INFO o przejściu do trybu Contest z nazwą zawodów i profilu

#### Scenario: Zmiana operatora
- **WHEN** operator wybiera SP9DEF w oknie Operator
- **THEN** Dziennik ma wpis INFO o zmianie operatora sesji na SP9DEF

### Requirement: Nieoczekiwane błędy w Dzienniku
Nieoczekiwany błąd programu (panika wątku) SHALL dodać wpis ERROR z opisem i miejscem błędu, wypisany także na konsolę.

#### Scenario: Panika wątku tła
- **WHEN** wątek tła kończy się nieoczekiwanym błędem
- **THEN** Dziennik i konsola mają wpis ERROR z opisem i miejscem błędu
