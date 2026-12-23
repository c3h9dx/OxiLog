# Tasks

## 1. Wiek w oknie Cluster

- [x] 1.1 Kolumna wieku zamiast czasu UTC z tekstami po polsku i angielsku (D1, D3). Weryfikacja: test funkcji wieku dla 0 s, 59 s, 60 s, 5 min 30 s, 60 min i czasu z przyszłości w obu językach; test zgodności kluczy tłumaczeń przechodzi.
- [x] 1.2 `ClusterTick` co 30 s (D2). Weryfikacja: istniejące testy wygaszania spotów i ich oznaczeń przechodzą; „Cisza na clusterze” w zadaniu 2.2.
- [x] 1.3 README: wiek zamiast czasu UTC w opisie spotów (DX Cluster, WSJT-X). Weryfikacja: opis zgodny ze specyfikacją.

## 2. Sprawdzenie całości

- [x] 2.1 `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate show-spot-age --strict` bez błędów.
- [x] 2.2 Ręcznie w programie: nowy spot z „Teraz”, zmiana na „1 min” i dalej bez ruszania myszą, nagłówek i teksty po polsku i angielsku, najdłuższy wiek mieści się w kolumnie. Weryfikacja: wynik potwierdzony przez operatora.
