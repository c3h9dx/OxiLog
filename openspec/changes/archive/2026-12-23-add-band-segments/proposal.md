# Proposal

## Why

Spot bez nazwy emisji w komentarzu dostaje dziś emisję z wbudowanej tabeli, która ma luki i nie da się jej zmienić. Na 7225 albo 7050 kHz spot nie ma emisji, więc w zawodach liczących duplikaty osobno dla emisji program nie rozpoznaje duplikatu, nie koloruje stacji, a skok Ctrl+↑ i tak na nią przechodzi. Do tego Band Mapa w trybie Contest używa innych kolorów niż Cluster.

## What Changes

- Ustawienia dostają kartę **QRG**: tabelę pasm od 160 m do 2 m z czterema częstotliwościami: początek pasma, koniec CW (początek emisji cyfrowych), koniec cyfrowych (początek fonii) i koniec pasma. Wartości domyślne są dla 1. Regionu IARU; koniec 40 m to 7200 kHz. Karta ma kontrolę wpisów i przywracanie wartości domyślnych.
- Emisja spotu wynika kolejno z komentarza (albo z WSJT-X), z typowych częstotliwości FT8 i FT4 oraz z tabeli QRG. Między granicami pasma nie ma już luk.
- Spot z segmentu cyfrowego bez dokładnej emisji ma emisję „DIGI”. Taki spot liczy się do duplikatów, kolorów i filtra, ale jego wybranie nie zmienia emisji w New QSO ani w radiu.
- Band Mapa pokazuje pasmo tylko między pierwszą a ostatnią częstotliwością z tabeli.
- Spoty spoza granic są ukryte w Clusterze i na Band Mapie, a skok je pomija. Po zmianie granic wracają od razu.
- Kolory w trybie Contest są takie same w Clusterze i na Band Mapie. Czerwony tekst oznacza stację, która da punkty, a zielone tło w Clusterze i zielona ramka na Band Mapie nowy mnożnik. Stacja warta 0 punktów nie jest czerwona. Pomarańczowy zostaje tylko w trybie Standard.

Poza zakresem: granice dla pasm spoza tabeli, osobne tabele dla Regionów 2 i 3, więcej niż jeden segment tej samej emisji na paśmie, zmiana listy częstotliwości FT8 i FT4 przez użytkownika, zaznaczanie segmentów na skali Band Mapy, blokada QSO poza granicami oraz zmiana pasma w logu, imporcie i eksporcie.

## Capabilities

### New Capabilities

Brak.

### Modified Capabilities

- `app-settings`: nowa karta QRG z granicami pasm, ich kontrolą, przywracaniem i wpisami w Dzienniku.
- `dx-cluster`: emisja spotu z tabeli QRG, emisja „DIGI”, ukrywanie spotów spoza granic, czerwony kolor tylko dla stacji dającej punkty.
- `band-map`: skala i spoty w granicach z tabeli QRG, filtr dla „DIGI”, kolory zawodów zgodne z Clusterem.

## Impact

- `crates/core/src`: nowy moduł z tabelą granic; `spot.rs` (emisja i granice spotu, lista spotów), `contest.rs` i `contest/state.rs` (ocena punktów spotu, „DIGI” w dozwolonych emisjach).
- `crates/app/src`: `settings.rs`, `state.rs`, `ui.rs` (karta QRG), `bandmap.rs`, `cluster_view.rs`, `contest_app.rs`, `app.rs`, `style.rs`; `menu_macos.rs` (polecenie „Zakończ” zamyka program tą samą drogą co okno główne).
- `crates/app/locales/pl.ftl`, `en.ftl`, `README.md`.
- Plik ustawień dostaje jedno nowe pole. Baza logu i zależności bez zmian.
