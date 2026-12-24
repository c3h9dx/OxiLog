# Spec Delta

## Purpose

Określa, jak otwarty log PostgreSQL pokazuje zmiany zapisane przez inne kopie programu i inne programy, bez ponownego otwierania logu.

## ADDED Requirements

### Requirement: Zmiany innych stacji na żywo
Przy działającym połączeniu QSO dodane, zmienione albo usunięte w bazie przez inną kopię programu lub inny program SHALL pojawić się w otwartym logu bez działania użytkownika, najpóźniej po 3 sekundach. To samo MUST dotyczyć Profili QSO i listy operatorów.

#### Scenario: Nowe QSO drugiej stacji
- **GIVEN** stacje A i B z otwartym tym samym logiem
- **WHEN** operator stacji A zapisuje QSO z DL1ABC
- **THEN** okno Log stacji B pokazuje to QSO najpóźniej po 3 sekundach

#### Scenario: Usunięte QSO
- **GIVEN** stacje A i B z otwartym tym samym logiem i QSO z DL1ABC
- **WHEN** operator stacji A usuwa to QSO
- **THEN** QSO znika z okna Log stacji B

#### Scenario: Zmiana z innego programu
- **WHEN** inny program zmienia w bazie imię korespondenta w QSO
- **THEN** otwarty log pokazuje nowe imię

### Requirement: Zestawienia po cudzej zmianie
Cudza zmiana SHALL odświeżyć liczbę QSO, duplikaty, stan i wynik zawodów, mnożniki, DXCC i dyplomy tak samo jak własna.

#### Scenario: Duplikat z drugiej stacji
- **GIVEN** stacje A i B w tych samych zawodach i profilu
- **WHEN** stacja A zapisuje DL1ABC na 20M, a operator stacji B wpisuje potem DL1ABC na 20M
- **THEN** New QSO stacji B pokazuje duplikat

### Requirement: Praca operatora przy cudzej zmianie
Cudza zmiana MUST NOT zmieniać wpisu w New QSO, otwartego okna edycji, zaznaczenia ani miejsca przewinięcia listy, ani przenosić fokusu. Okno Last QSO SHALL nadal pokazywać QSO według swoich dotychczasowych zasad.

#### Scenario: Wpis w trakcie cudzego zapisu
- **GIVEN** operator stacji B wpisał w New QSO znak OK1XYZ
- **WHEN** stacja A zapisuje QSO
- **THEN** wpis OK1XYZ i miejsce kursora się nie zmieniają

#### Scenario: Edytowane QSO usunięte
- **GIVEN** operator stacji B edytuje QSO, które stacja A właśnie usunęła
- **WHEN** operator stacji B zapisuje edycję
- **THEN** program podaje, że QSO już nie ma, i nie tworzy go ponownie

### Requirement: Aktywny profil usunięty przez inną stację
Gdy inna stacja usunie Profil QSO aktywny w tej kopii programu, program SHALL przejść w stan bez aktywnego profilu i pokazać komunikat z nazwą usuniętego profilu.

#### Scenario: Usunięty profil
- **GIVEN** stacja B z aktywnym profilem „SOTA”
- **WHEN** stacja A usuwa profil „SOTA”
- **THEN** stacja B nie ma aktywnego profilu i pokazuje komunikat z nazwą „SOTA”

### Requirement: Duża liczba zmian naraz
Import albo inna zmiana wielu rekordów SHALL pojawić się w innych kopiach programu jako całość po jej zakończeniu. Okna MUST działać w czasie odświeżania.

#### Scenario: Import na drugiej stacji
- **GIVEN** stacje A i B z otwartym tym samym logiem
- **WHEN** stacja A importuje plik ADIF z 20 000 QSO
- **THEN** stacja B po zakończeniu importu pokazuje wszystkie te QSO, a w trakcie odświeżania można pisać w New QSO
