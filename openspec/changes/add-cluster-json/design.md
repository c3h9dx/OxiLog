# Projekt

## Context

Po `add-cluster-cc11` zadanie połączenia (`cluster.rs`) dzieli strumień na linie, `parse_line` (`oxilog-core`) zamienia linię na spot z `SpotFormat`, a aplikacja na `AcceptsCommands` wysyła polecenia z pola. `parse_line` nie ma stanu między liniami.

Protokół JSON opisują źródła GoClustera z 23.12.2026 (`telnet/README.md`, `telnet/json_spot.go`). Nie był sprawdzony na żywym serwerze:

- `SET JSON ON [VERSION 1]` włącza JSON tylko dla bieżącego połączenia. Odpowiedzią jest linia `JSON ON 1`, a dalej każda linia to tablica JSON zakończona `\n`.
- Najpierw przychodzą `hello` i dwa `schema`: nazwy pól spotu i stacji, w kolejności.
- `s` to bieżący spot, `h` wiersz odpowiedzi `sh/dx`, między `hb` i `he`. Wiersz `h` nie ma pochodzenia emisji, procentu pewności ani propagacji.
- Polecenia działają, a odpowiedzi przychodzą jako `text`, `notice`, `bulletin` albo `yaml`.
- `SET JSON ON` przy włączonym CC11 kończy się odmową, a `set/ve7cc` w trybie JSON także.
- GoCluster wycina z komentarza nazwę emisji, raport i prędkość, i podaje je w osobnych polach.

W obejrzanych źródłach DXSpidera nie ma takiego trybu. Oba serwery zaczynają każde połączenie w zwykłym tekście.

## Goals / Non-Goals

**Goals:**

- Wybór mówi tylko, o co program prosi. Odczyt nie zależy od wyboru.
- Ten sam spot daje taką samą emisję niezależnie od formatu, o ile dane na to pozwalają.

**Non-Goals:**

- Ponowna próba w innym formacie po odmowie. Odpowiedzi serwerów nie mają wspólnej postaci, a dymek serwera i konsola pokazują, co się stało.
- Przenoszenie zapisanego `set/ve7cc\nsh/dx 5`. Przy CC11 drugie `set/ve7cc` nic nie zmienia, przy JSON kończy się odmową bez skutków, a przy DX włącza CC11, co opisuje dokumentacja.

## Decisions

### D1. Wybór formatu

`ClusterServer` dostaje pole z wyborem `Dx`, `Cc11` (domyślny) albo `Json`; `#[serde(default)]` daje CC11 zapisanym serwerom. To osobny typ niż `SpotFormat`: jeden mówi, o co prosić, drugi, co przyszło. Na karcie są trzy przyciski `radio` w jednym wierszu nad polem poleceń, z jednym zdaniem objaśnienia, że JSON działa tylko na GoClusterze.

Wybór, jak pole poleceń, nie należy do `ClusterTarget`, więc jego zmiana nie zrywa połączenia. Na `AcceptsCommands` aplikacja wysyła najpierw polecenie formatu, potem polecenia z pola, tą samą drogą `ClusterCommand::Send` i z wpisem `>` w konsoli. Nie czeka na `JSON ON 1`: serwer czyta polecenia po kolei i przełącza format przed wykonaniem następnego.

Wysyłamy `SET JSON ON VERSION 1`, a nie samo `SET JSON ON`, żeby przyszły serwer z nowszą wersją domyślną nie włączył układu, którego program nie zna.

Odrzucone: `unset/ve7cc` przy DX. Połączenie i tak zaczyna się w zwykłym tekście, a zbędne polecenie dałoby błąd na innych serwerach.

### D2. Odczyt JSON

Nowy moduł w `oxilog-core` ma czytnik ze stanem na jedno połączenie: nazwy pól z rekordów `schema`, a do ich nadejścia wbudowany układ wersji 2. Tworzy go `session`, więc po ponownym połączeniu zaczyna od nowa.

Linia zaczynająca się od `["` idzie do czytnika, każda inna do `parse_line`. Dzięki temu rozpoznanie formatu nie wymaga wiedzy o wyborze. Czytnik zwraca spot, tekst do konsoli albo jedno i drugie. Linia, która nie jest poprawną tablicą, trafia do konsoli bez zmian.

Pola są brane po nazwie. Wymagane są czas, częstotliwość i znaki obu stacji; reszta może nie istnieć albo mieć inny typ i jest wtedy pomijana. Czas (nanosekundy w tekście) jest ucinany do minuty, bo po niej porównywane są powtórzenia. Spot powstaje we wspólnym `build`, z tym samym usuwaniem `-12` i `-#`.

Wiersze `h` trafiają do tabeli od razu. GoCluster każe zachować stronę dopiero po `he`, ale to dotyczy przewijania historii; pojedynczy wiersz jest pełnym spotem.

Odrzucone: `parse_line` ze stałym układem pól. Nowsza wersja układu przesunęłaby dane bez żadnego błędu.

### D3. Emisja

| `modeProv` | Co robi program |
|---|---|
| `source_explicit`, `comment_explicit`, `recent_evidence` | przyjmuje emisję serwera |
| `digital_guard`, `regional_*` i nieznane wartości | ustala z częstotliwości |
| `null` | automat (`human` = false) albo emisja inna niż CW i fonia: przyjmuje; pozostałe: z częstotliwości |

Reguła dla `null` wynika z tego, że GoCluster z podziału pasma zgaduje tylko CW i fonię, a automaty zawsze podają emisję.

