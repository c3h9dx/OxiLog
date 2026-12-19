# Delta specyfikacji

## Purpose

Określa wybór zawodów i dostępność Profili QSO przy przełączaniu z trybu Standard na Contest.

## ADDED Requirements

### Requirement: Automatyczny wybór zawodów z aktywnego profilu
Przy przełączeniu ze Standard na Contest program SHALL porównać niepusty `CONTEST_ID` aktywnego Profilu QSO z identyfikatorami w dostępnych definicjach, bez rozróżniania wielkości liter. Gdy pasuje dokładnie jedna definicja, program MUST wejść w te zawody z aktywnym profilem bez otwierania okna „Zawody”. W pozostałych przypadkach MUST otworzyć to okno i pozostać w trybie Standard do zatwierdzenia wyboru.

#### Scenario: Jedna pasująca definicja
- **GIVEN** aktywny profil ma identyfikator CQ-WW-CW, a jedna dostępna definicja podaje `cq-ww-cw`
- **WHEN** użytkownik przełącza na Contest
- **THEN** program wchodzi w CQ WW CW z tym samym profilem i bez okna wyboru

#### Scenario: Brak dopasowania
- **GIVEN** aktywny profil nie ma identyfikatora lub żadna dostępna definicja do niego nie pasuje
- **WHEN** użytkownik przełącza na Contest
- **THEN** program pokazuje okno „Zawody” i zachowuje tryb Standard do zatwierdzenia wyboru

#### Scenario: Kilka definicji o wspólnym identyfikatorze
- **GIVEN** dwie dostępne definicje mają identyfikator aktywnego profilu
- **WHEN** użytkownik przełącza na Contest
- **THEN** program pokazuje obie definicje do ręcznego wyboru

### Requirement: Filtrowanie profili w oknie zawodów
Po wybraniu zawodów w oknie „Zawody” lista istniejących Profili QSO SHALL zawierać wyłącznie profile z pasującym `CONTEST_ID`, bez rozróżniania wielkości liter. Program MUST sprawdzić zgodność także przy zatwierdzeniu istniejącego profilu. Opcja „Nowy profil” MUST być dostępna dla wybranych zawodów.

#### Scenario: Profile dla wybranych zawodów
- **GIVEN** log ma profile z identyfikatorami CQ-WW-CW, CQ-WW-SSB i profil z pustym identyfikatorem
- **WHEN** użytkownik wybiera CQ WW CW w oknie „Zawody”
- **THEN** lista pokazuje profile z CQ-WW-CW oraz opcję „Nowy profil”

#### Scenario: Zmiana zawodów unieważnia wybrany profil
- **GIVEN** w oknie „Zawody” wybrano CQ WW CW i pasujący profil
- **WHEN** użytkownik wybiera CQ WW SSB
- **THEN** lista pokazuje profile z CQ-WW-SSB, a profil CQ-WW-CW przestaje być zaznaczony i dostępny

#### Scenario: Brak pasujących profili
- **GIVEN** żaden profil w logu nie ma identyfikatora wybranych zawodów
- **WHEN** użytkownik rozwija listę profili
- **THEN** może wybrać utworzenie nowego profilu, który otrzyma identyfikator tych zawodów
