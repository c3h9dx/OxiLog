# Design

## Context

- **QSO** (`crates/core`): kolumny nazwane jak pola ADIF:
  - `call`, `qso_time` (tekst `YYYY-MM-DDTHH:MM:SSZ`), `freq_hz`, `band` (np. `20M`), `mode` (np. `SSB`, `FT8`), `rst_sent`, `rst_rcvd`, `grid`;
  - referencje `sota_ref`, `pota_ref`, `wwff_ref`, `iota`;
  - `operator`;
  - około 20 pól stacji z `STATION_FIELDS`, z polem `adif` przy każdym (`STATION_CALLSIGN`, `MY_GRIDSQUARE`, `TX_PWR`…). Wartości efektywne daje widok `qso_effective`.
- **Zapis QSO:** `Logbook::save_qso` zapisuje jedno QSO z czasem „teraz”, aktywnym Profilem i operatorem sesji. Pod spodem jest `insert_qso(&QsoRecord)` z podanym czasem, operatorem i nadpisaniami. Walidacja pól jest w `validate_qso`.
- **Okno Log:** trzyma listę lekkich wierszy (`QsoRow`) i widok po filtrach (`log.view`, indeksy); zaznaczenie obejmuje jeden wiersz.
- **Menu Log:** `Command::LOG_MENU` (4 pozycje), wspólne dla menu macOS (`menu_macos.rs`) i paska w oknie (`menubar.rs`). Wybór pliku przez `rfd`.
- **`add-dxcc`:** planuje własny parser ADIF do importu potwierdzeń (zadanie 2.4); ta zmiana dostarcza wspólny.

## Goals / Non-Goals

**Goals:**
- Parser i zapis `.adi` w rdzeniu, bez nowych zależności, z testami na plikach z kilku programów.
- Import 100 000 rekordów i eksport 100 000 QSO bez blokowania interfejsu, w kilka sekund.
- Zaimportowane dane wracają w eksporcie (wymaganie „Wymiana bez utraty danych”).

**Non-Goals:**
- ADX, pola `_INTL`, pola aplikacji `APP_*` z interpretacją (są zachowywane jak każde pole dodatkowe).
- Walidacja wszystkich wyliczeń ADIF (np. listy `CONTEST_ID`).

## Decisions

### D1. Parser `.adi`

Moduł `hlog_core::adif`:
- `parse(&[u8]) -> Adif { header: Vec<Field>, records: Vec<Vec<Field>> }`, gdzie `Field { name (wielkie litery), value: String }`.
- Nagłówek kończy `<EOH>`; plik bez nagłówka (zaczynający się od `<`) jest dozwolony.
- Rekordy kończy `<EOR>`. Tekst poza znacznikami jest pomijany. Typ pola (`<NAME:5:S>`) jest czytany i pomijany.

Długość pola:
- Długość jest liczona w bajtach, tak jak w specyfikacji ADIF.
- Plik w UTF-8 z długościami w znakach (spotykany w praktyce) jest rozpoznawany po tym, że odczyt w bajtach przecina znak wielobajtowy albo nie kończy się przed `<`. Wtedy to pole jest czytane według długości w znakach.
- Tekst jest dekodowany jako UTF-8, a przy błędzie jako Latin-1, bo starsze programy piszą ISO-8859-1.

`write(header, records) -> String`:
- długości w bajtach UTF-8;
- jeden rekord w linii z `<EOR>`;
- nagłówek z `ADIF_VER` 3.1.5, `PROGRAMID` HLog, `PROGRAMVERSION` i `CREATED_TIMESTAMP`.

Alternatywa: biblioteka z crates.io. Odrzucona, bo format jest prosty, a potrzebna jest tolerancja dla nietypowych plików i zachowanie nieznanych pól, które trzeba i tak opisać testami.

### D2. Odwzorowanie pól (rekord ↔ QSO)

`adif::to_qso(&[Field]) -> Result<ImportedQso, Reject>` i `adif::from_qso(&Qso) -> Vec<Field>`; tabela odwzorowania w jednym miejscu.

