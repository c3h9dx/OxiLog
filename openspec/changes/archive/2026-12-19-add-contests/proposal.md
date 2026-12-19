# Proposal

## Why

Układ Contest z `add-entry-layouts` daje szybkie wpisywanie, ale program nie wie, w jakich zawodach pracuje: jaka jest wymiana, czy jest numer łączności, co jest mnożnikiem. Operator musi pamiętać numer, wymiana trafia do bazy jako jeden tekst, a Last QSO i Cluster pokazują cały log zamiast tych zawodów. Program logujący do zawodów (jak N1MM) zna definicję zawodów, sam numeruje łączności, pokazuje tylko potrzebne pola i podpowiada w clusterze, co jest nowe i co daje mnożnik.

## What Changes

- **Definicje zawodów w plikach konfiguracyjnych:**
  - Jeden plik tekstowy RON na zawody, w katalogu `contests` wewnątrz katalogu danych pobieranych z internetu (`hlog/cache/`, tym samym co lista krajów DXCC). Program tylko czyta ten katalog: niczego tam nie zapisuje i nie przywraca.
  - Kod programu nie zawiera żadnych definicji zawodów.
  - Repozytorium zawiera pliki SP DX, CQ WW (CW i SSB), ARRL DX (CW i SSB) i IARU HF (`contests/`). Na tym etapie użytkownik kopiuje je do katalogu ręcznie (opis w README).
  - Użytkownik może je zmieniać i dodawać własne. W programie definicji się nie edytuje.
  - Definicja opisuje:
    - nazwę i `CONTEST_ID` ADIF;
    - emisje;
    - pola wymiany nadawanej i odbieranej, zależne od kraju stacji (np. SP DX: stacje SP nadają województwo, reszta numer);
    - regułę duplikatu;
    - mnożniki.
  - Definicja IARU HF rozróżnia strefę ITU, skrót HQ i kod funkcyjny. Definicje CQ WW uwzględniają kraje DXCC, dodatkowe podmioty WAE oraz IG9/IH9.
- **Tryb pracy Standard / Contest:**
  - Przełącznik w menu, z wyborem zapamiętanym lokalnie. To ten sam przełącznik, który w `add-entry-layouts` zmienia układ New QSO; tutaj dodatkowo zmienia zachowanie okien Log, Last QSO i Cluster.
  - Wejście w tryb Contest wymaga wybrania zawodów i Profilu QSO dla tych zawodów: nowego (zakładanego w tym samym oknie) albo istniejącego, gdy kontynuujemy zawody.
  - Wyjście przywraca profil aktywny przed wejściem.
- **New QSO w trybie Contest:**
  - Pola wymiany według definicji zawodów (jak w N1MM).
  - Numer łączności nadawany automatycznie (następny po największym w tym profilu) i zwiększany po każdym zapisie.
- **Zapis w bazie zgodny z ADIF:**
  - RST w `rst_sent`/`rst_rcvd`;
  - numer łączności w `stx`/`srx` (liczby);
  - pozostała wymiana zawsze w `stx_string`/`srx_string`, a gdy pole definicji odpowiada polu ADIF (strefa CQ, strefa ITU, stan/prowincja), także w tym polu (`cqz`, `ituz`, `state`);
  - `contest_id` jako opcjonalne pole Profilu QSO, z dziedziczeniem i nadpisaniem w QSO. Nowy profil zawodów dostaje wartość z definicji.
  - Pola zawodów można poprawiać w Edycji QSO.
- **Log i Last QSO w trybie Contest:**
  - Last QSO pokazuje tylko QSO z profilu zawodów.
  - Log włącza filtr po tym profilu (można go zdjąć) i pokazuje kolumny wymiany.
- **Cluster i Band Map w trybie Contest:**
  - Oznaczenia liczą się tylko z QSO profilu zawodów.
  - Wyróżniony jest sam znak, gdy z tą stacją nie było jeszcze łączności według reguły duplikatu.
  - Cały wiersz jest wyróżniony, gdy łączność da nowy mnożnik.
  - W tym trybie zastępuje to oznaczenia nowości DXCC z `add-dxcc`.
- **Zasada projektu:** nowe kolumny bazy nazywamy jak pola ADIF (małymi literami). Istniejące `grid`, `my_grid`, `freq_hz`, `qso_time` zostają bez zmian.
- Poza zakresem:
  - punktacja i podsumowanie wyniku;
  - eksport Cabrillo;
  - bloki numerów dla kilku stanowisk na wspólnym logu;
  - edytor definicji w programie;
  - pobieranie definicji z internetu w ramach cotygodniowej synchronizacji danych (usługa `online` z `add-space-weather`) i ręczne wymuszenie synchronizacji: osobna zmiana, gdy będzie serwer z definicjami.

## Capabilities

### New Capabilities

- `contests`: definicje zawodów w plikach (bez definicji w kodzie), tryb pracy Standard/Contest, wybór zawodów i Profilu QSO, numeracja łączności, wyznaczanie mnożników i duplikatów.

### Modified Capabilities

- `qso-logging`: nowe wymagania: pola wymiany zawodów w QSO i ich edycja.
- `qso-profiles`: identyfikator zawodów (`CONTEST_ID`) w profilu, dziedziczony przez QSO.
- `qso-entry`: nowe wymaganie: pola wymiany i numer łączności w New QSO według definicji zawodów.
- `log-view`: nowe wymagania: Last QSO i Log w trybie Contest.
- `dx-cluster`: nowe wymaganie: oznaczenia spotów w trybie Contest (znak i mnożnik).

## Impact

- **Pliki w repozytorium:** katalog `contests/` z definicjami SP DX, CQ WW CW/SSB, ARRL DX CW/SSB i IARU HF, używany też w testach.
- **Zależności od zmian:**
  - `add-entry-layouts`: układ Contest, przełącznik, duplikaty, kolumny `stx_string`/`srx_string`;
  - `add-dxcc`: kraj, kontynent i strefy ze znaku, kolumny `dxcc`, `cqz`, `ituz`, oznaczenia nowości w Clusterze;
  - `add-space-weather`: katalog danych `hlog/cache/`; bez tej zmiany program tworzy tylko ścieżkę do odczytu, nie sam katalog;
  - `add-adif-exchange`: tabela odwzorowania pól dostaje `STX`, `SRX`, `STATE`, `CONTEST_ID`; dopisuje to zmiana wdrażana druga.
- **Baza:** migracja `stx INTEGER`, `srx INTEGER`, `state TEXT`, `contest_id TEXT` i indeks `(profile_id, call)`. Kolejna migracja dodaje `contest_id` do profilu i aktualizuje widok wartości efektywnych.
- **Rdzeń** (`crates/core`):
  - moduł `contest`: model definicji i odczyt RON, ocena pól wymiany, następny numer, duplikat, mnożniki z QSO profilu;
  - zapytania z filtrem po profilu.
- **Aplikacja** (`crates/app`):
  - tryb pracy i okno wyboru zawodów i profilu;
  - pola wymiany w New QSO i Edycji QSO;
  - filtry Log i Last QSO;
  - oznaczenia w Cluster i Band Map;
  - tłumaczenia pl i en.
- **Konfiguracja OpenSpec:** zasada nazw kolumn ADIF dopisana do `openspec/config.yaml`.
