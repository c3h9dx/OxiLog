# Spec Delta

## ADDED Requirements

### Requirement: DXCC 0 w potwierdzeniach LoTW
Import potwierdzeń LoTW SHALL przyjmować `DXCC` 0 z rekordu tak jak numer kraju: MUST zastąpić nim DXCC w QSO, a kontynent MUST być wtedy pusty. Numer kraju z rekordu MUST tak samo zastąpić DXCC 0 w QSO. Zmiana zapisanej wartości w obie strony MUST dawać wpis WARN. Rekord bez `DXCC` albo z wartością spoza 0–999 MUST NOT zmieniać DXCC ani kontynentu w QSO.

#### Scenario: Zero z LoTW zastępuje kraj
- **GIVEN** QSO z SP9ABC/MM z 2026-02-15 09:14 UTC z DXCC 269 i kontynentem EU
- **WHEN** program pobiera z LoTW potwierdzenie tego QSO z `DXCC` 0
- **THEN** QSO jest potwierdzone, ma DXCC 0 i pusty kontynent, a Dziennik ma wpis WARN `LoTW: SP9ABC/MM 2026-02-15 09:14 UTC: DXCC 269 -> 0`

#### Scenario: Zero z LoTW przy pustym DXCC
- **GIVEN** QSO z SP9ABC/MM bez DXCC
- **WHEN** program pobiera z LoTW potwierdzenie tego QSO z `DXCC` 0
- **THEN** QSO ma DXCC 0, a Dziennik nie ma wpisu WARN o zmianie DXCC

#### Scenario: Kraj z LoTW zastępuje zero
- **GIVEN** QSO z EA5HRT/P z 2026-02-15 09:14 UTC z DXCC 0 i wczytana lista krajów
- **WHEN** program pobiera z LoTW potwierdzenie tego QSO z `DXCC` 281
- **THEN** QSO ma DXCC 281 i kontynent EU, a Dziennik ma wpis WARN `LoTW: EA5HRT/P 2026-02-15 09:14 UTC: DXCC 0 -> 281`

#### Scenario: Rekord bez DXCC
- **GIVEN** QSO z DXCC 230 i kontynentem EU
- **WHEN** program pobiera z LoTW potwierdzenie tego QSO bez pola `DXCC`
- **THEN** QSO jest potwierdzone i ma nadal DXCC 230 i kontynent EU