| ADIF | QSO |
|---|---|
| `CALL` | `call`, wielkimi literami |
| `QSO_DATE` + `TIME_ON` (`HHMM` albo `HHMMSS`) | `qso_time` |
| `FREQ` (MHz) | `freq_hz` |
| `BAND` (`20m`) | `band` (`20M`); gdy brak pasma, z `band_for_freq`. Gdy pasmo i częstotliwość się nie zgadzają, wygrywa pasmo z pliku, a częstotliwość trafia do pól dodatkowych. |
| `MODE`, `SUBMODE` | `mode`: `SUBMODE`, gdy jest (FT4, JS8, PSK31…), w przeciwnym razie `MODE`; `USB`/`LSB` → `SSB` |
| `RST_SENT`, `RST_RCVD`, `GRIDSQUARE`, `SOTA_REF`, `POTA_REF`, `WWFF_REF`, `IOTA`, `OPERATOR` | kolumny o tych nazwach |
| pola stacji z `STATION_FIELDS` | nadpisania w QSO |
| `STX`, `SRX` (liczby dodatnie), `STX_STRING`, `SRX_STRING`, `STATE` | kolumny wymiany o tych nazwach |
| `DXCC` (1–999), `COUNTRY`, `CONT`, `CQZ` (1–40), `ITUZ` (1–90) | kolumny kraju korespondenta |
| `LOTW_QSL_RCVD`, `EQSL_QSL_RCVD`, `QSL_RCVD` = `Y` z datami `LOTW_QSLRDATE`, `EQSL_QSLRDATE`, `QSLRDATE` | kolumny potwierdzeń; inna wartość (np. `N`) i data bez `Y` to pola dodatkowe |
| `MY_LAT`, `MY_LON` (lokalizacja ADIF `N050 03.900` albo stopnie dziesiętne) | nadpisania `my_lat`, `my_lon` w stopniach; eksport w formacie lokalizacji ADIF |
| pozostałe | pola dodatkowe |

Zasady:
- Wartość znanego pola, która nie przechodzi walidacji (np. lokator `JO9`, referencja w złym formacie), nie trafia do kolumny, tylko do pól dodatkowych pod swoją nazwą. Raport liczy ją razem z pozostałymi polami dodatkowymi.
- Eksport emisji: tabela emisji, które ADIF zapisuje jako `SUBMODE`:
  - `FT4`, `JS8`, `Q65` → `MODE` MFSK;
  - `PSK31`, `PSK63` → `MODE` PSK;
  - `SSB` → `MODE` SSB i `SUBMODE` USB albo LSB według częstotliwości (`hamlib_mode_for_log` wie, które pasmo).
- Eksport czasu: `TIME_ON` zawsze `HHMMSS`, także przy zerowych sekundach (decyzja użytkownika 2026-12-19).
- Eksport częstotliwości: `FREQ` w MHz z kropką, bez zbędnych zer (co najmniej jedna cyfra po kropce, np. `14.0`).
- Pola, które QSO ma w kolumnach, są odwzorowywane na kolumny, żeby eksport nie zapisywał ich dwa razy (z kolumny i z pól dodatkowych). Pola o pustej wartości są przy imporcie pomijane.

### D3. Pola dodatkowe w bazie

Migracja `0004_adif_extra.sql` (albo kolejny wolny numer): `ALTER TABLE qso ADD COLUMN adif_extra TEXT` (NULL = brak) i odtworzenie widoku `qso_effective` z tą kolumną.
- **Zapis:** fragment ADIF (`<NAME:4>Hans <QTH:6>Berlin`) tym samym zapisem co plik, bez typów. Kolejność pól jest zachowana, a czytelność pozwala obejrzeć kolumnę narzędziem SQL.
- **Edycja QSO:** nie dotyka kolumny.
- **Eksport:** dopisuje pola dodatkowe po polach z kolumn i pomija pole dodatkowe o nazwie pola, które eksport już zapisał z kolumny. Lokator poprawiony później w Edycji QSO zastępuje więc niepoprawny z pliku.

