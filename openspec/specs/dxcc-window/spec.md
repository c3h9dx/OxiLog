# dxcc-window Specification

## Purpose

Określa okno DXCC, które dla stacji wpisanej w New QSO pokazuje jej kraj DXCC, stan zrobienia i potwierdzenia tego kraju na pasmach i w grupach emisji oraz to, czy kraj, strefa albo referencja są dla użytkownika nowe.

## Requirements

### Requirement: Okno DXCC
Program SHALL udostępniać okno DXCC, które MUST dać się otworzyć i zamknąć z menu Okno i które MUST działać w trybie jednookienkowym i wielookienkowym tak jak pozostałe okna robocze.

#### Scenario: Otwarcie okna DXCC
- **GIVEN** program uruchomiony
- **WHEN** użytkownik wybiera DXCC z menu Okno
- **THEN** program pokazuje okno DXCC, a po ponownym uruchomieniu okno jest otwarte w tym samym miejscu

### Requirement: Kraj stacji z New QSO
Okno DXCC SHALL pokazywać dla znaku wpisanego w New QSO kraj DXCC, główny prefiks, kontynent oraz strefy CQ i ITU i MUST nadążać za wpisywaniem znaku. Dla pustego znaku albo znaku bez kraju okno MUST to pokazać zamiast danych kraju.

#### Scenario: Wpisanie znaku
- **GIVEN** otwarte okna New QSO i DXCC
- **WHEN** użytkownik wpisuje znak JA1ABC
- **THEN** okno DXCC pokazuje Japonię, prefiks JA, kontynent AS i strefy CQ i ITU

### Requirement: Grupy emisji
Na potrzeby stanu DXCC program SHALL przypisywać emisję QSO do jednej z grup: CW (CW), fonia (SSB, AM, FM i emisje głosu cyfrowego) albo cyfrowe (pozostałe emisje, na przykład FT8, FT4, RTTY, PSK31).

#### Scenario: FT8 jako cyfrowe
- **GIVEN** QSO z JA1ABC na 20M w FT8
- **WHEN** program ustala stan Japonii na 20M
- **THEN** Japonia jest zrobiona na 20M w grupie cyfrowych, a nie w CW ani w fonii

### Requirement: Stan kraju na pasmach i w emisjach
Okno DXCC SHALL pokazywać tabelę pasm (wierszami) i grup emisji (kolumnami) dla kraju wpisanej stacji; każda komórka MUST mieć stan: brak QSO, zrobione (jest QSO) albo potwierdzone (jest QSO z potwierdzeniem LoTW albo kartą QSL). Stan MUST dotyczyć wszystkich QSO bieżącego logu z tym krajem, nie tylko QSO z wpisanym znakiem.

#### Scenario: Kraj zrobiony i potwierdzony
- **GIVEN** log z QSO z JA1XYZ na 20M w CW potwierdzonym przez LoTW oraz z JA2XYZ na 40M w CW bez potwierdzenia
- **WHEN** użytkownik wpisuje w New QSO znak JA1ABC
- **THEN** tabela pokazuje Japonię jako potwierdzoną na 20M w CW, zrobioną na 40M w CW, a pozostałe komórki bez QSO

### Requirement: Potwierdzenia eQSL w stanie DXCC
Okno DXCC SHALL mieć ustawienie „licz eQSL jako potwierdzenie”, domyślnie wyłączone i zapamiętywane lokalnie. Gdy jest włączone, QSO potwierdzone tylko przez eQSL MUST liczyć się jako potwierdzone.

#### Scenario: Włączenie eQSL
- **GIVEN** QSO z JA1XYZ na 20M w CW potwierdzone tylko przez eQSL
- **WHEN** użytkownik włącza „licz eQSL jako potwierdzenie” i wpisuje JA1ABC
- **THEN** komórka 20M CW pokazuje stan potwierdzone

### Requirement: Wyróżnienie nowości
Okno DXCC SHALL wyróżniać, czy dla wpisanej stacji i pasma oraz emisji z New QSO jest to: nowy kraj (brak QSO z tym krajem), nowy kraj na paśmie, nowy kraj w grupie emisji, nowa strefa CQ. Gdy żadne z nich nie zachodzi, okno MUST NOT pokazywać wyróżnienia.

