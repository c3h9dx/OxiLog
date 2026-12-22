# Spec Delta

## ADDED Requirements

### Requirement: Prawa autorskie i licencja w oknie

Okno „O programie” SHALL pokazywać w obu językach interfejsu prawa autorskie „© 2026 Kamil Palkowski (SQ8KFH)” oraz informację, że program jest na licencji GNU GPL w wersji 3 i nie ma żadnej gwarancji. Informacja o licencji MUST być linkiem, który otwiera `https://www.gnu.org/licenses/gpl-3.0.html` w domyślnej przeglądarce. Gdy przeglądarki nie da się uruchomić, program MUST pokazać błąd na pasku stanu.

#### Scenario: Odczyt licencji

- **WHEN** operator otwiera okno „O programie” w dowolnym języku i motywie
- **THEN** widzi prawa autorskie i licencję z informacją o braku gwarancji, a grafika, nazwa, wersja i adres projektu mieszczą się w oknie 500 × 400 bez obcięcia tekstu

#### Scenario: Otwarcie tekstu licencji

- **WHEN** operator klika informację o licencji
- **THEN** domyślna przeglądarka otwiera `https://www.gnu.org/licenses/gpl-3.0.html`
