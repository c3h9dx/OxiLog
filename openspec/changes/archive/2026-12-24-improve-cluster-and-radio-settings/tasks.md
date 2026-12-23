# Zadania

## 1. Karta Cluster i WSJT-X

- [x] 1.1 Przenieść ustawienia WSJT-X na koniec karty Ogólne (D2) i poprawić ścieżkę w README. Weryfikacja: testy scenariuszy „Włączenie na karcie Ogólne” i „Zajęty port na karcie Ogólne”; karta Cluster nie ma ustawień WSJT-X.
- [x] 1.2 Zbudować kartę Cluster z listą po lewej i polami po prawej, z wyborem pierwszego serwera przy wejściu i informacją przy pustej liście (D1); tłumaczenia pl i en, opis w README. Weryfikacja: testy wszystkich scenariuszy „Lista i pola serwera obok siebie” i „Serwer pokazany na karcie Cluster” oraz widoczność poleceń w domyślnym rozmiarze w obu trybach okien.

## 2. Model radia

- [x] 2.1 Dopasować zasadę wyszukiwania w `filter_models` do `combo_box` (D3). Weryfikacja: test scenariusza „Różny zapis” i test, że obie zasady dają te same modele dla kilku zapytań.
- [x] 2.2 Zastąpić opis modelu, pole wyszukiwania i listę wyników jednym polem `combo_box`, usunąć nieużywane tłumaczenia i poprawić README (D3). Weryfikacja: testy scenariuszy „Wybór modelu radia”, „Cała lista”, „Wybór klawiaturą”, „Rezygnacja z wyboru”, „Brak wyników” i „Model nieznany bibliotece”, także bez biblioteki Hamlib i w niskim oknie.

## 3. Sprawdzenie całości

- [x] 3.0 Większe marginesy osobnego okna Ustawień i nieaktywne przyciski minimalizacji i powiększania, z wyjątkami dla macOS i Linuksa (D4). Weryfikacja: test marginesów; pasek tytułu ręcznie w 3.1.
- [x] 3.1 Sprawdzić ręcznie karty Ogólne, Cluster i Radio w obu trybach okien, obu wyglądach i obu językach. Weryfikacja: kółko myszy nad listą modeli przewija tylko ją, a pola, lista i polecenia nie są ucięte; pasek tytułu osobnego okna Ustawień ma nieaktywną minimalizację (na macOS powiększanie może działać), a rozmiar okna można zmieniać.
- [x] 3.2 Uruchomić `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate improve-cluster-and-radio-settings --strict`. Weryfikacja: wszystkie trzy przechodzą.

## Workflow follow-up

- Wdrożyć po `reorganize-settings-tabs`, bo ta zmiana korzysta z jej układu kart.
