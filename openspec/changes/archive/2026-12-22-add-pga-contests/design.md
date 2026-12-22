# Design

## Context

- `exchange()` w `crates/core/src/cabrillo.rs` składa grupę przez `group.join(" ")`. `row()` zna tylko CW i SSB, a `render()` zawsze pisze `START-OF-LOG: 3.0`.
- `split_components` w `contest/group.rs` dzieli wpis wyłącznie po odstępach.
- Własną grupę składa `contest_entry::join`: numer bez zer, odstęp między składnikami. `send_cw` składa `{EXCH}` osobno i dopełnia numer do 3 cyfr.
- `Summary::score()` mnoży punkty przez liczbę mnożników, więc bez mnożników w definicji daje 0.
- Kolumny `cnty` i `my_cnty` już są w bazie.

Źródła: [regulamin PGA-TEST](https://pga-zawody.pzk.pl/readarticle.php?article_id=20) i [regulamin PGA-DIGI](https://pga-zawody.pzk.pl/readarticle.php?article_id=21), oba z przykładem logu Cabrillo.

## Goals / Non-Goals

**Goals:**

- Zgłoszenie PGA ma taką postać jak przykład organizatora.
- Pliki Cabrillo z istniejących definicji nie zmieniają się.

**Non-Goals:**

- Dyplomy PGA i SPPA oraz sprawdzanie kodu z listą gmin. Wzór `AA99` nie wykryje nieistniejącej gminy.
- Pilnowanie zgodności kategorii z emisjami w logu (np. SO-MIX przy samym CW). Sprawdza to robot organizatora.

## Decisions

### D1. Wpis wspólny, `joined` tylko dla zapisu

Rozdzielanie wpisu działa tak samo we wszystkich zawodach (D3). `joined: true` w definicji, domyślnie `false`, decyduje wyłącznie o tym, czym program łączy składniki na wyjściu. Ustawienie nie należy do sekcji `cabrillo`, bo dotyczy też pola własnej grupy i CW.

Odrzucone: łączenie grupy w każdych zawodach. Zapis zależy od organizatora: przykład logu UBA ma numer i sekcję w osobnych kolumnach, a PGA zabrania odstępu.

### D2. Baza bez zmian

`stx` i `srx` trzymają numer, a `stx_string` i `srx_string` kod gminy. Zapis łączny powstaje dopiero przy wyświetleniu, nadawaniu i eksporcie. Dzięki temu numeracja, duplikaty i ADIF działają jak w innych zawodach.

### D3. Wpis bez odstępu

Numer rozpoznajemy po cyfrach. Gdy `Serial` jest pierwszym składnikiem, program oddziela ciąg cyfr z początku pierwszego słowa, a gdy ostatnim, z końca ostatniego słowa. Dalej działa dotychczasowy podział po odstępach, więc komunikaty o błędach się nie zmieniają. Zmiana jest w `split_components`, z którego korzystają pole, zapis i makra.

Słowo łączące numer z tekstem było dotąd zawsze błędem, więc żaden poprawny wpis nie zmienia znaczenia.

Podział jest celowo ostrożny. Program nie dzieli samych cyfr (`0015` to numer 15 bez strefy, a nie numer 1 i strefa 5) ani dwóch składników tekstowych. Tekst zaczynający się cyfrą po numerze, np. `001 2A`, i tekst z cyframi na końcu przed numerem, np. `KS01 001`, wymagają odstępu. Odrzucone: wypróbowanie wszystkich podziałów według reguł pól, bo przy brakującym składniku mogłoby po cichu zapisać zły numer.

### D4. Jeden zapis własnej grupy

Pole grupy nadawanej i `{EXCH}` korzystają z jednej funkcji: numer ma co najmniej 3 cyfry, a składniki łączy odstęp albo nic, według `joined`. Dziś pole pokazuje `4`, a CW nadaje `004`. Cabrillo nadal używa `serial_digits`, bo szerokość numeru w pliku ustala organizator.

### D5. `check: Some(Pattern("AA99"))`

`A` to litera, `9` to cyfra, inne znaki wzoru są błędem definicji. Wyrażenia regularne byłyby trudniejsze do napisania w definicji i wymagałyby nowej zależności.

### D6. Kod gminy w `CNTY`

`adif: Some(Cnty)` zapisuje cały kod (`KS01`) w `cnty`, a `from_profile: Some("my_cnty")` bierze własny z profilu. Użytkownik zaakceptował ten zapis. Dwie pierwsze litery kodu są skrótem powiatu, więc powiat da się z niego później odczytać dla SPPA. Listy powiatów w ADIF dla Polski nie ma. Dopasowanie lokalizacji LoTW sprawdza powiat tylko w krajach, w których robi to TQSL, więc Polski to nie dotyczy.

### D7. Wersja i emisje w sekcji `cabrillo`

- `version`: `"2.0"` albo `"3.0"`, domyślnie `"3.0"`. Inna wartość jest błędem definicji. PGA używa 2.0, bo tak wygląda przykład organizatora, a sam nagłówek `CATEGORY` zamiast `CATEGORY-…` pochodzi z tej wersji.
- `modes`: mapa emisji ogólnej ADIF na oznaczenie, np. `{"RTTY": "RY", "PSK": "RY"}`. CW i SSB mają stałe `CW` i `PH`. Oznaczenie to dwie litery A–Z.

### D8. Definicje PGA

| | PGA-TEST | PGA-DIGI |
|---|---|---|
| Plik, `contest_id`, `contest` | `pga-test.ron`, `PGA-TEST` | `pga-digi.ron`, `PGA-DIGI` |
| Pasmo i emisje | 80M; CW, SSB | 80M; RTTY, PSK |
| Duplikat | `PerBandMode` | `Once` |
| Kategorie | MO, SO, SO-QRP i OPEN, każda z -MIX, -CW i -SSB | MO-DIGI, SO-DIGI, SO-QRP-DIGI, OPEN-DIGI |

Wspólne: `joined: true`, 1 punkt, `multipliers: []`, `serial_digits: 3`, `exchange_width: 7`, `required: ["NAME"]`, tylko nagłówek `CATEGORY`. Każda tura miesięczna to osobny profil, bo numeracja i duplikaty liczą się w profilu.

### D9. Wynik bez mnożników

`Summary::score()` dostaje informację, czy definicja ma mnożniki. Pusta lista daje sumę punktów. Definicja z mnożnikami, z których żaden nie jest jeszcze zdobyty, nadal daje 0.

### D10. Dziennik

Nowych wpisów nie ma. Obowiązują dotychczasowe: INFO, WARN i ERROR eksportu Cabrillo, błąd definicji i ERROR odrzuconego QSO. Testy sprawdzają je dla nowych przypadków.

### D11. `CONTEST_ID` z listy ADIF

[Lista `Contest_ID` w ADIF 3.1.8](https://www.adif.org/318/ADIF_318.htm) ma `SPDXContest`, a definicja `SP-DX`, której na liście nie ma. Identyfikatory CQ WW, ARRL DX i IARU HF są zgodne. Program zapisuje identyfikator wielkimi literami, czyli `SPDXCONTEST`, i porównuje go bez względu na wielkość liter.

PGA nie ma na liście. `CONTEST_ID` jest w ADIF tekstem, a lista służy zgodności między programami, więc zostają nazwy z regulaminu: `PGA-TEST` i `PGA-DIGI`.

Nagłówek `CONTEST` w Cabrillo to osobna nazwa i ta zmiana go nie dotyczy. Profile z `SP-DX` w logach deweloperskich trzeba poprawić ręcznie.

## Przegląd istniejących definicji

Porównanie z regulaminami i wzorami organizatorów z 22.12.2026:

| Zawody | Składnik poza raportem | Wynik |
|---|---|---|
| SP DX | litera województwa albo numer | wymiana, 16 województw, punkty, mnożniki i kategorie 2026 zgodne; `CONTEST_ID` do poprawy (D11) |
| CQ WW CW, SSB | strefa, 2 cyfry | wiersz, nagłówki, kategorie, numer nadajnika i punkty zgodne ze wzorem CQ WW |
| ARRL DX CW, SSB | stan lub prowincja albo moc | 63 skróty, kategorie, moce i punkty zgodne |
| IARU HF | strefa ITU albo skrót | kategorie, moce i punkty zgodne; wszystkie 165 skrótów jest na stronie IARU |

Dwie rzeczy zostają niepotwierdzone i wymagają sprawdzenia u organizatora przed wysłaniem logu:

- SP DX: przykłady organizatora z lat 2022 i 2023 mają `CONTEST: SPDX` i wersję 2.0, a definicja ma `SPDXC` i 3.0 według rejestru WWROF. Regulamin 2026 nie podaje nazwy.
- ARRL DX: nie znaleziono źródła wartości `CATEGORY-OVERLAY: LIMITED`. Formularz ARRL pyta o tę nakładkę osobno przy wysyłaniu logu.

## Risks / Trade-offs

- [Robot PGA może wymagać czegoś, czego nie ma w regulaminie] → przed wydaniem użytkownik sprawdza plik funkcją „Testuj log” (zadanie 4.3).
- [Profil ma dziś skrót powiatu `LN` zamiast kodu gminy] → zapis QSO wskazuje błędny kod w grupie nadawanej; opis w dokumentacji.
- [Regulamin PGA zmieni zapis] → wystarczy zmienić plik definicji.
