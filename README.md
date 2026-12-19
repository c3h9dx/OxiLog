# HLog

Program do logowania łączności krótkofalarskich na desktop. Na razie powstaje wersja na macOS. Windows i Linux dojdą później.

Plan prac i specyfikacje są w `openspec/` (zmiana `openspec/changes/add-log-core`).

## Wymagania

- macOS na Apple Silicon albo Intel.
- Rust 1.95 lub nowszy (`rustup update stable`).
- Narzędzia Xcode do kompilacji (`xcode-select --install`).


## Układ Contest w New QSO

W menu **Okno** wybierz **Przełącz tryb Standard / Contest** albo użyj Ctrl+L (Cmd+L na macOS). Program zapamiętuje tryb i profil zawodów dla aktywnego logu. W układzie Contest wpisujesz znak, raporty i wymianę w jednej linii. Spacja przenosi fokus między znakiem a polem odbieranej wymiany. Ctrl+R przełącza Run i S&P. Oznaczenie duplikatu uwzględnia aktywny profil, pasmo i grupę emisji.

Karta **Komunikaty** w Ustawieniach zawiera osobne zestawy F1–F8 dla Run i S&P. Enter korzysta z tych komunikatów i zapisuje QSO po odebraniu wymiany. Przycisk **Zapisz** zapisuje QSO bez uruchamiania komunikatu.

Do nadawania CW potrzebne jest połączenie z `rigctld` i radio obsługujące nadawanie Morse’a przez CAT. PgUp i PgDn zmieniają szybkość o 2 WPM, a Esc przerywa komunikat. Aplikacja odrzuca komunikat zawierający niedozwolony znak i pokazuje przyczynę. Wymiana nadana i odebrana są zapisywane jako `stx_string` i `srx_string`.

### Definicje zawodów

Skopiuj repozytoryjne pliki `contests/*.ron` do katalogu pokazanego w oknie **Zawody**. Typowe ścieżki:

- macOS — `~/Library/Application Support/hlog/cache/contests`
- Windows — `%APPDATA%\hlog\cache\contests`
- Linux — `${XDG_DATA_HOME:-$HOME/.local/share}/hlog/cache/contests`

Na macOS i Linuksie skopiuj pliki z katalogu repozytorium poleceniami:

```sh
# macOS
hlog_contest_dir="$HOME/Library/Application Support/hlog/cache/contests"
# Linux — zamiast powyższej ścieżki
# hlog_contest_dir="${XDG_DATA_HOME:-$HOME/.local/share}/hlog/cache/contests"
mkdir -p "$hlog_contest_dir"
cp -n contests/*.ron "$hlog_contest_dir/"
```

W PowerShellu na Windows:

```powershell
$ContestDir = Join-Path $env:APPDATA 'hlog\cache\contests'
New-Item -ItemType Directory -Force $ContestDir | Out-Null
Get-ChildItem contests -Filter *.ron | ForEach-Object {
    $Target = Join-Path $ContestDir $_.Name
    if (-not (Test-Path $Target)) { Copy-Item $_.FullName $Target }
}
```

Wybierz zawody i profil w oknie **Zawody**. Domyślne pola wymiany, numer i wskazania mnożnika wynikają z tego wyboru. W definicji CQ WW pole strefy odbieranej ma postać `Text(name: "zone", adif: Some(Cqz), check: Some(Range(1, 40)))`. Pole liczbowe `Serial` trafia do `stx` albo `srx`. Pozostała wymiana trafia do `stx_string` albo `srx_string`, a identyfikator zawodów (`contest_id`) QSO dziedziczy z profilu. Przy tworzeniu profilu w oknie **Zawody** pole wypełnia się z definicji. W Edycji QSO można je nadpisać w sekcji danych profilu. Szczegóły formatu i źródła reguł są w katalogu `contests/` oraz w projekcie OpenSpec.


W Edycji QSO akcja **Usuń QSO** wymaga potwierdzenia. Po usunięciu łączności z aktywnych zawodów HLog przelicza numerację i oznaczenia mnożników.

## Struktura

| Katalog | Pakiet | Zawartość |
|---|---|---|
| `crates/core` | `hlog-core` | rdzeń: domena, dostęp do danych (sqlx), migracje, reguły; bez zależności od UI |
| `crates/app` | `hlog-app` (program `hlog`) | aplikacja desktopowa (iced) |

## Budowanie i uruchamianie

```bash
cargo build --workspace            # budowanie
cargo run -p hlog-app            # uruchomienie aplikacji (wersja debug)
cargo run -p hlog-app --release  # uruchomienie wersji zoptymalizowanej
```

