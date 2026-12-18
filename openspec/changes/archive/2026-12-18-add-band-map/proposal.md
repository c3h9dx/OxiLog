# Proposal

## Why

Lista spotów w oknie Cluster mówi „kto”, ale nie pokazuje, co jest obok mojej częstotliwości. Band Map rysuje pasmo jako pionową skalę z moją częstotliwością pośrodku i spotami obok, więc operator od razu widzi stacje w zasięgu kilku kHz, a kliknięciem przestraja radio. Skala jest też miejscem, w którym `add-station-presence` pokaże stanowiska teamu (lewa strona skali).

## What Changes

- **Okno Band Map**: pionowa skala częstotliwości bieżącego pasma; moja częstotliwość (z radia albo z pola New QSO) w środku i zaznaczona; skala podąża za przestrajaniem.
- **Spoty po prawej stronie skali**, przy swoich częstotliwościach, z listy spotów `add-dx-cluster`; nakładające się podpisy rozsuwane, starsze spoty bledsze.
- **Kliknięcie spotu**: jak dwuklik w oknie Cluster, czyli New QSO i przestrojenie radia. **Kliknięcie w pustą skalę** przestraja radio na wskazaną częstotliwość.
- **Rozpiętość skali** zmieniana kółkiem myszy (przybliżanie i oddalanie) i zapamiętywana lokalnie.
- Lewa strona skali zostaje wolna; stanowiska teamu doda `add-station-presence`.
- Poza zakresem: kolory nowych krajów i stref (w `add-dxcc`), kilka pasm naraz, wskaźnik szerokości filtra radia, wodospad SDR.

## Capabilities

### New Capabilities

- `band-map`: okno Band Map: skala częstotliwości pasma, moja częstotliwość, spoty, kliknięcie spotu i skali, rozpiętość.

### Modified Capabilities

Brak.

## Impact

- **Kod aplikacji** (`crates/app`): okno `WindowKind::BandMap` rysowane na płótnie iced (`canvas`), układ podpisów spotów, obsługa kółka i kliknięć, tłumaczenia pl i en.
- **Rdzeń** (`crates/core`): granice pasm do zakresu skali (rozszerzenie tabeli pasm z `add-rig-control`).
- **Zależności**: brak nowych.
- **Zależność od zmian**: wymaga `add-rig-control` (moja częstotliwość, przestrajanie) i `add-dx-cluster` (lista spotów, spot do New QSO).
