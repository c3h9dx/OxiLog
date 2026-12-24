# Zadania

## 1. Rdzeń: zapis i wymiana

- [x] 1.1 Dopuścić DXCC 0 w odczycie ADIF i w walidacji QSO oraz opisać znaczenie 0 i NULL przy polu modelu i w `docs/schema.md` (D1). Weryfikacja: testy scenariuszy wymagania „DXCC 0 w ADIF” oraz „Wpisanie zera” i „Numer spoza zakresu” na poziomie logu.
- [x] 1.2 Przyjąć `DXCC` 0 w danych z potwierdzeń LoTW, bez zmiany zakresu stref (D4). Weryfikacja: testy czterech scenariuszy wymagania „DXCC 0 w potwierdzeniach LoTW”, w tym treść wpisów WARN; istniejący test niepoprawnych wartości z LoTW używa dla `DXCC` wartości 1000 zamiast 0.
- [x] 1.3 Sprawdzić testami przeliczenie i zapis z WSJT-X, które mają działać bez zmian w kodzie. Weryfikacja: testy scenariuszy „QSO z DXCC 0” i „Zero w rekordzie z WSJT-X”.
- [x] 1.4 Zaktualizować wiersze `DXCC` w `docs/review-adif-3.1.8.csv` i `docs/review-schematu-adif.md`. Weryfikacja: oba opisują 0 jako wartość kolumny, a wiersz `MY_DXCC` zachowuje dotychczasową treść.

## 2. Zawody

- [x] 2.1 Dodać metodę numeru kraju, użyć jej w eksporcie Cabrillo i odfiltrować 0 przy odczycie QSO dla zawodów (D2); dopisać DXCC 0 do opisu stacji bez kraju w `docs/contest-definitions.md`. Weryfikacja: testy scenariuszy „Mnożniki” i „Warunek spoza kraju” na zapisanym logu, test, że `SameCountry` nie łączy dwóch QSO z zerem, oraz test Cabrillo z DXCC 0 dający ten sam wynik co z pustym DXCC.

## 3. Aplikacja

- [x] 3.1 Pominąć DXCC 0 w dyplomie DXCC (D3). Weryfikacja: test scenariusza „Jedyne QSO z DXCC 0”.
- [x] 3.2 Pokazać w Edycji QSO „poza podmiotem DXCC” przy 0 i uzupełnić podpowiedź pola, w `pl.ftl` i `en.ftl` (D5). Weryfikacja: test scenariusza „Numer 0” bez listy krajów i z listą oraz zapis 0 z formularza.

## 4. Sprawdzenie całości

- [x] 4.1 Zaimportować `real_poprogramie.adi` do nowego logu. Weryfikacja: raport nie wymienia `DXCC`, wymienia `CONT` z liczbą 6, a 7 QSO ma DXCC 0.
- [x] 4.2 Uruchomić `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate accept-dxcc-zero --strict`. Weryfikacja: wszystkie trzy przechodzą.
