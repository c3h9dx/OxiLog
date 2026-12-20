# Tasks

## 1. Dane VUCC i potwierdzenia LoTW

- [ ] 1.1 Rozszerzyć tabelę pasm o pasma ADIF od 33CM do SUBMM. Dodać wspólne parsowanie pojedynczych i granicznych lokatorów Maidenhead. Dopisać kolumny VUCC (`vucc_grids`, `my_vucc_grids`, `prop_mode`, `band_rx`, `freq_rx`, `app_oxilog_airborne`, `app_oxilog_laser`) do tabeli `qso` w `0001_init.sql` i do widoku `qso_effective` w `0008_adif_extra.sql`, bez nowej migracji. Import ADIF zapisuje poprawne wartości w kolumnach, a niepoprawne w `adif_extra`; eksport pisze pola z kolumn (design: Kolumny VUCC w `qso`). Weryfikacja: testy obejmują:
  - pasmo z częstotliwości 1296,2 MHz i 10368 MHz;
  - skracanie `JO90ab`;
  - poprawne listy 2 i 4 pól, pola zduplikowane, listę niesąsiadującą i zgodność z `GRIDSQUARE`;
  - import i eksport każdego z siedmiu pól bez wymieniania ich w raporcie jako dodatkowych;
  - niepoprawny `VUCC_GRIDS` i nieznany `PROP_MODE` zachowane jako pola dodatkowe;
  - zachowanie innych tagów przy imporcie i eksporcie.
- [ ] 1.2 Dopisać tabelę `qso_grid_confirmation` do `0001_init.sql`, bez nowej migracji i bez zmiany wersji schematu, oraz dodać zbiorczy odczyt QSO do VUCC z efektywnym własnym lokatorem i kolumnami VUCC. Weryfikacja: istniejące testy `migrate.rs` przechodzą, a nowe testy obejmują tabelę w nowym logu, nadpisanie lokatora profilu, usuwanie wierszy potwierdzeń razem z QSO i brak kredytów w nowym logu.
- [ ] 1.3 Rozszerzyć dopasowanie i transakcyjny zapis raportu LoTW o lokatory, także dla wcześniej potwierdzonego QSO. Weryfikacja: testy obejmują:
  - poprawny drugi import i ponowny import tych samych danych;
  - pusty lub błędny lokator;
  - zachowanie daty i pierwotnego lokatora QSO;
  - dotychczasowe działanie eQSL.

## 2. Liczenie

- [ ] 2.1 Zaimplementować zbiór kategorii VUCC z progami, krokiem wyróżnienia i kwalifikacją pasma oraz propagacji. Weryfikacja: testy obejmują:
  - datę 1983-01-01;
  - wykluczenia `PROP_MODE=RPT` i `APP_OXILOG_AIRBORNE`;
  - cross-band;
  - pasma 2 m i 70 cm bez kontaktów satelitarnych oraz Satellite;
  - SUBMM z `APP_OXILOG_LASER` i bez niego.
- [ ] 2.2 Zbudować licznik unikalnych lokatorów WKD i CFD oraz licznik QSO wymagających sprawdzenia. Weryfikacja: testy obejmują:
  - lokator z kilku różnych emisji;
  - starsze QSO bez danych propagacji;
  - LoTW bez lokatora, kartę bez lokatora i eQSL;
  - QSO bez własnego lokatora;
  - konflikt lokatorów LoTW i karty zapisanych w tabeli.

## 3. Okno Dyplomy

- [ ] 3.1 Wpiąć VUCC w listę po WAS oraz pokazać szczegóły kategorii z WKD, CFD, progami, następnym wyróżnieniem, listą lokatorów, brakami danych i oznaczeniem wyniku wstępnego. Weryfikacja: test widoku pustego logu w wersji polskiej i angielskiej oraz pozycji z dwoma potwierdzonymi lokatorami z jednego QSO.
- [ ] 3.2 Podłączyć odczyt w tle i unieważnianie stanu. Weryfikacja: testy odświeżenia wpisu na liście i szczegółów po imporcie QSO lub LoTW, po zmianie lub usunięciu QSO i po zmianie profilu oraz odrzucenia wyniku, który wrócił po przełączeniu logu.
- [ ] 3.3 Uzupełnić instrukcję okna Dyplomy o VUCC, oznaczenie wyniku wstępnego, własne pola `APP_OXILOG_*` i uzupełnianie lokatorów przez ponowny import LoTW. Weryfikacja: instrukcja sprawdzona na przykładowym logu z 6 m, 2 m i Satellite.
- [ ] 3.4 Zaktualizować `docs/awards.md` o VUCC:
  - podmiot (czteroznakowy lokator) i kategorie per pasmo oraz Satellite, z progami i krokiem wyróżnienia;
  - źródła lokatorów (log, LoTW) i to, które z nich dają CFD;
  - lokatory graniczne z `VUCC_GRIDS`;
  - data 1983-01-01, wykluczenia, cross-band i Laser;
  - oznaczenie wyniku wstępnego;
  - licznik QSO wymagających sprawdzenia.
  Poprawić sekcję „Czego OxiLog jeszcze nie liczy” tak, żeby nie wymieniała progów, które VUCC już pokazuje, a dopisać zakres QTH i lokatory z karty. Weryfikacja: każda reguła w dokumencie ma odpowiednik w testach 2.1–2.2 albo w widoku z 3.1.

## 4. Weryfikacja integracji

- [ ] 4.1 Uruchomić `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` oraz `openspec validate add-vucc-award --strict`. Na nowym logu z zaimportowanym plikiem ADIF i raportem LoTW sprawdzić, czy pierwsze otwarcie Dyplomów, zmiana kategorii i odświeżenie po imporcie nie blokują interfejsu oraz czy wskazania pozostałych dyplomów są zgodne z wynikiem sprzed zmiany.

## Workflow follow-up

- Przed scaleniem delty VUCC scalić bazowe wymagania `awards` w kolejności opisanej w propozycji.
- Zmiana `add-vucc-card-qth-scope` wymaga wcześniejszego wdrożenia tej zmiany.
