# Tasks

## 1. Dane VUCC i potwierdzenia LoTW

- [ ] 1.1 Rozszerzyć tabelę pasm o pasma ADIF od 33CM do SUBMM. Dodać wspólne parsowanie pojedynczych i granicznych lokatorów Maidenhead oraz odczyt danych VUCC (`VUCC_GRIDS`, `MY_VUCC_GRIDS`, `PROP_MODE`, `BAND_RX`, `FREQ_RX`, `APP_HLOG_AIRBORNE`, `APP_HLOG_LASER`) z pól dodatkowych ADIF. Weryfikacja: testy obejmują:
  - pasmo z częstotliwości 1296,2 MHz i 10368 MHz;
  - skracanie `JO90ab`;
  - poprawne listy 2 i 4 pól, pola zduplikowane, listę niesąsiadującą i zgodność z `GRIDSQUARE`;
  - zachowanie innych tagów przy imporcie i eksporcie.
- [ ] 1.2 Dodać migrację 9 z tabelą `qso_grid_confirmation` oraz zbiorczy odczyt QSO do VUCC z efektywnym własnym lokatorem i polami dodatkowymi. Weryfikacja: testy migracji logu w wersji 8, nadpisania lokatora profilu, usuwania wierszy potwierdzeń razem z QSO i braku kredytów po migracji.
- [ ] 1.3 Rozszerzyć dopasowanie i transakcyjny zapis raportu LoTW o lokatory, także dla wcześniej potwierdzonego QSO. Weryfikacja: testy obejmują:
  - poprawny drugi import i ponowny import tych samych danych;
  - pusty lub błędny lokator;
  - zachowanie daty i pierwotnego lokatora QSO;
  - dotychczasowe działanie eQSL.

## 2. Liczenie

- [ ] 2.1 Zaimplementować zbiór kategorii VUCC z progami, krokiem wyróżnienia i kwalifikacją pasma oraz propagacji. Weryfikacja: testy obejmują:
  - datę 1983-01-01;
  - wykluczenia `PROP_MODE=RPT` i `APP_HLOG_AIRBORNE`;
  - cross-band;
  - pasma 2 m i 70 cm bez kontaktów satelitarnych oraz Satellite;
  - SUBMM z `APP_HLOG_LASER` i bez niego.
- [ ] 2.2 Zbudować licznik unikalnych lokatorów WKD i CFD oraz licznik QSO wymagających sprawdzenia. Weryfikacja: testy obejmują:
  - lokator z kilku różnych emisji;
  - starsze QSO bez danych propagacji;
  - LoTW bez lokatora, kartę bez lokatora i eQSL;
  - QSO bez własnego lokatora;
  - konflikt lokatorów LoTW i karty zapisanych w tabeli.

## 3. Okno Dyplomy

- [ ] 3.1 Wpiąć VUCC w listę po WAS oraz pokazać szczegóły kategorii z WKD, CFD, progami, następnym wyróżnieniem, listą lokatorów, brakami danych i oznaczeniem wyniku wstępnego. Weryfikacja: test widoku pustego logu w wersji polskiej i angielskiej oraz pozycji z dwoma potwierdzonymi lokatorami z jednego QSO.
- [ ] 3.2 Podłączyć odczyt w tle i unieważnianie stanu. Weryfikacja: testy odświeżenia wpisu na liście i szczegółów po imporcie QSO lub LoTW, po zmianie lub usunięciu QSO i po zmianie profilu oraz odrzucenia wyniku, który wrócił po przełączeniu logu.
- [ ] 3.3 Uzupełnić instrukcję okna Dyplomy o VUCC, oznaczenie wyniku wstępnego, własne pola `APP_HLOG_*` i uzupełnianie lokatorów przez ponowny import LoTW. Weryfikacja: instrukcja sprawdzona na przykładowym logu z 6 m, 2 m i Satellite.
- [ ] 3.4 Zaktualizować `docs/awards.md` o VUCC:
  - podmiot (czteroznakowy lokator) i kategorie per pasmo oraz Satellite, z progami i krokiem wyróżnienia;
  - źródła lokatorów (log, LoTW) i to, które z nich dają CFD;
  - lokatory graniczne z `VUCC_GRIDS`;
  - data 1983-01-01, wykluczenia, cross-band i Laser;
  - oznaczenie wyniku wstępnego;
  - licznik QSO wymagających sprawdzenia.
  Poprawić sekcję „Czego HLog jeszcze nie liczy” tak, żeby nie wymieniała progów, które VUCC już pokazuje, a dopisać zakres QTH i lokatory z karty. Weryfikacja: każda reguła w dokumencie ma odpowiednik w testach 2.1–2.2 albo w widoku z 3.1.

## 4. Weryfikacja integracji

- [ ] 4.1 Uruchomić `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` oraz `openspec validate add-vucc-award --strict`. Na kopii logu sprawdzić, czy pierwsze otwarcie Dyplomów, zmiana kategorii i odświeżenie po imporcie nie blokują interfejsu oraz czy wskazania pozostałych dyplomów są zgodne z wynikiem sprzed zmiany.

## Workflow follow-up

- Przed scaleniem delty VUCC scalić bazowe wymagania `awards` w kolejności opisanej w propozycji.
- Zmiana `add-vucc-card-qth-scope` wymaga wcześniejszego wdrożenia tej zmiany.
