# Spec Delta

## ADDED Requirements

### Requirement: DXCC 0 w dyplomie DXCC
QSO z DXCC 0 SHALL NOT liczyć się w dyplomie DXCC: w liczniku na liście dyplomów, nagłówku, tabeli i podsumowaniu ani jako powód dodania kolumny pasma. W pozostałych dyplomach MUST liczyć się według ich własnych pól, np. strefy CQ albo referencji.

#### Scenario: Jedyne QSO z DXCC 0
- **GIVEN** log ma tylko jedno QSO, na 2M, z DXCC 0 i strefą CQ 14
- **WHEN** operator otwiera szczegóły DXCC, a potem WAZ
- **THEN** w DXCC licznik zrobionych krajów i podsumowanie mają 0 i nie ma kolumny 2M, a w WAZ zrobiona jest strefa 14
