# Spec Delta

## MODIFIED Requirements

### Requirement: Nawigacja klawiaturą po operatorach
W aktywnym oknie Operator, przy zmianie operatora lub na początku sesji multi-op, Cmd+↑/↓ na macOS i Ctrl+↑/↓ na Windows i Linuksie SHALL przesuwać wyróżnienie o jedną pozycję w kolejności widocznej listy. Na krańcach listy wyróżnienie SHALL zawijać się: ↓ na ostatniej pozycji przechodzi na pierwszą, a ↑ na pierwszej na ostatnią. Wyróżnienie MUST pozostawać widoczne. Nawigacja MUST zachować operatora sesji do chwili zatwierdzenia.

#### Scenario: Pierwsze wyróżnienie
- **GIVEN** otwarte okno Operator z niepustą listą i bez wyróżnienia
- **WHEN** użytkownik po raz pierwszy naciska skrót z ↓ lub ↑
- **THEN** ↓ wyróżnia pierwszą pozycję, a ↑ ostatnią

#### Scenario: Zawijanie na krańcach listy
- **GIVEN** otwarte okno Operator z listą SP9ABC, SP9DEF i pozycją „brak operatora”
- **WHEN** przy wyróżnionej pozycji „brak operatora” użytkownik naciska skrót z ↓
- **THEN** wyróżnienie przechodzi na SP9ABC
- **AND** kolejny skrót z ↑ wyróżnia znów „brak operatora”

#### Scenario: Przeskok na długiej liście
- **GIVEN** lista operatorów wymaga przewijania i wyróżniona jest ostatnia pozycja
- **WHEN** użytkownik naciska skrót z ↓
- **THEN** wyróżniona jest pierwsza pozycja i lista przewija się tak, że jest ona widoczna

#### Scenario: Opcja braku operatora
- **GIVEN** wyłączona opcja multi-op i widoczna pozycja „brak operatora”
- **WHEN** użytkownik przesuwa wyróżnienie w dół od ostatniego znaku i naciska Enter
- **THEN** zatwierdza pozycję „brak operatora”

#### Scenario: Pusta lista operatorów w multi-op
- **GIVEN** otwarte okno Operator na początku sesji multi-op i brak znanych znaków
- **WHEN** użytkownik naciska dowolny skrót nawigacji
- **THEN** lista nie zyskuje wyróżnienia i nadal można wpisać operatora
