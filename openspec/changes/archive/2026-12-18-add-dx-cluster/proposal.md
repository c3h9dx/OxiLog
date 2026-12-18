# Proposal

## Why

DX Cluster to podstawowe źródło informacji, kto i gdzie jest teraz na pasmach. Operator chce widzieć spoty w programie, jednym dwukliknięciem przenieść stację do New QSO (i przestroić radio) oraz łapać aktywacje SOTA zgłaszane przez cluster SOTA (np. `cluster.sota.org.uk`). Sterowanie radiem z `add-rig-control` jest gotowe, więc kliknięcie spotu może od razu ustawić radio.

## What Changes

- **Okno Cluster (DX Spots)**: lista spotów z serwera DX Cluster (czas UTC, znak, częstotliwość, pasmo, emisja, zgłaszający, komentarz, referencja SOTA), od najnowszych, z filtrem pasm.
- **Połączenia TCP (telnet) z serwerami DX Cluster, także z kilkoma naraz**: logowanie znakiem, automatyczne ponowne łączenie, osobny stan i przycisk połącz/rozłącz każdego serwera w oknie, pole do wysyłania poleceń do wybranego serwera (np. `sh/dx 30`). Spoty ze wszystkich połączonych serwerów trafiają na jedną listę bez powtórzeń.
- **Rozpoznawanie referencji SOTA** w spotach (np. `OK/KR-001`), także ze spotów clustera SOTA.
- **Dwuklik w spot**: znak, częstotliwość, pasmo, emisja i referencja SOTA trafiają do New QSO, a połączone radio przestraja się na częstotliwość spotu.
- **Referencje korespondenta w QSO**: nowe pola SOTA, POTA, WWFF i IOTA korespondenta (łowca), w New QSO i Edycji QSO. Spot SOTA wypełnia pole SOTA.
- **Karta Cluster w Ustawieniach**: edytowalna lista serwerów (dodawanie własnych, zmiana i usuwanie; nazwa, adres, port, znak logowania), łączenie przy starcie ustawiane osobno dla każdego serwera.
- **Okna ogólniej**: wymagania o oknach programu i trybie jednookienkowym obejmują wszystkie okna robocze, także dodawane przez kolejne zmiany.
- Poza zakresem: oznaczanie nowych krajów, stref i pasm (w `add-dxcc`), spoty na skali częstotliwości (w `add-band-map`), wysyłanie własnych spotów z formularza (możliwe poleceniem `dx` w polu poleceń), RBN i skimmery jako osobne źródła, kolumny Logu dla referencji korespondenta.

## Capabilities

### New Capabilities

- `dx-cluster`: okno Cluster, połączenia z serwerami (także kilkoma naraz), lista i filtr spotów, rozpoznawanie SOTA, dwuklik do New QSO i radia, karta Cluster w Ustawieniach.

### Modified Capabilities

- `qso-logging`: nowe wymaganie o referencjach korespondenta; wymaganie o edycji zapisanego QSO obejmuje wszystkie pola łączności, także dodawane w kolejnych zmianach.
- `qso-entry`: układ Standard z polami referencji korespondenta; referencje są czyszczone po zapisie QSO.
- `workspace-windows`: okna programu i tryb jednookienkowy opisane dla wszystkich okien roboczych, nie dla zamkniętej listy.

## Impact

- **Baza (log)**: migracja SQLite dodająca do `qso` kolumny `sota_ref`, `pota_ref`, `wwff_ref`, `iota` (nazwy jak w ADIF). Stare logi otwierają się bez zmian w danych.
- **Rdzeń** (`crates/core`): parser linii spotów DX Cluster, rozpoznawanie i sprawdzanie formatu referencji, nowe pola w `NewQso` i `QsoEdit`.
- **Kod aplikacji** (`crates/app`): klient telnet jako zadanie tokio, okno `WindowKind::Cluster` z tabelą (wzór z `listview`), pole poleceń, karta Cluster, pola referencji w New QSO i Edycji QSO, tłumaczenia pl i en.
- **Zależności**: brak nowych.
- **Sieć**: program łączy się z serwerami wybranymi przez użytkownika i wysyła mu znak logowania; to jedyne dane użytkownika wychodzące z programu w tej zmianie i wymaga ich protokół clustera.