#### Scenario: Nowe pasmo
- **GIVEN** log z QSO z Japonią tylko na 20M, w New QSO pasmo 40M
- **WHEN** użytkownik wpisuje znak JA1ABC
- **THEN** okno DXCC wyróżnia „nowy kraj na paśmie”, ale nie „nowy kraj”

### Requirement: Nowe referencje
Gdy w New QSO wpisano referencję korespondenta (SOTA, POTA, WWFF albo IOTA), okno DXCC SHALL pokazywać dla każdej z nich, czy w bieżącym logu jest już QSO z tą referencją, i wyróżniać referencję nową.

#### Scenario: Nowy szczyt SOTA
- **GIVEN** log bez QSO z referencją SOTA OK/KR-001
- **WHEN** użytkownik wpisuje w New QSO referencję SOTA korespondenta OK/KR-001
- **THEN** okno DXCC wyróżnia OK/KR-001 jako nową referencję SOTA

### Requirement: Aktualność stanu
Stan w oknie DXCC SHALL uwzględniać QSO zapisane, zmienione i potwierdzone w czasie pracy, bez ręcznego odświeżania. Dla logu ze 100 000 QSO pokazanie stanu dla nowego znaku MUST trwać krócej niż 0,5 s.

#### Scenario: Zapis QSO z nowym krajem
- **GIVEN** okno DXCC wyróżnia Japonię jako nowy kraj
- **WHEN** użytkownik zapisuje QSO z JA1ABC i wpisuje kolejny znak JA2ABC
- **THEN** okno DXCC pokazuje Japonię jako zrobioną na paśmie i w emisji zapisanego QSO i nie wyróżnia nowego kraju

### Requirement: Reguła dopasowania w podglądzie DXCC
Przy rozpoznanym znaku okno DXCC SHALL wskazywać, czy Country Files dopasował pełny znak czy prefiks, oraz podawać dopasowaną wartość. Jeżeli pełny znak zmienia podmiot względem dopasowania prefiksowego, okno MUST pokazać również podmiot wynikający z prefiksu jako informację pomocniczą. Wyświetlane strefy i podmiot główny MUST pochodzić z reguły użytej do zapisu.

#### Scenario: Prefiks wskazuje Alaskę, pełny znak USA
- **GIVEN** Country Files ma prefiks KL dla Alaski i dokładny wyjątek KL7AR dla USA
- **WHEN** operator dopisuje AR do wpisanego KL7
- **THEN** okno pokazuje USA jako wynik, wyróżnia źródło „pełny znak KL7AR” i podaje Alaskę jako wynik z prefiksu KL
- **AND** strefy CQ i ITU pochodzą z dokładnego wpisu, a nie z prefiksu

#### Scenario: Dopasowanie części znaku łamanego
- **WHEN** operator wpisuje DL/SP9ABC/P i lista dopasowuje prefiks DL
- **THEN** podgląd pokazuje Niemcy i wskazuje prefiks DL jako podstawę rozpoznania

### Requirement: Aktywna lista Country Files w oknie DXCC
Okno DXCC SHALL pokazywać nazwę źródła odpowiedniego dla aktywnego trybu pracy. Zmiana trybu MUST automatycznie odświeżyć nazwę i bieżący wynik. Etykieta MUST pozostawać widoczna przy pustym znaku i braku dopasowania, a przy braku listy MUST wskazywać niedostępność tego źródła.

#### Scenario: Źródło widoczne po zmianie trybu
- **GIVEN** otwarte okno DXCC w trybie Standard i obie listy są dostępne
- **WHEN** operator przełącza na Contest
- **THEN** etykieta zmienia się z Big CTY na CTY, a wynik dla wpisanego znaku jest obliczany z CTY bez ręcznego odświeżenia

#### Scenario: Brak Big CTY
- **GIVEN** aktywny tryb Standard i brak poprawnej kopii Big CTY
- **WHEN** operator otwiera okno DXCC
- **THEN** okno wskazuje Big CTY jako niedostępne źródło dla bieżącego trybu
