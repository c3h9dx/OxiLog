# Design: Dyplomy

## Context

Okno DXCC korzysta z zestawienia `worked_summary()` (`WorkedRow`: grupy kraj × pasmo × emisja × strefa × referencje z flagami „potwierdzone LoTW/karta” i „eQSL”). Aplikacja buduje z niego `DxccState`: wczytuje go przy otwarciu logu, dopisuje nowe QSO przyrostowo (`add_qso`) i przebudowuje po edycji, imporcie i potwierdzeniach (`Request::WorkedSummary`). `DxccState` liczy eQSL zgodnie z ustawieniem okna DXCC i nie przechowuje liczby QSO ani dat, a referencje zna bez pasma i emisji. Lista krajów (`CtyList`) ma prywatny wektor krajów: numer, nazwę i prefiks. Kontynent kraju daje `entity(dxcc)`.

Okno Dziennik jest wzorcem osobnego okna: `own_window()`, `needs_log() == false` i `in_work_layout() == false` w `windows.rs`.

## Goals / Non-Goals

**Goals:**
- Jedno źródło danych dla okna DXCC i Dyplomów: to samo zapytanie i te same punkty odświeżania.
- Liczby dyplomów liczone raz po zmianie danych, a nie przy każdym rysowaniu.
- Struktura pozwalająca dodać kolejne dyplomy (WAZ, IOTA, …) jako kolejne warianty bez przebudowy okna.

**Non-Goals:**
- Konfigurowanie dyplomów z pliku, sortowanie po kolumnach, eksport zestawień.
- Zmiany schematu bazy.

## Decisions

### D1. `WorkedRow` z liczbą QSO i pierwszym czasem
`worked_summary()` dostaje `COUNT(*) AS qsos` i `MIN(qso_time) AS first`, a `WorkedRow` pola `qsos: u32` i `first: Option<String>`. Grupowanie się nie zmienia. Liczba QSO szczytu to suma `qsos` z jego wierszy, a pierwsza data to minimum `first`. `add_qso` tworzy wiersz z `qsos = 1` i czasem QSO.

Alternatywa: osobne zapytanie dla SOTA. Odrzucona, bo wymagałaby drugiej ścieżki odświeżania i drugiego żądania do serwisu.

### D2. Osobny `AwardsState` liczony z tych samych wierszy
Nowy moduł `crates/app/src/awards.rs` z `AwardsState::from_rows(&[WorkedRow])` i `add_row`. Jego stan żyje w stanie logu obok `DxccState` i jest aktualizowany w tych samych miejscach `state.rs`: przy `Reply::Worked` budowany od nowa, przy zapisanym QSO dopisywany. Potwierdzenie to wyłącznie `row.confirmed` (LoTW albo karta). `row.eqsl` jest pomijane, więc ustawienie „licz eQSL” nie ma wpływu na dyplomy.

Alternatywa: rozszerzenie `DxccState`. Odrzucona, bo `DxccState` liczy eQSL według ustawienia, a dyplomy nigdy. Wspólny stan wymagałby podwójnych map z dwoma regułami potwierdzeń.

Zawartość stanu:
- DXCC: `HashMap<(u16, String, Group), bool>`, gdzie `Group` to `Mix`, `Cw`, `Data` albo `Phone` (Mix dla każdego wiersza, także emisji bez grupy), a `bool` znaczy „potwierdzone”. Kraj bez pasma trafia do osobnej mapy `(u16, Group)` dla kolumny Razem i liczników nagłówka.
- SOTA: `BTreeMap<String, Summit>` z kluczem będącym referencją wielkimi literami (jak `refs()` w `dxcc_state.rs`) i polami `qsos`, `first` oraz `BTreeSet<(String, Group)>` pasm i grup. Referencje rozdzielane przecinkami są rozbijane jak w `refs()`.
- Podsumowania (D4) i zbiór pasm z logu (D3) są liczone przy każdej przebudowie lub dopisaniu i trzymane w stanie.

