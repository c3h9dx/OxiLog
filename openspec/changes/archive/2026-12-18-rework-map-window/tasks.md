# Tasks

## 1. Mapa wypełnia okno (map-view)

- [x] 1.1 `fit_2_to_1` wyśrodkowane w obu osiach; usunięcie wierszy tekstu spod mapy i nieużywanych kluczy tłumaczeń; płótno na cały obszar okna (D1). Weryfikacja: testy `fit_2_to_1` dla scenariuszy „Szerokie okno” (900 × 300 → 600 × 300, pasy po 150 px) i „Wysokie okno” (400 × 400 → 400 × 200, pasy po 100 px); test kluczy tłumaczeń (brak nieużywanych kluczy).
- [x] 1.2 Napis z azymutem i odległością na mapie, w lewym dolnym rogu, zawsze przy znanych obu pozycjach (D2). Weryfikacja: ręcznie w obu trybach okien scenariusze „Azymut i odległość” i „Profil bez pozycji”; zrzuty ekranu w opisie przeglądu.
- [x] 1.3 Minimalny rozmiar Mapy: `min_size` okna systemowego Mapy, minimum ramki Mapy przy przeciąganiu podziału i dynamiczne minimum okna głównego w trybie jednookienkowym (D4). Weryfikacja: testy obliczenia minimalnego obszaru ramek z drzewa podziałów (domyślny układ, Mapa w pionowym i poziomym podziale); ręcznie scenariusze „Zmniejszanie okna systemowego Mapy”, „Przeciąganie podziału ramek” i „Zmniejszanie okna głównego”.
- [x] 1.4 Linia long path w kolorze `primary`, bez napisu (D5). Weryfikacja: testy `geo::long_path` (koniec w obu punktach, długość 2π − d, środek w antypodzie środka krótkiej drogi, brak linii dla punktów pokrywających się); ręcznie scenariusz „Obie drogi”.

## 2. Azymut w New QSO (qso-entry)

- [x] 2.1 Wspólna funkcja pozycji dla Mapy i New QSO; etykieta `Az …°` przy polu lokatora korespondenta (D3); tłumaczenia pl i en. Weryfikacja: test funkcji pozycji i formatu azymutu (JO90 → JO62 około 300°, brak przy „JO6” i przy profilu bez pozycji); ręcznie scenariusze „Wpisanie lokatora” (z zamkniętą Mapą) i „Niepełny lokator”.
- [x] 2.2 Sprawdzenie całości na paczce `HLog.app`: Mapa w małej i dużej ramce, okno systemowe Mapy w trybie wielookienkowym, bezczynność procesora bez zmian (pomiar `ps`). Weryfikacja: wyniki w opisie przeglądu; `cargo test --workspace` i `cargo clippy --workspace --all-targets -- -D warnings` bez błędów.

## Workflow follow-up

- Zarchiwizować tę zmianę przed `add-space-weather` i `add-dxcc`, których delty `map-view` zakładają napis na mapie.
