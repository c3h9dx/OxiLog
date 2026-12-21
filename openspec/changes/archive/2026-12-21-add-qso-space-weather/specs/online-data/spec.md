## MODIFIED Requirements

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
