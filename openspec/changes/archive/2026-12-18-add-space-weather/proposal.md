# Proposal

## Why

Indeks K i strumień słoneczny (SFI) mówią operatorowi, czy pasma KF są otwarte i spokojne. Eksploracja przypisała je do okna Mapa, a `add-map` świadomie je pominęło, bo wymagają pierwszego w programie pobierania danych z internetu. Ta zmiana dodaje oba wskaźniki i zarazem wspólny sposób pobierania danych z sieci, z którego skorzystają kolejne zmiany (lista krajów DXCC w `add-dxcc`).

## What Changes

- **Indeks K i SFI w oknie Mapa**: ostatnie wartości z godziną pomiaru jako krótki napis na mapie, obok napisu z azymutem, zawsze widoczny (minimalny rozmiar Mapy z `rework-map-window`). Stare dane są oznaczone jako nieaktualne.
- **Pobieranie danych z internetu w tle**: program sam pobiera dane i odświeża je w ustalonych odstępach (K i SFI co 3 godziny). Pobrane dane zapisuje lokalnie, więc po uruchomieniu bez sieci pokazuje ostatnią kopię z jej datą.
- **Wyłącznik pobierania** na karcie Ogólne w Ustawieniach: po wyłączeniu program nie łączy się z internetem.
- **Ustawienia ogólniej**: karty Ustawień i lista ustawień lokalnych stają się otwarte na kolejne zmiany, które dodadzą własne karty (Radio, Cluster).
- Poza zakresem: prognozy, wykresy historii, indeks A i inne wskaźniki, ostrzeżenia o burzach geomagnetycznych.

## Capabilities

### New Capabilities

- `online-data`: pobieranie danych z internetu w tle: harmonogram odświeżania, lokalna kopia, praca bez sieci, wyłącznik w Ustawieniach.

### Modified Capabilities

- `map-view`: nowe wymaganie: indeks K i SFI w oknie Mapa.
- `app-settings`: kategorie Ustawień i ustawienia lokalne opisane ogólnie, tak żeby kolejne zmiany mogły dodawać karty i ustawienia bez przepisywania tych wymagań.

## Impact

- **Kod aplikacji** (`crates/app`): usługa pobierania w tle (zadanie asynchroniczne iced), etykiety K i SFI w oknie Mapa, przełącznik na karcie Ogólne, tłumaczenia pl i en.
- **Nowa zależność**: klient HTTP (pierwszy w programie) z TLS. Wybór biblioteki w design.md.
- **Pliki lokalne**: katalog kopii danych obok `settings.ron` (`dirs::data_dir()/hlog/cache`).
- **Sieć i prywatność**: program wysyła zapytania do zewnętrznego serwisu; zapytania nie zawierają danych użytkownika (bez znaku, lokatora, identyfikatorów).
- **Bezczynność procesora**: odświeżanie budzi program co kilka godzin, nie częściej.
