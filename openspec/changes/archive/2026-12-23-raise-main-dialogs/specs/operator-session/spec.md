# Spec Delta

## ADDED Requirements

### Requirement: Kursor w oknie Operator
Po otwarciu okna Operator, niezależnie od przyczyny, kursor SHALL być w polu nowego operatora, a okno programu, w którym jest to pole, MUST być aktywne. Ponowne użycie skrótu zmiany operatora przy otwartym oknie Operator MUST zrobić to samo i MUST NOT zmieniać wpisanego znaku ani wyróżnienia na liście.

#### Scenario: Skrót z innego okna
- **GIVEN** tryb wielookienkowy i aktywne okno Log zasłaniające okno główne
- **WHEN** użytkownik naciska Ctrl/Cmd+O i po pokazaniu się okna Operator wpisuje SP9GHI
- **THEN** pole nowego operatora zawiera SP9GHI

#### Scenario: Ponowny skrót
- **GIVEN** otwarte okno Operator z wpisanym SP9G, a użytkownik przeszedł do okna Log
- **WHEN** użytkownik naciska Ctrl/Cmd+O
- **THEN** okno główne jest znów aktywne, kursor jest w polu nowego operatora, a pole nadal zawiera SP9G

#### Scenario: Włączenie multi-op w Ustawieniach
- **GIVEN** tryb wielookienkowy, sesja bez operatora i aktywne okno Ustawienia
- **WHEN** użytkownik włącza opcję multi-op
- **THEN** okno główne z oknem Operator wychodzi na wierzch, a kursor jest w polu nowego operatora

#### Scenario: Tryb jednookienkowy
- **GIVEN** tryb jednookienkowy i kursor w filtrze logu
- **WHEN** użytkownik naciska Ctrl/Cmd+O i po pokazaniu się okna Operator wpisuje SP9GHI
- **THEN** znak trafia do pola nowego operatora, a filtr logu się nie zmienia
