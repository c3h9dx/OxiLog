# Propozycja

## Dlaczego

Gdy cluster przysyła kolejny spot tej samej stacji na innej częstotliwości, Band Map rysuje ją dwa razy: w starym i nowym miejscu. Stacja zwykle zmieniła częstotliwość, więc stary podpis wprowadza w błąd i zajmuje miejsce na skali.

## Co się zmienia

- Band Map pokazuje dla danego znaku i emisji tylko najnowszy spot z bieżącego pasma. Nowy spot tej samej stacji w tej samej emisji na innej częstotliwości zastępuje stary podpis na skali.
- Spoty tej samej stacji w różnych emisjach (np. CW i SSB) są nadal rysowane osobno.
- Lista spotów w oknie Cluster się nie zmienia: nadal pokazuje wszystkie spoty jako historię.

## Możliwości

### Nowe możliwości

Brak.

### Zmieniane możliwości

- `band-map` — nowe wymaganie „Jeden podpis na stację i emisję”: na skali tylko najnowszy spot danego znaku w danej emisji.

## Wpływ

- `crates/app/src/bandmap.rs`: wybór spotów do narysowania w `band_map_window`.
- Bez zmian w `crates/core` (lista spotów, duplikaty, okno Cluster) i w ustawieniach.
