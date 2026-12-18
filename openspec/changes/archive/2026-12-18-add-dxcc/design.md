# Design

## Context

- Usługa `online` (`add-space-weather`) pobiera zbiory danych w tle z kopią lokalną; ta zmiana dopisuje zbiór `cty`.
- QSO mają kolumny nazwane jak pola ADIF; migracje numerowane (`0003_contacted_refs.sql` z `add-dx-cluster` dodaje referencje korespondenta).
- Spoty i Band Map (`add-dx-cluster`, `add-band-map`) mają listę spotów w stanie aplikacji; oznaczenia nowości dochodzą jako dodatkowe pole liczone przy dodaniu spotu i po zapisie QSO.
- Okno Log obsługuje 100 000 QSO w pamięci (lekkie wiersze); zestawienia DXCC nie mogą wymagać ładowania pełnych rekordów.
- Specyfikacje: `specs/dxcc-data`, `specs/qsl-confirmations`, `specs/dxcc-window`, `specs/dx-cluster`, `specs/band-map`, `specs/map-view`.

## Goals / Non-Goals

**Goals:**
- Wyszukiwanie kraju ze znaku w rdzeniu, bez UI, szybkie (mikrosekundy na znak) i przetestowane na trudnych przypadkach.
- Jeden mechanizm „stanu zrobione/potwierdzone” dla okna DXCC, Clustera i Band Mapy.
- Import potwierdzeń bez nowych zależności (prosty parser ADIF w rdzeniu, przyda się później przy imporcie i eksporcie logów).

**Non-Goals:**
- Logowanie do LoTW i eQSL, wysyłanie QSO.
- Historia granic krajów (daty obowiązywania prefiksów); lista krajów usuniętych.
- Statystyki dyplomowe i raporty.

## Decisions

### D1. Źródło: `cty.csv` z Country Files

`https://www.country-files.com/cty/cty.csv` (format „CSV” AD1C): kolumny prefiks główny, nazwa kraju, numer DXCC (ADIF), kontynent, strefa CQ, strefa ITU, szerokość, długość, przesunięcie czasu, lista prefiksów i znaków wyjątkowych (`=` dla znaków dokładnych, `(n)` strefa CQ, `[n]` strefa ITU, `{XX}` kontynent, `<lat/lon>`, `~off~`) zakończona `;`.

- Wybór `cty.csv` zamiast `cty.dat`: zawiera numer DXCC ADIF, bez którego nie da się zapisywać pola `DXCC`.
- Odświeżanie co 7 dni (AD1C wydaje aktualizacje mniej więcej co kilka tygodni).
- Licencja (sprawdzona 2026-12-18, `country-files.com/copyright/`): MIT, wymaga dołączenia noty o prawach autorskich do kopii pliku. Kopia testowa `crates/core/testdata/cty.csv` ma notę w `cty.LICENSE.txt`; README wymienia źródło i licencję.
- Znaki współrzędnych w `cty.csv`: szerokość „+” na północ, długość „+” na zachód (odwrotnie niż w mapie programu), przesunięcie czasu też „+” na zachód; parser odwraca znak długości.
- Plik zawiera wpis `=VERSION` (przy Samoa, 5W) bez numeru wersji; parser go pomija.
- Wiersze zaczynające się od `*` to kraje tylko dla dyplomu WAE (np. `*IT9` Sycylia z numerem 248 Włoch); parser je pomija, więc ich prefiksy i znaki trafiają do kraju DXCC. Plik wzorcowy: 340 krajów DXCC, 6 wierszy WAE.

### D2. Wyszukiwanie kraju: mapa znaków dokładnych i drzewo prefiksów

- `HashMap<String, Entry>` dla znaków dokładnych (`=`), `HashMap<String, Entry>` dla prefiksów; wyszukiwanie najdłuższego prefiksu przez skracanie znaku od końca (znaki mają ≤ 10 liter, więc ≤ 10 zapytań).
- Ukośnik: znak dzielony na części; przyrostki `P`, `M`, `A`, `QRP`, `LH`, pojedyncza cyfra są pomijane; `MM` i `AM` → brak kraju; z dwóch pozostałych części kraj wyznacza krótsza, gdy jest prefiksem kraju (`DL/SP9ABC`, `SP9ABC/DL`), a w przeciwnym razie główna część znaku.
- Wynik: `DxccInfo { dxcc, name, prefix, cont, cqz, ituz, lat, lon }`.

