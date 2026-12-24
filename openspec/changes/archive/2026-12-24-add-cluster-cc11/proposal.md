# Propozycja: format CC11, polecenia po zalogowaniu i dymek spotu

## Why

W zwykłym tekście serwer DX Cluster skraca komentarz spotu, więc giną np. dalsze referencje SOTA i POTA. DXSpider i GoCluster mają format CC11 z pełnym komentarzem i datą, ale program go nie czyta, a po połączeniu nie wysyła nic poza znakiem. Polecenia trzeba wpisywać ręcznie po każdym połączeniu, a tabela zapełnia się dopiero nowymi spotami. W tabeli nie widać też kraju, stref i kierunku stacji.

## What Changes

- **Odczyt CC11:** spoty w formacie CC11 trafiają do tabeli tak jak dotychczasowe. Program czyta oba formaty przez cały czas połączenia, więc nie trzeba podawać rodzaju serwera.
- **Polecenia po zalogowaniu:** nowe pole przy każdym serwerze na karcie Cluster. Program wysyła je po każdym połączeniu, także ponownym. Zapis `\n` w polu rozdziela kolejne polecenia.
- **Wartość domyślna `set/ve7cc\nsh/dx 5`:** włącza CC11 i pobiera pięć ostatnich spotów. Dostają ją także serwery z już zapisanych ustawień. Puste pole oznacza, że program nic nie wysyła.
- **Format w dymku:** dymek nad nazwą serwera w oknie Cluster podaje, w jakim formacie przychodzą spoty, rozpoznanym po ostatnim spocie.
- **Dymek spotu:** po wskazaniu wiersza w oknie Cluster program pokazuje dane spotu bez komentarza: datę, kraje, strefy, lokatory, azymut, odległość, serwery i znaczenie kolorów. Działa dla spotów w zwykłym tekście, w CC11 i z WSJT-X; brakujące dane są pomijane.
- **Łączenie danych:** gdy ten sam spot przychodzi z drugiego serwera, program uzupełnia brakujące dane i skrócony komentarz.
- Poza zakresem: format JSON GoClustera, dymek na Band Mapie, nowe kolumny tabeli i przenoszenie lokatora ze spotu do New QSO.

## Capabilities

### New Capabilities

### Modified Capabilities

- `dx-cluster`: odczyt CC11, polecenia po zalogowaniu, format spotów w dymku serwera, dymek spotu i łączenie danych z kilku serwerów.
- `app-log`: wpisy o wysłanych poleceniach i formacie spotów.

## Impact

- `crates/core`: `spot.rs` (odczyt CC11, dodatkowe dane spotu, łączenie powtórzeń).
- `crates/app`: `cluster.rs`, `cluster_view.rs`, `app.rs`, `state.rs`, `locales/*.ftl`.
- Ustawienia: nowe pole serwera z wartością domyślną.
- `README.md`: rozdział DX Cluster, w tym zdanie, że znak jest jedyną informacją wysyłaną samodzielnie, oraz Dziennik.
- Zmiana opiera się na kodzie `add-cluster-spotting` (zdarzenie `LoggedIn`, dymek serwera do spotów).
- Bez zmian w bazie i zależnościach.
