# Proposal

## Why

Okno Mapa ma dziś pod mapą trzy wiersze tekstu (moja pozycja, korespondent, azymut i odległość), które zabierają miejsce samej mapie, zwłaszcza w małej ramce. Operatora interesuje z nich tylko kierunek i odległość do korespondenta. Mapa ma więc zajmować całe okno, azymut i odległość mają być zawsze naniesione na mapę (okno Mapa nie da się zmniejszyć poniżej rozmiaru, przy którym napis się mieści), a azymut ma być widoczny także w oknie New QSO, gdzie operator patrzy przy wpisywaniu.

## What Changes

- **Mapa zajmuje całe okno**: znikają wiersze tekstu pod mapą. Mapa zachowuje proporcje 2:1 i wypełnia okno w jednym wymiarze w całości; w drugim zostają puste pasy po obu stronach (mapa wyśrodkowana). Południk 0° zawsze w środku.
- **Azymut i odległość na mapie**: krótki napis (np. „300° · 471 km”) w rogu mapy, zawsze, gdy znane są obie pozycje.
- **Minimalny rozmiar Mapy**: okna systemowego Mapy i ramki Mapy nie da się zmniejszyć tak, by mapa była mniejsza niż 300 × 150 px; w trybie jednookienkowym okno główne dostaje odpowiednie minimum, a przeciąganie podziału nie zmniejsza ramki Mapy poniżej niego.
- **Long path**: obok linii krótkiej drogi (short path) mapa rysuje linię długiej drogi (long path) po kole wielkim, w kolorze niebieskim motywu, bez napisu z azymutem ani odległością.
- **Bez napisów o pozycjach**: współrzędne własnej stacji i korespondenta oraz informacja o nieznanej pozycji stacji znikają; pozycje pokazują tylko znaczniki.
- **Azymut w New QSO**: obok pola lokatora korespondenta, gdy znane są obie pozycje (te same, które pokazuje Mapa).
- **Spójność z planowanymi zmianami**: `add-space-weather` pokaże indeks K i SFI jako napis na mapie (w tym samym rogu, zawsze widoczny jak azymut), a `add-dxcc` oznaczy przybliżoną pozycję korespondenta w napisie na mapie, a nie w tekście pod mapą.
- Poza zakresem: odległość w New QSO, przybliżanie i przesuwanie mapy, wyśrodkowanie na własnej stacji.

## Capabilities

### New Capabilities

Brak.

### Modified Capabilities

- `map-view`: mapa wypełnia okno; azymut i odległość jako napis na mapie; minimalny rozmiar okna i ramki Mapy; linia long path; brak tekstów o pozycjach i o nieznanej pozycji stacji.
- `qso-entry`: nowe wymaganie: azymut do korespondenta w oknie New QSO.

## Impact

- **Kod aplikacji** (`crates/app`): `map.rs` (dopasowanie prostokąta 2:1 wyśrodkowanego w obu osiach, napis rysowany na płótnie, linia long path, usunięcie wierszy tekstu), minimalny rozmiar okna Mapy i ramki Mapy (`app.rs`, `dock.rs`, `ui.rs`), droga long path w `hlog_core::geo`, widok New QSO w `ui.rs` (azymut przy lokatorze), wspólna funkcja pozycji własnej i korespondenta dla Mapy i New QSO, tłumaczenia pl i en (usunięcie kluczy `map-me`, `map-me-unknown`, `map-dx`, `map-dx-none`).
- **Planowane zmiany**: poprawione delty `map-view` w `add-space-weather` (napis K i SFI bez progu rozmiaru) i `add-dxcc`.
- **Dostępność**: teksty pod mapą były czytane przez czytnik ekranu; dostępność w iced jest wstrzymana (add-platforms D3), a azymut w New QSO jest zwykłym tekstem.
