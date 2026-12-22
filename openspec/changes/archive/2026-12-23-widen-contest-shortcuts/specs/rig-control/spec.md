# Spec Delta

## MODIFIED Requirements

### Requirement: Przerwanie nadawania
W trybie Contest Esc SHALL przerywać nadawany komunikat CW w tym samym zasięgu co pozostałe skróty zawodów (qso-entry, „Zasięg skrótów zawodów”) i MUST NOT robić przy tym nic więcej. Poza tym zasięgiem oraz gdy nic nie jest nadawane, Esc MUST działać jak dotąd: czyści pola łączności w New QSO albo zamyka okno dialogowe.

#### Scenario: Przerwanie CQ
- **GIVEN** radio nadaje komunikat F1
- **WHEN** użytkownik naciska Esc
- **THEN** radio przestaje nadawać, a pola łączności pozostają bez zmian

#### Scenario: Przerwanie z innego okna
- **GIVEN** tryb wielookienkowy, radio nadaje komunikat F1, znak DL1ABC w New QSO i aktywne okno Log
- **WHEN** użytkownik naciska Esc
- **THEN** radio przestaje nadawać, a znak DL1ABC zostaje w polu

#### Scenario: Otwarte okno dialogowe
- **GIVEN** tryb jednookienkowy, radio nadaje komunikat F1 i otwarte Ustawienia
- **WHEN** użytkownik naciska Esc
- **THEN** Ustawienia się zamykają, a radio nadaje dalej; następny Esc przerywa nadawanie
