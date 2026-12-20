# Design: Dyplomy WAZ, WAC i WAS

## Context

Po `add-awards` i `add-reference-awards` `AwardsState` ma:
- macierz DXCC: `dxcc_cells` per (kraj, pasmo, grupa) z flagą potwierdzenia;
- podsumowania DXCC jako zbiory krajów;
- cztery listy referencji (`RefList`).

Komórki rysuje `letters_cell` (litery C/D/P w kolorach stanu), a pod podsumowaniem jest wspólna legenda. Potwierdzenie w stanie to `WorkedRow.confirmed` (LoTW albo karta). `WorkedRow.eqsl` jest dostępne osobno. `worked_summary()` grupuje po `dxcc, band, freq, mode, cqz` i referencjach. Nie ma w nim `cont` ani `state`, choć oba są kolumnami tabeli `qso`.

Reguły dyplomów, z podziałem na wyjątki puli (robione teraz) i wyjątki kwalifikacji QSO (odłożone), opisuje `docs/dyplomy_krotkofalarskie.md`.

## Goals / Non-Goals

**Goals:**
- WAZ, WAC i WAS jako osobne definicje dyplomów z listą zamkniętą. Każda ma własną pulę, klucz i regułę potwierdzenia. Wspólne pozostają tylko elementy widoku (macierz, filtry, podsumowanie, legenda).
- DXCC przechodzi na ten sam układ definicji bez zmiany zachowania.
- `docs/awards.md` jako opis zachowania programu, utrzymywany razem z kodem.

**Non-Goals:**
- Kwalifikacja QSO według kategorii (60M, SAT/EME, RTTY/SSTV, daty), progi, ścieżki zgłoszenia. To osobna zmiana „postęp do dyplomu”.

## Decisions

### D1. `cont` i `state` w zestawieniu
`WorkedRow` dostaje `cont: Option<String>` i `state: Option<String>`. `worked_summary()` wybiera `cont` i `UPPER(TRIM(state))` i dodaje oba do `GROUP BY`. Stan ma znaczenie tylko dla USA, więc liczba grup rośnie praktycznie tylko o QSO z USA z różnymi stanami. `dxcc_state::worked_row` przepisuje oba pola z QSO. `DxccState` ich nie używa.

Pomiar `pomiar_stanu_100k` musi nadal mieścić się w 0,5 s.

### D2. Definicja dyplomu zamkniętego
`enum ClosedAward { Dxcc, Waz, Wac, Was }` z metodami:
- `key(&WorkedRow) -> Option<Key>`, gdzie `Key` to `u16` dla DXCC i WAZ albo `&'static str` dla WAC i WAS:
  - DXCC: `dxcc`;
  - WAZ: `cqz` z zakresu 1–40;
  - WAC: `cont`, jeśli należy do `AF AS EU NA OC SA`;
  - WAS: `state` po zamianie `DC → MD`, jeśli należy do listy 50 stanów i `dxcc ∈ {291, 6, 110}`;
- `pool(cty) -> Vec<Entity>`: wiersze tabeli z kolumnami opisu. DXCC bierze je z `cty.csv`, WAZ to 1–40, WAC to stała lista 6 z nazwami tłumaczonymi, WAS to stała lista 50 kodów z nazwami po angielsku, jak na liście ARRL. Dzięki temu szukanie „tex” znajduje Texas w obu językach;
- `columns()`: nagłówki kolumn opisu (Prefiks/Kraj/Kont., Strefa, Kod/Kontynent, Kod/Stan);
- `bands()`: 160M–6M dla wszystkich;
- `accepts_eqsl()`: `true` tylko dla WAZ.

Stan (`ClosedList`) to dotychczasowe mapy DXCC uogólnione na klucz: komórki `(Key, pasmo, grupa) → potwierdzone` i zbiory podsumowania. `AwardsState` trzyma `closed: [ClosedList; 4]`. Potwierdzenie przy dodaniu wiersza to `row.confirmed || (accepts_eqsl && row.eqsl)`.

