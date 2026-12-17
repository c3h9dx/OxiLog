# Propozycja: środowisko pracy (okna, Ustawienia, tłumaczenia, New QSO, Log)

## Why

Obecny interfejs to jedno okno z panelami na stałe: wpis, Profile QSO, tabela i podgląd. Nie da się go rozbudować o kolejne okna (Mapa, Cluster, Band Map, DXCC), które są już zaplanowane. Konfiguracja Profili QSO zajmuje miejsce w głównym widoku, a teksty interfejsu są wpisane po polsku w kodzie, co blokuje zmianę języka. Szkielet okien trzeba zbudować teraz, zanim powstaną kolejne okna, żeby każde z nich od razu działało w obu trybach i w wielu językach.

## What Changes

- **Dwa tryby okien** przełączane z menu w czasie pracy:
  - **jednookienkowy**: okna programu są podoknami pływającymi wewnątrz okna głównego (MDI), bez dokowania;
  - **wielookienkowy**: każde okno programu jest osobnym oknem systemowym, a oknem głównym jest New QSO (na Windows i Linuksie z paskiem menu, na wszystkich systemach z paskiem stanu).
- Położenie, rozmiar i widoczność okien są zapamiętywane lokalnie, osobno dla każdego trybu.
- Tryb jednookienkowy jest domyślny i w pełni dostępny dla czytnika ekranu; w trybie wielookienkowym czytnik widzi tylko okno główne (ograniczenie eframe, `design.md` D9).
- **Okno Ustawień** otwiera się tak jak pozostałe okna trybu (podokno albo osobne okno systemowe). Kategorie są na kartach u góry okna: Profile QSO, Stanowisko, Ogólne. Konfiguracja Profili QSO przenosi się z głównego widoku do Ustawień.
- **Nazwa stanowiska**: ustawienie tej kopii programu przechowywane lokalnie, nie w logu. W tej zmianie jest tylko zapisywana i pokazywana; z sieci korzysta zmiana o obecności stanowisk.
- **Tłumaczenia interfejsu**: wszystkie teksty pochodzą z plików tłumaczeń, a język wybiera się w Ustawieniach. W tej zmianie: polski i angielski.
- **Start z ostatnio używanym logiem**: program przy uruchomieniu otwiera log, z którym pracowano ostatnio.
- **Okno New QSO** w układzie Standard: wpis łączności z edycją danych stacji, z nowym polem lokatora korespondenta. Układ Contest (w stylu N1MM) powstanie w zmianie o zawodach.
- **Okno Log**: lista QSO z sortowaniem po kolumnach, wyszukiwaniem i filtrowaniem. Edycja zapisanego QSO, w tym nadpisań danych stacji, odbywa się w oknie Edycja QSO otwieranym z Logu.
- **Okno Last QSO**: lista QSO ze stacją, której znak jest wpisany w New QSO.
- **Lokator korespondenta** w QSO (pole `GRIDSQUARE` w ADIF): nowa kolumna w schemacie bazy, potrzebna także przyszłemu oknu Mapa.

## Capabilities

### New Capabilities

- `workspace-windows`: zestaw okien programu, dwa tryby okien i ich przełączanie, rola okna głównego w każdym trybie, otwieranie i zamykanie okien z menu, zapamiętywanie układu dla każdego trybu.
- `app-settings`: okno Ustawień z kartami kategorii, ustawienia tej kopii programu przechowywane lokalnie (tryb okien, język, nazwa stanowiska, multi-op, ostatni log), zarządzanie Profilami QSO w Ustawieniach.
- `ui-localization`: teksty interfejsu z plików tłumaczeń, wybór języka, zachowanie przy brakującym tłumaczeniu.
- `qso-entry`: okno New QSO w układzie Standard: pola, zapis klawiaturą, dane stacji z aktywnego Profilu QSO z możliwością nadpisania.
- `log-view`: okna Log i Last QSO: sortowanie, wyszukiwanie, filtrowanie, otwieranie Edycji QSO.

### Modified Capabilities

Możliwości z zmiany `add-log-core` (po jej archiwizacji staną się głównymi specyfikacjami):

- `qso-logging`: dodany lokator korespondenta w QSO.
- `log-storage`: dodane otwieranie ostatnio używanego logu przy starcie programu.

## Impact

- **Zależność**: zmianę `add-log-core` trzeba zarchiwizować przed tą zmianą, bo ta zmiana dodaje wymagania do jej możliwości.
- **Kod aplikacji** (`crates/app`): przebudowa widoków na okna niezależne od sposobu wyświetlania, nowy moduł okien, nowy moduł tłumaczeń, nowe okno Ustawień. Obecne panele (wpis, Profile QSO, tabela, podgląd) zostają zastąpione.
- **Rdzeń** (`crates/core`): migracja schematu do wersji 2 (kolumna lokatora korespondenta), zapytania listy QSO z sortowaniem i filtrami, błędy rozpoznawalne po rodzaju, a nie tylko po polskim tekście.
- **Kontrakt bazy** (`docs/schema.md`): nowa kolumna i migracja 2.
- **Nowe zależności**: biblioteka tłumaczeń (wybór w `design.md`).
- **Platformy**: weryfikacja na macOS; Windows i Linux w zmianie `add-platforms`.
