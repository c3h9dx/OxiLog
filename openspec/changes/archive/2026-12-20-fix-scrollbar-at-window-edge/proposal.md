# Propozycja: pasek przewijania przy krawędzi okna

## Why

Gdy okno New QSO jest za małe na swoją zawartość, pionowy pasek przewijania rysuje się zaraz za najszerszym wierszem (za przyciskiem „Zapisz”), a nie przy prawej krawędzi okna. Pasek „wisi” w środku okna, a obszar po jego prawej stronie nie reaguje na przewijanie. Ten sam błąd mają inne okna i listy z przewijaną zawartością.

## What Changes

- Pionowy pasek przewijania okna albo ramki jest zawsze przy jej prawej krawędzi, niezależnie od szerokości zawartości. Kółko myszy przewija zawartość w całej szerokości okna.
- Poprawka obejmuje wszystkie okna z tym błędem:
  - New QSO w układach Standard i Contest;
  - Edycja QSO;
  - Ustawienia (wszystkie karty) i lista pól Profilu QSO;
  - Contest;
  - DXCC;
  - raport z polecenia (np. po imporcie) i lista wyników importu ADIF;
  - lista operatorów w oknie operatora.
- Okna, które już mają pasek przy krawędzi (Dziennik, Dyplomy, ekran startowy, tabele Log, Last QSO i Cluster), nie zmieniają się.

## Capabilities

### New Capabilities

Brak.

### Modified Capabilities

- `workspace-windows`: nowe wymaganie dotyczące położenia paska przewijania w oknach i ramkach.

## Impact

- `crates/app/src/ui.rs`, `crates/app/src/contest_view.rs`, `crates/app/src/dxcc_view.rs`: przewijane obszary okien.
- Bez zmian w danych, ustawieniach, rdzeniu logu i Dzienniku programu.
