# Tasks

## 1. Szerokość tabeli spotów (D1)

- [x] 1.1 `table::fit_widths(base, available)`: jedna funkcja dla tabeli QSO i tabeli spotów. Jeśli `fit-log-table-width` jest już wdrożona, uogólnić jej `column_widths`; jeśli nie, wprowadzić nową funkcję, z której `fit-log-table-width` potem skorzysta. Weryfikacja testami:
  - szerokość mniejsza od sumy i równa sumie zwraca `base`;
  - dwukrotna szerokość podwaja każdą kolumnę;
  - dla 8 i 12 kolumn i kilku szerokości suma wyników jest dokładnie równa dostępnej szerokości.
- [x] 1.2 Tabela spotów w `responsive`, szerokości nagłówka i wierszy z `fit_widths`, z odjętym paskiem przewijania. Weryfikacja: ręcznie w obu trybach okien scenariusze „Szerokie okno Cluster” i „Wąskie okno Cluster”.

## 2. Kolumna Serwer (D2)

- [x] 2.1 `Spot.sources` w `hlog-core`; `SpotList::add` przy powtórzeniu dopisuje brakujące źródło, nie dubluje go i zwraca `true`. Weryfikacja testami w `spot.rs`:
  - ten sam spot z serwerów 2 i 1 daje jeden spot ze źródłami `[2, 1]`;
  - ponowny spot z serwera 2 nie zmienia źródeł;
  - spot spoza powtórzeń ma jedno źródło.
- [x] 2.2 `on_cluster` ustawia źródło spotu; kolumna Serwer (ostatnia, 110 px) z bieżącymi nazwami serwerów, bez usuniętych; nagłówek `cluster-col-server` w pl i en. Weryfikacja:
  - test kluczy tłumaczeń;
  - ręcznie na dwóch udawanych serwerach clustera scenariusze „Serwer spotu” i „Ten sam spot z dwóch serwerów”;
  - po zmianie nazwy serwera w Ustawieniach kolumna pokazuje nową nazwę.

## 3. Historia konsoli dla każdego serwera (D3)

- [x] 3.1 `App.console` jako mapa numer serwera → `Console`. Linie, polecenia i komunikat o łączeniu trafiają do historii serwera, bez prefiksu `[nazwa]`. Usunięcie serwera w Ustawieniach usuwa jego historię i przenosi wybór. Weryfikacja testami w `app.rs` albo `cluster.rs`:
  - linie dwóch serwerów trafiają do osobnych historii;
  - limit 500 linii działa dla każdej historii osobno;
  - rozłączenie zostawia historię i wybór;
  - usunięcie serwera usuwa historię.
- [x] 3.2 Konsola w oknie: lista wyboru obejmuje serwery połączone i serwery z historią; pokazywana historia wybranego serwera; wysyłanie tylko do połączonego. Weryfikacja: ręcznie na dwóch udawanych serwerach scenariusze „Przełączenie historii”, „Historia rozłączonego serwera” i „Ostatnie spoty”.

## 4. Sprawdzenie całości

- [x] 4.1 Paczka `HLog.app`: oba tryby okien, dwa serwery naraz, zrzuty ekranu w opisie przeglądu. Weryfikacja: `cargo test --workspace` i `cargo clippy --workspace --all-targets -- -D warnings` bez błędów; `openspec validate improve-cluster-window --strict`.

## Workflow follow-up

- Archiwizacja dopiero po archiwizacji `add-dx-cluster`, bo delta modyfikuje wymagania ze specyfikacji `dx-cluster`, która powstaje w tamtej zmianie.
