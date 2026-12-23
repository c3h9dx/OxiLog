# Zadania

## 1. Liczenie według znaku

- [x] 1.1 Dodać znak obowiązujący do `worked_summary`, `vucc_rows` i wierszy tworzonych z nowego QSO (D1, D2). Weryfikacja: testy rdzenia dla QSO z profilem, bez profilu, z nadpisanym znakiem i bez znaku; istniejące testy okna DXCC i oznaczeń spotów przechodzą bez zmian oczekiwań.
- [x] 1.2 Liczyć stany dyplomów i VUCC dla każdego znaku, także przy dopisywaniu nowego QSO (D3). Weryfikacja: testy „Wybór znaku”, „Potwierdzenie pod innym znakiem”, „Zmiana dyplomu” dla wszystkich dziewięciu dyplomów i „Nowe QSO”; test, że stan po dopisaniu QSO jest równy stanowi po ponownym odczycie.

## 2. Wybór znaku

- [x] 2.1 Dodać listę „Mój znak” nad listą dyplomów z tekstami pl/en i stanem wyboru w otwartym logu (D4, D5). Weryfikacja: testy aplikacji „Znaki z logu”, „Pozostałe okna”, „Zmiana znaku w profilu”, „Inny log” i wyboru zachowanego po zamknięciu okna Dyplomy.
- [x] 2.2 Dodać filtr własnego znaku do okna Łączności dyplomu i ustawiać go razem z podmiotem (D6). Weryfikacja: testy „Wybrany własny znak”, „Zmiana własnego znaku w filtrze”, „Czyszczenie filtrów” i niezmiennej listy po zmianie znaku w Dyplomach; test zgodności listy z dyplomem z `add-award-contacts-window` przechodzi także przy wybranym znaku.
- [x] 2.3 Opisać wybór znaku w `README.md` i `docs/awards.md`, razem z regułą nadpisanego znaku i osobnymi pozycjami SP8ABC i SP8ABC/P. Weryfikacja: każda opisana reguła ma test z grup 1 i 2.

## 3. Sprawdzenie całości

- [x] 3.1 Sprawdzić ręcznie na kopii z osobnym katalogiem danych i logiem ze 100 000 QSO z `generate.rs` (znaki SP9XYZ i SP9XYZ/P): wybór znaku w każdym dyplomie, mapę VUCC i otwieranie łączności; zmierzyć czas odczytu zestawienia i wyboru znaku. Weryfikacja: wyniki zgadzają się ze specyfikacją, a wybór znaku trwa poniżej 0,5 s.
- [x] 3.2 Uruchomić `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate add-awards-station-call-filter --strict`. Weryfikacja: wszystkie trzy przechodzą.

## Workflow follow-up

- Wdrożyć i zarchiwizować po `add-award-contacts-window`, bo delta zmienia wymagania z tej zmiany.
