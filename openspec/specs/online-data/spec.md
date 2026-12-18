# online-data Specification

## Purpose

Określa, jak program pobiera dane z internetu w tle (na przykład indeks K i SFI albo listę krajów DXCC), przechowuje ich lokalną kopię i działa bez dostępu do sieci.

## Requirements

### Requirement: Pobieranie danych w tle
Program SHALL pobierać dane z internetu samodzielnie, w tle, bez działania użytkownika: przy starcie, gdy lokalna kopia jest starsza niż odstęp odświeżania danego zbioru, a potem co ten odstęp. Pobieranie MUST NOT blokować pracy w oknach programu.

#### Scenario: Odświeżenie przy starcie
- **GIVEN** lokalna kopia indeksu K i SFI sprzed 5 godzin i odstęp odświeżania 3 godziny
- **WHEN** użytkownik uruchamia program z dostępem do internetu
- **THEN** program pobiera nowe dane, a w tym czasie można wpisywać QSO

#### Scenario: Świeża kopia przy starcie
- **GIVEN** lokalna kopia indeksu K i SFI sprzed 1 godziny i odstęp odświeżania 3 godziny
- **WHEN** użytkownik uruchamia program
- **THEN** program nie pobiera danych od razu, tylko po upływie 3 godzin od pobrania kopii

### Requirement: Lokalna kopia danych
Program SHALL zapisywać pobrane dane lokalnie, razem z chwilą pobrania, i używać tej kopii, gdy internet jest niedostępny albo pobieranie się nie powiodło. Nieudane pobranie MUST NOT usuwać ani psuć ostatniej poprawnej kopii.

#### Scenario: Start bez sieci
- **GIVEN** lokalna kopia indeksu K i SFI z wczoraj
- **WHEN** użytkownik uruchamia program bez dostępu do internetu
- **THEN** program pokazuje wartości z kopii, a gdy są stare, z oznaczeniem, że są nieaktualne

#### Scenario: Uszkodzona odpowiedź serwera
- **GIVEN** poprawna lokalna kopia indeksu K i SFI
- **WHEN** serwer zwraca odpowiedź, której nie da się odczytać
- **THEN** program zachowuje poprzednią kopię i ponawia próbę przy następnym odświeżeniu

### Requirement: Ponawianie po błędzie
Po nieudanym pobraniu program SHALL ponowić próbę po krótszym odstępie niż zwykły (co najwyżej 15 minut), a po kolejnych niepowodzeniach MUST wydłużać odstęp, nie przekraczając zwykłego odstępu odświeżania. Błędy pobierania MUST NOT wyświetlać okien z komunikatem.

#### Scenario: Chwilowy brak sieci
- **GIVEN** program uruchomiony bez sieci, odstęp odświeżania 3 godziny
- **WHEN** po 10 minutach sieć wraca
- **THEN** program pobiera dane najpóźniej 15 minut po pierwszej nieudanej próbie, bez komunikatów o błędzie

### Requirement: Wyłącznik pobierania z internetu
Karta Ogólne w Ustawieniach SHALL mieć ustawienie „Pobieraj dane z internetu”, domyślnie włączone. Gdy jest wyłączone, program MUST NOT łączyć się z żadnym serwerem w celu pobrania danych i MUST korzystać tylko z lokalnych kopii.

#### Scenario: Wyłączenie pobierania
- **GIVEN** włączone pobieranie danych z internetu
- **WHEN** użytkownik wyłącza je na karcie Ogólne
- **THEN** program przestaje pobierać dane, a okna pokazują ostatnie lokalne kopie

### Requirement: Zapytania bez danych użytkownika
Zapytania o dane z internetu SHALL NOT zawierać danych użytkownika ani logu: znaku, lokatora, nazwy stanowiska, operatora ani identyfikatorów kopii programu.

#### Scenario: Treść zapytania
- **GIVEN** aktywny Profil QSO ze znakiem SP9ABC i lokatorem KN09
- **WHEN** program pobiera indeks K i SFI
- **THEN** adres i nagłówki zapytania nie zawierają znaku SP9ABC, lokatora KN09 ani innych danych z logu i Ustawień
