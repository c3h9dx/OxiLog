# Tasks

## 1. Pola QSO i ADIF

- [x] 1.1 Rozszerzyć tabelę pasm o pasma ADIF od 33CM do SUBMM (design D2). Weryfikacja: testy pasma dla 1296,2 MHz i 10368 MHz oraz kolejności pasm; zmienione testy `band.rs`, które zakładały brak 23CM i 33CM; testy SOTA i kolumn dyplomów przechodzą.
- [x] 1.2 Dodać wspólny parser lokatorów VUCC i list granicznych (design D4). Weryfikacja: testy skrócenia `JO90ab`, odrzucenia `JO`, poprawnych list 2 i 4 pól, powtórzonego pola, trzech pól i listy niesąsiadującej.
- [x] 1.3 Dodać sześć kolumn z design D3 do `qso` w `0001_init.sql` i do widoku w `0008_adif_extra.sql` oraz do modelu, odczytu i zapisu QSO. Weryfikacja: testy schematu i `migrate.rs` przechodzą, a test zapisu i odczytu obejmuje każdą kolumnę.
- [x] 1.4 Import i eksport sześciu pól ADIF z kolumn, z niepoprawnymi i sprzecznymi wartościami w `adif_extra`. Weryfikacja: testy scenariuszy z delty `adif-exchange`, import i eksport każdego pola bez wymieniania go w raporcie jako dodatkowego, nieznany `PROP_MODE` jako pole dodatkowe oraz `PROP_MODE` i `SAT_NAME` w LoggedADIF z WSJT-X.

## 2. Edycja QSO

- [x] 2.1 Dodać propagację i nazwę satelity do `QsoEdit` i Edycji QSO z tekstami pl/en (design D9). Weryfikacja: testy scenariuszy z delty `qso-logging`, usunięcia niepoprawnego `PROP_MODE` z `adif_extra` po zmianie propagacji (inne tagi bez zmian) i scenariusza „Zmiana propagacji po wysłaniu” dla Club Log.

## 3. LoTW i eQSL

- [x] 3.1 Uzupełniać puste `PROP_MODE`, `SAT_NAME` i `VUCC_GRIDS` z potwierdzeń LoTW (design D5). Weryfikacja: testy `plan` dla scenariuszy z delty `qsl-confirmations`, test zapisu w transakcji i test, że import eQSL nie zmienia tych pól.
- [x] 3.2 Dodać wpis WARN o lokatorze niezgodnym z LoTW przy pobraniu i imporcie pliku. Weryfikacja: testy treści wpisu, zgodnego lokatora 6-znakowego, rekordu bez lokatora i QSO na 20M (bez wpisu).
- [x] 3.3 Odrzucać niepełne QSO satelitarne przed podpisem i ponawiać podpis bez QSO satelitarnego odrzuconego przez tqsllib (design D10). Weryfikacja: testy na atrapie tqsllib dla scenariuszy z delty `lotw`, w tym wysłania pozostałych QSO, zakończenia bez podpisu, gdy nie zostało żadne QSO, i niezmienionej obsługi innych błędów; test atrapy `tqsl` dla ścieżki Windows; test pól rekordu LoTW.
- [x] 3.4 Sprawdzić pola w pozostałych serwisach. Weryfikacja: testy, że rekord eQSL ma `PROP_MODE`, a rekord Club Log nie ma żadnego z nowych pól.

## 4. Liczenie

- [x] 4.1 Dodać odczyt danych do VUCC z `qso_effective` (design D7). Weryfikacja: test na bazie z lokatorem z profilu, nadpisanym lokatorem i każdą z flag potwierdzenia.
- [x] 4.2 Zaimplementować kategorie, progi, kroki wyróżnień i kwalifikację (design D6, D8). Weryfikacja: testy obejmują:
  - datę 1983-01-01;
  - wykluczenie `PROP_MODE` RPT;
  - cross-band z `BAND_RX` i z samego `FREQ_RX`;
  - Satellite bez zaliczenia na 2 m i 70 cm;
  - SUBMM, które się nie liczy ani nie wchodzi do licznika QSO do uzupełnienia;
  - następne wyróżnienie przed progiem, na progu i po nim.
