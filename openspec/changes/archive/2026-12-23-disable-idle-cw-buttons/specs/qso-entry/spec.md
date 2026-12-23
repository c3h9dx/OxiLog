# Spec Delta

## ADDED Requirements

### Requirement: Przejście do definicji makra
Kliknięcie prawym przyciskiem myszy przycisku F1–F8 SHALL otworzyć Ustawienia na karcie Komunikaty, na wierzchu, z kursorem w widocznym polu treści tego komunikatu w zestawie Run albo S&P, który pokazuje New QSO. MUST działać z ustawioną i pustą treścią, przy każdej emisji i w obu trybach okien, także gdy Ustawienia są już otwarte, i MUST NOT niczego nadawać.

#### Scenario: Puste makro S&P
- **GIVEN** tryb Contest, S&P i pusta treść F7 w zestawie S&P
- **WHEN** operator klika przycisk F7 prawym przyciskiem myszy i wpisuje „AGN”
- **THEN** otwarta jest karta Komunikaty, wiersz F7 zestawu S&P jest widoczny, a jego treść to „AGN”
- **AND** po powrocie do New QSO przy emisji CW przycisk F7 jest aktywny

#### Scenario: Ustawienia otwarte na innej karcie
- **GIVEN** tryb wielookienkowy i okno Ustawienia na karcie Radio, zasłonięte przez okno główne
- **WHEN** operator klika prawym przyciskiem myszy przycisk F8 bez treści
- **THEN** okno Ustawienia jest na wierzchu na karcie Komunikaty, z kursorem w treści F8

#### Scenario: Makro z treścią
- **GIVEN** emisja CW, Run i ustawiona treść F1
- **WHEN** operator klika przycisk F1 prawym przyciskiem myszy
- **THEN** otwarta jest karta Komunikaty z kursorem w treści F1 zestawu Run, a program niczego nie nadaje

## MODIFIED Requirements

### Requirement: Przyciski makr CW w New QSO
W trybie Contest okno New QSO SHALL pokazywać przyciski F1–F8 bezpośrednio pod kontrolkami formularza. Każdy przycisk MUST pokazywać numer klawisza i skonfigurowaną etykietę aktywnego zestawu Run lub S&P. Przycisk MUST być aktywny tylko wtedy, gdy emisja w New QSO to CW, a treść komunikatu nie jest pusta. Kliknięcie aktywnego przycisku MUST wysłać ten sam komunikat CW co odpowiadający mu klawisz i MUST NOT zapisywać QSO.

#### Scenario: Wysłanie makra z bieżącego zestawu
- **GIVEN** tryb Contest, emisja CW i ustawione różne etykiety oraz treści F1 dla Run i S&P
- **WHEN** operator przełącza na S&P i klika przycisk F1
- **THEN** przycisk pokazuje etykietę S&P, a program wysyła komunikat z tego zestawu

#### Scenario: Emisja inna niż CW
- **GIVEN** tryb Contest i ustawione treści F1–F8
- **WHEN** emisja w New QSO zmienia się z CW na SSB, także po przestrojeniu radia
- **THEN** wszystkie przyciski F1–F8 są nieaktywne, a po powrocie na CW znów aktywne

#### Scenario: Puste makro
- **GIVEN** emisja CW, treść F7 złożona z samych odstępów w zestawie Run i ustawiona w zestawie S&P
- **WHEN** operator przełącza Run i S&P
- **THEN** przycisk F7 jest nieaktywny w Run, także z ustawioną etykietą, i aktywny w S&P

#### Scenario: Klawisz przy innej emisji
- **GIVEN** tryb Contest i emisja SSB
- **WHEN** operator naciska klawisz F1
- **THEN** program niczego nie nadaje i pokazuje, że komunikaty wymagają emisji CW
