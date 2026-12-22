# licensing Specification

## Purpose

Określa licencję, na której rozpowszechniany jest OxiLog, właściciela praw i miejsca, w których projekt o tym informuje.

## Requirements

### Requirement: Licencja programu

OxiLog SHALL być rozpowszechniany na licencji GNU General Public License wyłącznie w wersji 3. Dokumentacja i metadane projektu MUST podawać tę samą licencję i nie mogą zezwalać na jej nowsze wersje. Dokumentacja MUST wskazywać właściciela praw „Kamil Palkowski (SQ8KFH)”, brak gwarancji i miejsce pełnego tekstu licencji.

#### Scenario: Sprawdzenie licencji w repozytorium

- **WHEN** odbiorca kodu czyta `README.md` i metadane pakietów
- **THEN** znajduje w README właściciela praw, GNU GPL wyłącznie w wersji 3, brak gwarancji i odsyłacz do pliku `LICENSE`, a w metadanych każdego pakietu identyfikator `GPL-3.0-only`
