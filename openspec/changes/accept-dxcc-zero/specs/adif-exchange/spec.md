# Spec Delta

## ADDED Requirements

### Requirement: DXCC 0 w ADIF
Import SHALL przyjmować `DXCC` 0 jako wartość QSO, a eksport MUST zapisywać `DXCC` 0 z wartości QSO. Raport importu MUST NOT wymieniać go jako pola dodatkowego. Rekord bez `DXCC` MUST dać QSO bez DXCC, a eksport takiego QSO MUST NOT zapisywać `DXCC`. `DXCC`, które nie jest liczbą od 0 do 999, MUST zostać polem dodatkowym.

#### Scenario: Stacja morska
- **WHEN** użytkownik importuje rekord z SV1KMK/MM z `DXCC` 0, a potem eksportuje log
- **THEN** QSO ma DXCC 0, raport nie wymienia `DXCC` jako pola dodatkowego, a rekord w nowym pliku ma jedno pole `DXCC` z wartością 0

#### Scenario: Rekord bez DXCC
- **WHEN** użytkownik importuje rekord bez `DXCC`, a potem eksportuje log
- **THEN** QSO nie ma DXCC, a rekord w nowym pliku nie ma pola `DXCC`

#### Scenario: Niepoprawna wartość
- **WHEN** użytkownik importuje rekord z `DXCC` 1000
- **THEN** QSO nie ma DXCC, a `DXCC` 1000 jest polem dodatkowym i raport je wymienia

#### Scenario: Nieznany kontynent przy DXCC 0
- **WHEN** użytkownik importuje rekord z `DXCC` 0 i `CONT` ??
- **THEN** QSO ma DXCC 0 bez kontynentu, a raport wymienia jako pole dodatkowe tylko `CONT`
