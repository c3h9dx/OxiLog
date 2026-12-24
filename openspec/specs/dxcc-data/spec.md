# dxcc-data Specification

## Purpose

Określa listę krajów DXCC używaną przez program: jej pobieranie i lokalną kopię, ustalanie kraju, kontynentu i stref CQ/ITU ze znaku oraz zapisywanie tych danych w QSO.

## Requirements

### Requirement: Lista krajów DXCC
Program SHALL pobierać CTY i Big CTY z Country Files w tle zgodnie z ustawieniem pobierania danych z internetu, odświeżać każdą listę co 7 dni i przechowywać ich kopie niezależnie. Gdy brakuje poprawnej listy dla bieżącego trybu, funkcje zależne od DXCC MUST informować o niedostępności tej listy, a zapis QSO MUST działać bez automatycznych danych DXCC.

#### Scenario: Pierwsze uruchomienie bez sieci
- **GIVEN** brak lokalnej kopii listy krajów i brak dostępu do internetu
- **WHEN** użytkownik zapisuje QSO z DL1ABC
- **THEN** program zapisuje QSO bez kraju DXCC, a okno DXCC informuje, że lista krajów jest niedostępna

#### Scenario: Uszkodzona aktualizacja Big CTY
- **GIVEN** prawidłowe kopie obu list i włączone pobieranie danych
- **WHEN** pobranie Big CTY się nie powiedzie lub nowe dane są uszkodzone
- **THEN** program nadal może użyć ostatniej poprawnej kopii Big CTY i obsługuje aktualizacje CTY niezależnie

### Requirement: Kraj ze znaku
Program SHALL ustalać ze znaku kraj DXCC (numer i nazwę), kontynent oraz strefy CQ i ITU: według znaków wyjątkowych z listy, a w przeciwnym razie według najdłuższego pasującego prefiksu. Strefy przypisane na liście do konkretnego prefiksu albo znaku MUST mieć pierwszeństwo przed strefami kraju.

#### Scenario: Zwykły znak
- **WHEN** program ustala kraj dla znaku DL1ABC
- **THEN** wynikiem jest Niemcy (DXCC 230), Europa, strefa CQ 14, strefa ITU 28

#### Scenario: Znak wyjątkowy
- **GIVEN** lista krajów zawiera znak wyjątkowy przypisany do innego kraju niż wynikający z prefiksu
- **WHEN** program ustala kraj dla tego znaku
- **THEN** wynikiem jest kraj ze znaku wyjątkowego

### Requirement: Znaki z prefiksem i przyrostkiem
Dla znaku z ukośnikiem program SHALL ustalać kraj według części, która jest prefiksem kraju (na przykład `DL/SP9ABC` → Niemcy, `SP9ABC/DL` → Niemcy). Przyrostki `/P`, `/M`, `/A`, `/QRP` i pojedyncza cyfra MUST NOT zmieniać kraju. Dla przyrostka `/MM` (morski) i `/AM` (lotniczy) program MUST NOT przypisywać kraju DXCC, również gdy Country Files zawiera dokładny wpis dla pełnego znaku.

#### Scenario: Praca z zagranicy
- **WHEN** program ustala kraj dla znaku DL/SP9ABC
- **THEN** wynikiem są Niemcy

#### Scenario: Praca terenowa
- **WHEN** program ustala kraj dla znaku SP9ABC/P
- **THEN** wynikiem jest Polska

#### Scenario: Stacja morska
- **WHEN** program ustala kraj dla znaku SP9ABC/MM
- **THEN** program nie przypisuje kraju DXCC

#### Scenario: Dokładny wpis stacji morskiej
- **GIVEN** Country Files zawiera dokładny wpis `=RA0LQ/MM` z podmiotem azjatyckiej Rosji
- **WHEN** program ustala DXCC dla RA0LQ/MM
- **THEN** program nie przypisuje kraju DXCC

### Requirement: DXCC zapisywane w QSO
Przy zapisie QSO program SHALL zapisywać w nim kraj DXCC, kontynent i strefy CQ i ITU korespondenta, ustalone ze znaku według listy krajów obowiązującej w chwili zapisu. Dla tego samego znaku i tej samej wersji listy zapisywane dane MUST odpowiadać podglądowi w oknie DXCC. Późniejsze zmiany listy krajów MUST NOT zmieniać zapisanych QSO.

#### Scenario: Zapis QSO
- **GIVEN** dostępna lista krajów
- **WHEN** użytkownik zapisuje QSO z DL1ABC
- **THEN** QSO ma kraj DXCC 230 (Niemcy), kontynent EU, strefę CQ 14 i strefę ITU 28

#### Scenario: Dokładne wpisy KL7 z Country Files
- **GIVEN** lista zawiera prefiks KL przypisany Alasce (DXCC 6) oraz pod USA (DXCC 291) wpisy `=KL7S(3)[6]` i `=KL7AR(4)[7]`
- **WHEN** operator kolejno zapisuje QSO z KL7S i KL7AR z New QSO
- **THEN** oba rekordy mają DXCC 291 i kontynent NA, a ich pary CQ/ITU to odpowiednio 3/6 i 4/7
- **AND** zapisane wartości każdego QSO zgadzają się z podglądem pełnego znaku

### Requirement: Przeliczenie DXCC
Program SHALL udostępniać polecenie, które uzupełnia kraj DXCC, kontynent i strefy w QSO, które ich nie mają. QSO z już zapisanym krajem albo z DXCC 0 MUST pozostać bez zmian. Po zakończeniu program MUST pokazać, ile QSO uzupełnił, a ilu nie udało się przypisać kraju.

