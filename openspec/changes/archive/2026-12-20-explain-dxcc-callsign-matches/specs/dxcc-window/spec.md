# Spec Delta

## ADDED Requirements

### Requirement: Reguła dopasowania w podglądzie DXCC
Przy rozpoznanym znaku okno DXCC SHALL wskazywać, czy Country Files dopasował pełny znak czy prefiks, oraz podawać dopasowaną wartość. Jeżeli pełny znak zmienia podmiot względem dopasowania prefiksowego, okno MUST pokazać również podmiot wynikający z prefiksu jako informację pomocniczą. Wyświetlane strefy i podmiot główny MUST pochodzić z reguły użytej do zapisu.

#### Scenario: Prefiks wskazuje Alaskę, pełny znak USA
- **GIVEN** Country Files ma prefiks KL dla Alaski i dokładny wyjątek KL7AR dla USA
- **WHEN** operator dopisuje AR do wpisanego KL7
- **THEN** okno pokazuje USA jako wynik, wyróżnia źródło „pełny znak KL7AR” i podaje Alaskę jako wynik z prefiksu KL
- **AND** strefy CQ i ITU pochodzą z dokładnego wpisu, a nie z prefiksu

#### Scenario: Dopasowanie części znaku łamanego
- **WHEN** operator wpisuje DL/SP9ABC/P i lista dopasowuje prefiks DL
- **THEN** podgląd pokazuje Niemcy i wskazuje prefiks DL jako podstawę rozpoznania
