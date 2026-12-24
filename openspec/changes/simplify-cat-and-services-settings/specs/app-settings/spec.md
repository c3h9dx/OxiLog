# Zmiana specyfikacji

## MODIFIED Requirements

### Requirement: Kategorie Ustawień na kartach
Okno Ustawień SHALL dzielić ustawienia na kategorie przełączane kartami u góry okna. Karty MUST być w kolejności: Ogólne, Profile QSO, CAT, Cluster, Pasma i emisje, Komunikaty, Serwisy. Nowe funkcje programu MAY dodawać własne karty, które działają tak samo jak pozostałe.

#### Scenario: Przełączenie kategorii
- **GIVEN** otwarte okno Ustawień na karcie Ogólne
- **WHEN** użytkownik wybiera kartę Profile QSO
- **THEN** okno pokazuje zarządzanie Profilami QSO, a karta Profile QSO jest oznaczona jako wybrana

#### Scenario: Pierwsze otwarcie Ustawień
- **WHEN** użytkownik pierwszy raz po uruchomieniu programu otwiera Ustawienia
- **THEN** okno ma siedem kart, a wybrana jest pierwsza z nich, Ogólne

### Requirement: Wygląd zakładek Ustawień
Zakładki kart SHALL być w jednym rzędzie, bez tła, z podkreśloną wybraną zakładką. W domyślnym rozmiarze okna wszystkie MUST być widoczne w całości, w każdym języku interfejsu. Gdy okno jest za wąskie, rząd MUST przewijać się w poziomie, a nie zawijać.

#### Scenario: Wybrana zakładka
- **WHEN** użytkownik wybiera kartę CAT
- **THEN** podkreślona jest tylko zakładka CAT

#### Scenario: Zwężone okno
- **GIVEN** osobne okno Ustawień węższe niż rząd zakładek
- **WHEN** użytkownik przewija rząd w poziomie
- **THEN** może wybrać kartę Serwisy, a zakładki są nadal w jednym rzędzie

### Requirement: Niezapisane zmiany Profilu QSO
Przed wyborem innego profilu, rozpoczęciem nowego i zamknięciem Ustawień program SHALL zapytać, czy odrzucić niezapisane zmiany profilu, z odpowiedziami „Tak” i „Nie”. „Nie”, także klawiszem Esc, MUST zostawić zmiany i pokazany profil. Przejście na inną kartę MUST zachować zmiany bez pytania. Bez zmian program MUST NOT pytać.

#### Scenario: Odrzucenie zmian
- **GIVEN** zmieniony i niezapisany lokator profilu „Dom”
- **WHEN** użytkownik klika na liście „SOTA” i odpowiada „Tak”
- **THEN** po prawej są pola profilu „SOTA”, a „Dom” ma poprzedni lokator

#### Scenario: Powrót do edycji
- **GIVEN** zmieniony i niezapisany lokator profilu „Dom”
- **WHEN** użytkownik zamyka Ustawienia i odpowiada „Nie”
- **THEN** Ustawienia pozostają otwarte, a pole ma wpisany lokator

#### Scenario: Inna karta
- **GIVEN** zmieniony i niezapisany lokator profilu „Dom”
- **WHEN** użytkownik przechodzi na kartę CAT i wraca
- **THEN** program nie pyta, a pole ma wpisany lokator

#### Scenario: Cofnięta zmiana
- **GIVEN** pole lokatora zmienione i przywrócone ręcznie do zapisanej wartości
- **WHEN** użytkownik klika na liście inny profil
- **THEN** program pokazuje ten profil bez pytania
