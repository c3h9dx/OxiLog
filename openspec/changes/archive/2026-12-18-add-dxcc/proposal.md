# Proposal

## Why

Krótkofalowiec goniący DX-y chce od razu wiedzieć, czy wpisana albo zgłoszona stacja to dla niego nowy kraj, nowe pasmo albo nowa strefa, i czy ma już ten kraj potwierdzony (jak w oknie DXCC programu RUMlog). Do tego program musi znać kraj DXCC każdego znaku, zapisywać go w QSO i wiedzieć, które łączności są potwierdzone. Cluster i Band Map z poprzednich zmian dostaną dzięki temu oznaczenia „nowy”.

## What Changes

- **Lista krajów DXCC z internetu**: plik `cty.csv` (Country Files, AD1C) pobierany w tle przez usługę z `add-space-weather`, odświeżany co 7 dni, z lokalną kopią.
- **Kraj ze znaku**: kraj DXCC, kontynent, strefy CQ i ITU ustalane ze znaku (najdłuższy pasujący prefiks, znaki wyjątkowe z listy, znaki z prefiksem lub przyrostkiem, np. `DL/SP9ABC`, `SP9ABC/P`).
- **DXCC w QSO**: przy zapisie QSO program zapisuje kraj, kontynent i strefy korespondenta; polecenie przeliczenia dla QSO, które ich nie mają (stare logi); ręczna poprawka w Edycji QSO.
- **Potwierdzenia QSL w QSO**: LoTW, eQSL i karta QSL, każde z datą otrzymania; edycja w Edycji QSO; **import potwierdzeń z pliku ADIF** pobranego z LoTW albo eQSL.
- **Okno DXCC**: dla znaku z New QSO: kraj, prefiks, kontynent, strefy oraz tabela pasm i grup emisji (CW, fonia, cyfrowe) ze stanem „nie było / zrobione / potwierdzone”; wyróżnienie nowego kraju, pasma, emisji i strefy; dla referencji SOTA, POTA, WWFF i IOTA wpisanych w New QSO informacja, czy to nowa referencja.
- **Oznaczenia nowości w Clusterze i na Band Mapie**:
  - **Dwa stopnie:** czerwony, gdy nie ma żadnego pasującego QSO, i pomarańczowy, gdy QSO są, ale żadne nie jest potwierdzone.
  - **Cluster, cały wiersz:** według kraju DXCC.
  - **Cluster, komórka pasma:** według kraju na paśmie spotu.
  - **Cluster, komórka emisji:** według kraju w grupie emisji na paśmie spotu.
  - **Cluster, komórka SOTA:** według szczytu SOTA na dowolnym paśmie.
  - **Band Mapa:** kolor podpisu według najmocniejszego oznaczenia spotu.
  - Strefa CQ jest wyróżniana tylko w oknie DXCC.
- **Mapa**: gdy brak lokatora korespondenta, pozycja ze środka jego kraju DXCC.
- Poza zakresem: pobieranie potwierdzeń z LoTW i eQSL przez program (logowanie do serwisów), wysyłanie QSO do LoTW, statystyki i raporty dyplomów (DXCC Challenge, WAZ), listy szczytów SOTA i wysp IOTA z nazwami, kraje usunięte z listy DXCC.

## Capabilities

### New Capabilities

- `dxcc-data`: lista krajów DXCC (pobieranie, kopia), kraj i strefy ze znaku, dane DXCC zapisywane w QSO, przeliczanie, poprawka ręczna.
- `qsl-confirmations`: potwierdzenia LoTW, eQSL i kartą w QSO, ich edycja oraz import z plików ADIF.
- `dxcc-window`: okno DXCC: stan kraju na pasmach i w emisjach, nowe strefy i referencje.

### Modified Capabilities

- `dx-cluster`: nowe wymaganie: wyróżnianie w spotach nowego kraju (cały wiersz), kraju na paśmie (pasmo), kraju w grupie emisji na paśmie (emisja) i szczytu SOTA (SOTA), w dwóch stopniach: brak QSO albo QSO bez potwierdzenia.
- `band-map`: nowe wymaganie: kolor podpisu spotu według najmocniejszego oznaczenia z okna Cluster.
- `map-view`: pozycja korespondenta ze środka kraju DXCC, gdy brak lokatora.

## Impact

- **Baza (log)**: migracja dodająca do `qso` kolumny ADIF: `dxcc`, `country`, `cont`, `cqz`, `ituz`, `lotw_qsl_rcvd`, `lotw_qslrdate`, `eqsl_qsl_rcvd`, `eqsl_qslrdate`, `qsl_rcvd`, `qslrdate`; indeksy do zestawień według kraju, pasma i strefy.
- **Rdzeń** (`crates/core`): parser `cty.csv`, wyszukiwanie kraju ze znaku, grupy emisji, zestawienia „zrobione/potwierdzone” w SQL, parser ADIF (odczyt) i dopasowanie potwierdzeń do QSO.
- **Kod aplikacji** (`crates/app`): zbiór danych `cty` w usłudze `online`, okno `WindowKind::Dxcc`, pola DXCC i QSL w Edycji QSO, polecenia menu (przeliczenie DXCC, import potwierdzeń), oznaczenia w Clusterze i na Band Mapie, tłumaczenia pl i en.
- **Dane zewnętrzne**: `cty.csv` z `country-files.com`; licencja pozwala na użycie w programach krótkofalarskich (do potwierdzenia w zadaniu i opisania w README).
- **Wydajność**: zestawienia dla logu 100 000 QSO poniżej 0,5 s; po zapisie QSO aktualizacja przyrostowa w pamięci.
