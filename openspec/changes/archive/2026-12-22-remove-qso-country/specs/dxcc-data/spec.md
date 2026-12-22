## ADDED Requirements

### Requirement: Nazwa kraju z numeru DXCC
Program SHALL przechowywać w QSO numer DXCC bez nazwy kraju. Edycja QSO MUST pokazywać przy numerze DXCC nazwę kraju z listy krajów bieżącego trybu pracy, tylko do odczytu, i MUST nadążać za wpisywaniem numeru. Dla numeru spoza listy, na przykład kraju skreślonego, Edycja QSO MUST pokazać zamiast nazwy informację, że numeru nie ma na liście krajów. Bez numeru albo bez wczytanej listy krajów nazwa MUST NOT być pokazywana.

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
