# dxcc-data Specification

## Purpose

Określa listę krajów DXCC używaną przez program: jej pobieranie i lokalną kopię, ustalanie kraju, kontynentu i stref CQ/ITU ze znaku oraz zapisywanie tych danych w QSO.

## Requirements

### Requirement: Lista krajów DXCC
Program SHALL pobierać listę krajów DXCC z prefiksami i strefami w tle, według zasad pobierania danych z internetu, i odświeżać ją co 7 dni. Gdy nie ma ani pobranej listy, ani jej lokalnej kopii, funkcje zależne od DXCC MUST informować, że lista krajów jest niedostępna, a zapis QSO MUST działać bez danych DXCC.

#### Scenario: Pierwsze uruchomienie bez sieci
- **GIVEN** brak lokalnej kopii listy krajów i brak dostępu do internetu
- **WHEN** użytkownik zapisuje QSO z DL1ABC
- **THEN** program zapisuje QSO bez kraju DXCC, a okno DXCC informuje, że lista krajów jest niedostępna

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
Dla znaku z ukośnikiem program SHALL ustalać kraj według części, która jest prefiksem kraju (na przykład `DL/SP9ABC` → Niemcy, `SP9ABC/DL` → Niemcy). Przyrostki `/P`, `/M`, `/A`, `/QRP` i pojedyncza cyfra MUST NOT zmieniać kraju. Dla przyrostka `/MM` (morski) i `/AM` (lotniczy) program MUST NOT przypisywać kraju.

#### Scenario: Praca z zagranicy
- **WHEN** program ustala kraj dla znaku DL/SP9ABC
- **THEN** wynikiem są Niemcy

#### Scenario: Praca terenowa
- **WHEN** program ustala kraj dla znaku SP9ABC/P
- **THEN** wynikiem jest Polska

#### Scenario: Stacja morska
- **WHEN** program ustala kraj dla znaku SP9ABC/MM
- **THEN** program nie przypisuje kraju DXCC

### Requirement: DXCC zapisywane w QSO
Przy zapisie QSO program SHALL zapisywać w nim kraj DXCC, kontynent i strefy CQ i ITU korespondenta, ustalone ze znaku według listy krajów obowiązującej w chwili zapisu. Późniejsze zmiany listy krajów MUST NOT zmieniać zapisanych QSO.

#### Scenario: Zapis QSO
- **GIVEN** dostępna lista krajów
- **WHEN** użytkownik zapisuje QSO z DL1ABC
- **THEN** QSO ma kraj DXCC 230 (Niemcy), kontynent EU, strefę CQ 14 i strefę ITU 28

### Requirement: Przeliczenie DXCC
Program SHALL udostępniać polecenie, które uzupełnia kraj DXCC, kontynent i strefy w QSO, które ich nie mają. QSO z już zapisanym krajem MUST pozostać bez zmian. Po zakończeniu program MUST pokazać, ile QSO uzupełnił, a ilu nie udało się przypisać kraju.

#### Scenario: Stary log
- **GIVEN** log z 1000 QSO bez danych DXCC, w tym 3 ze znakami /MM
- **WHEN** użytkownik uruchamia przeliczenie DXCC
- **THEN** program uzupełnia 997 QSO i informuje, że 3 QSO zostały bez kraju

### Requirement: Ręczna poprawka DXCC
W Edycji QSO użytkownik SHALL móc zmienić kraj DXCC, kontynent i strefy CQ i ITU. Ręcznie ustawione wartości MUST NOT być zmieniane przez przeliczenie DXCC.

#### Scenario: Poprawka strefy
- **GIVEN** QSO z W1ABC ze strefą CQ 5
- **WHEN** użytkownik zmienia w Edycji QSO strefę CQ na 4 i zapisuje QSO
- **THEN** QSO ma strefę CQ 4, a przeliczenie DXCC jej nie zmienia