#### Scenario: Stary log
- **GIVEN** log z 1000 QSO bez danych DXCC, w tym 3 ze znakami /MM
- **WHEN** użytkownik uruchamia przeliczenie DXCC
- **THEN** program uzupełnia 997 QSO i informuje, że 3 QSO zostały bez kraju

#### Scenario: QSO z DXCC 0
- **GIVEN** log z jednym QSO z EA5HRT/P z DXCC 0 i jednym z EA5ABC bez DXCC
- **WHEN** użytkownik uruchamia przeliczenie DXCC
- **THEN** QSO z EA5HRT/P ma nadal DXCC 0, QSO z EA5ABC ma DXCC 281, a program podaje 1 uzupełnione QSO i 0 bez kraju

### Requirement: Ręczna poprawka DXCC
W Edycji QSO użytkownik SHALL móc zmienić kraj DXCC, kontynent i strefy CQ i ITU. Ręcznie ustawione wartości MUST NOT być zmieniane przez przeliczenie DXCC.

#### Scenario: Poprawka strefy
- **GIVEN** QSO z W1ABC ze strefą CQ 5
- **WHEN** użytkownik zmienia w Edycji QSO strefę CQ na 4 i zapisuje QSO
- **THEN** QSO ma strefę CQ 4, a przeliczenie DXCC jej nie zmienia

### Requirement: Źródło DXCC zależne od trybu pracy
OxiLog SHALL korzystać z Big CTY w trybie Standard i CTY w trybie Contest. Podgląd, zapis automatycznych danych DXCC, uzupełnianie braków i inne bieżące rozpoznania znaku MUST używać źródła odpowiedniego dla aktywnego trybu. Jeden przebieg operacji w tle MUST użyć jednej wybranej listy. Zmiana trybu MUST NOT zmieniać wcześniej zapisanych danych DXCC.

#### Scenario: Ten sam znak rozpoznany w obu trybach
- **GIVEN** kopia CTY rozpoznaje OR4TN jako Belgię po prefiksie, a kopia Big CTY ma pełny znak w Antarktydzie
- **WHEN** operator przegląda znak w Standard, a potem przełącza na Contest
- **THEN** bieżący wynik zmienia się z Antarktydy na Belgię i wcześniej zapisane QSO zachowują swoje dane

#### Scenario: Brak kopii wybranego źródła
- **GIVEN** aplikacja jest offline i ma poprawną kopię CTY oraz brak kopii Big CTY
- **WHEN** operator zapisuje QSO w trybie Standard
- **THEN** zapis kończy się powodzeniem bez automatycznych danych DXCC, a CTY jest dostępna po przejściu do Contest

### Requirement: Nazwa kraju z numeru DXCC
Program SHALL przechowywać w QSO numer DXCC bez nazwy kraju. Edycja QSO MUST pokazywać przy numerze DXCC nazwę kraju z listy krajów bieżącego trybu pracy, tylko do odczytu, i MUST nadążać za wpisywaniem numeru. Dla numeru spoza listy, na przykład kraju skreślonego, Edycja QSO MUST pokazać zamiast nazwy informację, że numeru nie ma na liście krajów. Dla 0 MUST pokazać „poza podmiotem DXCC”, także bez wczytanej listy. Bez numeru albo bez wczytanej listy krajów nazwa MUST NOT być pokazywana.

#### Scenario: Zmiana numeru DXCC
- **GIVEN** wczytana lista krajów i Edycja QSO z DXCC 230, która pokazuje nazwę „Fed. Rep. of Germany”
- **WHEN** użytkownik zmienia numer DXCC na 291
- **THEN** Edycja QSO pokazuje przy numerze nazwę „United States”

#### Scenario: Kraj skreślony
- **GIVEN** wczytana lista krajów bez numeru 81 i QSO z DXCC 81
- **WHEN** użytkownik otwiera Edycję QSO, zmienia raport odebrany i zapisuje QSO
- **THEN** Edycja QSO pokazuje, że numeru 81 nie ma na liście krajów, a zapisane QSO ma nadal DXCC 81

#### Scenario: Brak listy krajów
- **GIVEN** niedostępna lista krajów i QSO z DXCC 230
- **WHEN** użytkownik otwiera Edycję QSO
- **THEN** Edycja QSO pokazuje numer 230 bez nazwy kraju i bez informacji o numerze spoza listy

#### Scenario: Numer 0
- **GIVEN** niedostępna lista krajów
- **WHEN** użytkownik wpisuje w Edycji QSO DXCC 0
- **THEN** Edycja QSO pokazuje przy numerze „poza podmiotem DXCC”

### Requirement: Stacja poza podmiotem DXCC
DXCC 0 w QSO SHALL oznaczać, że korespondent jest poza podmiotem DXCC, a pusty DXCC, że kraj nie jest ustalony. Użytkownik MUST móc wpisać 0 w Edycji QSO. Zapisanego 0 program MUST NOT zastępować krajem ustalonym ze znaku.

#### Scenario: Wpisanie zera
- **GIVEN** QSO z SP9ABC/MM bez DXCC
- **WHEN** użytkownik wpisuje w Edycji QSO DXCC 0 i zapisuje QSO
- **THEN** QSO ma DXCC 0, a po ponownym otwarciu Edycja QSO pokazuje 0

#### Scenario: Zero w rekordzie z WSJT-X
- **GIVEN** wczytana lista krajów
- **WHEN** program zapisuje QSO z rekordu ADIF od WSJT-X ze znakiem DL1ABC i `DXCC` 0
- **THEN** QSO ma DXCC 0

#### Scenario: Numer spoza zakresu
- **WHEN** użytkownik wpisuje w Edycji QSO DXCC 1000 i próbuje zapisać QSO
- **THEN** program odmawia zapisu i wskazuje pole DXCC
