# Spec Delta

## ADDED Requirements

### Requirement: Zmiana profilu QSO wysłanego do Club Log
Gdy użytkownik wybierze w Edycji QSO inny Profil QSO, a efektywny znak stacji QSO ze stanem Club Log „wysłane” się przez to zmieni, program SHALL zapisać stan „zmienione po wysłaniu” i dodać wpis INFO jak przy zmianie pola łączności. Zmiana profilu bez zmiany znaku stacji MUST NOT zmieniać stanu Club Log. Stan Club Log ustawiony przez użytkownika w tej samej edycji MUST mieć pierwszeństwo. Stany LoTW i eQSL MUST pozostać bez zmian.

#### Scenario: Profil z innym znakiem
- **GIVEN** QSO z DL1ABC o 12:34 UTC 2026-12-01 ze stanem Club Log „wysłane”, w profilu ze znakiem SP9ABC
- **WHEN** użytkownik przenosi je do profilu ze znakiem SP9ABC/P
- **THEN** QSO ma stan Club Log „zmienione po wysłaniu”, a Dziennik ma wpis INFO `QSO with DL1ABC at 2026-12-01 12:34 UTC was changed after upload to Club Log`

#### Scenario: Profil z tym samym znakiem
- **GIVEN** QSO ze stanem Club Log „wysłane” w profilu ze znakiem SP9ABC
- **WHEN** użytkownik przenosi je do innego profilu ze znakiem SP9ABC
- **THEN** QSO ma nadal stan Club Log „wysłane”