### D3. Kolumny QSO i zapis

Migracja `0004_dxcc_qsl.sql`: `dxcc INTEGER`, `country TEXT`, `cont TEXT`, `cqz INTEGER`, `ituz INTEGER`, `lotw_qsl_rcvd TEXT`, `lotw_qslrdate TEXT`, `eqsl_qsl_rcvd TEXT`, `eqsl_qslrdate TEXT`, `qsl_rcvd TEXT`, `qslrdate TEXT` (wartości `Y`/`N` i daty `YYYYMMDD` jak w ADIF); indeksy `(dxcc, band)` i `(cqz)`.

- Kraj ustala aplikacja przy zapisie (rdzeń dostaje `DxccInfo` w `NewQso`), bo lista krajów żyje w aplikacji (pobieranie, kopia). Rdzeń nie zna sieci.
- Przeliczenie: aplikacja przekazuje rdzeniowi wczytaną listę krajów (`Request::RecalcDxcc(Arc<CtyList>)`); rdzeń czyta QSO bez `dxcc`, ustala kraj i zapisuje paczkami po 1000 w jednej transakcji na paczkę (`WHERE dxcc IS NULL`). QSO z ustawionym `dxcc` nie są dotykane, więc ręczne poprawki przetrwają bez osobnej flagi. Polecenie jest w menu Log („Przelicz DXCC”), wynik w oknie raportu.

### D4. Stan zrobione/potwierdzone

- Rdzeń: zapytanie `SELECT dxcc, band, mode, MAX(potwierdzone) ... GROUP BY dxcc, band, mode`, grupy emisji liczone w aplikacji (funkcja `mode_group` w rdzeniu). Wynik to zestaw kilku tysięcy krotek nawet dla dużego logu; aplikacja trzyma go w pamięci jako `HashMap<(dxcc, band, group), Status>` plus zbiory `dxcc`, `(dxcc, band)`, `(dxcc, group)`, `cqz` i referencji.
- Budowa przy otwarciu logu (pomiar dla 100 000 QSO w zadaniu), potem aktualizacja przyrostowa po zapisie, edycji i imporcie (zmiana dotyczy jednego QSO albo paczki).
- „Potwierdzone” = LoTW albo karta; eQSL tylko przy włączonym ustawieniu okna DXCC (lokalnie, `Settings.dxcc.count_eqsl`).
- Nowości dla okna DXCC: `new_entity`, `new_band`, `new_mode` (grupa emisji dla kraju na dowolnym paśmie), `new_zone`.
- Nowości dla spotów: stopień `Mark { New, Unconfirmed }` albo brak, osobno dla czterech kluczy:
  - kraj: `dxcc`;
  - pasmo: `(dxcc, band)`;
  - emisja: `(dxcc, band, group)`, czyli grupa emisji na paśmie spotu;
  - SOTA: referencja SOTA z QSO (`qso.sota_ref` z `add-dx-cluster`).
  - Stopnie: `New`, gdy klucza nie ma w zestawieniu; `Unconfirmed`, gdy jest, ale bez potwierdzenia; brak, gdy jest potwierdzony. Zestawienie SOTA powstaje tym samym zapytaniem, grupowane po `sota_ref`.
- Liczenie oznaczeń spotów: jedna funkcja `spot_marks(&Spot) -> SpotMarks`, wywoływana przy dodaniu spotu i dla całej listy po zmianie zestawienia (lista ma najwyżej 1000 spotów).

### D5. Parser ADIF i dopasowanie potwierdzeń

