# Design

## Context

- **`add-entry-layouts` (przed tą zmianą):**
  - układ Contest New QSO z jednym polem „odebrana wymiana” i nadawaną wymianą jako tekstem;
  - przełącznik układu w menu (Ctrl+L / Cmd+L, `Settings.entry_layout`);
  - ESM, klawisze F z makrem `{EXCH}`;
  - duplikaty po `(call, band, profile_id)` z grupą emisji;
  - kolumny `stx_string` i `srx_string`.
- **`add-dxcc` (przed tą zmianą):**
  - kraj, kontynent i strefy ze znaku (`cty.csv`), kolumny `dxcc`, `cont`, `cqz`, `ituz`;
  - oznaczenia nowości w Clusterze i na Band Mapie (`spot_marks`).
- **Ustawienia lokalne:** `settings.ron`; `remember-active-profile` dodaje `last_profiles` (log → profil).
- **Okna:**
  - Log filtruje i sortuje w pamięci na lekkich wierszach `QsoRow`, z filtrami w stanie okna;
  - Last QSO pokazuje QSO znaku wpisanego w New QSO.
- **Zawody na start i ich wymiana** (stan regulaminów z 2026; do sprawdzenia w zadaniu 2.1):
  - **SP DX:**
    - stacje SP: RST i jednoliterowy kod województwa;
    - pozostałe: RST i numer;
    - mnożniki: dla SP kraje DXCC na paśmie, dla reszty województwa na paśmie.
  - **CQ WW DX:** RST i strefa CQ. Na każdym paśmie liczą się strefy CQ i podmioty krajowe według zasad CQ WW.
  - **ARRL DX:**
    - W/VE: RST i stan/prowincja;
    - pozostałe: RST i moc;
    - mnożniki: dla W/VE kraje na paśmie, dla reszty stany i prowincje na paśmie.
  - **IARU HF:**
    - RST i jedna wartość wymiany: strefa ITU, skrót HQ albo kod AC/R1/R2/R3.
    - Mnożniki ITU, HQ i funkcyjne są liczone na paśmie niezależnie od emisji. Wymiana HQ albo kod funkcyjny daje tylko odpowiedni mnożnik HQ albo funkcyjny.

## Goals / Non-Goals

**Goals:**
- Definicje czytelne i edytowalne ręcznie, bez kodu dla każdych zawodów.
- Numer, duplikat i mnożnik liczone w rdzeniu z QSO profilu, testowalne bez interfejsu.
- Ocena spotu w czasie stałym względem liczby QSO (zestawienie w pamięci, nie zapytanie na spot).

**Non-Goals:** punktacja, Cabrillo, bloki numerów dla wielu stanowisk, edytor definicji, okres trwania zawodów (filtr po dacie). Profil zawodów zastępuje filtr po czasie.

## Decisions

### D1. Format definicji (RON)

Plik `<katalog danych>/hlog/cache/contests/<id>.ron`, przykład CQ WW CW:

```ron
(
    name: "CQ WW DX CW",
    contest_id: "CQ-WW-CW",
    modes: ["CW"],
    dupe: PerBand,                     // Once | PerBand | PerBandMode
    exchange: [
        (when: Any, sent: [Rst, Text(name: "zone", adif: Some(Cqz), from_profile: Some("my_cq_zone"))],
                    rcvd: [Rst, Text(name: "zone", adif: Some(Cqz), check: Some(Range(1, 40)))]),
    ],
    multipliers: [
        (when: Any, kind: CountrySet("cq-ww"), per: Band),
        (when: Any, kind: Field("zone"), per: Band),
    ],
)
```

**Warunki stron.** `when` przyjmuje `Any`, `Dxcc([..])` albo `NotDxcc([..])`:
- dla `exchange` dotyczy stacji nadającej daną część: `sent` według własnego kraju, `rcvd` według kraju korespondenta;
- dla `multipliers` dotyczy własnej stacji.

Przykład SP DX: `exchange: [(when: Dxcc([269]), sent: [Rst, Text(name: "woj", ...)], ...), (when: NotDxcc([269]), sent: [Rst, Serial], ...)]`.

