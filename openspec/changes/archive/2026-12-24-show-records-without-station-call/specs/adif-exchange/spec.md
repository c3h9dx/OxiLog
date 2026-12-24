# Zmiany specyfikacji: adif-exchange

## MODIFIED Requirements

### Requirement: Brak znaku stacji w Auto odrzuca cały plik
Przed przyjęciem pliku Auto MUST sprawdzić STATION_CALLSIGN we wszystkich rekordach, również pomijanych później jako duplikaty. Brak lub pusty znak w dowolnym rekordzie MUST odrzucić cały import z informacją o polu, liczbie takich rekordów i numerze pierwszego z nich. Odmowa i błąd zapisu MUST pozostawić liczbę QSO i profili bez zmian.

#### Scenario: Ostatni rekord bez znaku stacji
- **GIVEN** pierwszy rekord wymaga nowego profilu, a ostatni zawiera CALL i OPERATOR, lecz nie STATION_CALLSIGN
- **WHEN** operator rozpoczyna Auto
- **THEN** program zgłasza brak STATION_CALLSIGN w ostatnim rekordzie, zapisuje błąd ERROR i nie zapisuje żadnego profilu ani QSO

#### Scenario: Kilka rekordów bez znaku stacji
- **GIVEN** plik ze 100 rekordami, w którym rekord 17 nie ma STATION_CALLSIGN, a rekord 40 ma to pole puste
- **WHEN** operator rozpoczyna Auto
- **THEN** okno i wpis ERROR w Dzienniku podają 2 rekordy bez STATION_CALLSIGN i numer 17, a okno ma przycisk „Pokaż problematyczne (2)”

#### Scenario: Ponowienie ze wskazaniem profilu
- **WHEN** operator ponawia import tego samego poprawnego poza brakiem STATION_CALLSIGN pliku, wskazując profil
- **THEN** import przyjmuje rekordy zgodnie ze zwykłymi regułami walidacji i duplikatów, a brakujący znak stacji pochodzi ze wskazanego profilu

## ADDED Requirements

### Requirement: Problematyczne wpisy po odmowie importu Auto
Gdy Auto odrzuca cały plik z powodu braku znaku stacji, komunikat o odmowie SHALL mieć przycisk „Pokaż problematyczne (N)”. Problematycznymi wpisami MUST być wtedy tylko rekordy bez znaku stacji, w kolejności z pliku, a komentarz każdego MUST podawać jego numer i brak STATION_CALLSIGN. Zamknięcie okna wpisów wraca do komunikatu. Przy innych błędach importu przycisku MUST NOT być.

#### Scenario: Rekordy bez znaku stacji
- **GIVEN** komunikat o odmowie importu Auto, w którym rekordy 17 i 40 nie mają znaku stacji, a rekord 50 nie ma emisji
- **WHEN** użytkownik naciska „Pokaż problematyczne (2)”
- **THEN** okno pokazuje rekordy 17 i 40 ze wszystkimi polami z pliku i komentarzami o braku STATION_CALLSIGN

#### Scenario: Powrót do komunikatu
- **GIVEN** okno problematycznych wpisów otwarte z komunikatu o odmowie
- **WHEN** użytkownik naciska Esc
- **THEN** zamyka się tylko to okno, a komunikat i przycisk są nadal widoczne

#### Scenario: Inny błąd importu
- **WHEN** import kończy się błędem zapisu do bazy albo plik nie jest plikiem ADIF
- **THEN** okno pokazuje błąd bez przycisku „Pokaż problematyczne”
