# Spec Delta

## MODIFIED Requirements

### Requirement: Nazwa producenta danych

Eksport ADIF SHALL podawać `OxiLog` w polu PROGRAMID. Nagłówek HTTP User-Agent MUST mieć postać `OxiLog/<wersja>`, a w zapytaniach do Club Log postać `OxiLog/<wersja> (<znak>)` ze znakiem właściciela tokenu. Wersja aplikacji w odpowiedzi heartbeat WSJT-X MUST mieć postać `OxiLog <wersja>`.

#### Scenario: Identyfikacja wydania poza aplikacją

- **WHEN** operator eksportuje log, uruchamia pobieranie danych lub łączy instancję WSJT-X
- **THEN** odbiorca odpowiednio odczytuje OxiLog z nagłówka ADIF, żądania HTTP lub informacji o wersji w heartbeat
