# Spec Delta

## ADDED Requirements

### Requirement: Pierwszeństwo definicji użytkownika
Program SHALL czytać definicje najpierw z paczki, a potem z katalogu użytkownika, i pokazywać je na jednej liście. Definicje MUST być rozpoznawane po nazwie pliku: poprawny plik użytkownika MUST w całości zastąpić definicję z paczki o tej samej nazwie pliku, a plik o innej nazwie MUST dodać osobne zawody. Plik użytkownika z błędem MUST NOT usuwać definicji z paczki o tej samej nazwie.

#### Scenario: Zmieniona definicja z paczki
- **GIVEN** paczka z plikiem `sp-dx.ron` i plik `sp-dx.ron` w katalogu użytkownika ze zmienioną nazwą zawodów „SP DX klubowy”
- **WHEN** użytkownik przełącza na tryb Contest
- **THEN** lista zawiera „SP DX klubowy” i nie zawiera SP DX z paczki, a pozostałe zawody z paczki są bez zmian

#### Scenario: Dodatkowe zawody
- **GIVEN** paczka z sześcioma definicjami i plik `sp9-sprint.ron` w katalogu użytkownika
- **WHEN** użytkownik przełącza na tryb Contest
- **THEN** lista zawiera siedem zawodów, w tym „SP9 Sprint”

#### Scenario: Błąd w pliku zastępującym
- **GIVEN** paczka z plikiem `sp-dx.ron` i plik `sp-dx.ron` z błędem składni w katalogu użytkownika
- **WHEN** program wczytuje definicje
- **THEN** program pokazuje nazwę pliku i opis błędu, a na liście jest SP DX z paczki

#### Scenario: Powrót do definicji z paczki
- **GIVEN** plik `sp-dx.ron` użytkownika zastępuje definicję z paczki
- **WHEN** użytkownik usuwa ten plik i uruchamia program ponownie
- **THEN** lista zawiera SP DX z paczki

### Requirement: Definicje w paczkach programu
Każda paczka programu (`OxiLog.app` dla macOS, AppImage dla Linuksa oraz `.zip` i `.msi` dla Windows) SHALL zawierać wszystkie pliki definicji zawodów z repozytorium. Program MUST szukać ich w miejscu wyznaczonym względem własnego pliku, niezależnie od bieżącego katalogu. Budowanie w GitHub Actions MUST kończyć się błędem, gdy w paczce brakuje którejkolwiek definicji.

#### Scenario: Pierwsze uruchomienie z paczki
- **GIVEN** pobrana paczka i komputer bez katalogu danych OxiLog
- **WHEN** użytkownik otwiera log i przełącza na tryb Contest
- **THEN** lista zawodów zawiera SP DX, CQ WW DX CW, CQ WW DX SSB, ARRL DX CW, ARRL DX SSB i IARU HF

#### Scenario: Uruchomienie z innego katalogu
- **GIVEN** rozpakowane archiwum `.zip` dla Windows
- **WHEN** użytkownik uruchamia `oxilog.exe`, gdy bieżącym katalogiem jest katalog domowy
- **THEN** lista zawodów zawiera definicje z archiwum

#### Scenario: Nowa definicja w repozytorium
- **GIVEN** do repozytorium dodano plik kolejnych zawodów
- **WHEN** GitHub Actions buduje paczki
- **THEN** każda paczka zawiera ten plik bez zmiany konfiguracji pakowania

### Requirement: Katalog użytkownika z definicjami
Katalogiem użytkownika z definicjami zawodów SHALL być `contests` w katalogu danych programu, poza katalogiem `cache` z kopiami danych z internetu. Program MUST NOT czytać dawnego katalogu `cache/contests` ani zmieniać jego plików.

#### Scenario: Pliki w dawnym katalogu
- **GIVEN** plik „SP9 Sprint” jest tylko w `cache/contests`
- **WHEN** program startuje
- **THEN** zawodów „SP9 Sprint” nie ma na liście, a plik zostaje na miejscu bez zmian

## MODIFIED Requirements

### Requirement: Definicje zawodów w plikach
Program SHALL czytać definicje zawodów wyłącznie z plików tekstowych, po jednym pliku na zawody, z paczki programu i z katalogu użytkownika. Program MUST NOT zawierać definicji zawodów w kodzie, MUST NOT zapisywać, zmieniać ani przywracać plików w żadnym z tych miejsc i MUST NOT pozwalać edytować definicji w interfejsie.

#### Scenario: Własne zawody
- **GIVEN** użytkownik dodał w katalogu `contests` plik z definicją zawodów „SP9 Sprint”
- **WHEN** użytkownik uruchamia program i wybiera tryb Contest
- **THEN** lista zawodów zawiera „SP9 Sprint”

#### Scenario: Usunięty plik
- **GIVEN** użytkownik usunął z katalogu `contests` plik „SP9 Sprint”, którego nie ma w paczce
- **WHEN** program startuje ponownie
- **THEN** zawodów „SP9 Sprint” nie ma na liście, a katalog nie dostaje żadnego pliku

### Requirement: Błędy i brak definicji
Plik definicji z błędem SHALL być pominięty, a program MUST pokazać jego nazwę i opis błędu i działać z pozostałymi definicjami. Brak katalogu z paczki albo katalogu użytkownika MUST NOT być błędem. Gdy żadne z tych miejsc nie zawiera poprawnej definicji, okno wyboru zawodów MUST pokazać ścieżkę katalogu użytkownika i informację, że definicje trzeba do niego skopiować, a program MUST zostać w trybie Standard.

#### Scenario: Błąd w pliku definicji
- **GIVEN** plik definicji z błędem składni
- **WHEN** program startuje
- **THEN** program pokazuje nazwę pliku i opis błędu, a pozostałe zawody są dostępne

#### Scenario: Brak definicji
- **GIVEN** program uruchomiony bez paczki i pusty albo nieistniejący katalog `contests`
- **WHEN** użytkownik przełącza na tryb Contest
- **THEN** okno pokazuje ścieżkę katalogu użytkownika i informację o kopiowaniu definicji, a program zostaje w trybie Standard

### Requirement: Definicje w repozytorium
Projekt SHALL zawierać pliki definicji SP DX, CQ WW DX (CW i SSB), ARRL International DX (CW i SSB) i IARU HF Championship, zgodne z aktualnymi regulaminami. Te same pliki MUST trafiać do paczek programu i MUST dawać się skopiować do katalogu użytkownika `contests`, żeby je zmienić albo używać ich bez paczki.

#### Scenario: Skopiowane definicje
- **GIVEN** program uruchomiony bez paczki, a użytkownik skopiował pliki definicji z projektu do katalogu `contests`
- **WHEN** użytkownik przełącza na tryb Contest
- **THEN** lista zawodów zawiera SP DX, CQ WW DX CW, CQ WW DX SSB, ARRL DX CW, ARRL DX SSB i IARU HF
