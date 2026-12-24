# Zadania

## 1. Sprawdzenie założeń

- [x] 1.1 Sprawdzić w próbie z iced okno drukowania podpięte do okna programu (D5). Weryfikacja: przy otwartym oknie drukowania licznik w programie nadal rośnie, a wynik wydruku i rezygnacji dociera do programu; wybrane rozwiązanie wpisane do `design.md`.
- [x] 1.2 Wydrukować arkusz z ramkami ze `spikes/qsl-labels` i porównać z arkuszem naklejek. Weryfikacja: operator potwierdza wymiary Avery L7160 albo podaje zmierzone, a `design.md` (D4) ma ostateczne wartości.

## 2. Menu QSL

- [x] 2.1 Dodać menu QSL w `menubar.rs` i `menu_macos.rs` z przeniesionym „Importuj potwierdzenia…” (D7), z tekstami w `pl.ftl` i `en.ftl`; poprawić ścieżkę polecenia w `README.md` i `docs/eqsl.md`. Weryfikacja: testy scenariuszy „Kolejność menu na Windows i Linuksie”, „Kolejność menu na macOS”, „Import potwierdzeń w menu QSL” i „Menu Log bez importu potwierdzeń”; w dokumentacji nie ma „Log → Importuj potwierdzenia…”.

## 3. Naklejki i arkusz

- [x] 3.1 Dodać w `oxilog-core` odczyt kart w kolejce i oznaczanie wielu QSO jako wysłane (D1, D6). Weryfikacja: testy efektywnego znaku i lokatora stacji, daty UTC, pominięcia QSO spoza kolejki, usunięcia pól dodatkowych i braku zmian po błędzie w trakcie zapisu.
- [x] 3.2 Dodać podział na naklejki jako czystą funkcję (D2). Weryfikacja: testy scenariuszy „Kilka łączności z jedną stacją”, „Łączność z terenu” i „Wspólny manager” oraz kolejności dróg.
- [x] 3.3 Dodać formaty arkusza, kontrolę wymiarów i miejsca naklejek (D4) oraz zapis w ustawieniach. Weryfikacja: testy scenariuszy „Własny format”, „Naklejki poza stroną”, „Druk od piątej naklejki” i „Korekta przesunięcia” oraz odczytu `settings.ron` bez nowych pól.
- [x] 3.4 Dodać generator PDF z wbudowaną czcionką i plikiem jej licencji (D3). Weryfikacja: testy scenariuszy „Karta przez managera”, „Długie znaki” i „Część kart otrzymana”, rozmiaru strony A4 i mieszczenia się 5 łączności; obraz strony obejrzany po zamianie na PNG.

## 4. Okno i druk

- [x] 4.1 Dodać okno „Drukuj karty QSL” z listą, wyborem drogi i arkusza, rysunkiem arkusza i przesunięciem oraz polecenie „Drukuj karty…” (D1). Weryfikacja: testy na `App` wszystkich scenariuszy „Okno Drukuj karty QSL” i „Karty do druku”, kliknięcia naklejki na rysunku i zamknięcia razem z logiem; test zgodności kluczy tłumaczeń.
- [x] 4.2 Dodać druk na macOS według wyniku zadania 1.1 (D5). Weryfikacja: ręcznie scenariusze „Podgląd i skala”, „Radio w trakcie drukowania” i „Rezygnacja na macOS”.
- [x] 4.3 Dodać otwieranie PDF na Windows i Linuksie, przypomnienie o skali i usuwanie pliku (D5). Weryfikacja: testy na atrapie otwierania pliku: „Otwarcie PDF”, „Brak programu do PDF” i usunięcie pliku przy zamknięciu.
- [x] 4.4 Dodać pytanie o oznaczenie, stronę próbną, błędy i wpisy w Dzienniku (D6, D8). Weryfikacja: testy scenariuszy „Wydruk udany”, „Zacięty papier”, „Karta zmieniona w międzyczasie” i wszystkich wpisów; strona próbna nie pyta o oznaczenie.
- [x] 4.5 Opisać druk naklejek w `README.md`: kolejkę, okno, stronę próbną, skalę 100% i różnice między systemami. Weryfikacja: nazwy poleceń i pól zgodne z `pl.ftl`.

## 5. Sprawdzenie całości

- [x] 5.1 Wydrukować na macOS stronę próbną, a potem kilka kart na prawdziwym arkuszu naklejek, w tym od napoczętego miejsca. Weryfikacja: operator potwierdza, że tekst mieści się na naklejkach, a karty po oznaczeniu mają stan „wysłana”.
- [x] 5.2 Sprawdzić ręcznie druk z PDF na Windows i Linuksie. Weryfikacja: przy skali 100% obrysy strony próbnej mają wymiary z formatu.
- [x] 5.3 Uruchomić `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate add-qsl-label-printing --strict`. Weryfikacja: wszystkie trzy przechodzą.

## Workflow follow-up

- Wdrożyć po `add-qsl-card-sending`, z której pochodzą stan, droga i manager karty.