Klucz jako jeden `enum Key { Num(u16), Code(&'static str) }` pozwala trzymać cztery listy w jednym typie. Dla WAC i WAS kod pochodzi ze stałej listy, więc nie trzeba alokować `String`.

Alternatywa: osobne struktury stanu dla każdego dyplomu. Odrzucona: stan i podsumowania liczą się identycznie, a różnią się tylko klucz i pula. To właśnie zbiera definicja. Reguły, które naprawdę się różnią (wyjątki kwalifikacji), trafią w zmianie 3 do definicji, a nie do stanu.

Filtr puli DXCC (tylko kraje z `cty.csv`) zostaje w widoku, jak w `add-awards` D4. Pule WAZ, WAC i WAS są stałe, więc klucz spoza puli w ogóle nie powstaje.

### D3. Stan WAS: QSO bez stanu
`ClosedList` dla WAS dodatkowo sumuje `row.qsos` dla wierszy z `dxcc ∈ {291, 6, 110}`, w których `key()` daje `None`, czyli stan jest pusty albo nierozpoznany. Licznik trafia do nagłówka szczegółów WAS.

### D4. Widok
Szczegóły DXCC (`dxcc_details`) zmieniają się w `closed_details(ClosedAward)`. Kolumny opisu i ich szerokości pochodzą z definicji, a reszta (macierz, przełącznik grupy, ukrycie, szukanie, podsumowanie, legenda) jest wspólna. Szukanie przeszukuje wszystkie kolumny opisu, np. „14” w WAZ albo „tex” w WAS. Stan widoku: `dxcc_search` przechodzi w `closed_search: [String; 4]`. Grupa emisji i „ukryj nierobione” są wspólne dla dyplomów zamkniętych.

`Award` przyjmuje postać `Closed(ClosedAward) | Ref(RefAward)`, a `ALL` ma kolejność DXCC, WAZ, WAC, WAS, SOTA, POTA, WWFF, IOTA.

### D5. Nagłówek potwierdzeń
Każdy dyplom (zamknięty i referencyjny) ma metodę `confirmations()` zwracającą klucz tekstu:
- `awards-conf-lotw-card`: „Potwierdzenia: LoTW, karta”;
- `awards-conf-lotw-card-eqsl`: dla WAZ;
- `awards-conf-not-required`: „Potwierdzenia: LoTW, karta (dyplom nie wymaga QSL)”, dla SOTA, POTA i WWFF.

Wiersz jest pod licznikami nagłówka.

### D6. `docs/awards.md`
Dokument opisuje zachowanie programu, a regulaminy wydawców opisuje `docs/dyplomy_krotkofalarskie.md`. Dla każdego dyplomu podaje:
- klucz i pole QSO, pulę z wyjątkami (AN, DC → MD, AK/HI);
- regułę potwierdzenia;
- pasma;
- znaczenie liter i kolorów, podsumowania i kolumny Razem;
- czego program świadomie jeszcze nie liczy (wyjątki kwalifikacji QSO, kategorie, progi).

Na końcu jest krótka lista różnic między statystyką HLog a wynikiem wydawcy.

## Risks / Trade-offs

- [QSO bez `cont` (zapisane bez listy krajów)] → Nie liczą się w WAC. Log → Przelicz DXCC uzupełnia kontynent razem z krajem, a `docs/awards.md` o tym mówi.
- [Stan w QSO wpisany niestandardowo, np. „New York”] → Liczy się jako „bez stanu”, a licznik w nagłówku to pokazuje. Rozpoznawanie pełnych nazw jest poza zakresem.
- [Nowa grupa `GROUP BY` zwiększa zestawienie] → Pomiar na logu 100k w zadaniach.
- [Strefa CQ z prefiksu może różnić się od strefy z potwierdzenia] → Statystyka używa strefy z QSO. Zgodność z potwierdzeniem to temat zmiany 3, opisany w `docs/awards.md`.
