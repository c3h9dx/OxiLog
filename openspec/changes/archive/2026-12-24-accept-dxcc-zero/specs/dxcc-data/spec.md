# Spec Delta

## ADDED Requirements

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

## MODIFIED Requirements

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