- Parser ADIF: wspólny moduł `hlog_core::adif` (odczyt) według D1 zmiany `add-adif-exchange` (decyzja użytkownika 2026-12-18): tolerancyjny odczyt nagłówka i rekordów, długości w bajtach z obsługą plików z długościami w znakach, Latin-1. Zapis `.adi` dochodzi w `add-adif-exchange`. Plik bez żadnego rekordu `<EOR>` → „plik nie jest plikiem ADIF”.
- Rodzaj importu wybiera użytkownik (LoTW albo eQSL). LoTW: `QSL_RCVD=Y`, data `QSLRDATE`; eQSL: rekordy ze skrzynki, data `QSLRDATE` albo dzisiejsza.
- Dopasowanie: kandydaci z tym samym znakiem (indeks `qso_call`), pasmem i grupą emisji, czas różny o ≤ 30 min. Przy kilku kandydatach najpierw te z dokładnie tą samą emisją, potem z tą samą grupą, w każdej grupie najbliższy w czasie. QSO dopasowane do wcześniejszego rekordu z tego samego pliku nie jest już kandydatem. Bez tego dwa rekordy z tej samej minuty (LoTW podaje czas z dokładnością do minuty), np. FT8 i FT4, trafiały w to samo QSO, a drugie zostawało niepotwierdzone (decyzja użytkownika 2026-12-18, po sprawdzeniu 4.4). Cały import w jednej transakcji.
- Menu Log: „Importuj potwierdzenia…” (wybór pliku `rfd`, wybór rodzaju), wynik w oknie raportu.

### D6. Okno DXCC i Mapa

- `WindowKind::Dxcc`: nagłówek z krajem i strefami, wyróżnienie nowości, tabela pasm (od 160M do 6M, plus pasma z QSO tego kraju spoza tej listy) × CW/fonia/cyfrowe, sekcja referencji, przełącznik eQSL.
- Mapa i New QSO: gdy brak poprawnego lokatora, wspólna funkcja pozycji z `rework-map-window` zwraca pozycję z `DxccInfo.lat/lon` oznaczoną jako przybliżona; napis na mapie i azymut w New QSO dostają znak „≈”.

### D7. Wyróżnienia w oknie Cluster i na Band Mapie

- **Kolory:** czerwony i pomarańczowy z palety motywu (`danger` i kolor ostrzeżenia), czytelne w jasnym i ciemnym motywie. Wyróżnienie to tło komórki albo całego wiersza z kolorem tekstu dobranym do tła.
- **Zaznaczenie spotu:** ma pierwszeństwo przed kolorem wiersza, ale komórki pasma, emisji i SOTA zachowują swój kolor.
- **Czerwony wiersz:** wyklucza osobne oznaczenie pasma i emisji, bo i tak są nowe. SOTA jest oznaczane zawsze, bo szczyt nie zależy od kraju.
- **Band Map:** kolor podpisu według najmocniejszego oznaczenia spotu (czerwony przed pomarańczowym), bez tła, żeby skala pozostała czytelna.
- Alternatywa z poprzedniej wersji planu: kolumna „Nowy” z opisem i jeden kolor według najważniejszego rodzaju. Odrzucona na prośbę użytkownika, bo wyróżnienie w miejscu, którego dotyczy, czyta się szybciej i pokazuje kilka nowości naraz.

## Risks / Trade-offs

- [Pierwsze uruchomienie bez sieci nie ma listy krajów] → Zgodnie z wyborem użytkownika lista nie jest wbudowana; okno DXCC i oznaczenia jasno informują o braku listy, a zapis QSO działa; po pobraniu przeliczenie DXCC uzupełnia brakujące QSO.
- [Znaki z ukośnikiem są niejednoznaczne (np. `KH6/W1ABC/P`)] → Reguły D2 z testami typowych przypadków; ręczna poprawka w Edycji QSO.
- [`cty.csv` zmienia format] → Parser odrzuca plik, w którym mniej niż 300 krajów da się odczytać; zostaje poprzednia kopia.
- [Import dużego raportu LoTW (dziesiątki tysięcy rekordów)] → Jedna transakcja i wyszukiwanie po indeksie znaku; pomiar w zadaniu.

## Open Questions

Brak.
