## ADDED Requirements

### Requirement: Pogoda kosmiczna w ADIF
Import SHALL zapisywać poprawne `SFI`, `K_INDEX` i `A_INDEX` w polach QSO, a wartość spoza zakresu ADIF albo nieczytelną MUST zachować jako pole dodatkowe. Import MUST NOT dopisywać wartości, których nie ma w pliku. Eksport MUST zapisywać te pola, gdy QSO je ma.

#### Scenario: Import i eksport
- **WHEN** operator importuje rekord z `SFI` 145, `K_INDEX` 3 i `A_INDEX` 12, a potem eksportuje log
- **THEN** QSO ma te wartości w swoich polach, raport nie wymienia ich jako dodatkowych, a rekord wyjściowy zawiera `SFI` 145, `K_INDEX` 3 i `A_INDEX` 12

#### Scenario: Wartość spoza zakresu
- **WHEN** operator importuje rekord z `K_INDEX` 12
- **THEN** QSO nie ma indeksu K, a `K_INDEX` 12 zostaje polem dodatkowym i wraca przy eksporcie

#### Scenario: Import bez pogody kosmicznej
- **GIVEN** ważne bieżące K, A i SFI
- **WHEN** operator importuje rekord bez tych pól
- **THEN** zaimportowane QSO nie ma SFI, K ani A
