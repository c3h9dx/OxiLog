# Spec Delta

## ADDED Requirements

### Requirement: Wartości pilnowane przez bazę logu
Baza logu SHALL odrzucać wartości spoza list i zakresów ADIF, także zapisywane przez inny program. Dotyczy to pasm, propagacji, kontynentu, DXCC i stref korespondenta oraz własnej stacji, stanów wysłania i odbioru oraz numerów łączności. Baza MUST odrzucać także wartość innego typu niż kolumna. Dokumentacja schematu MUST opisywać te listy i zakresy.

#### Scenario: Wartość spoza listy
- **WHEN** inny program zapisuje w bazie logu QSO z kontynentem XX
- **THEN** baza odrzuca zapis

#### Scenario: Wartość spoza zakresu
- **WHEN** inny program zapisuje w bazie logu Profil QSO ze strefą CQ 41
- **THEN** baza odrzuca zapis

#### Scenario: Tekst w kolumnie liczbowej
- **WHEN** inny program zapisuje w bazie logu QSO z częstotliwością „abc”
- **THEN** baza odrzuca zapis

### Requirement: Brak wartości w bazie logu
Baza logu SHALL przyjmować QSO bez pasma, gdy ma ono częstotliwość, oraz bez propagacji, kontynentu, DXCC, stref i numerów łączności. Brak stanu Club Log MUST znaczyć „do wysłania”. Stany wysłania i odbioru karty QSL, LoTW i eQSL MUST zawsze mieć wartość, w nowym QSO równą N.

#### Scenario: Nieznany kraj i kontynent
- **WHEN** program zapisuje QSO bez DXCC, kontynentu i stref
- **THEN** baza przyjmuje QSO z tymi kolumnami bez wartości

#### Scenario: Stany nowego QSO
- **WHEN** program zapisuje nowe QSO
- **THEN** w bazie stany wysłania i odbioru karty QSL, LoTW i eQSL mają N, a stan Club Log nie ma wartości
