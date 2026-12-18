# Design

## Context

- Spoty są jedną listą w stanie aplikacji (`add-dx-cluster`), z częstotliwością w Hz, znakiem, czasem i emisją; wygaszanie po 60 min.
- Moja częstotliwość: stan radia (`add-rig-control`) albo `Entry.freq_khz`; polecenie `Tune` i funkcja „spot do New QSO” już istnieją.
- Mapa (`map.rs`) rysuje na płótnie iced z pamięcią podręczną geometrii; Band Map używa tego samego wzoru.
- Program nie ma stałego taktu; przerysowanie tylko po zmianie stanu.
- Specyfikacja: `specs/band-map/spec.md`.

## Goals / Non-Goals

**Goals:**
- Czytelne podpisy przy gęstych spotach (np. CW w zawodach) bez nakładania.
- Układ (pozycje podpisów) liczony czystą funkcją, testowalną bez UI.
- Miejsce po lewej stronie skali i kształt danych gotowe na stanowiska teamu.

**Non-Goals:**
- Kilka pasm naraz, ręczne przewijanie skali bez przestrajania (skala zawsze trzyma moją częstotliwość).
- Wskaźnik szerokości filtra, wodospad.

## Decisions

### D1. Geometria skali

- Środek skali = moja częstotliwość; rozpiętość `span` w Hz; zakres `[f − span/2, f + span/2]` przycięty do granic pasma (wtedy przesunięty, a znacznik odsunięty od środka).
- Podziałki: krok dobrany do rozpiętości (100 Hz, 500 Hz, 1, 5, 10, 25 kHz), tak by odstęp między opisami był co najmniej ~40 px.
- Kółko: `span` mnożone przez 0,8 albo 1,25, ograniczone do 2 kHz…szerokość pasma; zapisywane lokalnie dla każdego pasma osobno (`Settings.band_map.span_by_band`), bo 160M i 10M potrzebują innych rozpiętości.

### D2. Rozkład podpisów: rozsuwanie w pionie

Czysta funkcja `layout_labels(spots_y: &[f32], label_h, top, bottom) -> Vec<f32>`: sortuje według położenia, przesuwa podpisy w dół tak, żeby nie nachodziły na siebie, a potem całą grupę w górę, jeśli wychodzi poza okno. Każdy podpis łączy z punktem na skali cienka linia. Spoty poza widocznym zakresem nie są rysowane. Ten sam algorytm posłuży lewej stronie (stanowiska teamu).

- Alternatywa: kolumny podpisów obok siebie. Odrzucona: wąskie okno Band Map (typowo ~200 px) mieści jedną kolumnę.

### D3. Rysowanie i pamięć podręczna

Dwie warstwy płótna: skala z podziałkami (pamięć podręczna, klucz: zakres i rozmiar) oraz spoty i znacznik (rysowane przy każdej zmianie listy spotów albo częstotliwości). Bledsze spoty (> 15 min) liczone przy rysowaniu; wygaszanie co minutę z `add-dx-cluster` i tak wywołuje przerysowanie, więc bez nowego taktu.

### D4. Kliknięcia

- Trafienie w prostokąt podpisu → „spot do New QSO” z `add-dx-cluster` (to samo zachowanie co dwuklik w Clusterze).
- Kliknięcie gdzie indziej na skali → częstotliwość z położenia, zaokrąglona do 100 Hz → `Tune` bez emisji albo zmiana pola częstotliwości (pasmo z częstotliwości).

### D5. Dostępność

Płótno ma jedną nazwę dla czytnika („Band Map”). Pełna dostępność czeka na obsługę dostępności w iced (add-platforms D3); do tego czasu te same spoty są dostępne w tabeli okna Cluster.

## Risks / Trade-offs

- [Bardzo gęste pasmo (zawody CW) daje więcej podpisów niż mieści okno] → Rozsuwanie zachowuje kolejność; gdy podpisy nie mieszczą się, rysowane są najbliższe mojej częstotliwości, a liczba pominiętych pokazana na górze i dole skali.
- [Szybkie kręcenie gałką radia daje wiele przerysowań] → Odczyt radia co 250–2000 ms ogranicza częstość; przerysowanie skali z pamięci podręcznej jest tanie.

## Open Questions

Brak.
