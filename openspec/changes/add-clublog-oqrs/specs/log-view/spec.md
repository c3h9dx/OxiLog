# Spec Delta

## MODIFIED Requirements

### Requirement: Wartości w kolumnach
Kolumny pól stacji SHALL pokazywać wartości obowiązujące w QSO: nadpisanie, a gdy go brak, wartość z Profilu QSO. Nadpisanie MUST być wyróżnione w każdej z tych kolumn. Kolumna potwierdzenia MUST pokazywać datę otrzymania, a bez daty tekst „otrzymane”; brak potwierdzenia to pusta komórka, a karta zamówiona to tekst „zamówiona”. Kolumna wysłania MUST pokazywać stan, a przy stanie „wysłane” także znaną datę. Pusta wartość MUST dawać pustą komórkę.

#### Scenario: Zmiana pola w profilu
- **GIVEN** widoczna w Log kolumna referencji SOTA stacji i QSO dziedziczące ją z profilu „Dom”
- **WHEN** użytkownik zmienia referencję SOTA w profilu „Dom”
- **THEN** kolumna pokazuje nową referencję bez ponownego otwierania logu

#### Scenario: Nadpisane QTH stacji
- **GIVEN** QSO z importu, którego QTH stacji nadpisuje wartość z profilu
- **WHEN** użytkownik zaznacza kolumnę QTH stacji
- **THEN** komórka pokazuje wartość z QSO z wyróżnieniem

#### Scenario: Potwierdzenie i wysłanie LoTW
- **GIVEN** QSO wysłane do LoTW 2026-05-01 i potwierdzone w LoTW 2026-05-03
- **WHEN** użytkownik zaznacza obie kolumny LoTW
- **THEN** jedna pokazuje stan „wysłane” z datą 2026-05-01, a druga datę 2026-05-03

#### Scenario: Zamówiona karta
- **GIVEN** QSO z kartą QSL od korespondenta w stanie „zamówiona”
- **WHEN** użytkownik zaznacza kolumnę „Karta QSL”
- **THEN** komórka pokazuje „zamówiona”