Do oceny wydajności i zużycia procesora używaj wersji `--release`. Wersja debug interfejsu jest wielokrotnie wolniejsza.

Na macOS pasek menu jest w menu systemowym. Na Windows i Linuksie program ma pasek menu w oknie głównym. Na macOS można go włączyć do testów zmienną `HLOG_MENU_BAR=1`.

## Ustawienia

Ustawienia programu (język, tryb okien, układ ramek i okien, ostatni log) są w pliku `settings.ron` w katalogu danych programu:

- macOS: `~/Library/Application Support/hlog/settings.ron`
- Linux: `~/.local/share/hlog/settings.ron`
- Windows: `%APPDATA%\hlog\settings.ron`

Przy pierwszym uruchomieniu, gdy tego pliku nie ma, program przejmuje ustawienia z wcześniejszej wersji (`app.ron` w tym samym katalogu, na Windows w `data\app.ron`). Nie przejmuje układu podokien trybu jednookienkowego, bo ten tryb ma teraz ramki. Pliku `app.ron` nie zmienia.

## Dane z internetu (indeks K i SFI)

Okno Mapa pokazuje w prawym dolnym rogu planetarny indeks K (Kp) i strumień słoneczny 10,7 cm (SFI), np. „K 3 · SFI 145”. Dane pochodzą z NOAA Space Weather Prediction Center (domena publiczna, bez klucza ani rejestracji):

- Kp: `https://services.swpc.noaa.gov/products/noaa-planetary-k-index.json`
- SFI: `https://services.swpc.noaa.gov/json/f107_cm_flux.json`

Program pobiera je w tle co 3 godziny. Po nieudanej próbie ponawia ją po 5, 15, 30 i 60 minutach, potem rzadziej, nie rzadziej niż co 3 godziny, bez okien z błędami. Ostatnie dane zapisuje w katalogu `cache` obok `settings.ron` (np. `~/Library/Application Support/hlog/cache/space-weather.json`). Bez sieci pokazuje ostatnią kopię. Dopisek „nieaktualne” oznacza, że Kp ma ponad 12 godzin albo SFI ponad 48 godzin (SFI mierzy się raz dziennie).

Zapytania zawierają tylko adres i nagłówek `User-Agent: HLog/<wersja>`. Nie ma w nich znaku, lokatora, nazwy stanowiska ani innych danych z logu i Ustawień.

Pobieranie wyłącza się w Ustawieniach, na karcie Ogólne, polem „Pobieraj dane z internetu”. Po wyłączeniu program nie łączy się z żadnym serwerem i korzysta tylko z lokalnej kopii. Przy pierwszym połączeniu zapora systemu (np. Little Snitch, zapora Windows) może zapytać o zgodę.

W wersji debug zmienna `HLOG_ONLINE_INTERVAL_S` (sekundy, co najmniej 10) skraca odstęp odświeżania, do ręcznego sprawdzania.

## Lista krajów DXCC

