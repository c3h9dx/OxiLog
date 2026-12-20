# oxilog-mapdata

Narzędzie przygotowujące dane okna Mapa (zmiana `add-map`, design.md D1 i D2).
Zwykła kompilacja programu go nie potrzebuje: wynik, `crates/app/assets/world-110m.bin`,
jest w repozytorium i trafia do programu przez `include_bytes!`.

## Dane źródłowe

- Natural Earth, „Admin 0 – Countries”, skala 1:110 mln, plik `ne_110m_admin_0_countries.geojson`
  z repozytorium <https://github.com/nvkelso/natural-earth-vector> (katalog `geojson/`).
- Wersja użyta w programie: 5.2.0-pre (plik `VERSION` repozytorium, gałąź `master`, pobrane 2026-12-17).
- Licencja: domena publiczna (<https://www.naturalearthdata.com/about/terms-of-use/>).
- Natural Earth przyjmuje jedną wersję spornych granic; mapa jest schematyczna i nie służy
  do określania podmiotów DXCC.

## Odświeżenie danych

```sh
curl -fsSLO https://raw.githubusercontent.com/nvkelso/natural-earth-vector/master/geojson/ne_110m_admin_0_countries.geojson
cargo run --release -p oxilog-mapdata -- ne_110m_admin_0_countries.geojson crates/app/assets/world-110m.bin
```

Narzędzie przerywa z błędem, gdy obrys ma odcinek przechodzący przez południk 180°
(rysowałby poziomą kreskę przez całą mapę). Wyjątkiem jest odcinek wzdłuż bieguna
(obrys Antarktydy), który na mapie prostokątnej jest jej dolną krawędzią. Format pliku opisuje `src/lib.rs`.
