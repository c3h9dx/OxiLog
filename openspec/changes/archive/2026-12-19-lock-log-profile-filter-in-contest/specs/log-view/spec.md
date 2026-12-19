# Delta specyfikacji

## MODIFIED Requirements

### Requirement: Log w trybie Contest
Po wejściu w tryb Contest okno Log SHALL filtrować po profilu zawodów i pokazywać kolumny numerów oraz wymiany nadanej i odebranej. Do wyjścia z trybu Contest filtr Profilu QSO MUST być zablokowany, także dla polecenia czyszczenia filtrów. Po powrocie do trybu Standard program MUST przywrócić filtry i kolumny sprzed wejścia.

#### Scenario: Filtr po wejściu w zawody
- **GIVEN** log z QSO z profili „Dom” i „CQWW CW 2026”
- **WHEN** użytkownik wchodzi w tryb Contest z profilem „CQWW CW 2026”
- **THEN** okno Log pokazuje tylko QSO z „CQWW CW 2026” z kolumnami numerów i wymiany

#### Scenario: Zablokowany filtr profilu
- **GIVEN** tryb Contest z profilem „CQWW CW 2026”
- **WHEN** użytkownik otwiera filtry okna Log
- **THEN** wybór Profilu QSO pokazuje „CQWW CW 2026” i jest nieaktywny

#### Scenario: Czyszczenie filtrów w zawodach
- **GIVEN** tryb Contest z profilem „CQWW CW 2026” oraz ustawiony filtr pasma 20M i tekst wyszukiwania
- **WHEN** użytkownik wybiera polecenie czyszczenia filtrów
- **THEN** lista pokazuje wszystkie QSO z „CQWW CW 2026”, a filtr Profilu QSO pozostaje ustawiony na ten profil

#### Scenario: Powrót do trybu Standard
- **GIVEN** przed wejściem w zawody filtr Profilu QSO ustawiony na „Dom”, a w trybie Contest dodatkowo filtr pasma 40M
- **WHEN** użytkownik przełącza na tryb Standard
- **THEN** filtr Profilu QSO wskazuje „Dom”, filtra pasma nie ma, a wybór Profilu QSO jest znów aktywny
