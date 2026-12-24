# Zmiany specyfikacji: contests

## ADDED Requirements

### Requirement: Polecenie „Nowe zawody…” w menu Contest
Menu Contest SHALL zawierać pozycję „Nowe zawody…” bezpośrednio pod przełącznikiem trybu, aktywną tylko przy otwartym logu. Polecenie MUST otwierać okno „Nowe zawody” z listą zawodów w trybie Standard i w trybie Contest, bez automatycznego wyboru zawodów z aktywnego profilu.

#### Scenario: Aktywny profil pasuje do zawodów
- **GIVEN** tryb Standard i aktywny profil z identyfikatorem CQ-WW-CW
- **WHEN** operator wybiera „Nowe zawody…”
- **THEN** program pokazuje okno „Nowe zawody” bez wybranych zawodów i zostaje w trybie Standard

#### Scenario: Polecenie bez otwartego logu
- **GIVEN** program bez otwartego logu
- **WHEN** operator otwiera menu Contest
- **THEN** pozycja „Nowe zawody…” jest nieaktywna

#### Scenario: Brak definicji
- **GIVEN** nie ma żadnej poprawnej definicji zawodów
- **WHEN** operator wybiera „Nowe zawody…”
- **THEN** okno podaje ścieżkę katalogu użytkownika na definicje, a tryb pracy się nie zmienia

### Requirement: Nowy profil dla nowych zawodów
Zatwierdzenie okna „Nowe zawody” SHALL zawsze tworzyć nowy Profil QSO, aktywować go i włączać tryb Contest z wybranymi zawodami. Okno MUST NOT pokazywać istniejących profili. Profil MUST dostać dane stacji z aktywnego profilu i `CONTEST_ID` z definicji. Bez aktywnego profilu okno MUST wymagać znaku stacji.

#### Scenario: Te same zawody drugi raz
- **GIVEN** log z profilem „CQ WW DX CW 2026”, który ma 120 QSO, i zapamiętaną sesją tych zawodów
- **WHEN** operator wybiera „Nowe zawody…”, wskazuje CQ WW DX CW i zatwierdza
- **THEN** powstaje drugi profil z identyfikatorem CQ-WW-CW, numeracja zaczyna się od 1, a dotychczasowy profil i jego QSO się nie zmieniają

#### Scenario: Bez aktywnego profilu
- **GIVEN** log bez aktywnego Profilu QSO
- **WHEN** operator wybiera zawody w oknie „Nowe zawody”
- **THEN** okno pokazuje pole znaku stacji, a „Rozpocznij” jest nieaktywne, dopóki znak jest pusty

#### Scenario: Anulowanie
- **GIVEN** tryb Contest z profilem „CQ WW DX CW 2026”
- **WHEN** operator otwiera okno „Nowe zawody” i je anuluje
- **THEN** program zostaje w tych samych zawodach z tym samym profilem i nie tworzy nowego

#### Scenario: Błąd utworzenia profilu
- **GIVEN** tryb Contest i otwarte okno „Nowe zawody”
- **WHEN** zapis nowego profilu się nie udaje
- **THEN** program pokazuje błąd, okno pozostaje otwarte, a dotychczasowe zawody trwają

### Requirement: Proponowana nazwa nowego profilu zawodów
Po wybraniu zawodów program SHALL proponować dla nowego profilu nazwę złożoną z nazwy zawodów i bieżącego roku UTC. Gdy profil o tej nazwie już istnieje, program MUST dodać pierwszy wolny numer, począwszy od 2. Operator MUST móc zmienić nazwę.

#### Scenario: Nazwa zajęta
- **GIVEN** rok 2026 i log z profilem „CQ WW DX CW 2026”
- **WHEN** operator wybiera CQ WW DX CW w oknie „Nowe zawody”
- **THEN** proponowana nazwa to „CQ WW DX CW 2026 2”

### Requirement: Przejście między zawodami bez trybu Standard
Rozpoczęcie nowych zawodów w trybie Contest SHALL zastąpić dotychczasowe zawody bez przechodzenia przez tryb Standard. Późniejsze wyjście z trybu Contest MUST przywrócić profil, filtry i sortowanie sprzed wejścia w pierwsze z tych zawodów.

#### Scenario: Drugie zawody i powrót
- **GIVEN** operator wszedł z profilu „Dom”, z filtrem pasma 40M w oknie Log, w zawody CQ WW DX CW
- **WHEN** poleceniem „Nowe zawody…” rozpoczyna SP DX Contest, a potem przełącza na tryb Standard
- **THEN** aktywny jest profil „Dom”, a okno Log ma filtr pasma 40M bez filtra profilu zawodów

#### Scenario: Okno Log po zmianie zawodów
- **GIVEN** tryb Contest z zawodami CQ WW DX CW
- **WHEN** operator rozpoczyna SP DX Contest poleceniem „Nowe zawody…”
- **THEN** okno Log filtruje po nowym profilu, a wynik, duplikaty i mnożniki dotyczą SP DX Contest

### Requirement: Jedno okno wyboru zawodów
Program SHALL mieć najwyżej jedno okno wyboru zawodów. „Nowe zawody…” przy otwartym oknie MUST przenieść je na wierzch jako okno „Nowe zawody” z zachowanym wyborem zawodów. Przełącznik trybu przy otwartym oknie MUST tylko przenieść je na wierzch, bez zmiany trybu. W trakcie tworzenia profilu okno MUST NOT zmieniać rodzaju.

#### Scenario: Skrót przy otwartym oknie
- **GIVEN** tryb Contest i otwarte okno „Nowe zawody”
- **WHEN** operator naciska Ctrl+L
- **THEN** okno jest na wierzchu, a program zostaje w trybie Contest

#### Scenario: Zmiana rodzaju okna
- **GIVEN** okno „Zawody” z wybranym CQ WW DX CW i istniejącym profilem
- **WHEN** operator wybiera „Nowe zawody…”
- **THEN** okno ma tytuł „Nowe zawody”, nadal wybrane CQ WW DX CW i nie pokazuje istniejących profili
