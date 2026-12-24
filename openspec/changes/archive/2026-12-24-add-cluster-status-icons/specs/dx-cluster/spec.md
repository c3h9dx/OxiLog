# Zmiana specyfikacji

## MODIFIED Requirements

### Requirement: Połączenie z serwerem DX Cluster
Program SHALL łączyć się po TCP z serwerami z karty Cluster, także z kilkoma naraz, i logować się na każdym znakiem logowania tego serwera, a gdy jest pusty, znakiem stacji aktywnego Profilu QSO. Okno Cluster MUST pokazywać stan połączenia każdego serwera (łączenie, połączone, brak połączenia, rozłączony) i MUST pozwalać połączyć się i rozłączyć ręcznie z każdym serwerem osobno.

#### Scenario: Połączenie i logowanie
- **GIVEN** serwer `dxc.example.org:7300` ze znakiem logowania SP9ABC
- **WHEN** użytkownik łączy się z tym serwerem z okna Cluster
- **THEN** program loguje się znakiem SP9ABC, a okno pokazuje przy tym serwerze ikonkę połączenia i zaczyna pokazywać spoty

#### Scenario: Dwa serwery naraz
- **GIVEN** na karcie Cluster serwer SOTA i serwer DXSpider
- **WHEN** użytkownik łączy się z oboma
- **THEN** okno pokazuje oba jako połączone, a tabela zawiera spoty z obu serwerów, przy czym ten sam spot otrzymany z obu jest na liście raz

#### Scenario: Rozłączenie jednego serwera
- **GIVEN** połączenie z dwoma serwerami
- **WHEN** użytkownik rozłącza jeden z nich
- **THEN** drugi pozostaje połączony, a program nie łączy się ponownie z rozłączonym

#### Scenario: Brak znaku do logowania
- **GIVEN** serwer bez znaku logowania i brak aktywnego Profilu QSO
- **WHEN** użytkownik próbuje się z nim połączyć
- **THEN** program nie łączy się i wskazuje, że trzeba podać znak logowania na karcie Cluster

## ADDED Requirements

### Requirement: Ikonka stanu serwera
Okno Cluster SHALL pokazywać stan włączonego serwera ikonką obok nazwy, o innym kształcie dla każdego stanu: połączony, łączenie, brak połączenia z ponawianiem. Dymek nad ikonką MUST podawać stan słowami. Wyłączony serwer MUST mieć tylko puste pole wyboru, bez ikonki. Zmiana stanu MUST NOT przesuwać pozostałych elementów paska.

#### Scenario: Przebieg łączenia
- **GIVEN** wyłączony serwer SOTA bez ikonki
- **WHEN** użytkownik zaznacza SOTA, a serwer przyjmuje połączenie
- **THEN** obok nazwy jest najpierw pusty pomarańczowy okrąg, a potem pełna zielona kropka, i żadna nazwa na pasku nie zmienia położenia

#### Scenario: Zerwane połączenie w pasku
- **GIVEN** połączone serwery SOTA i GB7DJK
- **WHEN** serwer SOTA zamyka połączenie
- **THEN** SOTA ma czerwony trójkąt z wykrzyknikiem, a GB7DJK nadal zieloną kropkę

#### Scenario: Stan słowami
- **GIVEN** serwer, z którym program ponawia łączenie
- **WHEN** użytkownik wskazuje jego ikonkę kursorem
- **THEN** dymek mówi, że połączenia brak i program je ponawia
