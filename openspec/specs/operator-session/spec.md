# operator-session Specification

## Purpose

Operator to osoba, która robi łączność. Jest cechą sesji przy stanowisku, a nie Profilu QSO, żeby przy zmianach operatorów, na przykład w zawodach, każde QSO wskazywało osobę, która je zrobiła.

## Requirements

### Requirement: Operator zapisywany w QSO
Każde zapisane QSO MUST otrzymać operatora, który był ustawiony w sesji w chwili zapisu. Gdy operator sesji jest pusty, QSO SHALL zostać zapisane bez operatora.

#### Scenario: QSO zapamiętuje operatora
- **GIVEN** operatorem sesji jest SP9ABC
- **WHEN** użytkownik zapisuje QSO
- **THEN** QSO ma operatora SP9ABC

#### Scenario: QSO bez operatora
- **GIVEN** operator sesji jest pusty
- **WHEN** użytkownik zapisuje QSO
- **THEN** program zapisuje QSO bez operatora

#### Scenario: Zmiana operatora nie zmienia zapisanych QSO
- **GIVEN** QSO zapisane przez operatora SP9ABC
- **WHEN** operator sesji zmienia się na SP9DEF
- **THEN** zapisane QSO nadal ma operatora SP9ABC

### Requirement: Operator niezależny od Profilu QSO
Operator sesji MUST NOT zależeć od Profilu QSO. Wybór lub zmiana aktywnego Profilu QSO SHALL NOT zmieniać operatora sesji.

#### Scenario: Zmiana Profilu QSO
- **GIVEN** operatorem sesji jest SP9ABC i aktywny jest Profil QSO „Domyślny”
- **WHEN** użytkownik wybiera Profil QSO „SOTA SP/BZ-001”
- **THEN** operatorem sesji nadal jest SP9ABC

### Requirement: Opcja multi-op
Ustawienia kopii programu SHALL zawierać opcję multi-op. Opcja dotyczy tylko tej kopii programu i MUST NOT być zapisywana w logu.

#### Scenario: Ustawienie dotyczy kopii programu
- **GIVEN** dwie kopie programu pracujące na tym samym logu
- **WHEN** użytkownik włącza multi-op w pierwszej kopii
- **THEN** w drugiej kopii opcja multi-op pozostaje bez zmian

### Requirement: Operator na początku sesji
Przy włączonej opcji multi-op program MUST na początku sesji otworzyć okno wyboru operatora, którego nie można anulować. Przy wyłączonej opcji multi-op sesja SHALL zaczynać się z pustym operatorem.

#### Scenario: Start z włączonym multi-op
- **GIVEN** włączona opcja multi-op
- **WHEN** użytkownik uruchamia program i otwiera log
- **THEN** program wymaga wyboru operatora, zanim pozwoli zapisać QSO

#### Scenario: Start z wyłączonym multi-op
- **GIVEN** wyłączona opcja multi-op
- **WHEN** użytkownik uruchamia program i otwiera log
- **THEN** operator sesji jest pusty, a program pozwala od razu zapisywać QSO

### Requirement: Zmiana operatora skrótem klawiszowym
Program SHALL otwierać okno zmiany operatora skrótem Ctrl+O (Windows, Linux) i Cmd+O (macOS), niezależnie od opcji multi-op. W oknie użytkownik SHALL móc wybrać operatora z listy znanych operatorów logu albo wpisać nowy znak.

#### Scenario: Zmiana operatora w zawodach
- **GIVEN** operatorem sesji jest SP9ABC
- **WHEN** użytkownik naciska Ctrl/Cmd+O i wybiera SP9DEF
- **THEN** operatorem sesji jest SP9DEF i kolejne QSO są zapisywane z operatorem SP9DEF

#### Scenario: Nowy operator
- **WHEN** użytkownik w oknie zmiany operatora wpisuje znak SP9GHI, którego nie ma na liście
- **THEN** SP9GHI zostaje operatorem sesji i pojawia się na liście znanych operatorów logu

### Requirement: Wybór braku operatora
Przy wyłączonej opcji multi-op okno zmiany operatora SHALL zawierać pozycję „brak operatora”, która ustawia pusty operator sesji. Przy włączonej opcji multi-op okno MUST NOT zawierać tej pozycji.

#### Scenario: Powrót do pustego operatora
- **GIVEN** wyłączona opcja multi-op i operatorem sesji jest SP9ABC
- **WHEN** użytkownik naciska Ctrl/Cmd+O i wybiera „brak operatora”
- **THEN** operator sesji jest pusty

#### Scenario: Multi-op wymaga operatora
- **GIVEN** włączona opcja multi-op
- **WHEN** użytkownik otwiera okno zmiany operatora
- **THEN** okno nie zawiera pozycji „brak operatora”

### Requirement: Zmiany operatora nie można anulować
Okno zmiany operatora MUST NOT dać się zamknąć bez wyboru: bez przycisku anulowania, klawisza Esc ani zamknięcia okna. Użytkownik MAY wybrać tego samego operatora (albo „brak operatora”), który był ustawiony wcześniej, ale MUST zrobić to jawnie.

#### Scenario: Próba anulowania
- **GIVEN** otwarte okno zmiany operatora
- **WHEN** użytkownik naciska Esc albo próbuje zamknąć okno
- **THEN** okno pozostaje otwarte, a program nie pozwala zapisać QSO, dopóki użytkownik nie dokona wyboru

#### Scenario: Świadomy wybór tego samego operatora
- **GIVEN** operatorem sesji jest SP9ABC i otwarte jest okno zmiany operatora
- **WHEN** użytkownik jawnie wybiera SP9ABC
- **THEN** okno się zamyka, a operatorem sesji pozostaje SP9ABC
