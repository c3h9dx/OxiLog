# Projekt: DXCC 0 jako wartość QSO

## Context

- Kolumna `qso.dxcc` to `INTEGER` bez ograniczeń, model ma `Option<u16>`, a API synchronizacji dopuszcza 0. Zero odrzucają tylko odczyt ADIF (`adif/map.rs`, `int_in(v, 1, 999)`), walidacja (`logbook.rs`, `validate_dxcc`) i odczyt danych z LoTW (`qsl.rs`, `record_details`).
- Przeliczenie wybiera QSO z `dxcc IS NULL`, a zapis z WSJT-X ustala kraj tylko przy `None`. Oba miejsca same ominą zero.
- Część kodu traktuje każde `Some(n)` jako kraj: mnożnik `MultKind::Dxcc`, `When::NotDxcc` i `SameCountry` w zawodach oraz `ClosedAward::key` w dyplomach.
- Okno DXCC i oznaczenia spotów szukają stanu według kraju ustalonego ze znaku, a ten nigdy nie jest zerem. Nie wymagają zmian.

## Goals / Non-Goals

**Goals:**

- Rozróżnienie „nie wiadomo” i „poza podmiotem DXCC” bez zmiany schematu i typów.
- Zero nigdy nie jest liczone jako kraj.

**Non-Goals:**

- Zmiana traktowania stacji bez kraju w zawodach.
- Zmiana reguł dla `MY_DXCC`.

## Decisions

### D1. Zero w istniejącym `Option<u16>`

`None` to brak danych, `Some(0)` to stacja poza podmiotem. Tak samo rozróżnia je ADIF i baza, więc import, eksport, zapis i synchronizacja nie potrzebują przekształceń.

Alternatywa: osobny typ wyliczeniowy (nieustalony, poza podmiotem, kraj). Kompilator wskazałby każde użycie, ale zmiana objęłaby cały model i API, a miejsc liczących kraj jest kilka.

### D2. Jedna metoda dla „numeru kraju”

`DxccFields` dostaje metodę zwracającą numer kraju tylko dla wartości innej niż 0. Eksport Cabrillo korzysta z niej zamiast z pola `dxcc`. Odczyt QSO dla zawodów (`contest_qsos`) odfiltrowuje zero w jednym miejscu przy tworzeniu `ContestQso`, więc mnożniki, warunki i punktacja nie wymagają zmian i działają jak dla QSO bez kraju.

Alternatywa: warunki na zero w `When`, `SameCountry` i `MultKind::Dxcc`. To kilka miejsc zamiast jednego i łatwo któreś pominąć.

W Cabrillo QSO z zerem zachowuje się więc jak dotąd: gdy zawody potrzebują kraju, program próbuje ustalić go ze znaku, a bez wyniku zgłasza brak DXCC.

### D3. Dyplom DXCC

`ClosedAward::Dxcc` nie zwraca klucza dla 0. Dzięki temu QSO nie trafia do liczników, podsumowania ani listy pasm. WAS sprawdza konkretne numery krajów, a pozostałe dyplomy nie używają DXCC.

### D4. LoTW przyjmuje 0–999

`DXCC` w potwierdzeniu wynika z certyfikatu korespondenta, a TQSL ma na liście podmiotów osobną pozycję `-NONE-` z numerem 0. Zero z LoTW jest więc świadomą deklaracją pracy spoza podmiotu DXCC i zastępuje wartość w QSO tak jak każdy inny numer. `record_details` przyjmuje dla `DXCC` zakres od 0, a dla stref nadal od 1.

Kontynent po zmianie na 0 jest pusty bez dodatkowego kodu: lista krajów nie ma numeru 0, a `cont` jest zapisywany razem z nowym DXCC. Zmiana w obie strony daje istniejący wpis WARN, bo 0 jest niepustą wartością.

Alternatywa: pomijanie zera, żeby nie skasowało znanego kraju. Potwierdzone QSO ze stacją spoza podmiotu zostałoby wtedy przy błędnym kraju i zaliczało go w dyplomie DXCC.

### D5. Opis w Edycji QSO

`DxccEntity` dostaje wariant „poza podmiotem DXCC”, sprawdzany przed listą krajów, więc widoczny także bez niej. Tekst jest w `pl.ftl` i `en.ftl`. Podpowiedź pola mówi, że 0 oznacza stację poza podmiotem DXCC.

### D6. Dziennik

Zmiana nie dodaje wpisów. Import, zmiana danych z LoTW i eksport mają już swoje wpisy.

## Risks / Trade-offs

- [Inny program wpisał 0, bo nie rozpoznał znaku, np. RUMlog przy EA5HRT/P/QRP] → Przeliczenie takiego QSO nie poprawi. Użytkownik wpisuje numer kraju w Edycji QSO albo czyści pole i uruchamia przeliczenie.
- [Nie sprawdzono, czy raport LoTW podaje `DXCC` 0, czy pomija pole] → Rekord bez `DXCC` nie zmienia QSO, więc oba przypadki są obsłużone.
- [Nowy kod użyje pola `dxcc` jako kraju i policzy zero] → Komentarz przy polu wskazuje metodę z D2, a testy obejmują dyplom i zawody.
- [Istniejące logi mają zero w polach dodatkowych] → Bez przenoszenia, zgodnie z zasadami projektu przed pierwszą wersją. Log tworzy się od nowa przez import.