### D3. Kolumny pasm
Stały zestaw jest stałą w `awards.rs` (DXCC: 160M, 80M, 60M, 40M, 30M, 20M, 17M, 15M, 12M, 10M, 6M; SOTA: to samo plus 4M, 2M, 1.25M, 70CM). Dodatkowe pasma to pasma z wierszy danego dyplomu spoza zestawu. Kolejność ustala nowa funkcja `hlog_core::band::band_order(name) -> Option<usize>` (indeks w `BANDS`). Pasma nieznane tabeli `BANDS` (np. 23CM) trafiają na koniec, posortowane po nazwie. Wiersze bez pasma nie mają kolumny i liczą się tylko w Razem.

### D4. Podsumowania liczone zbiorami
Dla każdej pary (pasmo, grupa) i (Razem, grupa) stan trzyma zbiory numerów krajów: osobno zrobione i potwierdzone. Dla SOTA trzyma zbiory referencji. Komórka to liczność zbioru. Razem liczy różne kraje albo szczyty na wszystkich pasmach, a nie sumę wiersza. Podsumowanie zależy tylko od stanu, więc filtry widoku go nie dotyczą. DXCC liczy wyłącznie kraje obecne w `CtyList`: filtr jest stosowany przy liczeniu w widoku (kilka tysięcy elementów), żeby zmiana listy krajów nie wymagała przebudowy stanu.

### D5. Lista krajów z `CtyList`
`CtyList` dostaje `pub fn entities(&self) -> impl Iterator<Item = DxccInfo>`: kraje z wartościami prefiksu głównego, przez `entity(dxcc)`. Widok bierze listę raz przy zmianie listy krajów i sortuje ją po prefiksie. Bez wczytanej listy krajów szczegóły DXCC pokazują komunikat zamiast tabeli.

### D6. Okno
- `WindowKind::Awards`: `own_window() == true`, `needs_log() == true`, `in_work_layout() == false`; domyślny rozmiar 1240×640 (tabela SOTA z 15 pasmami bez przewijania w poziomie); tytuł `window-awards` („Dyplomy” / „Awards”).
- Osobne menu „Dyplomy” między Operator a Okno, na wszystkich systemach z jedną pozycją „Dyplomy” (macOS: `MenuItem` we własnym `Submenu`, bo na belce macOS mogą być tylko podmenu; Windows/Linux: piąte menu paska). Pozycja wykonuje nowe polecenie `Command::ShowWindow` (otwarcie albo fokus, bez zamykania), więc nie ma znacznika otwarcia. Jest aktywna tylko przy otwartym logu. Menu jest miejscem na kolejne polecenia dyplomowe.
- Stan widoku w `App`: wybrany dyplom, grupa emisji DXCC, „ukryj nierobione” i teksty szukania. Nie jest zapisywany w ustawieniach.
- Lista dyplomów to przyciski w stylu `style::pick`. Tabele to `scrollable` z wierszami w czcionce o stałej szerokości, jak w oknie Dziennik. Podsumowanie jest poza obszarem przewijania, zawsze widoczne pod tabelą. Kontrolki mają te same zaokrąglone style i `text_size(SIZE)` co okno główne.

## Risks / Trade-offs

- [Rysowanie 340 wierszy × kilkanaście komórek co klatkę] → Wiersze widoku są budowane z gotowych map (wyszukiwanie w `HashMap`). Przy problemach z wydajnością widok można cache'ować w `App` po zmianie stanu albo filtra.
- [Większe zestawienie przez `COUNT` i `MIN`] → Agregaty nie zmieniają liczby grup, a koszt zapytania dla 100 000 QSO pozostaje bliski obecnemu. Sprawdzić na `hlog-100k.hlog`.
- [Kraj w logu bez numeru DXCC (brak listy krajów przy zapisie)] → Nie liczy się w dyplomie, tak samo jak dziś w oknie DXCC.
- [Referencja SOTA w nieprawidłowym formacie (np. bez „/”)] → Liczy się jako szczyt. Asocjacja i region to wtedy cała referencja.
