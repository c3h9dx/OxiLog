# Tasks

## 1. Przyciski w New QSO

- [x] 1.1 Aktywność przycisków F1–F8 (D1). Weryfikacja: test na `App`: CW i SSB, treść pusta, z samych odstępów i ustawiona, różna w Run i S&P, zmiana emisji z radia; klawisz F1 przy SSB nadal pokazuje przyczynę.
- [x] 1.2 Prawy przycisk myszy na każdym przycisku (D2). Weryfikacja: test, że komunikat powstaje dla treści pustej i ustawionej, także przy SSB, i wskazuje właściwy zestaw oraz klawisz.

## 2. Przejście do karty Komunikaty

- [x] 2.1 Otwarcie Ustawień na karcie Komunikaty z zatwierdzeniem poprzedniej karty (D3). Weryfikacja: test na `App` w obu trybach okien, także z kartami Radio i QRG otwartymi wcześniej z niedokończonym wpisem.
- [x] 2.2 Fokus i przewinięcie do pola treści (D3). Weryfikacja: testy: fokus od razu w trybie jednookienkowym i przy otwartym oknie, po `Opened` dla nowego okna, raz, i wcale po zamknięciu Ustawień; test operacji przewijania na drzewie widżetów dla pierwszego i ostatniego wiersza.
- [x] 2.3 README: nieaktywne przyciski i prawy przycisk myszy. Weryfikacja: opis zgodny ze specyfikacją.

## 3. Sprawdzenie całości

- [x] 3.1 `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate disable-idle-cw-buttons --strict` bez błędów.
- [x] 3.2 Ręcznie w programie, w obu trybach okien: przyciski przy CW i SSB, wyczyszczone makro F8 w S&P, prawy przycisk myszy na nim i na przycisku z treścią, z zamkniętymi i otwartymi Ustawieniami, wpisanie treści bez klikania w pole. Weryfikacja: wynik potwierdzony przez operatora.