**Pola i mnożniki:**
- Pole `Text` ma `check` opcjonalny: `Range(a, b)` dla liczb, `OneOf([..])` dla listy, np. kody województw. `from_profile` podpowiada wartość nadawaną z pola stacji Profilu QSO.
- Mnożniki mogą pochodzić z `Dxcc`, `CountrySet(name)`, `Cont`, `CqZone`, `ItuZone` lub `Field(name)`. `CqZone` i `ItuZone` liczone są z kolumn `cqz`/`ituz`, czyli wartości z wymiany albo, gdy brak, z listy krajów. `Field(name)` liczony jest z wartości pola wymiany odebranej.

#### Alternatywna wartość wymiany

Pole wymiany może przyjmować jedną z kilku postaci wskazanych w definicji. Każda postać ma walidator, opcjonalne pole ADIF i własny rodzaj mnożnika. Definicja IARU HF rozróżnia zakres ITU 1–90, skróty organizacji IARU wraz z `IARU` dla sekretariatu oraz kody `AC`, `R1`, `R2` i `R3`. Walidacja normalizuje białe znaki na brzegach i wielkość liter. Kody i listy skrótów pochodzą z plików zawodów. Jedna odebrana wartość wybiera jedną postać, więc kod HQ lub funkcyjny nie zaliczy również strefy ITU. Tekst trafia do `SRX_STRING`, a tylko postać liczbowa zapisuje strefę wymiany w `ITUZ`.

Własną wymianę operator może zmienić w sesji zawodów. Profil może podpowiedzieć strefę ITU, lecz wysyłany tekst wynika z wartości wybranej przez operatora. Przy ocenie spotu wcześniejsza wymiana z tym znakiem w aktywnym profilu ma pierwszeństwo. Podpowiedź geograficzna ITU w New QSO pozostaje edytowalna, a sam znak bez znanej wymiany nie potwierdza rodzaju mnożnika IARU.

#### Zbiór podmiotów dla mnożnika krajowego

`CountrySet("cq-ww")` wybiera zestaw DXCC rozszerzony o podmioty WAE i klasyfikację IG9/IH9. Definicja wskazuje zbiór, a klasyfikator używa osobnego widoku danych `cty.csv` z tymi wpisami. Stosuje znak dokładny i najdłuższe dopasowanie prefiksu zgodnie z regułami listy. Kluczem mnożnika jest identyfikator wpisu z tego zbioru, ponieważ wpisy WAE mogą dzielić numer DXCC z innym wpisem. CQ WW używa tej samej klasyfikacji przy odbudowie stanu z QSO oraz przy ocenie spotu i wpisywanego znaku. Przy braku danych wynik tego mnożnika jest nieznany. Klasyfikator DXCC używany przez pozostałe widoki zachowuje dotychczasową interpretację DXCC.

Własny kraj pochodzi z `my_dxcc` aktywnego profilu, a gdy brak, ze znaku stacji przez listę krajów. Bez listy krajów zawody z warunkami `Dxcc` używają pierwszej pozycji `exchange` i pokazują ostrzeżenie.

Alternatywa: TOML. Odrzucona, bo ustawienia programu są już w RON (decyzja użytkownika w `remember-active-profile`), a RON lepiej oddaje warianty (`Text(...)`, `Field(...)`).

### D2. Katalog definicji tylko do odczytu, pliki w repozytorium

