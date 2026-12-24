# Zadania

## 1. Sprawdzenie na papierze

- [x] 1.1 Dodać do `spikes/qsl-qr` format QSL_QR_Label z korekcją L i naklejkami z 1, 2 i 3 łącznościami (D2, D3). Weryfikacja: test odczytuje z obrazu strony dokładnie zapisany tekst.
- [x] 1.2 Wydrukować stronę w skali 100% i zeskanować kody telefonem, przy module 0,4 i 0,35 mm. Weryfikacja: operator potwierdza odczyt i czytelność tabeli, a `design.md` (D3) i specyfikacja mają ostateczny moduł i limit łączności.

## 2. Kod i naklejka

- [x] 2.1 Dodać pakiet `qrcode` i tekst kodu jako czystą funkcję (D2). Weryfikacja: testy scenariuszy „Jedna łączność bez managera” i „Manager i otrzymana karta”.
- [x] 2.2 Dodać `LabelSettings.qr` i podział zależny od rozmiaru kodu (D1, D3). Weryfikacja: testy scenariuszy „Kilka łączności z kodem QR”, „Kilka łączności z jedną stacją” i „Bardzo długi manager” (część o podziale) oraz odczytu `settings.ron` bez nowego pola.
- [x] 2.3 Dodać kod do układu naklejki i do PDF (D4). Weryfikacja: test „Pełna naklejka” z odczytem kodu z obrazu, testy, że teksty nie nachodzą na kod ani na siebie, na L7160, 99,1 × 33,9 mm i 40 × 20 mm; dotychczasowe testy naklejki bez kodu bez zmian; obraz strony obejrzany po zamianie na PNG.

## 3. Okno

- [x] 3.1 Dodać przełącznik „Kod QR” obok pola „Droga”, z tekstami pl i en (D1). Weryfikacja: testy na `App` scenariuszy „Pierwsze otwarcie okna”, „Włączenie kodu QR” i „Wybór po ponownym uruchomieniu”; test zgodności kluczy tłumaczeń.
- [x] 3.2 Dodać zaznaczanie pozycji kliknięciem i podgląd naklejki na górze prawej kolumny, nad wyborem arkusza, z czcionkami DejaVu w iced i nowymi rozmiarami okna (D5). Weryfikacja: testy na prawdziwym widoku wszystkich scenariuszy „Podgląd naklejki” i że kliknięcie pola wyboru nadal zmienia tylko wybór do druku; obraz okna w jasnym i ciemnym motywie przy najmniejszym i domyślnym rozmiarze, także z własnym formatem i pytaniem o oznaczenie.
- [x] 3.3 Dodać informację o naklejkach bez kodu i wpis WARN (D6). Weryfikacja: test na `App` scenariusza „Bardzo długi manager” z wpisem; wydruk z samymi kodami i strona próbna nie dają wpisu WARN.
- [x] 3.4 Opisać w `README.md` kod QR, limit 3 łączności, podgląd i ograniczenia w biurach QSL. Weryfikacja: nazwy pól zgodne z `pl.ftl`.

## 4. Sprawdzenie całości

- [x] 4.1 Uruchomić `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate add-qsl-label-qr-code --strict`. Weryfikacja: wszystkie trzy przechodzą.
- [x] 4.2 Wydrukować z OxiLoga kilka kart z kodem QR. Weryfikacja: operator potwierdza, że wydruk wygląda jak podgląd, a telefon odczytuje dane łączności.

## Workflow follow-up

- Wdrożyć i zarchiwizować po `add-qsl-label-printing`, która wprowadza specyfikację `qsl-labels`.
