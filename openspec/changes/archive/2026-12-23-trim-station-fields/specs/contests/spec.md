# Spec Delta

## ADDED Requirements

### Requirement: Moc w grupie nadawanej
W zawodach, w których stacja nadaje moc, program SHALL zostawić ten składnik grupy nadawanej pusty, dopóki operator go nie wpisze. Po zapisie QSO wpisana wartość MUST zostać na kolejne QSO do wyjścia z zawodów, wejścia w nie ponownie, zmiany zawodów albo zamknięcia programu.

#### Scenario: Pierwsze QSO w ARRL DX
- **GIVEN** stacja z Polski, aktywne zawody ARRL DX CW, grupa nadawana jeszcze niewpisana
- **WHEN** operator otwiera New QSO
- **THEN** pole grupy nadawanej jest puste

#### Scenario: Kolejne QSO
- **GIVEN** zapisane QSO w ARRL DX CW z grupą nadawaną 100
- **WHEN** operator wpisuje kolejny znak
- **THEN** pole grupy nadawanej zawiera 100
