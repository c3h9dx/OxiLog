# Projekt techniczny VUCC

## Context

- Okno Dyplomy liczy z `WorkedRow` (`worked_summary`). To zestawienie grupuje QSO i nie ma lokatora, propagacji, daty pojedynczego QSO ani własnego lokatora. Zapisane QSO dopisuje przyrostowo `AwardsState::add_qso`.
- Import potwierdzeń LoTW uzupełnia puste `grid`, `state`, `cnty` i `iota` w QSO (`qsl::plan` → `DetailsUpdate`, zapis w `set_confirmations`). `PROP_MODE`, `SAT_NAME` i `VUCC_GRIDS` z raportu pomija.
- Wysyłka do LoTW i eQSL bierze pola z `adif::from_qso` i filtruje je listą `FIELDS`. Lista LoTW zawiera już `PROP_MODE`, `SAT_NAME`, `BAND_RX` i `FREQ_RX`, a lista eQSL `PROP_MODE`. Kolumn dla tych pól nie ma, więc dziś nie są wysyłane.
- Tabela pasm w `band.rs` kończy się na 70CM.

## Goals / Non-Goals

**Goals**

- VUCC liczy według tej samej zasady co inne dyplomy: podmiot z QSO, potwierdzenie z LoTW albo karty.
- Kwalifikacja VUCC nie zmienia agregacji pozostałych dyplomów.
- QSO satelitarne można oznaczyć, wysłać do LoTW i policzyć w Satellite.

**Non-Goals**

- Edycja `VUCC_GRIDS`, `BAND_RX` i `FREQ_RX` oraz zakres QTH: `add-vucc-qth-scope`.
- Kategoria Laser i wykluczanie łączności ze stacjami w powietrzu. ADIF nie ma na nie jednoznacznych pól, a przypadki są zbyt rzadkie na własne kolumny (decyzja użytkownika).
- Przechowywanie lokatorów z potwierdzeń osobno od QSO.
- Geokodowanie, synchronizacja przyznanych kredytów i przesyłanie danych do ARRL.
- Lista satelitów do wyboru. Nazwa satelity jest tekstem, a jej poprawność sprawdza TQSL.

## Decisions

### D1. Liczy się lokator z QSO

Decyzja użytkownika. Lokatory QSO to `vucc_grids`, a gdy ich brak, `grid`. Są potwierdzone, gdy QSO ma LoTW albo kartę. Dotyczy to także potwierdzenia z innym lokatorem albo bez lokatora.

- **Karta:** operator poprawia lokator w QSO i zaznacza otrzymaną kartę. Oba pola już są w Edycji QSO i w ADIF, więc przetrwają odtworzenie logu z pliku.
- **LoTW:** potwierdzenie wpisuje lokator do QSO tylko w puste pole. Niezgodność z niepustym lokatorem zgłasza wpis WARN (D5), a operator decyduje, czy go poprawić.

Odrzucone: tabela `qso_grid_confirmation` z lokatorami z LoTW i kart oraz znacznikiem ponownej weryfikacji. Dawała wynik bliższy regulaminowi, ale wymagała podwójnego wpisywania lokatora z karty, nie przechodziła przez ADIF i traktowała potwierdzenia inaczej niż pozostałe dyplomy.

### D2. Pasma mikrofalowe

Tabela pasm dostaje 33CM, 23CM, 13CM, 9CM, 6CM, 3CM, 1.25CM, 6MM, 4MM, 2.5MM, 2MM, 1MM i SUBMM z granicami ze specyfikacji ADIF. Skutki poza VUCC:

- pasmo z częstotliwości działa w całym programie także na mikrofalach;
- dodatkowe kolumny mikrofalowe w innych dyplomach układają się według długości fali, a nie po nazwie;
- eksport SOTA bez częstotliwości podaje dolną granicę pasma także dla nowych pasm; 23CM zostaje z listy SOTA;
- testy w `band.rs`, które zakładają brak 23CM i 33CM w tabeli, trzeba zmienić.

### D3. Kolumny QSO

| Kolumna | ADIF | Typ | Poprawna wartość |
|---|---|---|---|
| `prop_mode` | `PROP_MODE` | TEXT | kod z wyliczenia ADIF, wielkimi literami |
| `sat_name` | `SAT_NAME` | TEXT | niepusty tekst bez spacji na brzegach |
| `vucc_grids` | `VUCC_GRIDS` | TEXT | lista z D4 |
| `my_vucc_grids` | `MY_VUCC_GRIDS` | TEXT | lista z D4 |
| `band_rx` | `BAND_RX` | TEXT | pasmo z tabeli pasm, wielkimi literami |
| `freq_rx` | `FREQ_RX` | INTEGER | Hz, jak `freq_hz` |

Kolumny trafiają do `qso` w `0001_init.sql` i do ostatniej definicji widoku `qso_effective` w `0008_adif_extra.sql`. Wersja schematu zostaje 8. `my_vucc_grids` jest polem QSO bez odpowiednika w Profilu QSO.