Alternatywa: osobna tabela `qso_adif_field (qso_id, name, value)`. Odrzucona, bo pola dodatkowe są czytane tylko przy eksporcie i zawsze całe, więc tabela dawałaby tylko więcej zapytań i trudniejszą migrację.

### D4. Zapis paczki i duplikaty

`Logbook::import_qsos(records: Vec<QsoRecord>) -> Result<u64>`:
- jedna transakcja, wstawianie przygotowanym zapytaniem;
- walidacja przez tę samą funkcję co `save_qso` (`validate_qso`);
- bez wymogu wybranego operatora sesji, bo operator pochodzi z pliku.

Duplikaty liczone w aplikacji przed zapisem, bez zapytania na każdy rekord:
- Indeks jest budowany z istniejących QSO: lista czasów dla klucza `(call, band, mode)`, posortowana.
- Rekord jest duplikatem, gdy w liście jest czas w odległości najwyżej 300 s.
- Rekordy z pliku przyjęte do importu dopisują się do indeksu, więc powtórzenie w pliku też jest duplikatem.

### D5. Interfejs

- **Polecenia:** `Command::ImportAdif` i `Command::ExportAdif` w `LOG_MENU` (6 pozycji), `needs_log` = true.
- **Import:**
  1. Wybór pliku `.adi` (`rfd`, filtr `adi`, `adif`).
  2. Okno „Import ADIF” z nazwą pliku, liczbą rekordów (po parsowaniu w tle), wyborem Profilu QSO (domyślnie aktywny) i przyciskiem Importuj.
  3. Zapis w tle z postępem.
  4. W tym samym oknie raport. Lista rekordów odrzuconych jest przewijana i ma najwyżej 500 pozycji plus informację „i N więcej”.
  5. Po imporcie lista QSO okna Log jest wczytywana od nowa.
- **Eksport:** okno „Eksport ADIF” z wyborem „cały log” albo „widoczne w oknie Log (N QSO)”, potem wybór pliku do zapisu (domyślna nazwa `<nazwa logu>-RRRR-MM-DD.adi`). Zapis w tle i krótka informacja o liczbie wyeksportowanych QSO.
- Okna importu i eksportu są oknami dialogowymi (jak Ustawienia), nie oknami roboczymi menu Okno.

### D6. Wydajność

- **Import:** parsowanie w pamięci (plik 100 000 QSO to około 30 MB); duplikaty z indeksu w pamięci; jedna transakcja.
- **Eksport:** strumieniowy odczyt `qso_effective` z kolumną `adif_extra`, zapis przez `BufWriter`. Dla „widocznych w oknie Log” lista identyfikatorów z `log.view` i odczyt paczkami po 500.
- **Pomiar:** w zadaniu, na logu testowym 100 000 QSO, w wersji release.

## Risks / Trade-offs

- [Pliki z innych programów łamią specyfikację: długości w znakach, brak `<EOH>`, małe litery w nazwach, Latin-1] → Tolerancyjny parser (D1) i testy na wycinkach plików z kilku programów (pliki przykładowe od użytkownika albo napisane ręcznie według znanych odchyleń).
- [Import do złego Profilu QSO] → Profil jest wybierany jawnie w oknie importu, a domyślnie zaznaczony jest aktywny. Zbiorcza zmiana Profilu i cofnięcie importu są poza zakresem, więc przed dużym importem warto zrobić kopię pliku logu (wskazówka w README).
- [Duplikat w oknie 5 minut odrzuca prawdziwe drugie QSO (np. ponowna łączność po zmianie pasma, ale ten sam znak, pasmo i emisja)] → Okno 5 minut jest typowe dla programów logujących; raport podaje liczbę pominiętych.
- [`add-dxcc` planuje własny parser] → Ta zmiana dostarcza `hlog_core::adif`; przy wdrażaniu `add-dxcc` zadanie 2.4 korzysta z niego (do odnotowania w jej artefaktach).

## Migration Plan

Migracja bazy dodaje kolumnę z wartością NULL, więc stare logi działają bez zmian. Plik `.hlog` po migracji nie otwiera się w starszej wersji programu, tak samo jak przy poprzednich migracjach (`SchemaTooNew`).