Kraj DXCC, kontynent i strefy CQ/ITU program ustala ze znaku według listy `cty.csv` z Country Files (Jim Reisert, AD1C, https://www.country-files.com/). Lista jest na licencji MIT: kopia pliku musi mieć dołączoną notę o prawach autorskich. Kopia testowa jest w `crates/core/testdata/cty.csv`, nota w `crates/core/testdata/cty.LICENSE.txt`. Kraje tylko dla dyplomu WAE (wiersze z `*`, np. Sycylia) program traktuje jako część kraju DXCC.

Program pobiera listę z `https://www.country-files.com/cty/cty.csv` co 7 dni (gdy włączone jest „Pobieraj dane z internetu”) i trzyma kopię w `cache/cty.json`. Plik, z którego da się odczytać mniej niż 300 krajów, jest odrzucany i zostaje poprzednia kopia. Bez listy (pierwsze uruchomienie bez sieci) QSO zapisuje się bez kraju, a okno DXCC informuje, że lista jest niedostępna.

- **Zapis QSO:** kraj, kontynent i strefy trafiają do QSO przy zapisie. W Edycji QSO można je poprawić ręcznie.
- **Log → Przelicz DXCC:** uzupełnia kraj w QSO, które go nie mają (np. zapisanych bez listy albo zaimportowanych). Ręcznych poprawek nie zmienia. Raport podaje liczbę uzupełnionych QSO i QSO bez kraju (np. `/MM`, `/AM`).
- **Okno DXCC** (menu Okno → DXCC): kraj i strefy dla znaku z New QSO, tabela pasm × CW/fonia/cyfrowe (· brak QSO, ○ zrobione, ◉ potwierdzone), wyróżnienie nowości (nowy kraj, pasmo, grupa emisji, strefa CQ, referencje SOTA/POTA/WWFF/IOTA). Potwierdzenie to LoTW albo karta QSL; eQSL liczy się po zaznaczeniu „Licz eQSL jako potwierdzenie”.
- **Nowości w Clusterze i na Band Mapie:** czerwony oznacza brak pasującego QSO, pomarańczowy QSO bez potwierdzenia. W Clusterze kolor tekstu znaku DX dotyczy kraju, kolor częstotliwości kraju na paśmie spotu, a kolor emisji kraju na tym paśmie w grupie CW, fonia lub cyfrowe. Kolor tekstu SOTA dotyczy szczytu na dowolnym paśmie. Na Band Mapie kolor ma podpis stacji.
- **Mapa:** bez lokatora korespondenta mapa zaznacza środek kraju ze znaku, a azymut na mapie i w New QSO zaczyna się od „≈”.

## Potwierdzenia QSL

W Edycji QSO są pola potwierdzeń LoTW, eQSL i karty QSL: „otrzymane” i data (RRRR-MM-DD; pusta oznacza dzisiejszą).

**Log → Importuj potwierdzenia…** wczytuje plik ADIF (`.adi`, `.adif`) pobrany z LoTW (raport „QSL” z `lotwreport.adi`) albo ze skrzynki eQSL; rodzaj wybiera się przed wyborem pliku. Rekord pasuje do QSO z tym samym znakiem, pasmem (albo pasmem z częstotliwości) i grupą emisji, z czasem różnym najwyżej o 30 minut; przy kilku kandydatach wybierany jest najbliższy w czasie. Z LoTW liczą się tylko rekordy z `QSL_RCVD=Y`. Import zmienia wyłącznie pola potwierdzenia, a raport podaje liczbę potwierdzonych, już potwierdzonych, pominiętych i listę rekordów bez pasującego QSO.

## Import i eksport ADIF

**Log → Importuj ADIF…** dodaje do otwartego logu QSO z pliku `.adi` (`.adif`). Po wyborze pliku okno „Import ADIF” podaje liczbę rekordów i prosi o Profil QSO (domyślnie aktywny). Dane stacji z pliku (`STATION_CALLSIGN`, `MY_GRIDSQUARE`, `TX_PWR`…) zastępują w danym QSO wartości z Profilu. Operator pochodzi z pola `OPERATOR`; bez niego QSO jest bez operatora. Emisja to `SUBMODE`, gdy jest (`MFSK`/`FT4` → FT4), `USB` i `LSB` to SSB, a pasmo bez pola `BAND` wynika z `FREQ`.

- Rekord bez znaku, daty i czasu, emisji albo bez pasma i częstotliwości jest pomijany.
- Duplikat jest pomijany: ten sam znak, pasmo i emisja z czasem różnym najwyżej o 5 minut, w logu albo wcześniej w tym samym pliku.
- Raport podaje liczbę zaimportowanych QSO, duplikatów, rekordy odrzucone z numerem i powodem oraz pola zachowane jako dodatkowe.
- Import jest wykonywany w całości albo wcale. Cofnąć go nie można, więc **przed dużym importem zrób kopię pliku logu** (zamknij log i skopiuj plik `.hlog`).
- Kraj DXCC uzupełnia się w zaimportowanych QSO bez pola `DXCC` poleceniem **Log → Przelicz DXCC**.

**Pola dodatkowe.** Pola ADIF, których HLog nie obsługuje (np. `NAME`, `QTH`, `COMMENT`, `QSL_SENT`), są zapisywane w QSO bez zmian. Tak samo wartość znanego pola, której nie da się przyjąć (np. lokator `JO9`). Pól dodatkowych nie edytuje się w programie, a Edycja QSO ich nie zmienia. Wracają przy eksporcie; pole poprawione później w Edycji QSO (np. lokator) zastępuje wartość z pliku.

**Log → Eksportuj ADIF…** zapisuje plik `.adi` (ADIF 3.1.5) z całego logu albo z QSO widocznych w oknie Log po bieżących filtrach. Domyślna nazwa to `<nazwa logu>-RRRR-MM-DD.adi`. Rekord zawiera pola QSO, operatora, wartości efektywne pól stacji i pola dodatkowe; emisje zapisywane w ADIF jako `SUBMODE` mają `MODE` ogólny (FT4 → `MFSK` + `FT4`, SSB → `SSB` + `USB`/`LSB`).

## Sterowanie radiem (Hamlib rigctld)

HLog odczytuje częstotliwość i emisję radia przez `rigctld` z pakietu Hamlib. Program sam nie uruchamia `rigctld` i nie łączy się bezpośrednio z portem szeregowym radia.

1. Zainstaluj Hamlib:
   - macOS: `brew install hamlib`
   - Linux (Debian, Ubuntu): `sudo apt install libhamlib-utils`
   - Windows: instalator z <https://github.com/Hamlib/Hamlib/releases> (programy są w katalogu `bin`)
2. Znajdź numer modelu radia: `rigctl -l | grep -i <nazwa radia>` (np. IC-7300 to 3073).
3. Uruchom `rigctld` z modelem, portem szeregowym i prędkością radia, np.:
   ```bash
   rigctld -m 3073 -r /dev/cu.usbserial-1420 -s 115200
   ```
   Bez radia można sprawdzić działanie na radiu udawanym: `rigctld -m 1`.
4. W HLog: Ustawienia → Radio → „Sterowanie radiem”. Domyślny adres to `localhost`, port 4532 (domyślny port `rigctld`).

Pasek stanu pokazuje częstotliwość radia albo brak połączenia. Po zatrzymaniu `rigctld` program sam łączy się ponownie co kilka sekund.

**Wspólne radio z programami cyfrowymi (np. WSJT-X):** do portu szeregowego radia może być podłączony tylko jeden program. Uruchom jeden `rigctld` i ustaw w obu programach połączenie przez niego: w WSJT-X jako radio wybierz „Hamlib NET rigctl” z adresem `localhost:4532`. Zalecana jest aktualna wersja Hamlib.

## DX Cluster

Okno Cluster (menu Okno → Cluster) pokazuje spoty z serwerów DX Cluster. Program łączy się przez telnet, także z kilkoma serwerami naraz, a spoty ze wszystkich trafiają do jednej tabeli bez powtórzeń.

1. Ustawienia → Cluster: lista serwerów. Na początku są na niej serwer SOTA (`cluster.sota.org.uk:7300`) i węzeł DXSpider GB7DJK (`gb7djk.dxcluster.net:7300`). Serwery można dodawać, zmieniać i usuwać. Opcja „Łącz z tym serwerem przy starcie” jest osobna dla każdego serwera.
2. **Znak logowania:** serwer wymaga znaku przy logowaniu. HLog wysyła znak logowania podany przy serwerze, a gdy pole jest puste, znak stacji aktywnego Profilu QSO. Bez żadnego z nich program się nie łączy. Znak to jedyna informacja, którą program wysyła serwerowi sam; serwer wybiera użytkownik.
3. W oknie Cluster zaznacz serwer, żeby się połączyć, albo odznacz, żeby się rozłączyć. Po zerwaniu połączenia program sam łączy się ponownie (co 5 s, potem rzadziej, najwyżej co 60 s).

Tabela pokazuje spoty z ostatnich 60 minut (najwyżej 1000), od najnowszych, z filtrem pasm (wszystkie, bieżące pasmo z New QSO albo wybrane). Referencje SOTA z komentarza (np. `OK/KR-001`) są w osobnej kolumnie, a kolumna Serwer mówi, z którego serwera przyszedł spot (spot z kilku serwerów ma ich nazwy po przecinku). Tabela wypełnia szerokość okna; w wąskim oknie przewija się w poziomie. Dwuklik albo Enter na spocie wpisuje znak, częstotliwość, pasmo, emisję i referencję SOTA do New QSO i przestraja połączone radio.

Konsola (przycisk „Konsola”) ma osobną historię dla każdego serwera. Wybór serwera przy polu poleceń przełącza historię i ustawia, dokąd idzie polecenie (np. `sh/dx 30`). Historia rozłączonego serwera zostaje do zamknięcia programu, ale polecenia można wysyłać tylko do połączonego.

## Dostępność

Wersja na iced nie obsługuje jeszcze czytników ekranu (VoiceOver, NVDA, Orca). Obsługa wróci, gdy będzie ją miała biblioteka iced.

## Pakowanie (macOS)

```bash
cargo install cargo-packager --locked   # jednorazowo
cargo packager --release -p hlog-app  # tworzy target/release/HLog.app
```

Konfiguracja paczki jest w `crates/app/Cargo.toml` (`[package.metadata.packager]`). Tylko w paczce `.app` menu aplikacji ma nazwę programu (HLog).

Przy ręcznej podmianie pliku programu w gotowej paczce najpierw usuń stary plik (`rm`), potem skopiuj nowy. Nadpisanie pliku w miejscu kończy się przy starcie zabiciem procesu przez macOS (`Killed: 9`), bo system pamięta podpis starego pliku.

## Testy i kontrola jakości

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

Te same polecenia wykonuje CI (`.github/workflows/ci.yml`).