- **Katalog:** `<katalog danych>/hlog/cache/contests/`, czyli ten sam katalog danych pobieranych z internetu co `cty.csv` (`add-dxcc`) i dane propagacyjne (`add-space-weather`). Program wyznacza ścieżkę funkcją wspólną z usługą `online`, ale niczego w `contests/` nie tworzy, nie zapisuje i nie przywraca.
- **Kod:** nie zawiera definicji (żadnego `include_str!`, żadnych wartości domyślnych zawodów).
- **Odczyt:** wszystkie `*.ron` z katalogu przy starcie i przy każdym otwarciu okna wyboru zawodów, więc skopiowane pliki działają bez ponownego uruchomienia. Błąd jednego pliku daje wpis w liście błędów, pokazanej w oknie wyboru zawodów i w pasku komunikatów.
- **Identyfikator zawodów:** nazwa pliku bez rozszerzenia.
- **Repozytorium:** katalog `contests/` z plikami `sp-dx.ron`, `cq-ww-cw.ron`, `cq-ww-ssb.ron`, `arrl-dx-cw.ron`, `arrl-dx-ssb.ron`, `iaru-hf.ron`. README podaje polecenie kopiowania dla macOS, Windows i Linuksa. Testy rdzenia czytają te pliki ze ścieżki repozytorium (`CARGO_MANIFEST_DIR`), co pilnuje ich poprawności.
- **Później:** cotygodniowa synchronizacja usługi `online` (i ręczne wymuszenie) ma pobierać definicje z serwera do tego katalogu. Ta zmiana tego nie robi, bo serwera jeszcze nie ma. Pytanie, jak pogodzić pobieranie z plikami zmienionymi przez użytkownika, zostaje na tamtą zmianę.

### D3. Tryb pracy i wybór zawodów

`Settings.work_mode: Standard | Contest` zastępuje `Settings.entry_layout` z `add-entry-layouts`: układ New QSO wynika z trybu. Przełącznik i skrót z `add-entry-layouts` zmieniają tryb (do poprawienia w jej artefaktach przez tę zmianę, jeśli ta wejdzie pierwsza; inaczej w zadaniu 1.1).

`Settings.contest_sessions: BTreeMap<Uuid /*log*/, ContestSession { contest: String, profile: Uuid, previous_profile: Option<Uuid> }>` zapamiętuje zawody i profil dla logu.

Okno „Zawody” (dialog) przy wejściu w Contest:
1. lista zawodów i błędów plików;
2. wybór profilu: lista profili (najpierw te z pasującym polem `contest_id`) albo „Nowy profil” z nazwą podpowiedzianą `<nazwa> <rok>` i danymi stacji skopiowanymi z aktywnego profilu. Pole `contest_id` nowego profilu pochodzi z definicji; wybór istniejącego profilu zachowuje jego pola;
3. OK aktywuje profil i przełącza tryb.

Profil zawodów nie ma w bazie oznaczenia „zawody”: powiązanie jest lokalne, zgodnie z prośbą użytkownika, żeby tryb nie był ustawieniem profilu.

### D4. Zapis w bazie

Migracja (kolejny wolny numer po `add-dxcc`, `add-adif-exchange` i `add-entry-layouts`) dodaje `stx INTEGER`, `srx INTEGER`, `state TEXT`, `contest_id TEXT` i indeks `qso_profile_call (profile_id, call)` do duplikatów i Last QSO w zawodach. Migracja 7 dodaje `qso_profile.contest_id` i zmienia odczyt na `COALESCE(qso.contest_id, qso_profile.contest_id)`. Wspólny, niepusty identyfikator wszystkich QSO profilu przechodzi do tego profilu. Profile mieszane i QSO bez profilu zachowują dotychczasowe wartości w poszczególnych QSO.

Złożenie rekordu z pól wymiany (`contest::to_record(def, side, values) -> ContestFields`):
- `Rst` → `rst_*`;
- `Serial` → `stx`/`srx`;
- `Text` → dopisane do `stx_string`/`srx_string` (spacja między polami, w kolejności z definicji), a gdy ma `adif`, także do `cqz`/`ituz`/`state`.

Wartość strefy z wymiany odebranej ma pierwszeństwo przed strefą z listy krajów (`add-dxcc` liczy ją tylko, gdy pole jest puste).

Następny numer: `SELECT MAX(stx) FROM qso WHERE profile_id = ?`, po indeksie z D4 przy wejściu w tryb. Potem stan aplikacji zwiększa licznik po zapisie, a po usunięciu albo edycji QSO profilu liczy go od nowa.

### D5. Duplikaty i mnożniki w pamięci

