# Zmiana specyfikacji

## MODIFIED Requirements

### Requirement: Przejście do definicji makra
Kliknięcie prawym przyciskiem myszy przycisku F1–F8 SHALL otworzyć Ustawienia na karcie Komunikaty, na wierzchu, z kursorem w widocznym polu treści tego komunikatu w zestawie Run albo S&P, który pokazuje New QSO. MUST działać z ustawioną i pustą treścią, przy każdej emisji i w obu trybach okien, także gdy Ustawienia są już otwarte, i MUST NOT niczego nadawać.

#### Scenario: Puste makro S&P
- **GIVEN** tryb Contest, S&P i pusta treść F7 w zestawie S&P
- **WHEN** operator klika przycisk F7 prawym przyciskiem myszy i wpisuje „AGN”
- **THEN** otwarta jest karta Komunikaty, wiersz F7 zestawu S&P jest widoczny, a jego treść to „AGN”
- **AND** po powrocie do New QSO przy emisji CW przycisk F7 jest aktywny

#### Scenario: Ustawienia otwarte na innej karcie
- **GIVEN** tryb wielookienkowy i okno Ustawienia na karcie CAT, zasłonięte przez okno główne
- **WHEN** operator klika prawym przyciskiem myszy przycisk F8 bez treści
- **THEN** okno Ustawienia jest na wierzchu na karcie Komunikaty, z kursorem w treści F8

#### Scenario: Makro z treścią
- **GIVEN** emisja CW, Run i ustawiona treść F1
- **WHEN** operator klika przycisk F1 prawym przyciskiem myszy
- **THEN** otwarta jest karta Komunikaty z kursorem w treści F1 zestawu Run, a program niczego nie nadaje