- [x] 4.3 Policzyć WKD, CFD i QSO do uzupełnienia. Weryfikacja: testy obejmują:
  - lokator z kilku emisji i listę graniczną;
  - potwierdzenie LoTW, kartą i samym eQSL;
  - poprawiony lokator i otrzymaną kartę (JO91 potwierdzony, JO90 nie);
  - brak lokatora i lokator dwuznakowy;
  - QSO bez własnego lokatora i z samym `MY_VUCC_GRIDS`;
  - QSO na 20M bez lokatora, które nie wchodzi do licznika;
  - ten sam wynik po dopisaniu QSO i po pełnym odczycie.

## 5. Okno Dyplomy

- [x] 5.1 Dodać VUCC po WAS na liście i szczegóły z design D8, z legendą samych kolorów i oznaczeniem wyniku wstępnego, z tekstami pl/en. Weryfikacja: test widoku pustego logu po polsku i angielsku oraz pozycji z dwoma potwierdzonymi lokatorami z jednego QSO; test kompletności tłumaczeń.
- [x] 5.2 Podłączyć odczyt i odświeżanie (design D7). Weryfikacja: testy odświeżenia po zapisie, edycji i usunięciu QSO, imporcie ADIF i LoTW i po zmianie lokatora w profilu, pominięcia odpowiedzi dla zamkniętego logu oraz wpisu ERROR i komunikatu po nieudanym odczycie.
- [x] 5.3 Dodać mapę lokatorów wybranej kategorii (design D11), ze wspólnym podkładem okna Mapa. Weryfikacja: testy dopasowania widoku, granic, największego powiększenia, podpisów pól dwuznakowych, przybliżenia pod kursorem, przeciągania, dwukliku, zmiany kategorii i nazwy pola pod kursorem; testy okna Mapa przechodzą; obejrzany obraz widoku w jasnym i ciemnym motywie.

## 6. Dokumentacja i sprawdzenie

- [x] 6.1 Zaktualizować `docs/awards.md`: kategorie, progi, wykluczenia, licznik QSO do uzupełnienia, wynik wstępny i zasada, że liczy się lokator z QSO, z opisem postępowania z kartą i różnicy wobec regulaminu. Poprawić sekcję „Czego OxiLog jeszcze nie liczy” i dopisać do niej zakres QTH, kategorię Laser i łączności ze stacjami w powietrzu. Weryfikacja: każda reguła ma odpowiednik w testach z grupy 4 albo w widoku z 5.1.
- [x] 6.2 Zaktualizować README (VUCC, propagacja i satelita), `docs/schema.md` (nowe kolumny), `docs/lotw.md` (pola uzupełniane z raportu, ostrzeżenie o lokatorze, QSO satelitarne), `docs/review-schematu-adif.md` i `docs/review-adif-3.1.8.csv` (nowe kolumny, liczby mapowań, zamknięta luka w wysyłce). Weryfikacja: liczba kolumn i mapowań zgadza się z `PRAGMA table_info` i `adif/map.rs`.
- [x] 6.3 Uruchomić `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate add-vucc-award --strict`. Weryfikacja: wszystkie trzy przechodzą.
- [x] 6.4 Ręcznie, na nowym logu z zaimportowanym plikiem ADIF i pobranymi potwierdzeniami LoTW: otworzyć VUCC, przybliżyć i przesunąć mapę, zmienić lokator QSO na 2 m i zaznaczyć kartę, oznaczyć QSO jako satelitarne. Weryfikacja: operator potwierdza, że wyniki i mapa VUCC się zmieniają, okno się nie zacina, a pozostałe dyplomy mają te same liczby co przed zmianą.

## Workflow follow-up

- Zarchiwizowana przed `add-lotw-sync` (decyzja użytkownika). Specyfikację `lotw` tworzy ta zmiana, z celem z delty `add-lotw-sync`, która przy archiwizacji dołoży swoje wymagania.
- `add-vucc-qth-scope` wdrożyć po tej zmianie.
