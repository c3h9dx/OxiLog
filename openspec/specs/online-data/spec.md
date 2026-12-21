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
Program SHALL zapisywać pobrane dane lokalnie, razem z chwilą pobrania, i używać tej kopii, gdy internet jest niedostępny albo pobieranie się nie powiodło. Nieudane pobranie MUST NOT usuwać ani psuć ostatniej poprawnej kopii. Kopia, której nie da się odczytać (np. w poprzednim formacie), MUST być traktowana jak brak kopii.

#### Scenario: Start bez sieci
- **GIVEN** lokalna kopia indeksu K i SFI z wczoraj
- **WHEN** użytkownik uruchamia program bez dostępu do internetu
- **THEN** program pokazuje z kopii tylko wartości, które są jeszcze ważne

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

### Requirement: Wyłącznik łączenia z internetem
Karta Ogólne w Ustawieniach SHALL mieć ustawienie „Łącz się z internetem”, domyślnie włączone. Gdy jest wyłączone, program MUST NOT łączyć się z żadnym serwerem: ani w celu pobrania danych, ani z serwisami internetowymi. Program MUST wtedy korzystać tylko z lokalnych kopii danych.

#### Scenario: Wyłączenie pobierania
- **GIVEN** włączone łączenie z internetem
- **WHEN** użytkownik wyłącza je na karcie Ogólne
- **THEN** program przestaje pobierać dane i nie łączy się z żadnym serwisem, a okna pokazują ostatnie lokalne kopie

#### Scenario: Ponowne włączenie
- **GIVEN** wyłączone łączenie z internetem i lokalna kopia indeksu K i SFI starsza niż odstęp odświeżania
- **WHEN** użytkownik włącza łączenie z internetem
- **THEN** program pobiera nowe dane bez ponownego uruchamiania

### Requirement: Zapytania bez danych użytkownika
Zapytania pobierające zbiory danych (na przykład indeks K i SFI albo listę krajów DXCC) SHALL NOT zawierać danych użytkownika ani logu: znaku, lokatora, nazwy stanowiska, operatora ani identyfikatorów kopii programu. Połączenia z serwisami, które wymagają danych użytkownika, podlegają zasadom serwisów internetowych i nie są pobieraniem zbiorów danych.

#### Scenario: Treść zapytania
- **GIVEN** aktywny Profil QSO ze znakiem SP9ABC i lokatorem KN09
- **WHEN** program pobiera indeks K i SFI
- **THEN** adres i nagłówki zapytania nie zawierają znaku SP9ABC, lokatora KN09 ani innych danych z logu i Ustawień

### Requirement: Wpis o wyłączonym łączeniu z internetem
OxiLog SHALL dodać wpis INFO przy wyłączeniu i przy włączeniu ustawienia „Łącz się z internetem” oraz przy starcie programu z wyłączonym ustawieniem.

#### Scenario: Start bez łączenia z internetem
- **GIVEN** wyłączone ustawienie „Łącz się z internetem”
- **WHEN** program startuje
- **THEN** Dziennik ma wpis INFO, że łączenie z internetem jest wyłączone
