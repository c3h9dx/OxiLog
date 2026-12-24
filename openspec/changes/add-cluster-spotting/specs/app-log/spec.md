# Zmiana specyfikacji

## ADDED Requirements

### Requirement: Spoty w Dzienniku
OxiLog SHALL dodawać wpis INFO o każdym spocie przekazanym serwerowi DX Cluster, ze znakiem, częstotliwością i nazwą serwera, oraz wpis ERROR o każdym spocie, którego nie udało się przekazać, z tymi samymi danymi. Wpisy MUST mieć tę samą, przetłumaczoną treść co komunikat na pasku stanu albo w oknie Spot.

#### Scenario: Wysłany spot
- **WHEN** operator wysyła spot OK1ABC/P na 14062,0 kHz do serwera GB7DJK
- **THEN** Dziennik ma jeden wpis INFO ze znakiem, częstotliwością i nazwą serwera, o treści takiej jak na pasku stanu

#### Scenario: Niewysłany spot
- **GIVEN** otwarte okno Spot
- **WHEN** połączenie zrywa się przed przekazaniem spotu
- **THEN** Dziennik ma jeden wpis ERROR o treści takiej jak błąd w oknie i nie ma wpisu INFO o wysłaniu