Import zapisuje poprawne wartości w kolumnach, a niepoprawne w `adif_extra`. Tą samą drogą (`to_qso`) idzie zapis z WSJT-X. Do `adif_extra` trafiają też:

- `FREQ_RX` leżące w innym paśmie niż podane `BAND_RX` (tak jak `FREQ` sprzeczne z `BAND`);
- `VUCC_GRIDS`, które nie zawiera czteroznakowego lokatora z `GRIDSQUARE`, gdy oba są w rekordzie.

### D4. Lokatory

- Lokator do VUCC to poprawny Maidenhead skrócony do czterech znaków. Dwuznakowy (`JO`), który `is_maidenhead` przyjmuje, oznacza brak lokatora.
- Lista graniczna ma dwa pola ze wspólną krawędzią albo cztery ze wspólnym narożnikiem. Element ma cztery albo sześć znaków, jak dopuszcza ADIF 3.1.8, a pola muszą być różne. Zapis: wielkimi literami, po przecinku, bez spacji, z długością z rekordu. Liczą się pierwsze cztery znaki.
- Gdy QSO ma `vucc_grids`, zaliczają się wszystkie lokatory z listy.
- Geometria listy wykrywa błędne dane. Nie dowodzi, że stacja stała na granicy pól.

### D5. Dane z LoTW

`ContactDetails`, `MatchRow` i `DetailsUpdate` dostają `prop_mode`, `sat_name` i `vucc_grids`. Zapis pozostaje w transakcji `set_confirmations`, a zmiany wchodzą do `details_changed`. Uzupełniane są tylko puste pola, z dodatkowymi warunkami:

- `SAT_NAME` tylko wtedy, gdy propagacja QSO po imporcie to SAT;
- `VUCC_GRIDS` tylko wtedy, gdy zawiera lokator QSO albo QSO go nie ma;
- `GRIDSQUARE` tylko wtedy, gdy należy do `vucc_grids` QSO albo QSO ich nie ma.

Po uzupełnieniu `plan` porównuje czteroznakowe lokatory QSO z lokatorami rekordu. Gdy QSO ma lokator, którego nie ma w rekordzie, raport importu dostaje pozycję, z której program robi wpis WARN, jak dla `Overwrite`. Porównanie dotyczy tylko QSO w kategorii VUCC (D6), żeby lokatory z callbooków na KF nie zalały Dziennika. Rekord bez lokatora nie daje wpisu.

Ponowny import tego samego rekordu powtórzy wpis, bo niezgodność nadal istnieje.

### D6. Kwalifikacja

Kolejność sprawdzania QSO:

1. Data przed 1983-01-01 albo `PROP_MODE` RPT: pominięte.
2. `PROP_MODE` SAT: kategoria Satellite, bez względu na pasma i na to, czy jest nazwa satelity.
3. Pasmo odbioru (`band_rx`, a bez niego pasmo z `freq_rx`) inne niż pasmo QSO: cross-band, pominięte. Brak danych odbioru oznacza to samo pasmo.
4. Kategoria według pasma: 6M, 2M, 1.25M, 70CM, 33CM, 23CM, 13CM, 9CM, 6CM, 3CM, 1.25CM, 6MM, 4MM, 2.5MM, 2MM i 1MM. Pozostałe pasma, także SUBMM: pominięte.

QSO bez propagacji jest zwykłym QSO na swoim paśmie.

Licznik „do uzupełnienia” liczy raz każde QSO, które przeszło kroki 1–3 i ma pasmo VUCC albo SAT, a nie ma lokatora korespondenta albo własnego lokatora (`my_grid` ani `my_vucc_grids`). Brak własnego lokatora nie odbiera zaliczenia. QSO z KF nigdy się w nim nie liczą.

### D7. Odczyt i odświeżanie

Osobny, lekki odczyt z `qso_effective` zwraca wiersz na QSO: identyfikator, czas, pasmo, częstotliwość, pola z D3 bez `sat_name`, lokator, efektywny własny lokator, profil i flagę potwierdzenia (LoTW albo karta). Profil i własny lokator w pełnej dokładności przydadzą się w `add-vucc-qth-scope`.

Rozszerzenie `WorkedRow` o te pola rozbiłoby grupowanie używane przez pozostałe dyplomy.

Program wysyła to żądanie wszędzie tam, gdzie dziś `Request::WorkedSummary`, i dodatkowo po zmianie Profilu QSO, przywróceniu danych profilu i zmianie nadpisania własnego lokatora. Zapisane QSO dopisuje się przyrostowo w `add_qso`. Zbiory powstają przy odbiorze danych, a nie w pętli rysowania. Odpowiedź dla zamkniętego logu jest pomijana. Nieudany odczyt daje wpis ERROR, a VUCC pokazuje wtedy komunikat zamiast liczb.

### D8. Widok

`Award` dostaje wariant VUCC po WAS. Szczegóły to tabela kategorii (WKD, CFD, próg, następne wyróżnienie) i lista lokatorów wybranej kategorii z kolorem stanu. VUCC nie dzieli się na emisje, więc nie ma liter C, D i P, a legenda objaśnia tylko kolory. Nagłówek „Potwierdzenia:” pokazuje LoTW i kartę.

