## ADDED Requirements

### Requirement: Zgłoszenia REF i UBA DX
Zgłoszenie SHALL mieć wersję 3.0 i nagłówek CONTEST równy `REF-CW`, `REF-SSB`, `UBA-DX-CW` albo `UBA-DX-SSB`. REF MUST wymagać nagłówków NAME i LOCATION, a UBA DX nagłówków NAME i EMAIL. Kategorie stacji belgijskich z jednym operatorem poza QRP MUST wymagać `CATEGORY-TIME` 6, 12 albo 24 godziny, a kategorie pozostałych stacji MUST NOT go zawierać. W UBA DX numer i sekcja MUST być oddzielone odstępem.

#### Scenario: Zgłoszenie REF CW
- **WHEN** operator eksportuje QSO z przykładu organizatora w kategorii z jednym operatorem i LOCATION równym DX
- **THEN** nagłówki `CATEGORY-…` i pola wierszy QSO są takie jak w przykładzie organizatora dla Cabrillo 3.0

#### Scenario: Zgłoszenie UBA DX CW
- **WHEN** ON9TT eksportuje QSO z przykładu w regulaminie w kategorii 12-godzinnej
- **THEN** plik zawiera `CATEGORY-TIME: 12-HOURS`, a wiersze QSO mają grupy takie jak w regulaminie, np. `001 ACC` i `012`

#### Scenario: Brak adresu e-mail w UBA DX
- **WHEN** operator zapisuje zgłoszenie UBA DX bez EMAIL
- **THEN** program wskazuje pole EMAIL, nie zapisuje pliku i zapisuje w Dzienniku wpis WARN z tą samą treścią
