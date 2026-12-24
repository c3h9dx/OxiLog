# Zadania

## 1. Podkład

- [ ] 1.1 Dodać regułę szerokości odniesienia jako czystą funkcję stanu i czasu (D2). Weryfikacja: testy pierwszego rysowania, serii zmian co 16 ms bez nowego odniesienia, nowego odniesienia po 150 ms, skali poza zakresem i zmiany samych pustych pasów.
- [ ] 1.2 Dodać widżet podkładu z przesunięciem i skalą oraz dostosować `MapCache` (D1, D3). Weryfikacja: testy z licznikiem `draw_world`: jedno rysowanie na serię zmian rozmiaru i jedno po jej zakończeniu, natychmiastowe rysowanie po zmianie motywu; istniejący test pamięci podręcznej przechodzi.

## 2. Mapa

- [ ] 2.1 Złożyć Mapę z widżetu podkładu i `canvas` z nakładkami (D1). Weryfikacja: testy scenariuszy „Przeciąganie krawędzi okna”, „Koniec zmiany rozmiaru” i „Zmiana motywu w trakcie zmiany rozmiaru”; obraz po zakończeniu zmiany rozmiaru jest taki sam jak obraz mapy otwartej od razu w tym rozmiarze, a mapa VUCC się nie zmienia.

## 3. Sprawdzenie całości

- [ ] 3.1 Sprawdzić ręcznie w wersji release, w obu motywach: zmianę rozmiaru okna głównego z ramką Mapy, przeciąganie granicy ramki i osobne okno Mapy w trybie wielookienkowym. Weryfikacja: zmiana rozmiaru jest tak samo płynna jak bez Mapy, a znaczniki nie przesuwają się względem lądu.
- [ ] 3.2 Uruchomić `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate scale-map-while-resizing --strict`. Weryfikacja: wszystkie trzy przechodzą.
