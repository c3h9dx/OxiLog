# Tasks

## 1. Geometria i rozkład podpisów (D1, D2)

- [x] 1.1 Funkcje bez UI: zakres skali z mojej częstotliwości, rozpiętości i granic pasma; krok podziałek; położenie częstotliwości na osi i częstotliwość z położenia (zaokrąglenie do 100 Hz). Weryfikacja: testy: środek na 14 025 kHz, przycięcie przy 14 000 kHz (znacznik poza środkiem), kroki podziałek dla 2 kHz, 50 kHz i 350 kHz, 14 031,23 kHz → 14 031,2 kHz.
- [x] 1.2 `layout_labels`: rozsuwanie podpisów bez nakładania, przesunięcie grupy przy krawędzi, limit liczby podpisów z liczbą pominiętych. Weryfikacja: testy: dwa spoty 200 Hz od siebie nie nachodzą, kolejność zachowana, wszystkie podpisy w oknie, przepełnienie zgłasza liczbę pominiętych u góry i u dołu.

## 2. Okno Band Map (band-map)

- [x] 2.1 `WindowKind::BandMap` w menu Okno (także natywnym menu macOS): płótno ze skalą w pamięci podręcznej, znacznik mojej częstotliwości, informacja o nieznanej częstotliwości; tłumaczenia pl i en (D3). Weryfikacja: test kluczy tłumaczeń; ręcznie w obu trybach okien scenariusze „Otwarcie okna Band Map”, „Skala pasma 20M”, „Brak częstotliwości”.
- [x] 2.2 Spoty po prawej stronie z linią do skali, bledsze po 15 min, lewa strona wolna. Weryfikacja: ręcznie na udawanym serwerze clustera (spoty z testów `add-dx-cluster`) scenariusze „Spoty obok siebie” i „Nowy spot”; zrzut ekranu w opisie przeglądu.
- [x] 2.3 Rozpiętość kółkiem, zapamiętana dla pasma w `Settings.band_map` (D1). Weryfikacja: test odczytu starego `settings.ron` bez pola; ręcznie scenariusz „Przybliżenie” i zachowanie rozpiętości po ponownym uruchomieniu.
- [x] 2.4 Kliknięcie spotu i kliknięcie w skalę (D4). Weryfikacja: ręcznie z `rigctld -m 1` scenariusze „Przestrojenie radia”, „Wybranie spotu z Band Map”, „Przestrojenie na wolne miejsce”; bez radia: kliknięcie zmienia tylko pole częstotliwości.
- [x] 2.5 Sprawdzenie całości na paczce `HLog.app`: bezczynność procesora przy stałej częstotliwości i bez nowych spotów (pomiar `ps`), płynność przy kręceniu gałką radia (odczyt 250 ms). Weryfikacja: wyniki w opisie przeglądu; `cargo test --workspace` i `cargo clippy --workspace --all-targets -- -D warnings` bez błędów.

## Workflow follow-up

- Kolory nowych krajów i stref na Band Mapie powstaną w `add-dxcc`.
- Stanowiska teamu po lewej stronie skali powstaną w `add-station-presence`.
