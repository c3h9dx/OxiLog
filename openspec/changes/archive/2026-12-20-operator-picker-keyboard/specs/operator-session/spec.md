# Spec Delta

## ADDED Requirements

### Requirement: Nawigacja klawiaturą po operatorach
W aktywnym oknie Operator, przy zmianie operatora lub na początku sesji multi-op, Cmd+↑/↓ na macOS i Ctrl+↑/↓ na Windows i Linuksie SHALL przesuwać wyróżnienie o jedną pozycję w kolejności widocznej listy. Wyróżnienie MUST pozostawać widoczne. Nawigacja MUST zachować operatora sesji do chwili zatwierdzenia.

#### Scenario: Pierwsze wyróżnienie i koniec listy
- **GIVEN** otwarte okno Operator z niepustą listą i bez wyróżnienia
- **WHEN** użytkownik po raz pierwszy naciska skrót z ↓ lub ↑
- **THEN** ↓ wyróżnia pierwszą pozycję, a ↑ ostatnią
- **AND** dalsze ruchy zatrzymują się na krańcach listy, bez zawijania

#### Scenario: Opcja braku operatora
- **GIVEN** wyłączona opcja multi-op i widoczna pozycja „brak operatora”
- **WHEN** użytkownik przesuwa wyróżnienie w dół od ostatniego znaku i naciska Enter
- **THEN** zatwierdza pozycję „brak operatora”

#### Scenario: Pusta lista operatorów w multi-op
- **GIVEN** otwarte okno Operator na początku sesji multi-op i brak znanych znaków
- **WHEN** użytkownik naciska dowolny skrót nawigacji
- **THEN** lista nie zyskuje wyróżnienia i nadal można wpisać operatora

### Requirement: Zatwierdzanie operatora Enterem
Enter w aktywnym oknie Operator SHALL zatwierdzać wyróżnioną pozycję. Bez wyróżnienia MUST zatwierdzać niepusty znak z pola nowego operatora. Edycja pola SHALL zdejmować wyróżnienie listy. Bez wyróżnienia i bez wpisanego znaku okno MUST pozostać otwarte. Wybór przyciskiem jest nadal dostępny.

#### Scenario: Zatwierdzenie wyróżnienia z fokusem w polu tekstowym
- **GIVEN** fokus znajduje się w polu nowego operatora
- **WHEN** użytkownik wyróżnia pozycję SP9DEF skrótem nawigacji i naciska Enter
- **THEN** program zatwierdza SP9DEF dokładnie raz i po przyjęciu wyboru zamyka okno Operator

#### Scenario: Powrót do wpisywania znaku
- **GIVEN** wyróżniona pozycja SP9DEF
- **WHEN** użytkownik wpisuje nowy znak SP9GHI i naciska Enter
- **THEN** program zatwierdza SP9GHI

#### Scenario: Enter bez wyboru
- **GIVEN** brak wyróżnienia i puste pole nowego operatora
- **WHEN** użytkownik naciska Enter
- **THEN** okno Operator pozostaje otwarte i żaden operator nie zostaje zatwierdzony

#### Scenario: Inne okno ma fokus
- **GIVEN** osobne okno Log jest aktywne, a dialog Operator jest widoczny w oknie głównym
- **WHEN** użytkownik naciska skrót ze strzałką lub Enter w oknie Log
- **THEN** dialog Operator nie zmienia wyróżnienia ani nie zatwierdza wyboru
