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

### Requirement: Wygląd listy wyboru operatora
W oknie Operator pozycje bez wyróżnienia SHALL mieć ten sam styl tła co niewybrana pozycja w oknie Dyplomy dla bieżącego motywu. Sąsiednie wiersze MUST być rozdzielone odstępem. Pozycja wskazana klawiaturą MUST być widocznie wyróżniona także po przewinięciu listy.

#### Scenario: Przewinięcie długiej listy
- **GIVEN** lista operatorów wymaga przewijania
- **WHEN** użytkownik przesuwa wyróżnienie poza aktualnie widoczne wiersze
- **THEN** wyróżniony wiersz przewija się do widoku, sąsiednie pozycje zachowują odstępy, a pole nowego znaku jest nadal widoczne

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
