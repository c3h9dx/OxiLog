# Design

## Context

- `Field::parse` w `crates/core/src/contest.rs` sprawdza wartość pola regułą `Check` i zwraca ją z celem `Adif`. `to_record` składa z tego `ExchangeRecord`, z którego `submit_qso` w `crates/app/src/app.rs` przepisuje strefy i stan do QSO.
- `Adif::Cqz` i `Adif::Ituz` mają w `Field::parse` własne zakresy, niezależne od `check`.
- Kolumna `qso.grid`, jej walidacja i odczyt do VUCC już istnieją. `is_maidenhead` przyjmuje 2, 4, 6 i 8 znaków, a VUCC liczy lokator od 4 znaków.
- W trybie Contest callbook jest wyłączony, a formularz nie pokazuje pola lokatora. Może w nim jednak zostać wartość wpisana wcześniej w trybie Standard.

## Goals / Non-Goals

**Goals:**

- Lokator idzie tą samą drogą co strefy i stan, bez osobnej ścieżki zapisu.

**Non-Goals:**

- Skracanie lokatora w mnożnikach. `Field("…")` liczy całą wartość, więc JO90AB i JO90CD to dwa mnożniki (zakres ograniczył użytkownik).
- Punkty za odległość oraz trasa z odebranego lokatora.

## Decisions

### D1. Dwie niezależne wartości `Grid`

`Check::Grid` sprawdza wartość, a `Adif::Grid` wskazuje kolumnę, tak jak przy pozostałych polach. Samo `check` przydaje się, gdy lokator ma być sprawdzony, ale nie zapisany w `grid`.

`Adif::Grid` sprawdza lokator także bez `check`, jak dziś `Cqz` i `Ituz`. Bez tego błędna wartość przeszłaby przez formularz, a zapis odrzuciłaby dopiero walidacja bazy, bez wskazania składnika grupy.

Odrzucone: osobny rodzaj pola `Grid` obok `Text`. Wymagałby obsługi w każdym miejscu, które rozróżnia rodzaje pól, a nie dawałby nic więcej.

### D2. Poprawny lokator

Wartość po usunięciu spacji z brzegów i zamianie na wielkie litery musi mieć co najmniej 4 znaki i przejść `is_maidenhead`. Lokator dwuznakowy jest odrzucany, bo nie liczy się w VUCC, a w zawodach oznacza zwykle niepełny wpis. Dłuższy lokator zapisuje się w całości.

### D3. Pierwszeństwo odebranej wartości

`ExchangeRecord` dostaje pole `grid`. Gdy wymiana je zawiera, zastępuje lokator z formularza. Gdy nie zawiera, np. w wariancie `Choice` bez `adif`, zostaje lokator z formularza, jak dotąd.

### D4. Bez uzupełniania zapisanych QSO

Lokator zapisuje się tylko przy nowym QSO. Edycja tekstu wymiany go nie zmienia, zgodnie z dotychczasową zasadą dla stref i stanu.

## Risks / Trade-offs

- [Mnożnik `Field` z lokatorem sześcioznakowym liczy się osobno dla każdego podpola] → `docs/contest-definitions.md` opisuje to ograniczenie.
- [Pomyłka w lokatorze poprawiona tylko w tekście wymiany zostawia zły lokator w VUCC] → Ta sama zasada co przy strefach i stanie. Dokument przypomina, że lokator poprawia się osobno.
- [Definicji z `Grid` nie wczyta starsza wersja programu] → Plik jest wtedy pomijany z opisem błędu, a pozostałe zawody działają.