Nazwy: `USB`, `LSB` i `SSB` to SSB; CW, RTTY, FT8, FT4, JS8, MSK144 i SSTV zostają; inne nazwy (np. `PSK`, `FT2`) to `DIGI`, bez dopisku „z częstotliwości”. `UNKNOWN` i pusty tekst oznaczają brak emisji.

`Spot` pamięta pochodzenie emisji: komentarz albo WSJT-X, źródło spotu, niedawne spoty, częstotliwość. Zastępuje ono `mode_from_freq` i służy też dymkowi. Emisja przyjęta przy `null` ma osobne pochodzenie „nieznane”, słabsze od niedawnych spotów, a mocniejsze od częstotliwości.

### D4. Powtórzenia

`SpotList::add` uzupełnia nowe dane tak jak dotychczasowe `SpotInfo`. Emisję zmienia tylko na pochodzącą z mocniejszego źródła: komentarz, źródło spotu, niedawne spoty, nieznane, częstotliwość. Zmiana emisji trafia do `take_updated`, żeby oznaczenie powstało od nowa. Zastąpienie komentarza dłuższym nie kasuje emisji od serwera, gdy nowy komentarz jej nie zawiera.

Komentarz JSON nie ma emisji i raportu, więc zwykle różni się od tekstu tego samego spotu. Zostaje wtedy pierwszy, jak dotąd.

### D5. Dane dodatkowe i dymek

`SpotInfo` dostaje grupę danych z JSON, a `StationInfo` kontynent, używany bez listy krajów programu. `gridDerived` oznacza lokator przybliżony.

| Pole | W dymku |
|---|---|
| `modeProv` | przy emisji: „z niedawnych spotów” albo „podana przez źródło”; emisja z komentarza bez dopisku |
| `human`, `source` | „człowiek” albo „automat” z nazwą, np. RBN |
| `beacon` | „radiolatarnia” |
| `report`, `cwSpeeds` | „18 dB”, „24 WPM” |
| `conf`, `confPct` | `?` słabo potwierdzony, `S` częściowo potwierdzony, `P` potwierdzony, `V` dobrze potwierdzony, `C` poprawiony przez serwer, `B` poprawka odrzucona; procent w nawiasie |
| `path` | `HIGH` dobra, `MEDIUM` średnia, `LOW` słaba, `UNLIKELY` mało prawdopodobna, `CLOSED` zamknięta |
| `events` | nazwy programów |
| `obsFreq` | częstotliwość zmierzona |
| `clubRank`, `clubScope` | miejsce w Club Log: na tym paśmie i emisji albo ogółem |

Raport ma jednostkę dB tylko przy źródłach RBN, FT8, FT4 i PSKReporter. Przy innych dymek podaje samą liczbę, bo może to być RST. Nieznana litera albo klasa jest pomijana. Pozostałe pola program pomija: numery `id` i `adif`, `band`, `grid2`, `iaru` i `glyph` powtarzają inne dane, a `toxic` dotyczy komentarza, którego dymek nie pokazuje.

Nowe wiersze stoją po referencji SOTA, przed danymi stacji. Puste wiersze nie powstają.

### D6. Konsola

| Rekord | Konsola |
|---|---|
| `text` | tekst |
| `notice` | treść; pusta: nic |
| `bulletin` | linia w postaci podanej przez serwer |
| `yaml` | kolejne linie dokumentu |
| `s`, `h` | `DX de K1ABC:  14025.0  W1AW  CW 18 dB 24 WPM CQ  1234Z`, z pełnym komentarzem |
| `hello`, `schema`, `keepalive`, `hb`, `he` z wynikiem `exhausted`, `count` albo `budget` | nic |
| `he` z innym wynikiem, nieznane i uszkodzone | cały rekord |

Zamiana następuje w zadaniu połączenia, więc `Received.lines` niesie gotowy tekst, a konsola się nie zmienia.

### D7. Dokumentacja

`docs/cluster.md` jest dokumentem technicznym obok `docs/lotw.md`, z odnośnikiem w `README.md`. Zawiera: wybór formatu i wysyłane polecenia, ten sam spot w trzech formatach, tabelę danych w każdym z nich, pochodzenie emisji, znaczenie pewności i propagacji, ustawienia konta GoCluster potrzebne do pełnych danych (`SET GRID`, `SET NOISE`, `SET CWSPEED ON`), zachowanie serwera bez wybranego formatu i zapisane wcześniej `set/ve7cc`. Pomoc w programie (`docs/README.md`) się nie zmienia.

### D8. Dziennik

Żądany format ma osobny wpis INFO, bo jego treść jest stała i bez haseł. Wpis o poleceniach z pola nadal podaje samą liczbę.

## Risks / Trade-offs

- [Układ znany tylko ze źródeł GoClustera] → pola po nazwach z `schema`, ręczne sprawdzenie na żywym węźle w zadaniach.
- [Wiersz `sh/dx` człowieka z podaną emisją CW albo fonią poza jej segmentem dostanie emisję z częstotliwości] → bieżące spoty mają pochodzenie i tego błędu nie mają.
- [JSON wybrany dla DXSpidera daje zwykły tekst, uboższy niż CC11] → objaśnienie przy wyborze i dymek serwera.
- [Bez lokatora na koncie GoClustera nie ma oceny propagacji] → opis w `docs/cluster.md`; program sam ustawień konta nie zmienia.
