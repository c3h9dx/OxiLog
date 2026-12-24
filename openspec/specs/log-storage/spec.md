# log-storage Specification

## Purpose

Określa, jak użytkownik tworzy i otwiera log oraz jak log jest związany ze swoim backendem (bazą danych), tak żeby dane dało się w przyszłości przenosić między logami i synchronizować.

## Requirements

### Requirement: Tworzenie logu z wyborem backendu
Program SHALL pozwalać utworzyć nowy log i przy jego tworzeniu wymagać wyboru backendu. Dla backendu SQLite aplikacja MUST proponować plik `log.oxilog`.

#### Scenario: Utworzenie logu SQLite
- **WHEN** użytkownik tworzy nowy log i wybiera backend SQLite
- **THEN** program tworzy pusty log w wybranym pliku bazy SQLite i otwiera go do pracy

#### Scenario: Backend nie jest wybierany domyślnie bez wiedzy użytkownika
- **WHEN** użytkownik tworzy nowy log
- **THEN** program pokazuje wybór backendu, zanim log zostanie utworzony

### Requirement: Backend logu jest stały
Backend wybrany przy tworzeniu logu MUST pozostać przypisany do tego logu na zawsze. Program SHALL NOT oferować zmiany backendu istniejącego logu.

#### Scenario: Brak zmiany backendu
- **WHEN** użytkownik przegląda ustawienia istniejącego logu SQLite
- **THEN** program pokazuje backend logu jako informację, bez możliwości jego zmiany

### Requirement: Otwieranie istniejącego logu
Program SHALL pozwalać otworzyć istniejący log i pracować na jego QSO i Profilach QSO.

#### Scenario: Ponowne otwarcie logu
- **GIVEN** log SQLite z zapisanymi QSO i Profilami QSO
- **WHEN** użytkownik zamyka program i otwiera ten log ponownie
- **THEN** wszystkie QSO i Profile QSO są dostępne w niezmienionej postaci

### Requirement: Globalnie unikalne identyfikatory rekordów
Każde QSO i każdy Profil QSO MUST otrzymać przy utworzeniu identyfikator globalnie unikalny, niezależny od logu i backendu. Identyfikator MUST pozostać niezmienny przez cały czas życia rekordu.

#### Scenario: Identyfikatory nie kolidują między logami
- **GIVEN** dwa niezależnie utworzone logi
- **WHEN** w każdym z nich zostaje zapisane QSO
- **THEN** identyfikatory tych QSO są różne

#### Scenario: Identyfikator nie zmienia się przy edycji
- **WHEN** użytkownik edytuje zapisane QSO
- **THEN** QSO zachowuje swój pierwotny identyfikator

### Requirement: Otwieranie ostatnio używanego logu przy starcie
Przy uruchomieniu program SHALL otworzyć log, z którym ta kopia programu pracowała ostatnio. Jeśli tego logu nie da się otworzyć albo żaden log nie był jeszcze używany, program MUST pokazać ekran wyboru logu z informacją o przyczynie.

#### Scenario: Start z ostatnim logiem
- **GIVEN** ostatnio używany log zawody.oxilog
- **WHEN** użytkownik uruchamia program
- **THEN** program otwiera zawody.oxilog bez dodatkowych pytań

#### Scenario: Ostatni log usunięty z dysku
- **GIVEN** ostatnio używany log, którego plik został usunięty
- **WHEN** użytkownik uruchamia program
- **THEN** program pokazuje ekran wyboru logu z informacją, że ostatniego logu nie znaleziono

#### Scenario: Log wskazany przy uruchomieniu
- **GIVEN** ostatnio używany log zawody.oxilog
- **WHEN** użytkownik uruchamia program z plikiem codzienny.oxilog (np. przez otwarcie pliku z systemu)
- **THEN** program otwiera codzienny.oxilog i zapamiętuje go jako ostatnio używany

### Requirement: Wartości pilnowane przez bazę logu
Baza logu SHALL odrzucać wartości spoza list i zakresów ADIF, także zapisywane przez inny program. Dotyczy to pasm, propagacji, kontynentu, DXCC i stref korespondenta oraz własnej stacji, stanów wysłania i odbioru oraz numerów łączności. Baza MUST odrzucać także wartość innego typu niż kolumna. Dokumentacja schematu MUST opisywać te listy i zakresy.

#### Scenario: Wartość spoza listy
- **WHEN** inny program zapisuje w bazie logu QSO z kontynentem XX
- **THEN** baza odrzuca zapis

#### Scenario: Wartość spoza zakresu
- **WHEN** inny program zapisuje w bazie logu Profil QSO ze strefą CQ 41
- **THEN** baza odrzuca zapis

#### Scenario: Tekst w kolumnie liczbowej
- **WHEN** inny program zapisuje w bazie logu QSO z częstotliwością „abc”
- **THEN** baza odrzuca zapis

### Requirement: Brak wartości w bazie logu
Baza logu SHALL przyjmować QSO bez pasma, gdy ma ono częstotliwość, oraz bez propagacji, kontynentu, DXCC, stref i numerów łączności. Brak stanu Club Log MUST znaczyć „do wysłania”. Stany wysłania i odbioru karty QSL, LoTW i eQSL MUST zawsze mieć wartość, w nowym QSO równą N.

#### Scenario: Nieznany kraj i kontynent
- **WHEN** program zapisuje QSO bez DXCC, kontynentu i stref
- **THEN** baza przyjmuje QSO z tymi kolumnami bez wartości

#### Scenario: Stany nowego QSO
- **WHEN** program zapisuje nowe QSO
- **THEN** w bazie stany wysłania i odbioru karty QSL, LoTW i eQSL mają N, a stan Club Log nie ma wartości