Przy wejściu w tryb Contest i po każdej zmianie QSO profilu rdzeń buduje `ContestState`:
- `worked: HashMap<(call, dupe_key), ()>`, gdzie `dupe_key` wynika z reguły: `()`, pasmo, albo pasmo i grupa emisji;
- `mults: HashSet<(MultKind, value, Option<band>)>`;
- `known: HashMap<call, Vec<(field, value)>>`, czyli ostatnie wartości wymiany stacji, do oceny spotu (scenariusz „Mnożnik z wcześniejszej wymiany”).

Odczyt idzie z lekkiego zapytania tylko po QSO profilu (kolumny `call, band, mode, dxcc, cont, cqz, ituz, srx_string`), a pola `Field` są odczytywane z `srx_string` według pozycji w definicji. Typowy profil zawodów ma do kilku tysięcy QSO; pomiar przy 10 000.

Funkcje:
- `is_dupe(call, band, mode)`;
- `new_mults(call, band, mode, values) -> Vec<MultKind>` dla New QSO;
- `spot_mark(spot) -> { call_new, mult }` dla Clustera i Band Mapy, w miejsce `spot_marks` z `add-dxcc`, gdy tryb to Contest.

Duplikat z `add-entry-layouts` (zapytanie po indeksie) jest w trybie Contest zastępowany przez `is_dupe` z regułą z definicji.

### D6. New QSO, Log, Last QSO

- **New QSO:**
  - pola odbierane z definicji zamiast jednego pola „odebrana wymiana”; Spacja przechodzi przez nie po kolei;
  - makro `{EXCH}` z `add-entry-layouts` rozwija się do wymiany nadawanej, a `{NR}` do numeru (z zerami do 3 cyfr, jak w praktyce CW: `001`);
  - przyciski F1–F8 pod kontrolkami pokazują etykiety z aktywnego zestawu Run lub S&P i wywołują tę samą akcję co klawisze;
  - podpowiedź strefy ze znaku jest wpisywana, dopóki użytkownik nie zmieni pola;
  - informacja o nowym mnożniku jest wyświetlana przy linii pól.
- **Last QSO:** filtr `profile_id = profil zawodów` dodany do warunku znaku.
- **Log:**
  - przy wejściu w tryb zapamiętuje bieżące filtry i kolumny w stanie trybu i ustawia filtr profilu oraz kolumny `STX`, `SRX`, `STX_STRING`, `SRX_STRING`;
  - przy wyjściu przywraca stan sprzed wejścia;
  - `QsoRow` dostaje cztery pola zawodów.

## Risks / Trade-offs

- [Błędna definicja zawodów, np. stara po zmianie regulaminu] → Definicje są w plikach do poprawienia bez nowej wersji programu; README opisuje format z przykładem; błędy składni nie blokują programu.
- [Mnożniki z pól tekstowych zależą od poprawnego wpisu (np. różne zapisy stanu)] → `check: OneOf([...])` w definicjach dostarczanych (lista stanów, prowincji i województw) odrzuca nieznane wartości przy zapisie.
- [Dwa stanowiska na wspólnym logu w jednym profilu zawodów dublują numery] → Poza zakresem. Każde stanowisko może mieć własny profil; bloki numerów w osobnej zmianie.
- [Pierwsze uruchomienie trybu Contest bez skopiowanych definicji] → Okno wyboru zawodów pokazuje ścieżkę katalogu i informację o kopiowaniu (wymaganie „Błędy i brak definicji”), a README opisuje kopiowanie.
- [Zależność od trzech niewdrożonych zmian] → Kolejność wdrażania: `add-dxcc`, `add-entry-layouts`, `add-adif-exchange` (dowolnie względem tej), potem ta zmiana; zadanie 1.1 sprawdza stan zależności i dopisuje poprawki w ich artefaktach.

## Open Questions

- Przed dostarczeniem plików definicji sprawdzić pełne listy skrótów i kody z aktualnym wydaniem regulaminów (zadanie 2.1).

## Sources

- [Regulamin IARU HF, sekcje 4 i 5.2](https://contests.arrl.org/ContestRules/IARU-HF-Rules.pdf)
- [Wykaz organizacji członkowskich IARU](https://www.iaru.org/reference/member-societies/)
- [Regulamin CQ WW 2026](https://cqww.com/rules/rules_cs_2026.pdf)
