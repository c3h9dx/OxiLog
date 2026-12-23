# Definicje zawodów: działanie i składnia

Definicja zawodów to jeden plik tekstowy `.ron`. Mówi programowi, jaką wymianę nadają i odbierają stacje, co jest duplikatem, co jest mnożnikiem, ile punktów daje QSO i jak zapisać zgłoszenie Cabrillo. Program nie ma reguł zawodów w kodzie: nowe zawody dodaje się plikiem.

- [Szybki start](#szybki-start)
- [Skąd program bierze definicje](#skąd-program-bierze-definicje)
- [Jak program używa definicji](#jak-program-używa-definicji)
- [Zasady zapisu RON](#zasady-zapisu-ron)
- [Pola definicji](#pola-definicji)
- [Wymiana: `exchange`](#wymiana-exchange)
- [Mnożniki: `multipliers`](#mnożniki-multipliers)
- [Punkty: `scoring`](#punkty-scoring)
- [Eksport Cabrillo: `cabrillo`](#eksport-cabrillo-cabrillo)
- [Pełny przykład](#pełny-przykład)
- [Błędy i pułapki](#błędy-i-pułapki)
- [Czego nie da się zapisać](#czego-nie-da-się-zapisać)

## Szybki start

1. Zapisz poniższy tekst jako `sp9-sprint.ron` w katalogu użytkownika (ścieżki są w następnej sekcji).
2. Wejdź w tryb Contest (Ctrl+L, na macOS Cmd+L). Program wczytuje wtedy pliki od nowa, więc nie trzeba go uruchamiać ponownie.
3. W oknie **Zawody** wybierz „SP9 Sprint” i utwórz nowy profil.

```ron
(
    name: "SP9 Sprint",
    contest_id: "SP9-SPRINT",
    modes: ["CW", "SSB"],
    bands: ["80M", "40M"],
    dupe: PerBand,
    exchange: [
        (when: Any, sent: [Rst, Serial], rcvd: [Rst, Serial]),
    ],
    multipliers: [
        (when: Any, kind: Dxcc, per: Band),
    ],
    scoring: [
        (points: 1),
    ],
)
```

Każda stacja nadaje raport i numer, z tą samą stacją można pracować raz na paśmie, każdy kraj na każdym paśmie jest mnożnikiem, a QSO daje 1 punkt.

Do prawdziwych zawodów najłatwiej skopiować podobną definicję z katalogu `contests` repozytorium:

| Wzór | Kiedy się przyda |
|---|---|
| `cq-ww-cw.ron` | wszyscy nadają to samo: raport i strefę |
| `spdxcontest.ron` | jeden kraj pracuje z resztą świata, a każda strona nadaje co innego |
| `arrl-dx-cw.ron` | jak wyżej, z mocą w wymianie |
| `iaru-hf.ron` | w jednym polu może być strefa albo skrót organizacji |
| `pga-test.ron` | numer i kod pisane łącznie, wynik bez mnożników |
| `pga-digi.ron` | jak wyżej, na emisjach cyfrowych |
| `uba-dx-cw.ron` | mnożnik tylko z wybranych krajów, pominięta wartość wymiany i mnożnik z prefiksu |
| `ref-cw.ron` | grupa krajów pracuje z resztą świata, a do `STATE` trafia tylko część wartości |

## Skąd program bierze definicje

Program czyta najpierw definicje z paczki, a potem z katalogu użytkownika:

| System | Katalog użytkownika |
|---|---|
| macOS | `~/Library/Application Support/oxilog/contests` |
| Windows | `%APPDATA%\oxilog\contests` |
| Linux | `${XDG_DATA_HOME:-$HOME/.local/share}/oxilog/contests` |

- Katalog trzeba utworzyć samemu. Program niczego w nim nie zapisuje.
- Liczą się tylko pliki z rozszerzeniem `.ron` (małymi literami) bezpośrednio w tym katalogu, bez podkatalogów.
- **Kluczem definicji jest nazwa pliku**, a nie `name` ani `contest_id`. Plik o tej samej nazwie co w paczce zastępuje definicję z paczki w całości, a plik o nowej nazwie dodaje zawody.
- Program zapamiętuje ostatnie zawody logu po nazwie pliku. Po zmianie nazwy pliku nie wznowi ich przy otwarciu logu i zostanie w trybie Standard.
- Pliki są czytane przy starcie i przy każdym wejściu w tryb Contest. Po zmianie pliku w trakcie zawodów wyjdź z trybu Contest i wejdź ponownie.

Wpis `Contest definitions: …` w Dzienniku podaje, ile definicji wczytano, z jakich katalogów i które zostały zastąpione.

## Jak program używa definicji

**Wejście w zawody.** Profil QSO pasuje do zawodów, gdy jego `CONTEST_ID` jest równy `contest_id` definicji (wielkość liter nie ma znaczenia). Gdy do aktywnego profilu pasuje dokładnie jedna definicja, program wchodzi w zawody od razu. W pozostałych przypadkach otwiera okno **Zawody**. Nowy profil dostaje `CONTEST_ID` z definicji.

**Wpisywanie QSO.** Z `exchange` wynikają pola **Grupa nad.** i **Grupa odb.**. Grupę nadaną program wypełnia z profilu i licznika numerów. Kraj korespondenta, a z nim zestaw odbieranych pól, ustala ze znaku według listy CTY.

**Zapis.** Program odmawia zapisu, gdy emisja, pasmo albo para krajów nie pasują do `modes`, `bands` i `opponents` albo gdy wymiana jest niepełna lub niepoprawna. Duplikat tylko oznacza, ale pozwala go zapisać.

**Gdzie trafia wymiana:**

| Pole wymiany | Nadane | Odebrane |
|---|---|---|
| `Rst` | `rst_sent` | `rst_rcvd` |
| `Serial` | `stx` | `srx` |
| `Text` i `Choice` | `stx_string` | `srx_string` |

Kilka pól `Text` i `Choice` trafia do jednej kolumny, w kolejności z definicji i ze spacją między wartościami. Wartość odebrana z polem `adif` trafia dodatkowo do strefy CQ, strefy ITU, stanu, lokatora albo powiatu korespondenta w QSO.

**Wynik.** Program liczy go od nowa z zapisanych QSO aktywnego profilu, których `CONTEST_ID` pasuje do definicji, od najstarszego:

1. QSO na niedozwolonym paśmie, emisji albo z niedozwolonym krajem i QSO z błędną wymianą są pomijane. Okno **Contest** podaje ich liczbę.
2. Powtórzenie według `dupe` jest duplikatem i nie daje punktów ani mnożników.
3. Pozostałe QSO dostają punkty według `scoring` i mnożniki według `multipliers`.
4. **Wynik = suma punktów × liczba mnożników.** Gdy lista `multipliers` jest pusta, wynik to suma punktów.

Numer do nadania to największy numer nadany w profilu plus 1. Tu liczą się wszystkie QSO profilu, także z innym `CONTEST_ID`.

Definicja nie zawiera dat zawodów, więc **na każdą edycję potrzebny jest nowy profil**. Inaczej QSO z poprzedniego roku liczyłyby się do wyniku i do duplikatów.

## Zasady zapisu RON

RON to zapis podobny do struktur w języku Rust:

| Element | Zapis | Przykład |
|---|---|---|
| grupa pól | nawiasy okrągłe | `(when: Any, kind: Dxcc, per: Band)` |
| lista | nawiasy kwadratowe | `["CW", "SSB"]` |
| mapa | nawiasy klamrowe | `{"CATEGORY-MODE": ["CW"]}` |
| tekst | cudzysłów | `"SPDXContest"` |
| nazwa z ustalonej listy | bez cudzysłowu, z wielkością liter jak w opisie | `PerBand`, `Dxcc([269])` |
| wartość opcjonalna | `Some(…)`, a brak wartości: `None` albo pominięte pole | `adif: Some(State)` |
| komentarz | `//` do końca wiersza albo `/* … */` | `// regulamin 2026` |

Przecinek po ostatnim elemencie jest dozwolony. Kolejność nazwanych pól w nawiasach okrągłych jest dowolna, ale kolejność elementów listy często ma znaczenie, np. w `exchange` i `scoring`. Plik musi być zapisany w UTF-8.

Częsty błąd to brak `Some`: `adif: Cqz` daje komunikat `Expected option`. Można też pisać bez `Some` w całym pliku, jeśli pierwszym wierszem jest `#![enable(implicit_some)]`.

## Pola definicji

| Pole | Wymagane | Znaczenie |
|---|---|---|
| `name` | tak | nazwa na liście zawodów i w oknie **Contest** |
| `contest_id` | tak | `CONTEST_ID` z ADIF; łączy definicję z profilem i z QSO. Weź nazwę z [listy `Contest_ID` w ADIF](https://www.adif.org/318/ADIF_318.htm), a gdy zawodów na niej nie ma, nazwę organizatora |
| `modes` | nie | dozwolone emisje; brak albo pusta lista oznacza wszystkie |
| `bands` | nie | dozwolone pasma; brak albo pusta lista oznacza wszystkie |
| `opponents` | nie | dozwolone pary krajów; brak albo pusta lista oznacza wszystkie |
| `dupe` | tak | kiedy QSO jest duplikatem |
| `exchange` | tak | wymiana nadawana i odbierana |
| `joined` | nie | `true`: grupę pisze się łącznie, np. `001EL09`; domyślnie `false`, czyli z odstępem |
| `multipliers` | tak | mnożniki; przy pustej liście wynik to suma punktów |
| `scoring` | nie | punkty; bez tego pola punkty i wynik są niedostępne |
| `cabrillo` | nie | zgłoszenie Cabrillo; bez tego pola eksport jest niedostępny |

### `modes`

Emisja ogólna obejmuje swoje podtryby ADIF: `"SSB"` dopuszcza USB i LSB, a `"MFSK"` także FT4. Gdy przy wejściu w zawody emisja w New QSO nie jest dozwolona, program ustawia pierwszą z listy.

Lista emisji w New QSO pokazuje te emisje w tej samej kolejności. Bez `modes` pokazuje emisje zaznaczone w Ustawieniach na karcie **Emisje**, a przy wejściu w zawody emisja w New QSO się nie zmienia.

### `bands`

Nazwy pasm jak w logu: `"160M"`, `"20M"`, `"70CM"`. Kolejność na liście jest kolejnością pasm w oknie **Contest**.

### Warunek na kraj

Ten sam warunek występuje w `opponents`, `exchange` i `multipliers`, a w `scoring` w `Station(…)` i `Other(…)`:

| Zapis | Pasuje do |
|---|---|
| `Any` | każdej stacji, także z nieznanym krajem |
| `Dxcc([269])` | krajów z listy |
| `NotDxcc([291, 1])` | krajów spoza listy |

Liczby to numery krajów DXCC, np. 269 Polska, 291 USA, 1 Kanada, 230 Niemcy. Nieznany kraj nie spełnia ani `Dxcc`, ani `NotDxcc`.

Kraj własnej stacji pochodzi z `MY_DXCC` profilu, a gdy go brak, ze znaku stacji według listy CTY.

### `opponents`

Lista dozwolonych par. Wystarczy, że pasuje jedna. Przykład z SP DX, gdzie Polska pracuje z resztą świata:

```ron
opponents: [
    (station: Dxcc([269]), other: NotDxcc([269])),
    (station: NotDxcc([269]), other: Dxcc([269])),
],
```

`station` to własna stacja, a `other` korespondent. Gdy kraj którejś stacji jest nieznany, program nie blokuje QSO.

### `dupe`

| Wartość | Z tą samą stacją można pracować |
|---|---|
| `Once` | raz w zawodach |
| `PerBand` | raz na każdym paśmie |
| `PerBandMode` | raz na każdym paśmie w każdej grupie emisji: CW, fonia, cyfrowe |

SSB, USB, LSB, AM i FM to jedna grupa (fonia), a FT8 i RTTY to też jedna grupa (cyfrowe).

## Wymiana: `exchange`

```ron
exchange: [
    (when: Dxcc([269]), sent: [Rst, Text(name: "province", from_profile: Some("my_state"))],
                        rcvd: [Rst, Text(name: "province", adif: Some(State))]),
    (when: NotDxcc([269]), sent: [Rst, Serial], rcvd: [Rst, Serial]),
],
```

**`when` opisuje zawsze stację, która nadaje.** To najważniejsza zasada tej sekcji:

- `sent` program bierze z pierwszej pozycji pasującej do **własnego** kraju;
- `rcvd` program bierze z pierwszej pozycji pasującej do kraju **korespondenta**.

W powyższym przykładzie polska stacja nadaje województwo (pierwsza pozycja), a od niemieckiej odbiera numer (druga pozycja). `sent` i `rcvd` w jednej pozycji opisują więc tę samą wymianę: raz nadawaną, raz odbieraną.

Gdy nic nie pasuje, np. kraj jest nieznany, obowiązuje pierwsza pozycja listy.

### Rodzaje pól

| Pole | Wartość |
|---|---|
| `Rst` | raport |
| `Serial` | numer łączności, liczba od 1; `007` zapisuje się jako 7 |
| `Text(…)` | jedna wartość tekstowa albo liczbowa |
| `Choice(…)` | jedna z kilku różnych wartości, np. strefa albo skrót organizacji |

`Rst` ma w formularzu osobne pole. Pozostałe tworzą grupę wpisywaną w kolejności z definicji, np. `015 K` dla `[Rst, Serial, Text(…)]`. Nazwy pól w jednej liście nie mogą się powtarzać. `rst` i `serial` to nazwy pól `Rst` i `Serial`, więc nie używaj ich w `Text` ani `Choice`.

### Grupa z numerem i `joined`

**Wpis.** Gdy `Serial` jest pierwszy albo ostatni w grupie, operator nie musi wpisywać odstępu obok numeru. We wszystkich zawodach `004ACC`, `4ACC` i `004 ACC` znaczą to samo, tak samo jak `MA015` i `MA 015`. Numerem jest cały ciąg cyfr z tej strony grupy, dlatego odstęp jest potrzebny:

- między dwiema liczbami, np. numerem i strefą: `001 5`;
- gdy sąsiedni kod ma od strony numeru cyfrę: `001 2A`, `KS01 001`;
- między dwoma polami tekstowymi.

**Zapis.** `joined` decyduje tylko o tym, jak program zapisuje grupę w polu **Grupa nad.**, w makrze `{EXCH}` i w Cabrillo. Raport zawsze jest osobno. W logu numer i kod zostają w osobnych polach.

| `joined` | Pole i `{EXCH}` | Cabrillo przy `serial_digits: 3` |
|---|---|---|
| `false` | `004 ACC` | `004 ACC` |
| `true` | `004LN02` | `004LN02` |

W polu i w `{EXCH}` numer ma zawsze co najmniej trzy cyfry, a w Cabrillo tyle, ile podaje `serial_digits`.

### `Text`

| Pole | Wymagane | Znaczenie |
|---|---|---|
| `name` | tak | nazwa, do której odwołują się mnożniki `Field("…")` |
| `check` | nie | reguła poprawności; bez niej przechodzi każdy niepusty tekst |
| `adif` | nie | gdzie dodatkowo zapisać wartość odebraną: `Cqz`, `Ituz`, `State`, `Grid` albo `Cnty` (powiat) |
| `from_profile` | nie | kolumna profilu, z której program wypełnia wartość nadawaną |

Nazwy `zone`, `province`, `region`, `power`, `itu_or_hq`, `commune`, `department` i `uba_section` mają w programie przetłumaczone etykiety. Każda inna pojawia się w komunikatach tak, jak jest wpisana.

**`check`:**

| Zapis | Przyjmuje | Zapisuje |
|---|---|---|
| `Range(1, 40)` | liczbę całkowitą z zakresu, z granicami | bez zer z przodu: `05` → `5` |
| `OneOf(["B", "C", "D"])` | wartość z listy, bez względu na wielkość liter | wielkimi literami |
| `Power` | moc w watach: `100`, `100W`; także `K`, `KW`, `1K` i `1KW` | w watach: `1KW` → `1000` |
| `Grid` | lokator Maidenhead z 4, 6 albo 8 znakami, bez względu na wielkość liter | w całości, wielkimi literami |
| `Pattern("AA99")` | tekst zgodny ze wzorem znak po znaku: `A` to litera A–Z, `9` to cyfra; innych znaków wzór nie może mieć | wielkimi literami |

**`adif`:** `Cqz` przyjmuje tylko 1–40, a `Ituz` 1–90, niezależnie od `check`. `Grid` tak samo sprawdza lokator także bez `check`. Dla pól ze strefą program podpowiada odebraną wartość ze znaku korespondenta, o ile potrafi podpowiedzieć całą grupę.

**`from_profile`:** nazwa kolumny Profilu QSO:

`station_call`, `my_grid`, `my_city`, `my_dxcc`, `my_cq_zone`, `my_itu_zone`, `my_state`, `my_cnty`, `my_lat`, `my_lon`, `my_altitude`, `my_sota_ref`, `my_pota_ref`, `my_wwff_ref`, `my_iota`, `my_sig`, `my_sig_info`, `my_rig`, `my_antenna`, `tx_pwr`.

Działa tylko w `sent`. W `rcvd` program je pomija.

**Lokator w wymianie.** Raport, numer i lokator, np. `59 015 JO90AB`:

```ron
exchange: [
    (when: Any,
     sent: [Rst, Serial, Text(name: "locator", from_profile: Some("my_grid"), check: Some(Grid))],
     rcvd: [Rst, Serial, Text(name: "locator", adif: Some(Grid), check: Some(Grid))]),
],
```

Odebrany lokator trafia do `srx_string` i do lokatora korespondenta w QSO, więc od razu liczy się w VUCC. Zastępuje też lokator, który został w formularzu z trybu Standard. Późniejsza poprawka tekstu wymiany w Edycji QSO nie zmienia lokatora, więc trzeba go poprawić osobno.

Mnożnik `Field("locator")` liczy cały lokator: `JO90AB` i `JO90CD` to dwa mnożniki.

**Kod gminy w PGA.** Raport, a po nim numer i kod gminy łącznie, np. `599 001KS01`:

```ron
joined: true,
exchange: [
    (when: Dxcc([269]),
     sent: [Rst, Serial, Text(name: "commune", from_profile: Some("my_cnty"), check: Some(Pattern("AA99")))],
     rcvd: [Rst, Serial, Text(name: "commune", adif: Some(Cnty), check: Some(Pattern("AA99")))]),
    (when: NotDxcc([269]), sent: [Rst, Serial], rcvd: [Rst, Serial]),
],
```

Własny kod pochodzi z pola Powiat w profilu, a odebrany trafia do `srx_string` i do powiatu korespondenta. Wzór pilnuje tylko układu znaków, więc nie wykryje gminy, której nie ma na liście.

### `Choice`

Pole przyjmuje pierwszy wariant z `alternatives`, do którego pasuje wpis. Skrócony przykład z IARU HF:

```ron
Choice(name: "itu_or_hq", from_profile: Some("my_itu_zone"), alternatives: [
    (kind: "itu", check: Range(1, 90), adif: Some(Ituz)),
    (kind: "hq", check: OneOf(["DARC", "PZK", "RSGB"])),
    (kind: "official", check: OneOf(["AC", "R1", "R2", "R3"])),
])
```

- `kind` to nazwa wariantu. Można jej użyć w punktacji: `Exchange("hq")`.
- W wariancie `check` jest wymagane, a `adif` opcjonalne.
- Wartości różnych wariantów są osobnymi mnożnikami.

## Mnożniki: `multipliers`

```ron
multipliers: [
    (when: Dxcc([269]), kind: Dxcc, per: Band),
    (when: NotDxcc([269]), kind: Field("province"), per: Band),
],
```

**`when` opisuje tu własną stację**, a nie korespondenta. W przykładzie polska stacja zbiera kraje, a zagraniczna województwa. Liczą się wszystkie pasujące pozycje, więc jedno QSO może dać kilka mnożników.

| Pole | Wymagane | Znaczenie |
|---|---|---|
| `when` | tak | [warunek na kraj](#warunek-na-kraj) własnej stacji |
| `other` | nie | warunek na kraj korespondenta; bez niego liczą się wszyscy |
| `kind` | tak | co jest mnożnikiem (tabela niżej) |
| `except` | nie | wartości pola wymiany, które nie są mnożnikiem; tylko z `kind: Field("…")` |
| `per` | tak | `Band` albo `Once` |

| `kind` | Mnożnikiem jest |
|---|---|
| `Dxcc` | kraj DXCC korespondenta |
| `CountrySet("cq-ww")` | kraj z listy CQ WW: DXCC, dodatkowe kraje WAE i IG9/IH9; jedyny dostępny zbiór, wymaga listy CTY |
| `Cont` | kontynent |
| `CqZone`, `ItuZone` | strefa CQ albo ITU |
| `Prefix` | prefiks znaku według zasad WPX |
| `Field("nazwa")` | odebrana wartość pola `Text` albo `Choice` o tej nazwie |

`per: Band` liczy mnożnik osobno na każdym paśmie, a `per: Once` raz w zawodach. Mnożnik daje także QSO za 0 punktów.

**Zawężenie mnożnika.** Przykład z UBA DX, gdzie 209 to Belgia:

```ron
multipliers: [
    (when: Any, kind: Field("uba_section"), except: ["XXX"], per: Band),
    (when: NotDxcc([209]), other: Dxcc([209]), kind: Prefix, per: Band),
    (when: NotDxcc([209]), other: Dxcc([230, 227, 281]), kind: Dxcc, per: Band),
],
```

- Każda odebrana sekcja jest mnożnikiem, oprócz `XXX`. `uba_section` to nazwa pola `Text` z `rcvd` w tym samym pliku.
- Stacjom spoza Belgii liczą się prefiksy, ale tylko belgijskie.
- Z krajów liczą się im tylko te z listy, tutaj Niemcy, Francja i Hiszpania.

QSO, które nie spełnia `other` albo ma wartość z `except`, nadal dostaje punkty według `scoring`. Stacja bez kraju DXCC, np. `/MM`, nie spełnia ani `Dxcc`, ani `NotDxcc`.

**`Prefix`** to początek znaku do ostatniej cyfry:

| Znak | Prefiks | Zasada |
|---|---|---|
| `ON4UN`, `OR70UBA` | `ON4`, `OR70` | do ostatniej cyfry włącznie |
| `OT4/DL1ABC` | `OT4` | dopisany prefiks innego kraju zastępuje własny |
| `ON/DL1ABC`, `RAEM` | `ON0`, `RA0` | bez cyfry program dodaje 0 |
| `ON4UN/5` | `ON5` | cyfra po ukośniku zastępuje ostatnią cyfrę prefiksu |
| `ON4UN/P`, `ON4UN/QRP` | `ON4` | `/P`, `/M`, `/A`, `/MM`, `/AM`, `/LH` i `/QRP` niczego nie zmieniają |

## Punkty: `scoring`

Program sprawdza reguły od góry i bierze punkty z **pierwszej**, której wszystkie warunki są spełnione. Reguła bez `when` pasuje zawsze, dlatego powinna być ostatnia. Gdy nie pasuje żadna, QSO ma 0 punktów. `points` to liczba całkowita od 0.

`when` jest tu **listą** warunków w nawiasach kwadratowych, inaczej niż w pozostałych sekcjach:

```ron
scoring: [
    (when: [SameCountry], points: 0),
    (when: [StationCont(["EU"]), OtherCont(["EU"])], points: 1),
    (when: [Not(SameCont)], points: 3),
    (points: 2),
],
```

| Warunek | Spełniony, gdy |
|---|---|
| `Station(Dxcc([269]))` | własny kraj spełnia [warunek na kraj](#warunek-na-kraj) |
| `Other(NotDxcc([291, 1]))` | kraj korespondenta spełnia warunek na kraj |
| `StationCont(["NA"])`, `OtherCont(["EU"])` | kontynent stacji jest na liście: `AF`, `AN`, `AS`, `EU`, `NA`, `OC`, `SA` |
| `SameCountry` | obie stacje są z tego samego kraju DXCC |
| `SameCountrySet("cq-ww")` | obie stacje są z tego samego kraju listy CQ WW |
| `SameCont` | obie stacje są z tego samego kontynentu |
| `SameCqZone`, `SameItuZone` | obie stacje są z tej samej strefy |
| `Exchange("hq")` | odebrana wymiana jest wariantem `hq` pola `Choice` |
| `Not(…)` | warunek w nawiasie nie jest spełniony |

Gdy brakuje danych, żeby rozstrzygnąć regułę, a żadna wcześniejsza nie pasowała, QSO zostaje bez punktów. Okno **Contest** oznacza wtedy wynik jako niepełny i podaje liczbę takich QSO. Dzieje się tak też wtedy, gdy definicja wymaga pola `Text` albo `Choice`, a QSO nie ma zapisanej odebranej wymiany.

## Eksport Cabrillo: `cabrillo`

Sekcja jest opcjonalna i ma podwójny nawias: `cabrillo: Some((…))`. Wymiana w wierszach `QSO:` wynika z `exchange`, a tutaj podaje się nagłówki i format.

| Pole | Wymagane | Znaczenie |
|---|---|---|
| `contest` | tak | wartość nagłówka `CONTEST`: litery A–Z, cyfry i `-`, do 32 znaków. Może być inna niż `contest_id` (SP DX: `SPDXC` i `SPDXContest`) |
| `version` | nie | wersja w `START-OF-LOG`: `"2.0"` albo `"3.0"`; domyślnie `"3.0"` |
| `modes` | nie | oznaczenia emisji innych niż CW i SSB, np. `{"RTTY": "RY", "PSK": "RY"}` |
| `serial_digits` | tak | najmniejsza liczba cyfr numeru: `3` daje `007`, a `0` numer bez zer z przodu; najwyżej 20 |
| `zone_digits` | tak | to samo dla pól `Text` z `adif: Some(Cqz)`; `0` zostawia wartość bez zmian, najwyżej 3 |
| `exchange_width` | tak | szerokość kolumny wymiany, najwyżej 80 |
| `required` | tak | wymagane dane zgłoszenia, może być `[]` |
| `soapbox_overlays` | nie | wartości `CATEGORY-OVERLAY`, przy których `SOAPBOX` jest wymagane |
| `categories` | tak | kategorie do wyboru, co najmniej jedna |

W `required` można użyć: `LOCATION`, `NAME`, `EMAIL`, `ADDRESS`, `ADDRESS-CITY`, `ADDRESS-STATE-PROVINCE`, `ADDRESS-POSTALCODE`, `ADDRESS-COUNTRY`, `OPERATORS`, `CLUB` i `SOAPBOX`. `OPERATORS` jest też zawsze wymagane przy `CATEGORY-OPERATOR: MULTI-OP`.

**Kategoria:**

| Pole | Wymagane | Znaczenie |
|---|---|---|
| `name` | tak | nazwa na liście, bez polskich liter, niepowtarzalna |
| `headers` | tak | mapa nagłówków `CATEGORY` i `CATEGORY-…` na listy wartości |
| `bands` | nie | ile różnych pasm trzeba zadeklarować, najwyżej 6 |
| `tx_id` | nie | `true` wymaga numeru nadajnika 0 albo 1 przy każdym QSO |

W `headers` jedna wartość jest stała, a kilka daje listę wyboru. Pusty tekst `""` na liście pozwala pominąć nagłówek:

```ron
(name: "SINGLE-OP", headers: {
    "CATEGORY-OPERATOR": ["SINGLE-OP"],
    "CATEGORY-POWER": ["HIGH", "LOW", "QRP"],
    "CATEGORY-OVERLAY": ["", "YOUTH"],
})
```

Zadeklarowane pasma program dopisuje do nagłówka `CATEGORY`, a przy `bands: 1` dodaje też `CATEGORY-BAND`.

CW ma w wierszu `QSO:` oznaczenie `CW`, a SSB, USB i LSB `PH`. Każda inna emisja wymaga wpisu w `modes`: emisja ogólna ADIF i dwie wielkie litery. Emisja ogólna obejmuje swoje podtryby, więc `"PSK"` działa też dla PSK63, a wpis `"PSK63"` jest błędem definicji.

QSO z emisją bez oznaczenia, bez częstotliwości albo z niepełną wymianą zatrzymuje zapis, a komunikat podaje, które to QSO.

## Pełny przykład

Zmyślone zawody krajowe: obie stacje są z Polski, wymiana to raport, numer i litera województwa. Każde QSO daje 2 punkty, a województwo jest mnożnikiem raz na paśmie.

```ron
// Przykład, nie prawdziwy regulamin.
(
    name: "Sprint Województw",
    contest_id: "SPRINT-WOJ",
    modes: ["CW", "SSB"],
    bands: ["80M", "40M"],
    // Tylko łączności między polskimi stacjami.
    opponents: [(station: Dxcc([269]), other: Dxcc([269]))],
    // Z tą samą stacją raz na CW i raz na fonii na każdym paśmie.
    dupe: PerBandMode,
    exchange: [
        (
            when: Any,
            sent: [Rst, Serial, Text(
                name: "province",
                from_profile: Some("my_state"),
                check: Some(OneOf(["B", "C", "D", "F", "G", "J", "K", "L", "M", "O", "P", "R", "S", "U", "W", "Z"])),
            )],
            rcvd: [Rst, Serial, Text(
                name: "province",
                adif: Some(State),
                check: Some(OneOf(["B", "C", "D", "F", "G", "J", "K", "L", "M", "O", "P", "R", "S", "U", "W", "Z"])),
            )],
        ),
    ],
    multipliers: [
        (when: Any, kind: Field("province"), per: Band),
    ],
    scoring: [
        (points: 2),
    ],
    cabrillo: Some((
        contest: "SPRINT-WOJ",
        serial_digits: 3,
        zone_digits: 0,
        exchange_width: 6,
        required: ["NAME", "EMAIL"],
        categories: [
            (name: "SINGLE-OP", headers: {
                "CATEGORY-OPERATOR": ["SINGLE-OP"],
                "CATEGORY-MODE": ["CW", "SSB", "MIXED"],
                "CATEGORY-POWER": ["HIGH", "LOW", "QRP"],
            }),
            (name: "CHECKLOG", headers: {"CATEGORY-OPERATOR": ["CHECKLOG"]}),
        ],
    )),
)
```

Kolejne QSO stacji, która ma w profilu `my_state` = `K`:

| Zapisane QSO | Punkty | Mnożnik | Wynik po QSO |
|---|---|---|---|
| SP1AAA, 80M CW, odebrane `001 Z` | 2 | Z na 80M | 2 × 1 = 2 |
| SP1AAA, 80M SSB, odebrane `014 Z` | 2 | już jest | 4 × 1 = 4 |
| SP1AAA, 40M CW, odebrane `020 Z` | 2 | Z na 40M | 6 × 2 = 12 |
| SP1AAA, 80M CW, odebrane `031 Z` | duplikat | — | 12 |

Przy pierwszym QSO grupa nadana to `001 K`, tak samo w New QSO, na CW i w zgłoszeniu Cabrillo.

## Błędy i pułapki

Plik z błędem jest pomijany, a pozostałe zawody działają. Nazwę pliku i opis błędu pokazują okno **Zawody**, pasek stanu i wpis WARN w Dzienniku. Liczby na początku opisu, np. `1:39`, to wiersz i znak w pliku.

| Komunikat | Przyczyna |
|---|---|
| `Expected option` | brakuje `Some(…)` |
| `Unexpected missing field named …` | brakuje wymaganego pola |
| `Unexpected field named …` | nieznane pole albo literówka |
| `Unexpected variant named …` | nieznana nazwa, np. zła wielkość liter |
| `name, contest_id i exchange są wymagane` | jedno z tych pól jest puste |
| `exchange zawiera puste lub powtórzone pole` | pusta lista `sent` lub `rcvd`, powtórzona nazwa pola albo `Choice` bez wariantów |
| `scoring[2]: …` | błąd w trzeciej regule punktów (numeracja od 0) |
| `exchange: wzór pola …` | pusty `Pattern` albo znak inny niż `A` i `9` |
| `multipliers: except działa tylko z …` | `except` przy innym `kind` niż `Field("…")` |
| `cabrillo: …` | wartość poza limitami z sekcji o Cabrillo |

**Tych pomyłek program nie zgłasza:**

| Pomyłka | Skutek |
|---|---|
| literówka w nazwie opcjonalnego pola w `exchange`, np. `chekc:` zamiast `check:` | pole jest pomijane, np. wymiana nie jest sprawdzana |
| `Field("…")` z nazwą, której nie ma w `rcvd` | mnożnik nigdy się nie zalicza |
| nieznana nazwa w `from_profile` | wartość nadawana się nie wypełnia |
| nieznane pasmo, np. `"20"` zamiast `"20M"` | QSO na 20 m nie da się zapisać |
| ten sam `contest_id` w dwóch plikach | program pyta o zawody przy każdym wejściu, a eksport Cabrillo tych zawodów nie działa |

Nową definicję najlepiej sprawdzić w osobnym logu: zapisać po jednym QSO na każdą regułę punktów, jeden duplikat i jedno QSO z nowym mnożnikiem, a potem porównać okno **Contest** z regulaminem.

## Czego nie da się zapisać

- Punktów zależnych od pasma, emisji, mocy, odległości albo godziny.
- Innego wzoru na wynik niż punkty × mnożniki albo sama suma punktów, np. premii procentowej z UBA DX albo mnożnika za moc.
- Mnożnika liczonego osobno na każdej emisji.
- Mnożnika z czterech znaków lokatora, gdy stacje podają sześć.
- Terminu zawodów i limitu czasu pracy.
- Wartości ze spacją w wymianie z kilkoma polami `Text` lub `Choice`: przy liczeniu wyniku program dzieli zapisaną wymianę na spacjach.

Takie zawody można prowadzić z definicją przybliżoną: wymiana, numery i duplikaty będą działać, a wynik trzeba policzyć inaczej. Najlepiej pominąć wtedy `scoring`, żeby okno **Contest** nie pokazywało błędnych punktów.

Źródła reguł dołączonych definicji są w [`contests/README.md`](../contests/README.md).
