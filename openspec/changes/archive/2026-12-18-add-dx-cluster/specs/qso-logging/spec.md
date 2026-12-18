# Spec Delta

## ADDED Requirements

### Requirement: Referencje korespondenta
QSO SHALL móc zawierać referencje programów dyplomowych stacji korespondenta: SOTA, POTA, WWFF i IOTA. Pola są opcjonalne. Program MUST zapisywać referencje wielkimi literami i MUST odrzucić referencję w niepoprawnym formacie, wskazując pole.

#### Scenario: Łączność z aktywatorem SOTA
- **WHEN** użytkownik zapisuje QSO z OK1ABC/P z referencją SOTA korespondenta „ok/kr-001”
- **THEN** QSO ma referencję SOTA korespondenta OK/KR-001

#### Scenario: Niepoprawna referencja
- **WHEN** użytkownik wpisuje referencję SOTA korespondenta „OKKR001” i próbuje zapisać QSO
- **THEN** program odmawia zapisu i wskazuje pole referencji SOTA

## MODIFIED Requirements

### Requirement: Edycja zapisanego QSO
Program SHALL pozwalać zmienić w zapisanym QSO wszystkie pola łączności, między innymi znak korespondenta, datę i czas UTC, częstotliwość, pasmo, emisję, raporty RST, lokator korespondenta i referencje korespondenta. Zmieniane QSO MUST spełniać te same reguły co nowe QSO. Edycja MUST NOT zmieniać operatora ani powiązania z Profilem QSO.

#### Scenario: Poprawka znaku
- **GIVEN** zapisane QSO ze znakiem DL1ABD
- **WHEN** użytkownik zmienia znak na DL1ABC i zapisuje QSO
- **THEN** QSO ma znak DL1ABC, a jego operator i Profil QSO są bez zmian

#### Scenario: Usunięcie wymaganego pola
- **GIVEN** zapisane QSO
- **WHEN** użytkownik czyści emisję i próbuje zapisać QSO
- **THEN** program odmawia zapisu, a QSO pozostaje bez zmian

#### Scenario: Dopisanie referencji SOTA
- **GIVEN** zapisane QSO z OK1ABC/P bez referencji korespondenta
- **WHEN** użytkownik wpisuje w Edycji QSO referencję SOTA korespondenta OK/KR-001 i zapisuje QSO
- **THEN** QSO ma referencję SOTA korespondenta OK/KR-001
