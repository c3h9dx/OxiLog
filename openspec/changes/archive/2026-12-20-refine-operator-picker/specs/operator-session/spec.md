# Spec Delta

## MODIFIED Requirements

### Requirement: Zmiany operatora nie można anulować
Okno zmiany operatora MUST NOT dać się zamknąć bez wyboru. Przy wyłączonej opcji multi-op Esc w oknie Operator SHALL jawnie wybrać „brak operatora” i po przyjęciu wyboru zamknąć dialog. Przy włączonej opcji multi-op Esc MUST pozostawić dialog otwarty. Użytkownik MAY jawnie wybrać tę samą pozycję, która była ustawiona wcześniej.

#### Scenario: Próba anulowania
- **GIVEN** otwarte okno zmiany operatora przy włączonej opcji multi-op
- **WHEN** użytkownik naciska Esc albo próbuje zamknąć okno
- **THEN** okno pozostaje otwarte, a program nie pozwala zapisać QSO, dopóki użytkownik nie dokona wyboru

#### Scenario: Świadomy wybór tego samego operatora
- **GIVEN** operatorem sesji jest SP9ABC i otwarte jest okno zmiany operatora
- **WHEN** użytkownik jawnie wybiera SP9ABC
- **THEN** okno się zamyka, a operatorem sesji pozostaje SP9ABC

#### Scenario: Esc wybiera brak operatora
- **GIVEN** otwarty dialog Operator, wyłączona opcja multi-op i aktywny operator SP9ABC
- **WHEN** użytkownik naciska Esc, także gdy wyróżnił inny znak lub edytuje pole nowego znaku
- **THEN** po zaakceptowaniu wyboru dialog się zamyka, operator sesji jest pusty i kolejne QSO są zapisywane bez operatora
- **AND** poprzednie QSO zachowują swoich operatorów

#### Scenario: Esc działa tylko w oknie Operator
- **GIVEN** dialog Operator jest widoczny w oknie głównym, a osobne okno Log ma fokus
- **WHEN** użytkownik naciska Esc w oknie Log
- **THEN** dialog Operator pozostaje otwarty i operator sesji pozostaje bez zmian

## ADDED Requirements

### Requirement: Wygląd listy wyboru operatora
W oknie Operator pozycje bez wyróżnienia SHALL mieć ten sam styl tła co niewybrana pozycja w oknie Dyplomy dla bieżącego motywu. Sąsiednie wiersze MUST być rozdzielone odstępem. Pozycja wskazana klawiaturą MUST być widocznie wyróżniona także po przewinięciu listy.

#### Scenario: Przewinięcie długiej listy
- **GIVEN** lista operatorów wymaga przewijania
- **WHEN** użytkownik przesuwa wyróżnienie poza aktualnie widoczne wiersze
- **THEN** wyróżniony wiersz przewija się do widoku, sąsiednie pozycje zachowują odstępy, a pole nowego znaku jest nadal widoczne
