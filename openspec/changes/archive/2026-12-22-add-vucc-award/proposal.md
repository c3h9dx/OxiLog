# Propozycja dodania VUCC do okna Dyplomy

## Why

OxiLog przechowuje lokator korespondenta, ale okno Dyplomy nie pokazuje postępu VUCC. Operator potrzebuje osobnych liczników lokatorów Maidenhead dla poszczególnych pasm i łączności satelitarnych. Program nie obsługuje też propagacji ani nazwy satelity: zachowuje je z importu jako pola dodatkowe, więc QSO satelitarne trafia do LoTW bez oznaczenia satelity.

## What Changes

- **VUCC w oknie Dyplomy:** po WAS na liście pojawi się VUCC. Widok pokaże unikalne czteroznakowe lokatory, WKD, CFD, progi i następne wyróżnienie osobno dla każdego pasma od 6M oraz Satellite. Lokatory wybranej kategorii będą widoczne na liście i na mapie.
- **Liczy się lokator z QSO:** tak jak w pozostałych dyplomach podmiot pochodzi z QSO, a potwierdzeniem jest LoTW albo karta QSL. Gdy na karcie jest inny lokator, operator poprawia lokator w QSO i zaznacza otrzymaną kartę. Program nie przechowuje osobno lokatorów z potwierdzeń.
- **Wynik wstępny:** wynik obejmuje wszystkie QSO w logu i jest oznaczony jako wstępny, bo OxiLog nie sprawdza jeszcze zakresu własnych QTH. Widok pokaże liczbę QSO z brakującymi danymi.
- **Nowe pola QSO:** `PROP_MODE`, `SAT_NAME`, `VUCC_GRIDS`, `MY_VUCC_GRIDS`, `BAND_RX` i `FREQ_RX` dostają kolumny, import i eksport ADIF.
- **Edycja QSO:** propagacja i nazwa satelity.
- **Dane z LoTW:** `PROP_MODE`, `SAT_NAME` i `VUCC_GRIDS` z potwierdzenia uzupełniają puste pola QSO. Lokator QSO niezgodny z LoTW daje wpis WARN w Dzienniku.
- **Wysyłka do LoTW i eQSL:** wysyłane rekordy zawierają propagację, a do LoTW także satelitę oraz pasmo i częstotliwość odbioru. QSO satelitarne bez nazwy satelity albo z nazwą nieznaną TQSL jest odrzucane z przyczyną i nie zatrzymuje pozostałych.
- **Tabela pasm** obejmie pasma ADIF od 33CM do SUBMM.

Poza zakresem tej zmiany, w `add-vucc-qth-scope`: edycja pozostałych nowych pól oraz wybór i poświadczenie zakresu własnych QTH. Poza zakresem obu zmian: kategoria Laser i wykluczanie łączności ze stacjami w powietrzu, składanie wniosków, pobieranie przyznanych kredytów ARRL i FFMA oraz wpisywanie propagacji i satelity w New QSO.

## Capabilities

### New Capabilities

### Modified Capabilities

- `awards`: widok VUCC z mapą lokatorów, zasady kwalifikacji QSO, podsumowania według kategorii, oznaczenie wyniku wstępnego i legenda.
- `qso-logging`: propagacja i nazwa satelity w QSO i w Edycji QSO.
- `adif-exchange`: nowe pola przyjmowane i eksportowane jako pola QSO.
- `qsl-confirmations`: uzupełnianie propagacji, satelity i lokatorów granicznych z LoTW, ostrzeżenie o niezgodnym lokatorze oraz pola, których zmiana nie wpływa na stan Club Log.
- `lotw`: propagacja, satelita i dane odbioru w podpisywanym rekordzie oraz odrzucanie niepełnych QSO satelitarnych.

## Impact

- **Baza:** sześć kolumn w `qso` (`0001_init.sql`) i w widoku `qso_effective` (`0008_adif_extra.sql`), bez nowej migracji i bez zmiany wersji schematu. Istniejące logi deweloperskie trzeba utworzyć od nowa, np. przez eksport i import ADIF.
- **`crates/core`:** `band.rs` (pasma), parser list lokatorów, `model.rs`, `store.rs`, `logbook.rs`, `adif/map.rs`, `qsl.rs` i odczyt danych do VUCC.
- **`crates/app`:** `awards.rs` i `awards_view.rs` (VUCC), `gridmap.rs` (mapa lokatorów), wspólny podkład w `map.rs`, Edycja QSO, `lotw.rs` (sprawdzenie satelity przed podpisem), wpisy Dziennika, teksty pl/en.
- **eQSL:** specyfikacja już wymaga `PROP_MODE`. Kod zacznie je wysyłać po dodaniu kolumny, bez zmiany specyfikacji.
- **Club Log:** wysyłany rekord bez zmian.
- **Dokumentacja:** README, `docs/awards.md`, `docs/schema.md`, `docs/lotw.md`, `docs/review-schematu-adif.md` i `docs/review-adif-3.1.8.csv`.
- **Zależności:** delta `lotw` rozszerza specyfikację z `add-lotw-sync`. Ta zmiana została zarchiwizowana wcześniej (decyzja użytkownika), więc sama tworzy specyfikację `lotw`, a archiwizacja `add-lotw-sync` dołoży do niej swoje wymagania. `add-vucc-qth-scope` opiera się na tej zmianie.
- Reguły liczenia opisuje [dokument dyplomów](../../../../docs/dyplomy_krotkofalarskie.md).
