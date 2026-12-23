# Zadania

## 1. Próba

- [x] 1.1 Sprawdzić na małym programie w `spikes/` okno iced dopasowane do treści (D3, D7, D8): pomiar i zmianę rozmiaru przy otwarciu i zmianie treści, `set_resizable` z zielonym przyciskiem na macOS, wyłączone minimalizowanie oraz wybór pliku z okna, które zostaje, i z okna, które się zamyka. Weryfikacja: wynik na macOS zapisany w design.md; jeśli dopasowanie zawodzi, zatrzymać prace i uzgodnić stałe rozmiary.

## 2. Okno dialogowe

- [x] 2.1 `MainDialog`, `top_main_dialog()` i treść okien dialogowych wspólna dla obu trybów, z tytułem osobno (D2, D7). Weryfikacja: test kolejności wszystkich 12 okien dialogowych; istniejące testy trybu jednookienkowego przechodzą bez zmian.
- [x] 2.2 Otwieranie, zamykanie i rysowanie osobnego okna w trybie wielookienkowym (D1). Weryfikacja: testy „Import ADIF przy małym New QSO”, „Przełączenie trybu przy otwartym oknie dialogowym” i „Problematyczne wpisy z podsumowania”; okno nie pojawia się w zapisanych ustawieniach ani w menu Okno.
- [x] 2.3 Rozmiar i położenie (D3, D4), z wysokościami liczonymi z okna, w którym rysowane jest okno dialogowe. Weryfikacja: testy zmiany wysokości między etapami importu, ograniczenia do ekranu, New QSO na drugim monitorze i pola „Problematycznych wpisów” rosnącego z oknem; każde z 12 okien dialogowych ma w swoim oknie widoczne wszystkie przyciski.
- [x] 2.4 Przycisk zamknięcia (D7) i wybór pliku (D8). Weryfikacja: testy zamykania dla każdego okna dialogowego, w tym trwającego importu, wyboru zawodów i okna Operator z multi-op i bez.

## 3. Blokada i klawiatura

- [x] 3.1 Blokada New QSO dla myszy i klawiatury (D5). Weryfikacja: testy „Pisanie w zablokowanym New QSO” i „Zasłonięte okno dialogowe” na prawdziwym widoku; zamknięcie New QSO nadal kończy program.
- [x] 3.2 Uaktywnianie okna, klawisze i powrót do New QSO (D6). Weryfikacja: testy scenariuszy „Okna dialogowe na wierzchu”, „Raport przy aktywnym innym programie”, „Powrót do New QSO po oknie dialogowym” oraz zmienionych scenariuszy `operator-session`; skróty zawodów nie działają przy otwartym oknie dialogowym.
- [x] 3.3 Przewijanie okien dialogowych w trybie jednookienkowym (D9). Weryfikacja: test „Niskie okno główne”.
- [x] 3.4 Opisać w README okna dialogowe w trybie wielookienkowym i blokadę New QSO. Weryfikacja: opis zgadza się z programem.

## 4. Sprawdzenie całości

- [x] 4.1 Sprawdzić ręcznie na kopii z osobnym katalogiem danych, w trybie wielookienkowym z domyślnym New QSO: każde z 12 okien dialogowych, zmianę operatora z okna Log z wpisaniem znaku bez myszy, zapis i wybór pliku z okna dialogowego, raport przy aktywnym innym programie, New QSO na drugim monitorze i przełączenie trybu przy otwartym oknie dialogowym; w trybie jednookienkowym okna dialogowe w niskim oknie głównym. Weryfikacja: wszystkie przyciski są osiągalne, a okna nie migają.
- [x] 4.2 Uruchomić `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate add-dialog-window --strict`. Weryfikacja: wszystkie trzy przechodzą.
