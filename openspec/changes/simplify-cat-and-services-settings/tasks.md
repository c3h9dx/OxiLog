# Zadania

## 1. Karta CAT

- [x] 1.1 Zmienić nazwę karty na CAT w tłumaczeniach pl i en, w README, w specyfikacjach (delty tej zmiany) i w niezarchiwizowanej zmianie `add-hamlib-platforms` (D3). Weryfikacja: test zakładek przechodzi, `openspec validate --strict` przechodzi dla obu zmian, a wyszukanie „karta Radio” w tłumaczeniach i README nic nie znajduje.
- [x] 1.2 Zastąpić pole włączenia listą „Sposób sterowania” z wartością Brak i ukrywać przy niej parametry (D1); opis w README. Weryfikacja: testy scenariuszy „Włączenie sterowania”, „Wyłączenie sterowania” z wpisami w Dzienniku, „Powrót do poprzedniego sposobu” i „Program bez Hamlib”; plik ustawień z `enabled: false` daje „Brak”.
- [x] 1.3 Nie łączyć się bezpośrednio bez modelu i prosić o jego wybór (D2). Weryfikacja: test scenariusza „Pierwszy wybór sposobu” z brakiem wpisów WARN.

## 2. Karta Serwisy

- [x] 2.1 Usunąć informację o ochronie przy polach haseł i opisać ją w README (D4). Weryfikacja: testy scenariusza „Wpisanie hasła” i prośby o ponowne wpisanie hasła, którego nie da się odszyfrować.
- [x] 2.2 Pokazać lokalizacje TQSL w tabeli, usunąć nieużywane tłumaczenia i poprawić README (D5). Weryfikacja: testy trzech scenariuszy „Tabela lokalizacji stacji” w domyślnym rozmiarze w obu trybach okien; raport wysyłki i Dziennik mają dotychczasowy zapis danych stacji.

## 3. Sprawdzenie całości

- [x] 3.1 Sprawdzić ręcznie karty CAT i Serwisy w obu trybach okien, obu wyglądach i obu językach, z radiem Dummy i lokalizacjami TQSL. Weryfikacja: nic nie jest ucięte, a „Brak” rozłącza radio.
- [x] 3.2 Uruchomić `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate simplify-cat-and-services-settings --strict`. Weryfikacja: wszystkie trzy przechodzą.

## Workflow follow-up

- Archiwizować po `add-lotw-sync`, bo ta zmiana korzysta z jego wymagań.
