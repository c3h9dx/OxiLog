# Jak OxiLog liczy dyplomy

Ten dokument opisuje, jak okno **Dyplomy** liczy postęp. To statystyka z QSO zapisanych w logu, a nie wynik wydawcy dyplomu. Regulaminy samych dyplomów opisuje [dyplomy_krotkofalarskie.md](dyplomy_krotkofalarskie.md). Ostatnia sekcja wymienia różnice między nimi.

## Wspólne zasady

- **Źródło danych:** wszystkie QSO w logu, bez filtra profilu. Stan odświeża się po zapisie, edycji, imporcie ADIF i imporcie potwierdzeń.
- **Grupy emisji:** każde QSO należy do Mix oraz do grupy swojej emisji: CW, Data (emisje cyfrowe) albo Phone. Emisja spoza tych grup liczy się tylko w Mix.
- **Oznaczenia w komórkach pasm:** litery grup emisji C (CW), D (Data), P (Phone). Zielona litera oznacza, że któreś QSO w tej grupie na tym paśmie ma potwierdzenie uznawane przez dyplom. Pomarańczowa oznacza QSO bez takiego potwierdzenia. `.` oznacza brak QSO.
- **Pasma:** każdy dyplom ma stały zestaw kolumn. Pasma spoza zestawu, na których są QSO liczone w dyplomie, dochodzą jako dodatkowe kolumny. QSO bez pasma liczy się tylko w kolumnie Razem.
- **Podsumowanie i Razem:** wiersze CW, Data, Phone i Mix liczą różne podmioty na każdym paśmie. Kolumna Razem liczy różne podmioty na wszystkich pasmach, więc nie jest sumą wiersza. Podsumowanie nie zależy od filtrów tabeli.

## Dyplomy z pełną listą

Tabela pokazuje całą pulę podmiotów, także tych bez QSO.

| Dyplom | Podmiot | Pole QSO | Pula | Potwierdzenie | Pasma |
|---|---|---|---|---|---|
| DXCC | kraj | DXCC | aktualne kraje z `cty.csv` (bez usuniętych) | LoTW, karta | 160M–6M |
| WAZ | strefa CQ | strefa CQ | 1–40 | LoTW, karta, eQSL | 160M–6M |
| WAC | kontynent | kontynent | AF, AS, EU, NA, OC, SA | LoTW, karta | 160M–6M |
| WAS | stan USA | stan | 50 stanów | LoTW, karta | 160M–6M |

- **DXCC:** QSO z krajem spoza aktualnej listy (np. usuniętym) nie liczy się ani w tabeli, ani w licznikach.
- **WAZ:** strefa pochodzi z QSO, czyli z listy krajów przy zapisie albo z ręcznej poprawki. Strefa spoza 1–40 albo jej brak oznacza, że QSO się nie liczy.
- **WAC:** kontynent pochodzi z QSO. Antarktyda (AN) nie ma wiersza i się nie liczy. QSO bez kontynentu, np. zapisane bez listy krajów, uzupełnia Log → Przelicz DXCC.
- **WAS:**
  - liczy się tylko QSO z krajem DXCC 291 (USA), 6 (Alaska) albo 110 (Hawaje);
  - stan to dwuliterowy kod z pola stanu, bez względu na wielkość liter, a DC liczy się jako MD;
  - QSO z tych krajów z pustym albo nierozpoznanym stanem trafia do licznika „QSO z USA bez stanu” w nagłówku;
  - pole stanu w QSO z innych krajów, np. prowincja z Kanady, nie liczy się.

## Dyplomy referencyjne

Tabela pokazuje tylko zrobione referencje, z liczbą QSO i datą pierwszego QSO.

| Dyplom | Pole QSO | Liczniki w nagłówku | Potwierdzenie | Pasma |
|---|---|---|---|---|
| SOTA | SOTA_REF | szczyty, asocjacje (przed „/”), regiony (przed „-”) | LoTW, karta (dyplom nie wymaga QSL) | 160M–70CM |
| POTA | POTA_REF | parki, programy (przed „-”) | LoTW, karta (dyplom nie wymaga QSL) | 160M–70CM |
| WWFF | WWFF_REF | obszary, programy (przed „-”) | LoTW, karta (dyplom nie wymaga QSL) | 160M–70CM |
| IOTA | IOTA | wyspy, kontynenty (przed „-”) | LoTW, karta | 160M–6M |

Pole z kilkoma referencjami rozdzielonymi przecinkiem (np. two-fer POTA `SP-0001,SP-0002`) liczy QSO w każdej z nich. Referencje są porównywane bez względu na wielkość liter.

SOTA, POTA i WWFF zaliczają łączności z dziennika aktywatora bez QSL. Kolor litery w tych dyplomach pokazuje więc tylko, czy masz własne potwierdzenie.

## Czego OxiLog jeszcze nie liczy

Statystyka może różnić się od wyniku wydawcy, bo OxiLog na razie nie sprawdza:

- wyjątków kwalifikacji QSO: pasm i emisji wyłączonych z niektórych dyplomów (np. 60M), łączności przez satelitę i EME, osobnych kategorii RTTY i SSTV;
- dat granicznych: QSO sprzed daty, od której dyplom je uznaje, oraz QSO z krajem po jego usunięciu z listy DXCC;
- zgodności z potwierdzeniem: strefy, stanu i kontynentu z potwierdzenia LoTW zamiast z QSO;
- warunków stacji: wymogu, by wszystkie QSO pochodziły z jednego kraju albo z określonego promienia;
- kategorii, progów i naklejek (np. DXCC 100, WAZ 5 pasm) ani brakujących podmiotów do następnego progu.

Te zasady mają wejść w kolejnej zmianie „postęp do dyplomu”.
