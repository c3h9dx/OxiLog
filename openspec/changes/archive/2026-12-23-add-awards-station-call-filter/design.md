# Projekt: mój znak w oknie Dyplomy

## Context

- Dyplomy poza VUCC liczą się z `WorkedRow`: zestawienia QSO pogrupowanych w SQL (`worked_summary`). Te same wiersze trzyma `DxccState`, z którego korzystają okno DXCC i oznaczenia spotów. Zestawienie nie ma znaku stacji.
- VUCC liczy się z `VuccRow`, po jednym na QSO. Po policzeniu `VuccState` wiersze są porzucane.
- Znak obowiązujący w QSO daje widok `qso_effective`: nadpisanie w QSO, a bez niego znak profilu. Tej samej wartości używają okno Log, ADIF, SOTA i Club Log.
- Znaki stacji są zapisywane wielkimi literami, bez spacji na brzegach.
- Nowe QSO jest dopisywane do stanu bez ponownego odczytu logu (`add_worked`), a zmiany QSO i profili odczytują zestawienie od nowa (`reload_worked`).

## Goals / Non-Goals

**Goals:**

- Jedna reguła znaku dla wszystkich dyplomów i dla okna Łączności dyplomu.
- Zmiana znaku bez odczytu bazy.

**Non-Goals:**

- Łączenie wariantów znaku. Czy SP8ABC/P liczy się razem z SP8ABC, zależy od dyplomu i kraju stacji, więc program nie zgaduje.

## Decisions

### D1. Znak obowiązujący zamiast samego znaku profilu

Dla QSO z profilem bez nadpisania i dla QSO bez profilu wynik jest dokładnie taki, jak chce użytkownik. Różnica dotyczy tylko QSO z importu, w których znak nadpisano: liczy się znak użyty w łączności. Tak pokazuje je okno Log i taki znak trafia do LoTW, więc potwierdzenie dotyczy tego znaku.

Alternatywa: znak profilu także przy nadpisaniu. Łączność SP8XYZ liczyłaby się wtedy jako SP8ABC, wbrew kolumnie „Znak stacji” w oknie Log.

### D2. Znak w danych z rdzenia

`WorkedRow` i `VuccRow` dostają `station_call: Option<String>`. `worked_summary` bierze go przez `COALESCE(q.station_call, p.station_call)` z dołączonym profilem i dodaje do grupowania, a `vucc_rows` z widoku `qso_effective`. Wierszy zestawienia przybywa najwyżej tyle razy, ile jest własnych znaków. `DxccState` pomija znak, więc jego wyniki się nie zmieniają.

### D3. Stany dla każdego znaku

`OpenLog` trzyma stan „wszystkie” i mapę `znak → stan` osobno dla `AwardsState` i `VuccState`. Wiersz trafia do stanu „wszystkie” i do stanu swojego znaku, także przy dopisywaniu nowego QSO. Zmiana znaku wybiera gotowy stan. Lista znaków to klucze mapy dyplomów.

Alternatywa: trzymać wiersze i liczyć po wyborze. Dla VUCC oznaczałoby to kopię danych wszystkich QSO w pamięci, a stany są małymi zbiorami podmiotów.

Błąd odczytu danych VUCC obejmuje wszystkie znaki, jak dziś.

### D4. Wybór znaku

Wybór `Option<String>` jest w `OpenLog`, więc zostaje po zamknięciu okna Dyplomy i znika z logiem. Po każdym nowym zestawieniu program sprawdza, czy znak nadal istnieje, i w razie braku wraca do „wszystkie”. Zestawienie i dane VUCC przychodzą osobno. Gdy mapa VUCC nie ma jeszcze wybranego znaku, widok pokazuje pusty stan VUCC, a nie stan „wszystkie”.

### D5. Widok

Lista rozwijana ma szerokość listy dyplomów (180 px) i stoi nad nią z etykietą „Mój znak”. Przy jednym znaku w logu też jest widoczna, żeby układ okna był stały.

### D6. Okno Łączności dyplomu

`listview::Filter` dostaje pole `station_call: Option<String>`, porównywane z `QsoRow::station`, które ma już wartość obowiązującą. Okno Dyplomy ustawia je razem z podmiotem. Lista wyboru w tym oknie zawiera znaki z wierszy logu. Okno Log nie dostaje tego filtra.

## Risks / Trade-offs

- [Dołączenie profilu i dodatkowa grupa wydłużają zestawienie] → czas odczytu i wyboru mierzony w zadaniu 3.1 na logu ze 100 000 QSO.
- [Operator może oczekiwać wspólnego wyniku SP8ABC i SP8ABC/P] → README i `docs/awards.md` mówią, że to osobne pozycje.
- [Zmiana `add-vucc-qth-scope` też zawęża VUCC] → oba zakresy mają działać łącznie; ta z dwóch zmian, która wejdzie później, dodaje test obu naraz.
