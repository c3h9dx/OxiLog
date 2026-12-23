# Zmiany specyfikacji

## MODIFIED Requirements

### Requirement: Zmiany operatora nie można anulować
Okno zmiany operatora MUST NOT dać się zamknąć bez wyboru. Przy wyłączonej opcji multi-op Esc w oknie Operator SHALL jawnie wybrać „brak operatora” i po przyjęciu wyboru zamknąć dialog. Przy włączonej opcji multi-op Esc MUST pozostawić dialog otwarty. Użytkownik MAY jawnie wybrać tę samą pozycję, która była ustawiona wcześniej.

#### Scenario: Próba anulowania
- **GIVEN** otwarte okno zmiany operatora przy włączonej opcji multi-op
- **WHEN** użytkownik naciska Esc albo próbuje zamknąć okno, także przyciskiem w pasku tytułu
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
- **GIVEN** tryb wielookienkowy, dialog Operator jest widoczny w swoim oknie, a okno Log ma fokus
- **WHEN** użytkownik naciska Esc w oknie Log
- **THEN** dialog Operator pozostaje otwarty i operator sesji pozostaje bez zmian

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
- **GIVEN** tryb wielookienkowy, okno Log jest aktywne, a dialog Operator jest widoczny w swoim oknie
- **WHEN** użytkownik naciska skrót ze strzałką lub Enter w oknie Log
- **THEN** dialog Operator nie zmienia wyróżnienia ani nie zatwierdza wyboru

### Requirement: Kursor w oknie Operator
Po otwarciu okna Operator, niezależnie od przyczyny, kursor SHALL być w polu nowego operatora, a okno programu, w którym jest to pole, MUST być aktywne. Ponowne użycie skrótu zmiany operatora przy otwartym oknie Operator MUST zrobić to samo i MUST NOT zmieniać wpisanego znaku ani wyróżnienia na liście.

#### Scenario: Skrót z innego okna
- **GIVEN** tryb wielookienkowy i aktywne okno Log zasłaniające okno główne
- **WHEN** użytkownik naciska Ctrl/Cmd+O i po pokazaniu się okna Operator wpisuje SP9GHI
- **THEN** pole nowego operatora zawiera SP9GHI

#### Scenario: Ponowny skrót
- **GIVEN** otwarte okno Operator z wpisanym SP9G, a użytkownik przeszedł do okna Log
- **WHEN** użytkownik naciska Ctrl/Cmd+O
- **THEN** okno Operator jest znów aktywne, kursor jest w polu nowego operatora, a pole nadal zawiera SP9G

#### Scenario: Włączenie multi-op w Ustawieniach
- **GIVEN** tryb wielookienkowy, sesja bez operatora i aktywne okno Ustawienia
- **WHEN** użytkownik włącza opcję multi-op
- **THEN** okno Operator pokazuje się na wierzchu, a kursor jest w polu nowego operatora

#### Scenario: Tryb jednookienkowy
- **GIVEN** tryb jednookienkowy i kursor w filtrze logu
- **WHEN** użytkownik naciska Ctrl/Cmd+O i po pokazaniu się okna Operator wpisuje SP9GHI
- **THEN** znak trafia do pola nowego operatora, a filtr logu się nie zmienia