Następne wyróżnienie to najniższy poziom większy niż CFD: próg, a po nim kolejne kroki. Liczba na liście dyplomów to różne lokatory WKD ze wszystkich kategorii.

### D9. Edycja propagacji i satelity

Edycja QSO dostaje listę wyboru propagacji (puste i kody ADIF z opisem pl/en) oraz pole nazwy satelity. Oba są niezależne i żadne nie blokuje zapisu. Zapis zmienionej propagacji usuwa niepoprawne `PROP_MODE` z `adif_extra`, tak jak dziś dzieje się ze stanami wysłania (`drop_fields`).

`contact_changed` nie obejmuje pól z D3, bo Club Log ich nie dostaje. Zmiana `grid` nadal ustawia „zmienione po wysłaniu”.

### D10. Wysyłka QSO satelitarnych do LoTW

TQSL zgłasza błąd dla `PROP_MODE=SAT` bez `SAT_NAME`, dla `SAT_NAME` bez `SAT` i dla nieznanej nazwy satelity (teksty w `libtqsllib` 2.8.8). Na macOS i Linuksie `tqsl::sign` przerywa wtedy podpis całej lokalizacji. Dlatego:

- dwa pierwsze przypadki OxiLog odrzuca przed podpisem, na każdym systemie, z przetłumaczoną przyczyną (`QsoResult::Rejected`);
- gdy biblioteka wskaże błąd QSO (`SignError::Tqsl` z indeksem), a to QSO ma propagację SAT, program odrzuca je z treścią błędu TQSL i ponawia podpis pozostałych. Podpis jest wtedy już wycofany, więc baza duplikatów nie wymaga dodatkowej obsługi. Inne błędy działają jak dotąd;
- na Windows TQSL opisuje wynik każdego QSO osobno, więc nieznany satelita nie zatrzymuje reszty.

### D11. Mapa lokatorów

Nad listą lokatorów wybranej kategorii jest mapa z zaznaczonymi polami 2° × 1°. Kontury i kolory lądu są te same co w oknie Mapa (`draw_world` w `map.rs`), więc działa bez internetu.

- Mapa całego świata pokazałaby pole jako kilka pikseli. Dlatego widok domyślnie obejmuje zrobione lokatory kategorii, a operator może go przybliżyć i przesunąć. Dwuklik wraca do widoku domyślnego.
- Największe powiększenie pokazuje siatkę 3 × 3 pól dwuznakowych (np. JO), czyli 60° × 30° (decyzja użytkownika). Dotyczy też widoku domyślnego, więc nazwy w polach mieszczą się tylko w szerokim oknie.
- Widok jest stanem płótna, a nie ustawieniem. Zmiana kategorii wraca do widoku domyślnego.
- Zaznaczenie ma co najmniej 5 pikseli boku. Siatka pól i napisy w polach pojawiają się dopiero, gdy się mieszczą, a nazwę pola pod kursorem pokazuje napis w rogu. Pola dwuznakowe (JO, KO) są podpisane w lewym górnym rogu widocznej części, o ile podpis się mieści i nie zasłania nazwy zrobionego lokatora.
- Widok nie zawija się na południku 180°. Lokatory po obu jego stronach dają widok całego świata.
- Kontury 1:110 mln są po przybliżeniu uproszczone, więc brzeg lądu może się rozmijać z siatką. Zaliczenia to nie dotyczy.

Odrzucone: warstwa lokatorów w oknie Mapa, bo to okno pokazuje bieżącą łączność i nie zna wybranej kategorii.

## Risks / Trade-offs

- [Lokator z callbooka albo wpisany z błędem liczy się jako potwierdzony, gdy QSO ma LoTW albo kartę] → Świadomy wybór (D1). WARN pokazuje niezgodność z LoTW, a `docs/awards.md` opisuje zasadę i różnicę wobec regulaminu.
- [Potwierdzenia pobrane przed tą zmianą nie dają ostrzeżeń ani nowych pól] → Pobieranie jest przyrostowe. Nowy log bez daty pobrania dostaje pełny raport, a dla istniejącego działa import pliku z LoTW.
- [QSO satelitarne bez nazwy satelity przestaje być wysyłane] → Dziś trafia do LoTW jako zwykłe, czyli błędnie. Raport podaje przyczynę, a nazwę uzupełnia się w Edycji QSO.
- [QSO ze stacją w powietrzu liczy się w VUCC, choć regulamin je wyklucza] → Rzadki przypadek, opisany w `docs/awards.md`.
- [Wynik obejmuje QSO z różnych QTH] → Oznaczenie „wstępny” do czasu `add-vucc-qth-scope`.

## Migration Plan

Nie dotyczy: przed wydaniem pierwszej wersji nie ma migracji. Logi deweloperskie tworzy się od nowa, np. przez eksport i import ADIF. Nowe pola zachowane dotąd w `adif_extra` trafią przy imporcie do kolumn.
