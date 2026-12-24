# Zadania

## 1. Ikonki stanu

- [x] 1.1 Narysować ikonki trzech stanów z kolorami zależnymi od motywu (D1, D2). Weryfikacja: test obrazu, że każdy stan ma inny kształt także w odcieniach szarości, i test kontrastu 3:1 w obu wyglądach.
- [x] 1.2 Zastąpić napisy w pasku serwerów ikonkami z dymkiem i stałym miejscem, usunąć nieużywane tłumaczenie i opisać ikonki w README (D3). Weryfikacja: testy trzech scenariuszy „Ikonka stanu serwera” oraz test, że położenie elementów paska jest takie samo we wszystkich stanach.

## 2. Sprawdzenie całości

- [x] 2.1 Sprawdzić ręcznie pasek z kilkoma serwerami w obu trybach okien i obu wyglądach, z łączeniem, zerwaniem sieci i wyłączeniem serwera. Weryfikacja: ikonki są czytelne i ostre, a dymek nie jest ucięty.
- [x] 2.2 Uruchomić `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate add-cluster-status-icons --strict`. Weryfikacja: wszystkie trzy przechodzą.
