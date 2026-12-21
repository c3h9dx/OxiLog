## ADDED Requirements

### Requirement: Komentarz do QSO
QSO SHALL móc zawierać komentarz (odpowiednik pola `COMMENT` w ADIF) jako dowolny tekst w jednym wierszu. Pole jest opcjonalne. Program MUST zastępować znaki nowego wiersza spacją i usuwać spacje z początku i końca wartości, a pusta wartość MUST oznaczać brak komentarza. Edycja QSO SHALL pozwalać zmienić komentarz.

#### Scenario: Poprawka komentarza
- **GIVEN** zapisane QSO z komentarzem „PSE QSL direct”
- **WHEN** użytkownik zmienia w Edycji QSO komentarz na „tnx” i zapisuje QSO
- **THEN** QSO ma komentarz „tnx”

#### Scenario: Usunięcie komentarza
- **GIVEN** zapisane QSO z komentarzem „tnx”
- **WHEN** użytkownik czyści w Edycji QSO pole komentarza i zapisuje QSO
- **THEN** QSO nie ma komentarza
