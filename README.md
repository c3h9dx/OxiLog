# OxiLog

Program do logowania łączności krótkofalarskich na desktop. Na razie powstaje wersja na macOS. Windows i Linux dojdą później.

Plan prac i specyfikacje są w `openspec/` (zmiana `openspec/changes/add-log-core`).

## Wymagania

- macOS na Apple Silicon albo Intel, Windows 10 lub nowszy (x64) albo Linux x64 z glibc 2.35 lub nowszą (np. Ubuntu 22.04, Debian 12).
- Rust 1.95 lub nowszy (`rustup update stable`).
- Kompilator C dla zależności z kodem C (SQLite, aws-lc):
  - macOS: narzędzia Xcode (`xcode-select --install`);
  - Windows: Visual Studio Build Tools z „Programowanie aplikacji klasycznych w języku C++”;
  - Linux (Debian, Ubuntu): `sudo apt install build-essential pkg-config libxkbcommon-dev libwayland-dev libx11-dev`. Te same pakiety instaluje CI (`.github/workflows/ci.yml`).
- Do uruchomienia na Linuksie: sesja X11 albo Wayland i sterownik grafiki z Vulkan albo OpenGL.


## Układ Contest w New QSO

W menu **Contest** wybierz **Przełącz tryb Standard / Contest** albo użyj Ctrl+L (Cmd+L na macOS). Program zapamiętuje tryb i profil zawodów dla aktywnego logu. Zawody od nowego profilu zaczyna **Contest → Nowe zawody…**, opisane w części [Definicje zawodów](#definicje-zawodów). Formularz Contest ma pięć wierszy. W pierwszym jest Profil QSO, a po prawej azymuty krótkiej (SP) i długiej drogi (LP) oraz odległość w km; znak „≈” oznacza pozycję przybliżoną środkiem kraju DXCC. Drugi wiersz to znak, RST nadany, **Grupa nad.**, RST odebrany i **Grupa odb.**. Każda grupa jest jednym polem z wartościami w kolejności z definicji zawodów, oddzielonymi spacją, np. „MA 015”. Grupę nadaną program proponuje z Profilu QSO i kolejnego numeru; poprawka poza numerem przechodzi na następne QSO. Przy zapisie numer trafia do kolumny `stx` albo `srx`, a pozostałe wartości do `stx_string` albo `srx_string`. Spacja w polu znaku przenosi fokus do grupy odebranej, a w polach grup wpisuje odstęp. Tab i Shift+Tab krążą po polach drugiego wiersza; z grupy odebranej Tab wraca do znaku. Trzeci wiersz to częstotliwość, emisja i szybkość CW, czwarty Run, S&P, Zapisz i [Spot](#wysyłanie-spotów), a piąty przyciski F1–F8. Oznaczenie duplikatu uwzględnia aktywny profil, pasmo i grupę emisji.

Pasmo wynika w trybie Contest zawsze z częstotliwości, więc bez niej QSO się nie zapisze. Bez połączonego radia wystarczy przybliżona, np. 14000; zostaje ona na kolejne QSO.

Emisję wybiera się z listy emisji zawodów. Ogólna emisja z definicji ma na liście także swoje odmiany: zawody CW i SSB dają CW, SSB, USB i LSB, a PSK daje też PSK31, PSK63 i PSK125. Gdy definicja nie podaje emisji, lista zawiera emisje zaznaczone w Ustawieniach na karcie **Pasma i emisje**. Wybór z listy robi trzy rzeczy naraz:

- ustawia grupę tej emisji w filtrze Band Mapy: CW, DIGI albo PHONE (zmiana emisji w radiu i kliknięcie spotu filtra nie zmieniają),
- przestawia połączone radio na tę emisję bez zmiany częstotliwości; USB i LSB ustawiają tę wstęgę, dla SSB wstęga wynika z częstotliwości, a dla emisji cyfrowych poza RTTY radio dostaje `PKTUSB`,
- przy przejściu między fonią a CW lub emisją cyfrową zmienia domyślny RST z 599 na 59 albo odwrotnie. Raport wpisany ręcznie, np. 579, zostaje.

RST zmienia się tak samo po zmianie emisji w radiu. Pole emisji pokazuje też emisję z radia, której nie ma na liście.

Czerwona ramka oznacza pole z błędem: znak, RST, grupę, częstotliwość albo emisję. Pojawia się w trzech sytuacjach:

- przy próbie zapisu QSO, na wszystkich błędnych polach naraz, także pustych; przyczynę podaje pasek stanu,
- po wyjściu z pola, którego treść została zmieniona, np. Tabem, spacją albo kliknięciem w inne miejsce; puste pole czeka wtedy do próby zapisu,
- gdy Enter przenosi kursor do zaczętej, ale niepełnej wymiany odebranej.

Ramka znika od razu po zmianie treści pola i po wyczyszczeniu formularza.

Skróty zawodów to Ctrl+↑ i Ctrl+↓, Alt+Q, Alt+U, F1–F8 oraz Esc przerywający nadawanie CW. W trybie Contest działają wszystkie tak samo, z każdego okna i każdej ramki programu. Nie działają przy otwartym oknie dialogowym oraz w oknach Ustawienia i Edycja QSO: Esc zamyka tam okno dialogowe, a radio nadaje dalej.

Ctrl+↑ i Ctrl+↓ (Cmd+↑ i Cmd+↓ na macOS) przeskakują do najbliższej stacji z otwartej Band Mapy o wyższej albo niższej częstotliwości. Skok działa jak kliknięcie stacji: wpisuje znak, częstotliwość i emisję do New QSO i przestraja połączone radio, więc zastępuje niezapisany wpis. Obejmuje stacje z całego bieżącego pasma, które pasują do filtra emisji Band Mapy, także spoza widocznego zakresu, a pomija wyczyszczone i duplikaty. Przełącza też New QSO na S&P i przerywa nadawany komunikat CW.

Przy każdym przejściu z Run na S&P program zapamiętuje częstotliwość i emisję Run. Alt+Q (Option+Q na macOS) wraca z S&P do Run: przerywa nadawany komunikat CW i przestraja radio na zapamiętane miejsce, a bez niego zostawia bieżącą częstotliwość. Alt+U (Option+U) przełącza Run i S&P tak jak przyciski, bez zmiany częstotliwości. Oba skróty przenoszą kursor do pola znaku. Każde przejście z S&P na Run, także przyciskiem, czyści niezapisany wpis tak samo jak Esc. Miejsce Run znika po zmianie zawodów albo logu, po wyjściu z trybu Contest i po zamknięciu programu.

Karta **Komunikaty** w Ustawieniach zawiera osobne zestawy F1–F8 dla Run i S&P. Enter korzysta z tych komunikatów i zapisuje QSO po odebraniu wymiany. Przycisk **Zapisz** zapisuje QSO bez uruchamiania komunikatu. Przyciski F1–F8 w New QSO są aktywne tylko przy emisji CW i tylko wtedy, gdy komunikat w bieżącym zestawie ma treść. Kliknięcie przycisku prawym przyciskiem myszy otwiera kartę Komunikaty z kursorem w polu treści tego komunikatu, przy każdej emisji i także wtedy, gdy przycisk jest nieaktywny.

Do nadawania CW potrzebne jest sterowanie radiem (przez `rigctld` albo bezpośrednio) i radio obsługujące nadawanie Morse’a przez CAT. PgUp i PgDn zmieniają szybkość o 2 WPM, a Esc przerywa komunikat; gdy nic nie jest nadawane, Esc w New QSO czyści pola łączności. Aplikacja odrzuca komunikat zawierający niedozwolony znak i pokazuje przyczynę. Wymiana nadana i odebrana są zapisywane jako `stx_string` i `srx_string`.

### Definicje zawodów

Paczki programu (`OxiLog.app`, AppImage, `.zip` i `setup.exe`) zawierają definicje SP DX, CQ WW DX (CW i SSB), ARRL DX (CW i SSB), IARU HF, PGA-TEST, PGA-DIGI, REF (CW i SSB) i UBA DX (CW i SSB), więc zawody można wybrać od razu po instalacji. Program czyta najpierw definicje z paczki, a potem z katalogu użytkownika:

- macOS — `~/Library/Application Support/oxilog/contests`
- Windows — `%APPDATA%\oxilog\contests`
- Linux — `${XDG_DATA_HOME:-$HOME/.local/share}/oxilog/contests`

Katalog trzeba utworzyć samemu; program niczego w nim nie zapisuje. O tym, co się stanie, decyduje nazwa pliku:

- **Ta sama nazwa co w paczce** (np. `spdxcontest.ron`): plik użytkownika zastępuje całą definicję z paczki. Po jego usunięciu wraca definicja z paczki.
- **Nowa nazwa** (np. `sp9-sprint.ron`): na liście pojawiają się dodatkowe zawody.
- **Plik z błędem** jest pomijany z komunikatem, a definicja z paczki zostaje.

Kopiuj tylko te pliki, które chcesz zmienić: kopia zasłania też poprawki z nowszych wersji programu. Plików wewnątrz `OxiLog.app` nie zmieniaj, bo psuje to podpis paczki. Które definicje program wczytał, skąd i które zostały zastąpione, podaje wpis `Contest definitions: …` w Dzienniku przy starcie i przy wejściu w Contest.

Przykład zmiany SP DX, uruchamiany w katalogu repozytorium:

```sh
# macOS
oxilog_contest_dir="$HOME/Library/Application Support/oxilog/contests"
# Linux — zamiast powyższej ścieżki
# oxilog_contest_dir="${XDG_DATA_HOME:-$HOME/.local/share}/oxilog/contests"
mkdir -p "$oxilog_contest_dir"
cp contests/* "$oxilog_contest_dir/"
```

W PowerShellu na Windows:

```powershell
$ContestDir = Join-Path $env:APPDATA 'oxilog\contests'
New-Item -ItemType Directory -Force $ContestDir | Out-Null
Copy-Item contests\spdxcontest.ron $ContestDir
```

Program uruchomiony bez paczki (np. `cargo run`) zna tylko katalog użytkownika. Skopiuj wtedy do niego wszystkie pliki: `cp contests/*.ron "$oxilog_contest_dir/"`.

Wcześniejsze wersje czytały definicje z katalogu `cache/contests`. Program już do niego nie zagląda, więc własne pliki przenieś raz do nowego miejsca (macOS i Linux, po ustawieniu `oxilog_contest_dir` jak wyżej):

```sh
mv "$oxilog_contest_dir/../cache/contests/"*.ron "$oxilog_contest_dir/"
```

Jeśli aktywny Profil QSO ma identyfikator zawodów (`CONTEST_ID`) i pasuje do niego dokładnie jedna definicja, przełączenie na tryb Contest od razu wchodzi w te zawody z tym profilem. Wielkość liter nie ma znaczenia. Okno **Zawody** pojawia się, gdy profil nie ma identyfikatora, żadna definicja do niego nie pasuje albo pasuje kilka. Po powrocie do trybu Standard aktywny pozostaje ten sam profil, a Log wraca do wcześniejszego filtra. W trybie Contest okno Log pokazuje tylko QSO profilu zawodów, a filtr profilu jest zablokowany. **Wyczyść filtry** czyści wtedy pozostałe filtry i wyszukiwanie, ale profil zostawia.

Wybierz zawody i profil w oknie **Zawody**. Lista profili pokazuje tylko profile z identyfikatorem wybranych zawodów. Zawsze można też utworzyć nowy profil. Domyślne pola wymiany, numer i wskazania mnożnika wynikają z tego wyboru. W definicji CQ WW pole strefy odbieranej ma postać `Text(name: "zone", adif: Some(Cqz), check: Some(Range(1, 40)))`. Pole liczbowe `Serial` trafia do `stx` albo `srx`. Pozostała wymiana trafia do `stx_string` albo `srx_string`, a identyfikator zawodów (`contest_id`) QSO dziedziczy z profilu. Przy tworzeniu profilu w oknie **Zawody** pole wypełnia się z definicji. W QSO powiązanym z profilem jest tylko do odczytu; zmienia się je w profilu. Działanie definicji, pełną składnię, przykłady i typowe błędy opisuje [docs/contest-definitions.md](docs/contest-definitions.md), a źródła reguł [contests/README.md](contests/README.md).

**Contest → Nowe zawody…** zaczyna zawody zawsze od nowego profilu, także gdy aktywny profil do nich pasuje. W oknie **Nowe zawody** wybierz zawody, popraw w razie potrzeby nazwę profilu i kliknij **Rozpocznij**. Istniejących profili okno nie pokazuje. Dane stacji program kopiuje z aktywnego profilu, a bez niego prosi o znak stacji. Polecenie działa też w trybie Contest: program przechodzi wtedy wprost do nowych zawodów, a późniejszy powrót do trybu Standard przywraca profil, filtry i sortowanie sprzed pierwszych z nich. Gdy proponowana nazwa jest zajęta, program dodaje numer, np. „CQ WW DX CW 2026 2”; dotyczy to także nowego profilu w oknie **Zawody**.


Tryb Standard i tryb Contest mają osobne układy okien, w każdym z trybów okien: które okna są otwarte, ułożenie ramek oraz położenie i rozmiar okien. Przy przejściu w zawody i powrocie program odtwarza układ zapisany dla danego trybu, a zmiany w jednym trybie nie zmieniają drugiego. Przy pierwszym wejściu w tryb Contest jego układ jest kopią bieżącego układu Standard. Ustawienia, Edycja QSO i okno Dziennik zachowują przy przełączeniu swój stan. Układy Contest są w `settings.ron` w polach `contest_single_layout` i `contest_multi_layout`.

W trybie wielookienkowym okna dialogowe, takie jak wybór operatora, import, eksport i raport, pokazują się w osobnym oknie nad New QSO. Do jego zamknięcia New QSO jest przyciemnione i nie przyjmuje danych; kliknięcie w nie przenosi okno dialogowe na wierzch. Pozostałe okna działają dalej, poza skrótami zawodów. W trybie jednookienkowym okna dialogowe są w oknie głównym.

Profil QSO ma 16 danych własnej stacji: znak, identyfikator zawodów, lokator, lokatory graniczne, QTH, DXCC, strefy CQ i ITU, województwo, powiat, referencje SOTA, POTA, WWFF i IOTA oraz „Inny program lub wydarzenie” z referencją (ADIF `MY_SIG` i `MY_SIG_INFO`, np. `WCA` i `SP-00123`). W QSO z profilem wszystkie są tylko do odczytu; zmienia się je w profilu. W QSO bez profilu (np. po usunięciu profilu z zachowaniem QSO) można je zmienić w Edycji QSO. Pozycja własnej stacji na mapie to środek lokatora z aktywnego profilu.

Profile QSO zmienia się w Ustawieniach na karcie **Profile QSO**: po lewej jest przycisk **Nowy profil** i lista profili, po prawej pola wybranego profilu. Kliknięcie nazwy tylko pokazuje profil, a aktywny wybiera się znacznikiem obok nazwy. Przy niezapisanych zmianach program pyta przed pokazaniem innego profilu i przed zamknięciem Ustawień, czy je odrzucić. Do zapisania albo odrzucenia zmian nie można zablokować profilu ani przywrócić jego danych w QSO.

**Moc [W]** należy do pojedynczego QSO. Wpisuje się ją pod danymi stacji w New QSO (układ Standard) i w Edycji QSO, także przy profilu. Program jej nie podpowiada, a po zapisie QSO czyści pole. W trybie Contest moc jest tylko częścią wymiany, np. w ARRL DX, a wartość wpisana wcześniej w układzie Standard nie trafia do QSO z zawodów.

W Edycji QSO lista **Profil QSO** nad danymi stacji przenosi łączność do innego profilu albo przypisuje profil łączności, która go nie ma. Wszystkie dane własnej stacji pochodzą wtedy z nowego profilu, a moc zostaje, bo należy do QSO. Formularz pokazuje nowe dane od razu, a QSO zmienia się po **Zapisz zmiany**. Gdy zmienia się znak stacji, QSO wysłane do Club Log dostaje stan „zmienione po wysłaniu”. Łączności nie da się odpiąć od profilu.

W Edycji QSO akcja **Usuń QSO** wymaga potwierdzenia. Po usunięciu łączności z aktywnych zawodów OxiLog przelicza numerację i oznaczenia mnożników.

### Okno Contest

Okno **Contest** otwierasz z menu **Okno**. Pokazuje liczbę zaliczonych QSO i duplikatów, punkty, mnożniki i szacowany wynik aktywnych zawodów, a także zestawienie pasm i rozwijaną listę zdobytych mnożników. Wynik obejmuje QSO aktywnego profilu, których identyfikator zawodów pasuje do definicji. OxiLog przelicza go po każdym zapisie, edycji i usunięciu QSO. Reguły punktacji pochodzą z sekcji `scoring` definicji (opis w `contests/README.md`). Definicja bez tej sekcji pokazuje QSO i mnożniki bez punktów. Wynik to szacunek z lokalnego logu: nie uwzględnia sprawdzania logów przez organizatora.

## Struktura

| Katalog | Pakiet | Zawartość |
|---|---|---|
| `crates/core` | `oxilog-core` | rdzeń: domena, dostęp do danych (sqlx), migracje, reguły; bez zależności od UI |
| `crates/app` | `oxilog-app` (program `oxilog`) | aplikacja desktopowa (iced) |

## Budowanie i uruchamianie

```bash
cargo build --workspace            # budowanie
cargo run -p oxilog-app            # uruchomienie aplikacji (wersja debug)
cargo run -p oxilog-app --release  # uruchomienie wersji zoptymalizowanej
```

Do oceny wydajności i zużycia procesora używaj wersji `--release`. Wersja debug interfejsu jest wielokrotnie wolniejsza.

Program przyjmuje argumenty wywołania:

```bash
oxilog moj.oxilog            # otwiera wskazany log
oxilog moj.oxilog --debug    # to samo, z wpisami DEBUG w dzienniku programu
cargo run -p oxilog-app -- --debug
```

Pierwszy argument niezaczynający się od `--` to ścieżka logu. `--debug` może stać w dowolnym miejscu. Nieznane argumenty z `--` są pomijane z ostrzeżeniem w dzienniku.

Na macOS pasek menu jest w menu systemowym. Na Windows i Linuksie program ma pasek menu w oknie głównym. Na macOS można go włączyć do testów zmienną `OXILOG_MENU_BAR=1`.

## Ustawienia

Ustawienia programu, w tym język, tryb i układ okien, ostatni log oraz ostatnio aktywny Profil QSO dla każdego logu, są w pliku `settings.ron` w katalogu danych programu.

- macOS: `~/Library/Application Support/oxilog/settings.ron`
- Linux: `$XDG_DATA_HOME/oxilog/settings.ron` lub domyślnie `~/.local/share/oxilog/settings.ron`
- Windows: `%APPDATA%\oxilog\settings.ron`

Przy pierwszym uruchomieniu, gdy tego pliku nie ma, program przejmuje ustawienia z wcześniejszej wersji (`app.ron` w tym samym katalogu, na Windows w `data\app.ron`). Nie przejmuje układu podokien trybu jednookienkowego, bo ten tryb ma teraz ramki. Pliku `app.ron` nie zmienia.

Wygląd wybierasz w menu **Okno → Wygląd** (na Windows i Linuksie pozycje **Wygląd: …** w menu Okno). **Jasny** i **Ciemny** działają niezależnie od systemu. Na macOS jest też **Systemowy** (domyślny), który podąża za jasnym lub ciemnym motywem systemu, także po jego zmianie w trakcie pracy. Na Windows i Linuksie domyślny jest **Jasny**. Zmiana obejmuje od razu wszystkie okna, a wybór jest zapisywany w `settings.ron` (`theme: Dark`). Natywne menu macOS i systemowe okna wyboru pliku zostają w motywie systemu.

Przy otwarciu logu program przywraca ostatnio używany w nim Profil QSO. Zapamiętuje go w ustawieniach tej kopii programu. Log otwierany pierwszy raz oraz log, z którego usunięto zapamiętany profil, otwiera się bez aktywnego profilu. W trybie multi-op nadal trzeba wybrać operatora.

`settings.ron` jest plikiem tekstowym w formacie RON. Możesz go edytować po zamknięciu programu, np. zmienić nazwę stanowiska na `station_name: "RUN1"`. Warto wcześniej zachować kopię pliku. Brakujące pola przyjmują wartości domyślne. Jeśli plik ma błąd składni, program uruchomi się z ustawieniami domyślnymi.

Hasła, klucze i tokeny serwisów są w `settings.ron` zaszyfrowane losowym kluczem tej kopii programu. Chroni to przed odczytem samego pliku ustawień, ale nie przed kimś, kto ma też plik klucza: klucz jest w tym samym katalogu danych, więc kopia całego katalogu zawiera i hasła, i klucz.

Kolumny tabel w oknach **Log**, **Last QSO** i **Łączności dyplomu** wybierasz w menu, które otwiera prawy przycisk myszy na nagłówku tabeli. Każde z tych okien ma własny wybór.

- Menu ma wszystkie dane QSO, które program obsługuje, w grupach: Łączność, Korespondent, Potwierdzenia i wysyłka, Operator i Profil QSO, Wymiana w zawodach. Zmiana działa od razu, a menu zostaje otwarte. Zamyka je Esc albo kliknięcie obok.
- Kolejność kolumn jest stała, taka jak w menu. Co najmniej jedna kolumna zostaje wybrana.
- Domyślnie Log pokazuje czas UTC, znak, częstotliwość, pasmo, emisję, RST nadany i odebrany, lokator, imię i QTH korespondenta, operatora, znak i lokator stacji oraz Profil QSO. Łączności dyplomu mają te same kolumny co Log. Last QSO pokazuje czas UTC, znak, pasmo, emisję, operatora i Profil QSO. **Przywróć domyślne** na końcu menu wraca do tych kolumn i do domyślnych szerokości w danym oknie.
- Szerokość kolumny zmieniasz, przeciągając jej prawą krawędź w nagłówku, w granicach od 40 do 1000 pikseli. Kolumna trzyma potem tę szerokość także po zmianie rozmiaru okna, a wolne miejsce biorą pozostałe. Dwuklik na krawędzi przywraca domyślną szerokość tej kolumny. Ukryta kolumna pamięta swoją szerokość.
- Ukrycie kolumny, według której posortowany jest Log albo Łączności dyplomu, przywraca w tym oknie sortowanie od najnowszych QSO.
- W trybie Contest obowiązuje ten sam wybór, a numer nadany, numer odebrany, wymiana nadana i wymiana odebrana są zawsze widoczne na końcu obu tabel.
- Wybór i szerokości są wspólne dla wszystkich logów i zapisane w `settings.ron` w polu `columns`. Nieznaną nazwę kolumny i niedozwoloną szerokość program pomija i zapisuje ostrzeżenie w Dzienniku.

Okno Ustawień ma siedem kart: Ogólne (język, tryb okien, nazwa stanowiska, multi-op, internet, WSJT-X), Profile QSO, Radio, Cluster, Pasma i emisje, Komunikaty i Serwisy.

Karta **Pasma i emisje** w Ustawieniach zawiera u góry emisje w grupach CW, Fonia i Cyfrowe. Zaznaczone są na liście emisji w New QSO w zawodach, których definicja nie podaje emisji. Filtra Band Mapy karta nie zmienia. Na początku zaznaczone są CW, SSB, AM, FM, FT8, FT4, RTTY, PSK31, JT65, Q65 i MSK144. Odznaczenie emisji nie zmienia zapisanych QSO, importu ani eksportu, a QSO w tej emisji nadal można zapisać.

Pod emisjami na tej samej karcie jest tabela granic pasm od 160 m do 2 m. Każde pasmo ma cztery częstotliwości w kHz: początek pasma, koniec CW (początek emisji cyfrowych), koniec cyfrowych (początek fonii) i koniec pasma. Dwie równe sąsiednie wartości oznaczają, że pasmo nie ma danego segmentu, np. fonii na 30 m. Wartości domyślne są dla 1. Regionu IARU, a przycisk **Przywróć domyślne** wraca do nich na wszystkich pasmach.

- Z tabeli program ustala emisję spotów i to, które spoty pokazuje (zob. [DX Cluster](#dx-cluster)). Band Mapa sięga od początku do końca pasma z tabeli.
- Domyślnie 40 m kończy się na 7200 kHz, więc spotu na 7225 kHz nie widać. Po wpisaniu 7300 pojawia się od razu.
- Zmiana działa po wpisaniu poprawnych wartości. Czerwona ramka pokazuje błędne pole; do czasu poprawki obowiązują poprzednie granice.
- Granice nie zmieniają pasma QSO, zapisu, importu ani eksportu: QSO na 7225 kHz nadal zapisuje się na 40 m. Pasma spoza tabeli nie mają granic.

## Log na serwerze PostgreSQL

Log może być w pliku albo w bazie PostgreSQL, z której korzysta kilka komputerów. Łączności z innych komputerów pojawiają się same, a przy utracie sieci program zapisuje nowe QSO na dysku i wysyła je po jej powrocie. Założenie bazy, szyfrowanie, praca kilku komputerów, tryb offline i kopia zapasowa: [docs/postgresql.md](docs/postgresql.md).

## Pomoc i lista zmian

**Pomoc → Pomoc** pokazuje treść `docs/README.md`, a **Pomoc → Lista zmian** treść `CHANGELOG.md`. Oba dokumenty są wbudowane w program przy kompilacji, więc działają bez internetu i bez otwartego logu, ale zmianę w pliku widać dopiero po ponownym zbudowaniu programu.

- Okna są osobnymi oknami systemowymi w obu trybach okien i mogą być otwarte jednocześnie.
- Program otwiera z dokumentów tylko adresy `http` i `https`. Odnośniki do innych plików działają na GitHubie, ale w programie zapisują jedynie ostrzeżenie w Dzienniku, więc w tych dokumentach trzeba podawać pełne adresy.
- Obrazy nie są wyświetlane, widać tylko ich opis.

## Dziennik programu

Program zbiera komunikaty bieżącej sesji w dzienniku: błędy (ERROR), ostrzeżenia (WARN), informacje (INFO) i, po uruchomieniu z `--debug`, komunikaty diagnostyczne (DEBUG), np. wyniki sprawdzania znaków w callbookach. Odczyty stanu radia nie mają wpisów. Każdy komunikat z paska stanu trafia też do dziennika, a pasek nadal pokazuje ostatni komunikat.

- Każdy wpis jest wypisywany na konsolę (standardowe wyjście błędów), np. `2026-12-19T12:34:56Z WARN  wsjtx: …`. Zbudowany program (release) na Windows nie otwiera okna konsoli, więc wpisy są tam widoczne w oknie Dziennik.
- **Pomoc → Dziennik** otwiera okno dziennika. Zawsze jest to osobne okno systemowe, także w trybie jednookienkowym, i działa bez otwartego logu. Lista **Pokaż od poziomu** ukrywa wpisy poniżej wybranego poziomu, np. WARN pokazuje WARN i ERROR.
- Pobieranie danych z internetu (CTY, Big CTY, indeksy K i A, SFI) ma wpisy ze źródłem `online`: INFO przy każdej próbie i po aktualizacji, WARN po błędzie (z przyczyną i czasem następnej próby) albo nieudanym zapisie kopii. Przy starcie każdy zbiór dostaje jeden wpis o wczytanej kopii, jej braku albo uszkodzeniu. Szczegóły w sekcji „Dane z internetu”.
- Połączenia mają wpisy przy zmianie stanu, nie przy każdej próbie:
  - DX Cluster (źródło `cluster`): łączenie, połączenie, rozłączenie przez operatora (INFO); utrata połączenia, nieudane łączenie i brak znaku do logowania (WARN);
  - radio (`rig`, z opisem `rigctld host:port` albo `Hamlib <producent> <model> (<numer>) <urządzenie>`): włączenie i wyłączenie sterowania, połączenie, załadowanie biblioteki Hamlib i wyłączenie pamięci podręcznej `rigctld` (INFO); utrata, nieudane łączenie, brak biblioteki Hamlib przy połączeniu bezpośrednim, odrzucone `\set_cache 0` i odrzucone nadawanie CW (WARN);
  - WSJT-X (`wsjtx`): nasłuch na porcie i wyłączenie (INFO), nieudane otwarcie portu (ERROR z przyczyną).
- Log na serwerze (źródło `PostgreSQL`): połączenie, rozłączenie i odzyskanie połączenia (INFO), jego utrata z przyczyną, raz na przerwę (WARN), i wynik sprawdzenia połączenia (DEBUG); przejście w tryb offline (WARN) i powrót (INFO), liczba QSO wysłanych z bufora (INFO), każde odrzucone QSO i odtworzony Profil QSO (WARN), błąd lokalnej kopii (ERROR); zapis QSO do bufora, nieudane próby połączenia i zmiany z innych stacji (DEBUG).
- Spoty (źródło `app`): każdy spot przekazany serwerowi DX Cluster (INFO) i każdy, którego nie udało się przekazać (ERROR), ze znakiem, częstotliwością i nazwą serwera.
- LoTW (źródło `services`): stan TQSL przy pierwszym sprawdzeniu w sesji i przy każdej zmianie (INFO z wersją, sposobem użycia i liczbą lokalizacji albo ERROR z przyczyną, gdy TQSL nie da się użyć), liczba podpisanych QSO dla każdej lokalizacji (INFO), brakujący zestaw danych stacji z liczbą QSO i każde inne QSO odrzucone przed podpisem (WARN); na Windows kod wyjścia `tqsl` z jego znaczeniem.
- VUCC: lokator QSO, którego nie ma w potwierdzeniu LoTW (WARN, źródło `services`), i nieudany odczyt danych do dyplomu (ERROR, źródło `app`).
- Praca programu: start z wersją, katalogiem danych i trybem pracy, zamknięcie (`app`); przy starcie także pełna ścieżka odczytanego pliku ustawień albo informacja o ustawieniach domyślnych, gdy pliku nie ma (INFO) lub nie da się go odczytać (WARN z przyczyną, przy błędzie składni z wierszem i kolumną) (`app`); przejście do trybu Contest z nazwą zawodów i profilu, powrót do Standard i nieudane przywrócenie sesji zawodów jako WARN (`mode`); zmiana aktywnego Profilu QSO i operatora sesji (`session`).
- Nieoczekiwany błąd programu (panika wątku) daje wpis ERROR ze źródłem `panic` z opisem, nazwą wątku i miejscem błędu.
- Wpisy nie zawierają haseł ani loginów do clustera.

Przykład:

```
2026-12-20T09:00:00Z INFO  app: OxiLog 0.1.0 uruchomiony; katalog danych: /Users/op/Library/Application Support/oxilog; tryb Standard
2026-12-20T09:00:01Z INFO  cluster: Łączenie z clusterem DX Summit (dxc.example.org:7300)
2026-12-20T09:00:02Z INFO  cluster: Połączono z clusterem DX Summit (dxc.example.org:7300)
2026-12-20T09:00:02Z WARN  rig: Nie można połączyć z radiem (rigctld 127.0.0.1:4532); ponawiam
2026-12-20T09:00:03Z ERROR wsjtx: Nie można otworzyć portu UDP 2237 dla WSJT-X: Address already in use
2026-12-20T09:05:00Z INFO  mode: Tryb Contest: zawody CQ WW DX CW, profil "CQ WW"
```

- Dziennik trzyma do 5000 ostatnich wpisów tylko w pamięci. Nie jest zapisywany w żadnym pliku i znika po zamknięciu programu.

## Dane z internetu (indeks K, A i SFI)

Okno Mapa pokazuje w prawym dolnym rogu planetarny indeks K (Kp), dobowy planetarny indeks A (Ap) i strumień słoneczny 10,7 cm (SFI), np. „K 2.3 · A 6 · SFI 145”. Liczby zawsze mają kropkę dziesiętną, niezależnie od języka i ustawień regionalnych systemu. Dane pochodzą z NOAA Space Weather Prediction Center (domena publiczna, bez klucza ani rejestracji):

- Kp: `https://services.swpc.noaa.gov/products/noaa-planetary-k-index.json`
- SFI: `https://services.swpc.noaa.gov/json/f107_cm_flux.json`
- Ap: `https://services.swpc.noaa.gov/text/daily-geomagnetic-indices.txt` (ostatnia pełna doba UT; wiersz bieżącej doby jest jeszcze niepełny)

Program pobiera je w tle co 15 minut, żeby nowy K był widoczny tuż po końcu 3-godzinnego okresu. Po nieudanej próbie ponawia ją po 5 i 15 minutach, bez okien z błędami. Ostatnie dane zapisuje w katalogu `cache` obok `settings.ron` (np. `~/Library/Application Support/oxilog/cache/space-weather.json`). Bez sieci korzysta z ostatniej kopii.

Każda wartość jest ważna tylko przez określony czas. Po nim znika z mapy (bez dopisku „nieaktualne”), a gdy nieważne są wszystkie trzy, napisu nie ma:

| Wartość | Ważna od | Ważna do |
|---|---|---|
| K | początku 3-godzinnego okresu | 3 h 30 min po jego końcu |
| A | początku doby UT | 27 h po końcu tej doby |
| SFI | pomiaru | 26 h po pomiarze (pomiary są tylko około 17–22 UTC) |

**Pogoda kosmiczna w QSO.** Przy zapisie w New QSO i z WSJT-X program dopisuje do łączności wartości ważne w chwili QSO jako `SFI`, `K_INDEX` i `A_INDEX`. ADIF wymaga liczb całkowitych, więc Kp 2.67 zapisuje się jako 3, a SFI 145.4 jako 145. QSO z WSJT-X z czasem sprzed ważności bieżących danych dostaje tylko te wartości, które podał WSJT-X; pole z rekordu WSJT-X ma zawsze pierwszeństwo. Import ADIF przenosi te pola z pliku, ale niczego nie dopisuje. Edycja QSO je zachowuje. Z `--debug` Dziennik podaje przy każdym zapisie dopisane i pominięte pola, np. `Space weather for QSO with DL1ABC 2026-12-21T13:05:00Z: SFI=145, A_INDEX=6; skipped K_INDEX`.

Zapytania zawierają tylko adres i nagłówek `User-Agent: OxiLog/<wersja>`. Nie ma w nich znaku, lokatora, nazwy stanowiska ani innych danych z logu i Ustawień.

Pobieranie wyłącza się w Ustawieniach, na karcie Ogólne, polem „Pobieraj dane z internetu”. Po wyłączeniu program nie łączy się z żadnym serwerem i korzysta tylko z lokalnej kopii. Przy pierwszym połączeniu zapora systemu (np. Little Snitch, zapora Windows) może zapytać o zgodę.

Każdą próbę pobrania i jej wynik widać w Dzienniku programu (źródło `online`), np.:

```
2026-12-21T09:00:00Z INFO  online: Downloading: space weather (K, A, SFI)
2026-12-21T09:00:01Z INFO  online: Updated space weather (K, A, SFI): K 1 (2026-12-18T18:00:00Z), A 6 (2026-12-20), SFI 86 (2026-12-17T22:00:00Z); copy saved
2026-12-21T12:31:00Z INFO  online: Space weather K_INDEX expired (period ended 2026-12-21T09:00:00Z)
2026-12-21T09:00:01Z WARN  online: Downloading CTY failed: <przyczyna>. Next attempt: 2026-12-21T09:05:01Z
```

Przy starcie Dziennik ma wpis o kopii każdego zbioru, np. `Wczytano kopię CTY z 2026-12-18T10:00:00Z`, `Brak lokalnej kopii Big CTY` albo WARN `Lokalna kopia CTY jest nieczytelna`. Po wyłączeniu pobierania wpisów o próbach nie ma. Pośrednie kroki pobierania Big CTY (strona wydania, archiwum) są widoczne tylko z `--debug`.

W wersji debug zmienna `OXILOG_ONLINE_INTERVAL_S` (sekundy, co najmniej 10) skraca odstęp odświeżania, do ręcznego sprawdzania.

## Lista krajów DXCC

Kraj DXCC, kontynent i strefy CQ/ITU program ustala ze znaku według listy Country Files (Jim Reisert, AD1C, https://www.country-files.com/): w trybie Standard według Big CTY, w trybie Contest według CTY. Listy są na licencji MIT: kopia pliku musi mieć dołączoną notę o prawach autorskich. Kopie testowe są w `crates/core/testdata/cty.csv` i `crates/core/testdata/big-cty.csv`, noty w plikach `*.LICENSE.txt` obok. Kraje tylko dla dyplomu WAE (wiersze z `*`, np. Sycylia) program traktuje jako część kraju DXCC.

Program pobiera obie listy niezależnie co 7 dni (gdy włączone jest „Pobieraj dane z internetu”): CTY z `https://www.country-files.com/cty/cty.csv` do kopii `cache/cty.json`, a Big CTY z archiwum najnowszego wydania do kopii `cache/big-cty.json`. Plik, z którego da się odczytać mniej niż 300 krajów, jest odrzucany i zostaje poprzednia kopia. Bez listy bieżącego trybu (np. pierwsze uruchomienie bez sieci) QSO zapisuje się bez kraju, a okno DXCC informuje, że ta lista jest niedostępna. Okno DXCC pokazuje nazwę używanej listy, a zmiana listy po przełączeniu trybu trafia do Dziennika programu. Szczegóły, w tym pomiar czasu wyszukiwania w obu listach, opisuje [docs/zrodla-danych-dxcc.md](docs/zrodla-danych-dxcc.md).

- **Zapis QSO:** kraj, kontynent i strefy trafiają do QSO przy zapisie. W Edycji QSO można je poprawić ręcznie.
- **Log → Przelicz DXCC:** uzupełnia kraj w QSO, które go nie mają (np. zapisanych bez listy albo zaimportowanych). Ręcznych poprawek nie zmienia. Raport podaje liczbę uzupełnionych QSO i QSO bez kraju (np. `/MM`, `/AM`).
- **Okno DXCC** (menu Okno → DXCC): kraj i strefy dla znaku z New QSO, tabela pasm × CW/fonia/cyfrowe (· brak QSO, ○ zrobione, ◉ potwierdzone), wyróżnienie nowości (nowy kraj, pasmo, grupa emisji, strefa CQ, referencje SOTA/POTA/WWFF/IOTA). Potwierdzenie to LoTW albo karta QSL; eQSL liczy się po zaznaczeniu „Licz eQSL jako potwierdzenie”.
- **Reguła dopasowania w oknie DXCC:** wiersz „Country Files: …” pod krajem i strefami mówi, skąd pochodzi wynik:
  - pełny znak: wyjątek z listy, np. `KL7AR`, który Country Files przypisuje USA, ze strefami CQ 4 i ITU 7;
  - prefiks, np. `KL` dla `KL7`;
  - prefiks z części znaku łamanego, np. `DL` dla `DL/SP9ABC/P`.

  Gdy pełny znak wskazuje inny kraj niż sam prefiks, wiersz podaje też kraj z prefiksu (dla `KL7AR`: Alaska). To tylko informacja: zapisane QSO dostaje kraj i strefy z reguły pokazanej jako wynik. Znaki z `/MM` i `/AM` nie dostają kraju DXCC, także gdy lista ma dla nich wpis pełnego znaku. Jeśli rzeczywiste QTH korespondenta w czasie łączności było inne, popraw kraj i strefy QSO w Edycji QSO. Przelicz DXCC nie zmienia takiej poprawki.
- **Nowości w Clusterze i na Band Mapie (tryb Standard):** czerwony oznacza brak pasującego QSO, pomarańczowy QSO bez potwierdzenia. W Clusterze kolor tekstu znaku DX dotyczy kraju, kolor częstotliwości kraju na paśmie spotu, a kolor emisji kraju na tym paśmie w grupie CW, fonia lub cyfrowe. Kolor tekstu SOTA dotyczy szczytu na dowolnym paśmie. Na Band Mapie kolor ma podpis stacji.
- **Mapa:** bez lokatora korespondenta mapa zaznacza środek kraju ze znaku, a azymut na mapie i w New QSO zaczyna się od „≈”.

## Dyplomy

**Dyplomy → Dyplomy** (menu między Contest a Okno) otwiera zestawienie postępu w programach dyplomowych, a gdy okno jest już otwarte, przenosi je na wierzch. Okno jest zawsze osobnym oknem systemowym, także w trybie jednookienkowym, i jest dostępne tylko przy otwartym logu. Nie należy do układów trybu pracy, więc zostaje otwarte przy przejściu do trybu Contest i z powrotem. Po lewej jest lista dyplomów (DXCC, WAZ, WAC, WAS, VUCC, SOTA, POTA, WWFF, IOTA) z liczbą zrobionych podmiotów (dla DXCC, WAZ, WAC i WAS „zrobione / wszystkie”), po prawej szczegóły wybranego. Dokładne reguły liczenia każdego dyplomu opisuje [docs/awards.md](docs/awards.md). Liczby pochodzą z QSO w logu i odświeżają się po zapisie, edycji, imporcie i potwierdzeniach.

- **Oznaczenia:** w każdym dyplomie poza VUCC komórka pasma ma litery grup emisji: C (CW), D (Data), P (Phone), w kolejności C, D, P. Kolor litery to stan: zielony oznacza potwierdzone, pomarańczowy zrobione bez potwierdzenia. `.` oznacza brak łączności na paśmie. Pod podsumowaniem jest legenda tych oznaczeń.
- **Potwierdzenie:** zależy od dyplomu. WAZ uznaje LoTW, kartę QSL i eQSL, pozostałe dyplomy tylko LoTW i kartę QSL. Ustawienie „Licz eQSL” w oknie DXCC nie wpływa na dyplomy. Wiersz „Potwierdzenia:” w nagłówku szczegółów pokazuje, co uznaje wybrany dyplom.
- **Pasma:** każdy dyplom poza VUCC ma stały zestaw kolumn (DXCC, WAZ, WAC, WAS i IOTA 160M–6M, SOTA, POTA i WWFF 160M–70CM). Pasma spoza zestawu, na których są łączności, dochodzą jako dodatkowe kolumny.
- **DXCC:** pełna lista aktualnych krajów z `cty.csv` (bez usuniętych), posortowana po prefiksie, z kolumnami Prefiks, Kraj i Kont. Przełącznik Mix / CW / Fonia / Cyfrowe działa jak filtr: przy CW komórki pokazują tylko literę C, a przy Mix wszystkie litery. „Ukryj nierobione” chowa kraje bez QSO w wybranej grupie, a pole szukania filtruje po prefiksie i nazwie. Pod tabelą jest stałe podsumowanie: liczba różnych krajów per pasmo w wierszach CW, Data, Phone i Mix, każdy jako wkd (zrobione) i cfd (potwierdzone). Kolumna Razem liczy różne kraje na wszystkich pasmach, a nie sumę wiersza. Podsumowanie nie zależy od filtrów.
- **WAZ, WAC i WAS:** działają jak DXCC (pełna lista, przełącznik grupy, ukrycie nierobionych, szukanie, podsumowanie):
  - WAZ: 40 stref CQ ze strefy zapisanej w QSO;
  - WAC: 6 kontynentów (AF, AS, EU, NA, OC, SA) z kontynentu w QSO. Antarktyda (AN) się nie liczy;
  - WAS: 50 stanów z pola stanu w QSO z USA, Alaską i Hawajami. DC liczy się jako Maryland. Nagłówek pokazuje liczbę QSO z USA bez rozpoznanego stanu.
- **VUCC:** różne lokatory korespondentów (cztery znaki) osobno w kategoriach od 50 MHz do 241 GHz i w Satellite, z liczbą zrobionych (WKD) i potwierdzonych (CFD), progiem i następnym wyróżnieniem. Kliknięcie kategorii pokazuje jej lokatory na mapie i na liście. Mapę przybliża kółko myszy, przesuwa przeciągnięcie, a dwuklik poza zrobionymi lokatorami pokazuje znów wszystkie. Liczy się lokator zapisany w QSO, a potwierdza go LoTW albo karta. Wynik jest wstępny, bo obejmuje QSO ze wszystkich własnych QTH. Nagłówek podaje też liczbę QSO bez potrzebnych lokatorów.
- **SOTA, POTA, WWFF i IOTA (dyplomy referencyjne):** tylko zrobione referencje, z kolumnami Referencja, QSO (liczba łączności), Pierwsza (data pierwszego QSO) i pasmami. Pole szukania filtruje po referencji, osobno w każdym dyplomie. Pod tabelą jest podsumowanie liczby różnych referencji per pasmo w wierszach CW, Data, Phone i Mix z kolumną Razem. Nagłówek pokazuje liczniki:
  - SOTA: szczyty, asocjacje (część przed „/”) i regiony (część przed „-”);
  - POTA: parki i programy (część przed „-”, np. `SP`). QSO z kilkoma parkami (`SP-0001,SP-0002`) liczy się w każdym z nich;
  - WWFF: obszary i programy (np. `SPFF`);
  - IOTA: wyspy i kontynenty (np. `EU`).

### Mój znak

Lista **Mój znak** nad dyplomami ma pozycję „wszystkie” i własne znaki z QSO w logu. Po wyborze znaku wszystkie dyplomy i mapa VUCC obejmują tylko QSO zrobione pod nim.

- Znak pochodzi z Profilu QSO, a w QSO bez profilu ze znaku stacji zapisanego w QSO. Znak nadpisany w QSO z profilem ma pierwszeństwo.
- SP8ABC i SP8ABC/P to osobne pozycje.
- Wybór nie zmienia okien DXCC i Log ani oznaczeń spotów. Po otwarciu innego logu wraca do „wszystkie”.

### Łączności dyplomu

Okno **Łączności dyplomu** pokazuje QSO, które liczą się do wybranego podmiotu. Otwierasz je z okna Dyplomy:

- **Wszystkie pasma:** kliknij opis zrobionego podmiotu (np. prefiks albo nazwę kraju, strefę, referencję).
- **Jedno pasmo:** kliknij dwukrotnie litery w kolumnie pasma. Okno pokazuje wszystkie emisje na tym paśmie, także gdy w Dyplomach wybrana jest jedna grupa.
- **VUCC:** kliknij dwukrotnie zrobiony lokator na mapie albo na liście pod nią. Okno pokazuje QSO z tym lokatorem na paśmie wybranej kategorii, a w kategorii Satellite łączności satelitarne.

Okno ma tabelę i filtry jak Log oraz filtr własnego znaku i filtr podmiotu, np. „DXCC: 1A Sov Mil Order of Malta”. Przycisk × usuwa sam podmiot, a **Wyczyść filtry** wszystkie filtry, i wtedy widać cały log. Kolejny wybór w Dyplomach ustawia podmiot, pasmo i znak wybrany w Dyplomach, a pozostałe filtry czyści. Filtry nie zmieniają okna Log. W trybie Contest okno nadal obejmuje QSO ze wszystkich profili. Dwuklik na QSO otwiera Edycję QSO.

Jest to zawsze osobne okno systemowe, bez pozycji w menu. Zamyka się razem z logiem, a po uruchomieniu programu jest zamknięte. Program pamięta jego położenie, kolumny i szerokości.

### Eksport SOTA CSV

**Dyplomy → Eksportuj SOTA CSV…** zapisuje łączności SOTA do pliku CSV w formacie V2, który przyjmuje baza SOTA (sotadata.org.uk) przy wgrywaniu wielu łączności naraz. Polecenie działa przy otwartym logu.

1. Okno pyta o zakres: cały log albo QSO widoczne w oknie Log po bieżących filtrach.
2. Okno zapisu proponuje nazwę `<nazwa logu>-sota-RRRR-MM-DD.csv` (data UTC). Anulowanie nie tworzy pliku.
3. Plik obejmuje QSO z zakresu, które mają własny szczyt (`MY_SOTA_REF` z profilu albo nadpisany w QSO), szczyt korespondenta (`SOTA_REF`) albo oba. Aktywacje, łowy i łączności S2S są w jednym pliku, w kolejności czasu.

Plik nie ma nagłówka. Każdy wiersz to jedno QSO zakończone CR LF, z 10 polami po przecinku: `V2`, własny znak, własny szczyt, data `DD/MM/YY`, czas UTC `HHMM`, pasmo, emisja, znak korespondenta, szczyt korespondenta i notatka. Przykład aktywacji, łowu i S2S:

```
V2,SP9ABC/P,SP/BZ-001,20/12/26,1202,7.032MHz,CW,G4ELZ,,"Dave, PSE QSL direct"
V2,SP9ABC,,20/12/26,1300,14.062MHz,CW,OK1ABC/P,OK/KR-001,
V2,SP9ABC/P,SP/BZ-001,20/12/26,1407,7MHz,CW,DL0DAN/P,DM/BW-019,
```

- **Pasmo:** częstotliwość w MHz z kropką, z 1–3 miejscami po kropce (`7.0MHz`, `14.062MHz`, `145.5MHz`). QSO bez częstotliwości dostaje wartość z listy SOTA (`2M` → `144MHz`, `70CM` → `432MHz`), a pasmo spoza listy dostaje swoją dolną granicę (`4M` → `70.0MHz`).
- **Emisja:** CW (także CWR), SSB (także USB i LSB), FM, AM, DV (fonia cyfrowa: DIGITALVOICE, DSTAR, DMR, C4FM, FREEDV, M17), Other (ATV, SSTV, FAX i ogólne PHONE, bo nie wiadomo, czy to SSB, czy FM) i Data (wszystkie inne emisje cyfrowe, np. FT8 i RTTY).
- **Notatka:** komentarz QSO (pole Komentarz w New QSO i Edycji QSO, ADIF `COMMENT`). Cudzysłów zmienia się w apostrof, a znak nowej linii w spację. Notatka z przecinkiem albo tabulatorem jest w cudzysłowie.
- **Pominięte QSO:** QSO bez własnego znaku stacji (np. zaimportowane bez Profilu QSO) i QSO ze spacją w znaku nie trafiają do pliku. Komunikat po zapisie podaje liczbę zapisanych i pominiętych QSO. Gdy w zakresie nie ma QSO SOTA, pliku nie ma, a pasek stanu to mówi.
- **Aktywacja w kilku dniach UTC:** baza SOTA traktuje cały plik jako jedną aktywację. Gdy ten sam własny szczyt ma QSO w kilku dniach UTC, program po zapisie ostrzega o tym, podając szczyt i daty. Przed wysłaniem trzeba wtedy podzielić plik na dni. QSO bez własnego szczytu między QSO z tego samego szczytu też przerywa aktywację w rozumieniu SOTA. Program nie przestawia QSO w pliku.
- **Błąd zapisu** pokazuje przyczynę, a niepełnego pliku nie ma.

Wpisy w Dzienniku mają źródło `sota`. Komunikat o zapisie, ostrzeżenie o kilku dniach i błąd zapisu są przetłumaczone, tak jak na pasku stanu. Każde pominięte QSO ma wpis WARN po angielsku, np. `SOTA export skipped QSO with DL1ABC 2026-12-20T12:02:00Z: no station callsign`. Treść notatek nie trafia do Dziennika.

## Pasmo i częstotliwość QSO

New QSO i Edycja QSO przyjmują tylko pasma ADIF z jednostką, np. `20M` albo `70CM`; wielkość liter nie ma znaczenia. Program nie poprawia wpisanego pasma: `20` albo `11M` blokuje zapis z komunikatem o nieznanym paśmie. Częstotliwość z innego pasma niż podane też blokuje zapis. Częstotliwość spoza wszystkich pasm ADIF, np. 27205 kHz, można zapisać bez pasma. Pasma w plikach ADIF program poprawia sam ([Import i eksport ADIF](#import-i-eksport-adif)).

## Propagacja, odbiór i lokatory graniczne

W New QSO (układ Standard) sekcja „Propagacja i odbiór” ma propagację, satelitę, częstotliwość i pasmo odbioru oraz lokatory graniczne korespondenta. Te same pola są w Edycji QSO.

- **Propagacja:** wybiera się ją z listy kodów ADIF, a w New QSO można też wpisać kod z klawiatury, np. `SAT`. Łączność satelitarna potrzebuje propagacji SAT i nazwy satelity.
- **Odbiór:** częstotliwość odbioru podaje się w kHz. W New QSO ustawia ona pasmo odbioru. Częstotliwość z innego pasma niż podane pasmo odbioru blokuje zapis.
- **Lokatory graniczne:** dwa pola o wspólnej krawędzi albo cztery o wspólnym narożniku, po przecinku, np. `JO90,JO91`. Lista musi zawierać lokator korespondenta, jeśli jest wpisany.
- **Po zapisie QSO** propagacja, satelita, częstotliwość i pasmo odbioru zostają na następną łączność, a lokatory graniczne znikają. Nagłówek zwiniętej sekcji pokazuje ustawione wartości. Wybranie spotu czyści całą sekcję.
- **W układzie Contest** sekcji nie ma, a jej wartości nie trafiają do QSO.

Lokatory graniczne własnej stacji (`MY_VUCC_GRIDS`) wpisuje się w Profilu QSO. QSO dziedziczą je tak jak własny lokator. Gdy profil ma też lokator, lista musi go zawierać.

Zmiana pól tej sekcji nie oznacza QSO jako zmienionego po wysłaniu do Club Log, bo Club Log ich nie dostaje.

## Potwierdzenia QSL

W Edycji QSO są pola potwierdzeń LoTW, eQSL i karty QSL: „otrzymane” i data (RRRR-MM-DD; pusta oznacza dzisiejszą).

Niżej są dane własnej karty, czyli wysyłanej do korespondenta:

- **Wysłanie karty QSL:** „niewysłana” (tak zaczyna każde nowe QSO), „poproszono o kartę”, „w kolejce do druku”, „wysłana” albo „nie wysyłać”. Datę ma tylko karta „wysłana”; pusta oznacza dzisiejszą (UTC), a zmiana na inny stan ją usuwa.
- **Droga wysłania karty:** „biuro”, „direct” albo „elektronicznie”.
- **Manager QSL:** znak albo dowolny tekst.

Drogę i managera można wpisać przed wysłaniem karty. Własna karta nie potwierdza QSO i nie zmienia stanów wysłania do LoTW, eQSL i Club Log.

### Druk naklejek na karty

Naklejki drukuje się z kart, które w Edycji QSO mają stan „w kolejce do druku”. **QSL → Drukuj karty…** otwiera okno „Drukuj karty QSL”, które nie blokuje logowania w New QSO.

- **Lista kart:** jedna pozycja to łączności o tym samym znaku, managerze, drodze, znaku stacji i własnym lokatorze. Na początku wszystkie są zaznaczone. Pole „Droga” ogranicza listę i wydruk, np. do biura.
- **Naklejka:** znak korespondenta, manager („via”), do 5 łączności (data, czas UTC, pasmo, emisja, raport nadany), znak stacji, lokator i potwierdzenie łączności dwustronnej („Confirming our 2-way QSO”). Dalsze łączności trafiają na następną naklejkę. „TNX QSL” jest na niej wtedy, gdy ze wszystkich jej łączności masz już kartę, a w przeciwnym razie „PSE QSL”.
- **Kod QR:** przełącznik obok pola „Droga”, na początku wyłączony. Dodaje na naklejce kod z nadawcą, managerem, odbiorcą i łącznościami, w formacie programu [QSL_QR_Label](https://github.com/DM2PF/QSL_QR_Label). Naklejka z kodem mieści najwyżej 3 łączności, a mała naklejka mniej. Gdy kod się nie mieści, np. przy bardzo długim managerze, naklejka ma same teksty, a okno podaje liczbę takich naklejek. Kod to zwykły tekst, więc aparat telefonu może go nie pokazać; użyj wtedy aplikacji do skanowania kodów. Według autora QSL_QR_Label takie karty stosuje się na razie tylko w Niemczech i oddaje do biura osobno, więc przed wysłaniem zapytaj w swoim biurze.
- **Podgląd:** kliknij pozycję listy, żeby zobaczyć w prawym górnym rogu jej naklejkę, taką jak na wydruku. Kliknięcie nie zmienia wyboru do druku. Gdy pozycja ma kilka naklejek, przechodzą między nimi przyciski „Poprzednia” i „Następna”.
- **Arkusz:** Avery L7160 (A4, 3 × 7 naklejek 63,5 × 38,1 mm) albo „Własny (A4)” z wymiarami w milimetrach. Naklejka musi mieć co najmniej 40 × 20 mm.
- **Napoczęty arkusz:** kliknij na rysunku pierwszą wolną naklejkę.
- **Strona próbna:** drukuje same obrysy naklejek. Wydrukuj ją na zwykłym papierze i przyłóż do arkusza. Różnicę popraw w polach „Przesuń w prawo” i „Przesuń w dół” (od -20 do 20 mm; wartość ujemna przesuwa w lewo albo w górę).

**Drukuj…** na macOS otwiera systemowe okno drukowania z podglądem, zawsze w skali 100%. Na Windows i Linuksie otwiera PDF w domyślnym programie: wybierz tam papier A4 i **skalę 100%** (rzeczywisty rozmiar), bo dopasowanie do strony przesuwa naklejki. Plik PDF jest w katalogu tymczasowym, a program usuwa go przy zamknięciu.

Potem okno pyta, czy oznaczyć wydrukowane karty jako wysłane. **Oznacz jako wysłane** ustawia stan „wysłana” z dzisiejszą datą (UTC), a **Zostaw w kolejce** niczego nie zmienia, np. gdy papier się zaciął.

### Import potwierdzeń

Menu **QSL** ma osobne polecenia LoTW i eQSL: wysyłkę, pobieranie i import z pliku. Wysyłka i pobieranie są nieaktywne, gdy serwis jest wyłączony, a import działa też bez konta.

**QSL → Importuj potwierdzenia LoTW z ADIF…** wczytuje plik ADIF (`.adi`, `.adif`) pobrany z LoTW (raport „QSL” z `lotwreport.adi`), a **QSL → Importuj potwierdzenia eQSL z ADIF…** plik ze skrzynki eQSL. Rekord pasuje do QSO z tym samym znakiem, pasmem (albo pasmem z częstotliwości) i grupą emisji, z czasem różnym najwyżej o 30 minut; przy kilku kandydatach wybierany jest najbliższy w czasie. Z LoTW liczą się tylko rekordy z `QSL_RCVD=Y`. Import zmienia pola potwierdzenia, a z LoTW także dane korespondenta: DXCC i strefy CQ/ITU zastępują wartości QSO (z wpisem WARN w Dzienniku), a lokator (także lokatory graniczne), stan, hrabstwo, IOTA, propagacja i satelita uzupełniają puste pola. Gdy LoTW podaje inny lokator niż QSO z kategorii VUCC, QSO się nie zmienia, a Dziennik dostaje wpis WARN ([docs/lotw.md](docs/lotw.md)). Raport podaje liczbę potwierdzonych, już potwierdzonych, pominiętych, a z LoTW też QSO ze zmienionymi danymi, oraz rekordów bez pasującego QSO. Te ostatnie z całą zawartością pokazuje przycisk **Pokaż problematyczne (N)** ([Problematyczne wpisy](#problematyczne-wpisy)), tak samo po pobraniu z LoTW i eQSL.

**eQSL.cc** (szczegóły: [docs/eqsl.md](docs/eqsl.md)). W Ustawieniach, na karcie Serwisy, włącz eQSL i wpisz login (znak konta eQSL) i hasło. QTH Nickname podaj, gdy znak ma w eQSL kilka kont. Hasło jest zaszyfrowane w pliku ustawień.

- **QSL → Wyślij oczekujące do eQSL** wysyła QSO ze stanem eQSL „do wysłania” i znakiem stacji równym loginowi, w paczkach po 250. Rekord zawiera tylko znak, datę i czas, pasmo, częstotliwość, emisję, RST nadany i propagację. Przyjęte QSO i duplikaty dostają stan „wysłane”, a odrzucone zostają z przyczyną z eQSL w raporcie. eQSL podaje w ostrzeżeniu datę, znak, pasmo i emisję bez godziny, więc dwa QSO z tym samym znakiem tego samego dnia program wysyła wtedy drugi raz, każde osobno.
- **QSL → Pobierz potwierdzenia z eQSL** pobiera skrzynkę odbiorczą od dnia ostatniego pobrania (za pierwszym razem całą) i stosuje ją jak import potwierdzeń eQSL, z datą potwierdzenia z eQSL (`EQSL_QSLRDATE`).
- eQSL przyjmuje hasło do pobrania skrzynki tylko w adresie zapytania (HTTPS). We wpisach Dziennika program zastępuje je `***` albo `<hidden>`. Z `--debug` Dziennik pokazuje liczby rekordów wysłanych, dodanych i z ostrzeżeniem oraz liczbę rekordów w pliku skrzynki, np. `eQSL: batch 1/1: sent 2, added 1, duplicate 1, rejected 0`.

**LoTW (ARRL Logbook of the World)** (szczegóły techniczne: [docs/lotw-tqsllib.md](docs/lotw-tqsllib.md)). Do wysyłki potrzebny jest zainstalowany program TQSL (ARRL TrustedQSL), który podpisuje QSO certyfikatem LoTW. OxiLog go nie zawiera. Pobieranie potwierdzeń działa bez TQSL.

- **Jak OxiLog używa TQSL:** na macOS i Linuksie ładuje bibliotekę tqsllib z instalacji TQSL. Na Windows uruchamia `tqsl.exe` z wiersza poleceń, bo biblioteka TQSL na Windows jest 32-bitowa.
- **Sprawdzone wersje:** TQSL 2.8.8 na macOS (`/Applications/TrustedQSL/tqsl.app`) i TQSL 2.5.9 z pakietu `trustedqsl` w Ubuntu 22.04 (`/usr/lib/trustedqsl/libtqsllib.so`). Na Windows wysyłka przez `tqsl.exe` i pobieranie potwierdzeń są sprawdzone z prawdziwym certyfikatem.
- **Przygotowanie w TQSL:** certyfikat znaku z kluczem prywatnym na tym komputerze i lokalizacja stacji (Station Location) dla każdego zestawu danych stacji, z którego pracujesz. Lokalizacja to znak, lokator, DXCC, strefy CQ i ITU, IOTA, a w USA, Kanadzie, Rosji, Chinach, Australii, Japonii i Finlandii także stan i powiat. OxiLog nie zmienia danych TQSL; czyta lokalizacje i certyfikaty z katalogu danych TQSL (`~/.tqsl`, na Windows `%APPDATA%\TrustedQSL`, albo katalog ze zmiennej `TQSLDIR`).
- **Ustawienia → Serwisy → LoTW:**
  - włącz LoTW i wpisz login i hasło do strony LoTW (służą do pobierania potwierdzeń);
  - hasło klucza prywatnego podaj tylko wtedy, gdy klucz w TQSL jest chroniony hasłem; to jedno hasło program stosuje do wszystkich kluczy;
  - „Katalog TQSL” wskazuje instalację TQSL. Puste pole oznacza typowe miejsca: `/Applications/TrustedQSL` (także w `~/Applications`) na macOS, `/usr/lib/trustedqsl`, `/usr/lib64/trustedqsl` i `/usr/local/lib` na Linuksie oraz `Program Files\TrustedQSL` i `Program Files (x86)\TrustedQSL` na Windows. Zmienne `OXILOG_TQSLLIB` (biblioteka) i `OXILOG_TQSL` (program `tqsl`) wskazują jedyną ścieżkę.

  Sekcja pokazuje znaleziony TQSL, tabelę lokalizacji stacji z TQSL (nazwa, znak, lokator, DXCC, strefy, IOTA, certyfikat, a gdy ma je któraś lokalizacja, także stan i powiat) oraz przyczynę, gdy wysyłka nie jest możliwa (brak TQSL, lokalizacji albo certyfikatu).
- **Dobór lokalizacji do QSO:** lokalizacji się nie wybiera. Program dobiera ją do każdego QSO według efektywnych danych stacji z logu, według reguł TQSL:
  - znak stacji QSO musi być równy znakowi lokalizacji;
  - pole ustawione w lokalizacji (lokator, DXCC, strefa CQ lub ITU, IOTA, stan, powiat) musi mieć w QSO tę samą wartość; puste pole w QSO też jest niezgodne (tu OxiLog jest ostrzejszy niż TQSL);
  - pole puste w lokalizacji pasuje do każdej wartości z QSO;
  - lokalizacja z lokatorem 6-znakowym pasuje do QSO z lokatorem 4-znakowym o tych samych pierwszych czterech znakach (np. FT8), a lokalizacja 4-znakowa nie pasuje do QSO z lokatorem 6-znakowym;
  - kody stanów porównywane są jak w TQSL, z zamianami QC→PQ i NL→NF (Kanada) oraz YR→JA i YN→JN (Rosja); pełne nazwy stanów zamiast kodów nie pasują.

  Dane stacji w Profilu QSO muszą więc odpowiadać lokalizacjom w TQSL. Dla QSO bez pasującej lokalizacji raport wysyłki podaje brakujący zestaw danych w zapisie pól TQSL, np. `CALL SP9ABC, GRIDSQUARE JO90AA, DXCC 269, CQZ 15, ITUZ 28, IOTA —`, z liczbą QSO; wystarczy dodać taką lokalizację w TQSL albo poprawić profil. QSO pasujące do kilku lokalizacji jest odrzucane z ich nazwami.
- **QSL → Wyślij oczekujące do LoTW** bierze QSO ze stanem LoTW „do wysłania” wszystkich znaków stacji. QSO bez znaku stacji pomija. Dla każdej lokalizacji podpisuje jeden plik i wysyła go do LoTW. TQSL sprawdza zgodność QSO z lokalizacją drugi raz (tryb „zgłaszaj”). QSO, które TQSL ma już w swojej bazie wysłanych, dostają stan „wysłane” jako już obecne. QSO spoza okresu certyfikatu są odrzucane z przyczyną, tak samo QSO z propagacją SAT bez nazwy satelity, z nazwą satelity bez SAT albo z satelitą, którego TQSL nie zna; reszta jest wysyłana. Gdy wysyłka kolejnego pliku się nie uda, QSO z plików już przyjętych zostają „wysłane”, a reszta „do wysłania”.
- **QSL → Pobierz potwierdzenia z LoTW** pobiera raport potwierdzeń (`lotwreport.adi`) dla wszystkich znaków konta LoTW od dnia ostatniego pobrania (za pierwszym razem wszystkie) i stosuje go jak import potwierdzeń LoTW. Błędny login lub hasło blokuje LoTW do czasu zmiany danych logowania.
- **Hasła:** LoTW przyjmuje hasło do raportu tylko w adresie zapytania (HTTPS); we wpisach Dziennika program zastępuje je `***`. Na Windows hasło klucza trafia do `tqsl.exe` w argumencie `-p` i przez czas podpisu jest widoczne na liście procesów; Dziennik pokazuje polecenie z `-p ***`.

## Import i eksport ADIF

**Log → Importuj ADIF…** dodaje do otwartego logu QSO z pliku `.adi` (`.adif`). Po wyborze pliku okno „Import ADIF” podaje liczbę rekordów i pozwala wybrać **Auto** (domyślnie) albo jeden Profil QSO dla całego pliku.

- **Auto** przypisuje każde QSO do profilu o dokładnie tych samych 16 danych własnej stacji: `STATION_CALLSIGN`, `CONTEST_ID`, `MY_GRIDSQUARE`, `MY_VUCC_GRIDS`, `MY_CITY`, `MY_DXCC`, `MY_CQ_ZONE`, `MY_ITU_ZONE`, `MY_STATE`, `MY_CNTY`, `MY_SOTA_REF`, `MY_POTA_REF`, `MY_WWFF_REF`, `MY_IOTA`, `MY_SIG` i `MY_SIG_INFO`. Brak pola liczy się jak pusta wartość, więc QSO bez referencji POTA nie trafi do profilu z referencją. Gdy rekord ma nazwę profilu (`APP_OXILOG_PROFILE_NAME`, zapisuje ją eksport z OxiLog), profil musi mieć też tę samą nazwę, z tą samą wielkością liter. Dzięki temu „SP DX 2025” i „SP DX 2026” o tych samych danych stacji pozostają osobnymi profilami. Gdy pasującego profilu nie ma, import go tworzy. Nowy profil dostaje nazwę z pliku, nawet gdy istnieje już profil o tej nazwie i innych danych. Bez nazwy w pliku profil dla QSO z `CONTEST_ID` dostaje nazwę zawodów z ich definicji, np. „CQ WW DX CW”, a bez definicji sam identyfikator. Gdy ta nazwa jest zajęta, dochodzi znak i lokator, np. „CQ WW DX CW SP9XYZ/P JO91”. Profil dla pozostałych QSO nazywa się od znaku i lokatora, np. „SP9XYZ JO90”. Przy dalszym powtórzeniu nazwy dochodzi numer. Bez nazwy w pliku kolejne lata tych samych zawodów z tego samego miejsca mają te same dane stacji, więc trafiają do jednego profilu. Moc (`TX_PWR`) i pola dodatkowe, np. `MY_RIG`, nie wpływają na wybór i zostają w QSO. Auto działa też w logu bez profili, więc pierwszy import do pustego logu sam zakłada profile. Każdy rekord musi mieć `STATION_CALLSIGN`; jeden rekord bez niego odrzuca cały plik bez zmian w logu. Komunikat i Dziennik podają liczbę takich rekordów i numer pierwszego, a przycisk **Pokaż problematyczne (N)** pokazuje je wszystkie ([Problematyczne wpisy](#problematyczne-wpisy)). Taki plik można zaimportować, wybierając profil, albo po dopisaniu znaku stacji w pliku.
- **Wskazany profil**: QSO dziedziczą dane z tego profilu. Podana w pliku wartość różna od profilu zostaje wyjątkiem w QSO, a Dziennik dostaje ostrzeżenie WARN, np. `ADIF import: record 1, profile Dom, MY_GRIDSQUARE: profile JO82, imported JO90`. Brak pola w rekordzie oznacza wartość z profilu (także znak stacji). Nazwa profilu z pliku jest pomijana.

Profile i QSO zapisują się w jednej transakcji, a po imporcie Dziennik dostaje podsumowanie, np. `ADIF import completed: mode=auto, imported=2, duplicates=3, profiles_created=1`. Dane własnej stacji (16 pól wyżej) w QSO powiązanym z profilem są w New QSO i Edycji QSO tylko do odczytu; wyjątek z importu oznaczony jest kropką i zostaje po edycji innych pól, a znika po wyborze innego profilu w Edycji QSO. Moc z `TX_PWR` jest zwykłym polem QSO i można ją zmienić; wartość inna niż liczba nieujemna (np. `QRP`) zostaje polem dodatkowym. Operator pochodzi z pola `OPERATOR`; bez niego QSO jest bez operatora. Emisja to `SUBMODE`, gdy jest (`MFSK`/`FT4` → FT4, `SSB`/`USB` → USB), w przeciwnym razie `MODE`. Wstęga zostaje taka, jak w pliku: `USB` i `LSB` (także samo `MODE=USB`) dają USB i LSB, a `MODE=SSB` bez `SUBMODE` daje ogólne SSB. Pasmo bez pola `BAND` wynika z `FREQ`.

- Rekord bez znaku, daty i czasu, emisji albo bez pasma i częstotliwości jest pomijany.
- **Pasmo bez jednostki** jest poprawiane. Najpierw liczy się częstotliwość (`BAND` 70 i `FREQ` 432.2 → 70CM), a bez niej program dopisuje `M` (20 → 20M). Dziennik podaje liczbę poprawek, np. `ADIF import: 12 band value(s) without unit corrected`.
- **Nieznane pasmo**, np. `11m`: gdy `FREQ` leży w paśmie ADIF, QSO dostaje pasmo z częstotliwości, a wartość z pliku zostaje polem dodatkowym. W przeciwnym razie rekord jest odrzucany.
- **Pasmo niezgodne z częstotliwością**, np. `20m` i 7.074 MHz: rekord jest odrzucany. Częstotliwość spoza wszystkich pasm nie przeczy pasmu. Przy paśmie odbioru (`BAND_RX`) rekord nie jest odrzucany, a jedna ze sprzecznych wartości zostaje polem dodatkowym.
- Liczbę rekordów odrzuconych z powodu pasma podaje wpis WARN w Dzienniku, a przyczynę każdego z nich okno **Problematyczne wpisy**.
- Duplikat jest pomijany: ten sam znak, pasmo, emisja i czas co do sekundy, w logu albo wcześniej w tym samym pliku. Gdy `TIME_ON` w rekordzie albo we wcześniejszym rekordzie pliku nie ma sekund (`HHMM`), wystarczy ta sama minuta. Ta sama łączność zapisana w dwóch programach z różnym czasem wejdzie więc do logu dwa razy; zbędny wpis można usunąć w Edycji QSO.
- Raport podaje liczby zaimportowanych QSO, duplikatów i rekordów odrzuconych oraz pola zachowane jako dodatkowe. Rekordy odrzucone i duplikaty pokazuje przycisk **Pokaż problematyczne (N)** ([Problematyczne wpisy](#problematyczne-wpisy)). Dziennik ma tylko liczbę duplikatów.
- Potwierdzenia z LoTW i eQSL wczytują osobne polecenia **QSL → Importuj potwierdzenia LoTW z ADIF…** i **QSL → Importuj potwierdzenia eQSL z ADIF…** ([Potwierdzenia QSL](#potwierdzenia-qsl)). Skrzynka eQSL ma czasy zapisane przez korespondentów, więc wczytana przez „Importuj ADIF…” dodałaby łączności drugi raz.
- Import jest wykonywany w całości albo wcale. Cofnąć go nie można, więc **przed dużym importem zrób kopię pliku logu** (zamknij log i skopiuj plik `.oxilog`).
- Kraj DXCC uzupełnia się w zaimportowanych QSO bez pola `DXCC` poleceniem **Log → Przelicz DXCC**.

**Pola dodatkowe.** Pola ADIF, których OxiLog nie obsługuje (np. `NOTES`, `QSLMSG`, a z danych stacji `MY_RIG`, `MY_ANTENNA`, `MY_LAT`, `MY_LON` i `MY_ALTITUDE`), są zapisywane w QSO bez zmian. Tak samo wartość znanego pola, której nie da się przyjąć (np. lokator `JO9`). Pól dodatkowych nie edytuje się w programie, a Edycja QSO ich nie zmienia. Wracają przy eksporcie; pole poprawione później w Edycji QSO (np. lokator) zastępuje wartość z pliku.

**Własna karta QSL.** Import i eksport obejmują stan karty (`QSL_SENT`: N, R, Q, Y albo I), datę wysłania (`QSLSDATE`), drogę (`QSL_SENT_VIA`: B, D albo E) i managera (`QSL_VIA`). Znaczenie stanów jest w części [Potwierdzenia QSL](#potwierdzenia-qsl). Data liczy się tylko przy karcie wysłanej; data przy innym stanie i wartości spoza list zostają polami dodatkowymi. `QSL_SENT` N i `QSL_RCVD` N znaczą to samo co brak pola, więc eksport ich nie zapisuje.

**Stany potwierdzeń.** `QSL_RCVD`, `LOTW_QSL_RCVD` i `EQSL_QSL_RCVD` mogą mieć stan Y (otrzymane), N (nieotrzymane), R (zamówione) albo I (pomijane). V z pliku staje się Y. W dyplomach liczy się tylko Y. R i I wracają przy eksporcie i zostają po edycji innych pól QSO.

**Log → Eksportuj ADIF…** zapisuje plik `.adi` (ADIF 3.1.5) z całego logu albo z QSO widocznych w oknie Log po bieżących filtrach. Domyślna nazwa to `<nazwa logu>-RRRR-MM-DD.adi`. Rekord zawiera pola QSO, operatora, wartości efektywne pól stacji i pola dodatkowe; emisje zapisywane w ADIF jako `SUBMODE` mają `MODE` ogólny (FT4 → `MFSK` + `FT4`, USB → `SSB` + `USB`, LSB → `SSB` + `LSB`). Ogólne SSB ma samo `MODE=SSB`: program nie zgaduje wstęgi z pasma.

**Nazwa Profilu QSO w pliku.** QSO z profilem ma w eksporcie pole `APP_OXILOG_PROFILE_NAME` z nazwą tego profilu, więc **nazwy profili widzi każdy, kto dostanie plik**. Do LoTW, eQSL i Club Log nazwa nie jest wysyłana. QSO bez profilu nie ma tego pola i po imporcie w Auto dostaje profil według danych stacji. Eksport i import nie są pełną kopią logu: nie odtwarzają blokady profili, profili bez QSO, oznaczenia wyjątków w danych stacji (QSO z wyjątkiem trafia w Auto do osobnego profilu), listy operatorów ani dat pobrania potwierdzeń. Pełną kopią jest plik `.oxilog`.

### Problematyczne wpisy

Gdy dane części wpisów nie trafiły do logu, podsumowanie importu ma przycisk **Pokaż problematyczne (N)**. Otwiera on okno z tymi wpisami w postaci ADIF, a przed każdym rekordem jest komentarz z przyczyną:

- **Import ADIF:** najpierw rekordy odrzucone (numer i powód), potem duplikaty. Przy duplikacie jest numer rekordu, znak, pasmo, emisja i czas z pliku oraz czas QSO z logu albo numer wcześniejszego rekordu, który powtarza.
- **Import ADIF odrzucony w całości:** gdy w trybie **Auto** brakuje znaku stacji, przycisk jest przy komunikacie o błędzie i pokazuje tylko rekordy bez `STATION_CALLSIGN`. Do logu nie trafił wtedy żaden rekord pliku, także poprawny. Zaimportuj cały plik jeszcze raz ze wskazanym Profilem QSO albo dopisz brakujące znaki w pliku źródłowym, a nie w zapisanej liście wpisów.
- **Potwierdzenia z pliku, LoTW i eQSL:** rekordy bez pasującego QSO.
- **Pobranie logu przez sieć:** QSO z innymi danymi niż w głównym logu, potem zalogowane na obu komputerach. Rekord ma dane z drugiego komputera.

Tekst można zaznaczać i kopiować, ale nie zmieniać. Pole pokazuje pierwsze 500 wpisów i liczbę pozostałych, a **Kopiuj** i **Zapisz .adi…** obejmują wszystkie. Lista znika po zamknięciu podsumowania albo komunikatu o błędzie.

Zapisany plik jest poprawnym plikiem ADIF. Odrzucone rekordy popraw w edytorze tekstu i zaimportuj ponownie przez **Log → Importuj ADIF…**; liczba w znaczniku to długość wartości w bajtach, np. `<MODE:2>CW`. QSO, które po synchronizacji różni się od głównego logu, popraw w Edycji QSO: ponowny import pliku zwykle uzna je za duplikat.

## Synchronizacja logów w sieci lokalnej

Log z laptopa w terenie (slave) można pobrać do głównego logu na innym komputerze (master), a z głównego logu wysłać na laptop Profile QSO. Oba komputery muszą mieć tę samą wersję OxiLog.

1. **Przed wyjazdem.** Na laptopie otwórz log i wybierz **Synchronizacja → Udostępnij log**. Na głównym komputerze wybierz **Synchronizacja → Logi w sieci…**, zaznacz log laptopa i **Wyślij profile…**. Wysłane profile są na laptopie zablokowane, żeby nikt ich tam nie zmienił przez pomyłkę.
2. **Po powrocie.** Udostępnij log na laptopie tak samo, a na głównym komputerze zaznacz go i wybierz **Pobierz log**. Raport podaje liczby QSO: nowych, pobranych wcześniej, zalogowanych na obu komputerach i takich, które różnią się od pobranych wcześniej. Dwa ostatnie rodzaje nie zmieniają głównego logu; pokazuje je przycisk **Pokaż problematyczne (N)** ([Problematyczne wpisy](#problematyczne-wpisy)). Różnice popraw w Edycji QSO.

Jeśli profil na laptopie zmienił się od ostatniego pobrania, program pokazuje różnice i pyta, czy utworzyć kopię profilu. Bez zgody nic nie zapisuje. Wysłanie profilu, który na laptopie ma inne dane, kończy się błędem z listą różnic.

- **Udostępnianie** trzeba włączyć po każdym uruchomieniu programu. Kończy się po ponownym wybraniu polecenia, po zamknięciu albo zmianie logu i po zamknięciu programu. Dopóki trwa, pasek stanu pokazuje „Log udostępniony w sieci”; kliknięcie otwiera okno z adresem.
- **Brak zabezpieczeń.** Każdy w tej samej sieci może pobrać udostępniony log i dodać do niego Profile QSO, bez hasła i szyfrowania. W obcej sieci nie udostępniaj logu albo użyj VPN.
- **Adres ręczny.** Gdy log nie pojawia się na liście, wpisz adres z okna na laptopie, np. `192.168.1.20:51234`. Port zmienia się przy każdym włączeniu udostępniania. Program pamięta ostatni adres.
- **VPN.** Wykrywanie zwykle nie działa przez VPN (np. Tailscale, WireGuard), ale adres wpisany ręcznie tak: użyj adresu laptopa w sieci VPN.
- **Zapora.** Windows pyta o dostęp do sieci przy pierwszym udostępnieniu; zezwól co najmniej na sieci prywatne. Na Linuksie zapora musi przepuszczać UDP 5353 (wykrywanie) i połączenia TCP do programu na porcie z okna. macOS pyta o zgodę na sieć lokalną (Ustawienia systemowe → Prywatność i ochrona → Sieć lokalna). Sieci dla gości często blokują połączenia między urządzeniami.

Wpisy w Dzienniku zaczynają się od `Log sync:` i podają adres komputera, który pobrał log albo wysłał profile. Interfejs HTTP opisuje `docs/sync-api.json` (OpenAPI 3.1); do wydania 1.0 może się zmieniać bez zachowania zgodności.

Wykrywanie przez mDNS w swojej sieci sprawdzisz poleceniem `cargo test -p oxilog-app -- --ignored wykrywanie_przez_mdns`.

## Sterowanie radiem (Hamlib)

OxiLog odczytuje częstotliwość i emisję radia, przestraja je i nadaje CW na jeden z dwóch sposobów, wybieranych w Ustawienia → CAT → „Sposób sterowania”. Domyślne „Brak” wyłącza sterowanie i zwalnia radio, a parametry obu sposobów zostają zapisane.

- **Przez rigctld:** program łączy się z uruchomionym `rigctld` z pakietu Hamlib. Sam go nie uruchamia. Ten sposób wybierz, gdy z radia korzystają też inne programy (np. WSJT-X).
- **Bezpośrednio (biblioteka Hamlib):** OxiLog sam otwiera radio przez bibliotekę `libhamlib`, bez `rigctld`. Program szuka biblioteki najpierw obok siebie, potem w systemie:
  - macOS: `OxiLog.app/Contents/Frameworks` (paczka zawiera bibliotekę), potem `/opt/homebrew/lib`, `/opt/local/lib` (MacPorts) i `/usr/local/lib`;
  - Windows: `libhamlib-4.dll` w katalogu `oxilog.exe`, potem w `PATH`;
  - Linux: `../lib` względem programu (AppImage: program w `usr/bin`, biblioteka w `usr/lib`), potem systemowe `libhamlib.so.4`.

  Zmienna `OXILOG_HAMLIB` wskazuje jedyną ścieżkę do biblioteki, np. `OXILOG_HAMLIB=/nie/ma` pozwala sprawdzić program bez Hamlib. Wymagana jest Hamlib 4.5 lub nowsza: systemowa Hamlib z Ubuntu 22.04 (4.3.1) jest za stara, więc tam potrzebna jest biblioteka dołączona do programu (`scripts/bundle-hamlib-linux.sh`, niżej). Gdy biblioteki brak, karta CAT pokazuje przyczynę, a połączenie przez `rigctld` działa jak dotąd.

Pozostałe działanie (podążanie New QSO za radiem, przestrajanie z innych okien, nadawanie CW, pasek stanu, ponowne łączenie co kilka sekund) jest takie samo przy obu sposobach.

### Połączenie bezpośrednie

1. Ustawienia → CAT: sposób sterowania „Bezpośrednio”. Program łączy się dopiero po wybraniu modelu.
2. Model radia: kliknij pole i wybierz radio z listy wszystkich modeli Hamlib. Wpisany fragment nazwy, producenta albo numeru (np. `7300`) zawęża listę; Esc zamyka ją bez zmiany modelu.
3. Port albo adres: port szeregowy radia (przyciski pod polem podpowiadają porty: `/dev/cu.*` na macOS, `COM<n>` na Windows, `/dev/ttyUSB*`, `/dev/ttyACM*` i stałe nazwy z `/dev/serial/by-id` na Linuksie) z prędkością portu („Domyślna modelu” albo 4800–115 200), albo adres radia sieciowego w postaci `host:port`, np. `192.168.33.100:9200`.

Każdy odczyt pyta radio (OxiLog wyłącza pamięć podręczną Hamlib i jej wewnętrzny wątek odpytujący radio co sekundę, `poll_interval`), więc zmiana częstotliwości gałką pojawia się w New QSO po jednym odstępie odczytu. Odstęp odczytu (Ustawienia → CAT, od 50 do 2000 ms, domyślnie 500 ms) decyduje o szybkości reakcji: Hamlib nie obsługuje zmian wysyłanych przez radio (np. Auto Info w K4), więc program pyta radio w stałym rytmie. Dla radia sieciowego wystarcza 50–100 ms. Wartość spoza zakresu program po zatwierdzeniu pola (Enter, inna karta albo zamknięcie Ustawień) ustawia na 50 albo 2000 ms. Radio otwarte przez OxiLog nie jest dostępne dla innych programów. Na Linuksie użytkownik musi należeć do grupy `dialout` (w Arch `uucp`), np. `sudo usermod -aG dialout $USER` i ponowne zalogowanie; bez tego otwarcie portu się nie udaje, a karta CAT pokazuje brak połączenia. Nazwa z `/dev/serial/by-id` nie zmienia się po ponownym podłączeniu radia, w przeciwieństwie do `ttyUSB0`. Modele wymagające dodatkowej konfiguracji (np. innego adresu CI-V) obsłuż przez `rigctld` z pełną konfiguracją.

### Połączenie przez rigctld

1. Zainstaluj Hamlib:
   - macOS: `brew install hamlib` albo `sudo port install hamlib`
   - Linux (Debian, Ubuntu): `sudo apt install libhamlib-utils`
   - Windows: instalator z <https://github.com/Hamlib/Hamlib/releases> (programy są w katalogu `bin`)
2. Znajdź numer modelu radia: `rigctl -l | grep -i <nazwa radia>` (np. IC-7300 to 3073).
3. Uruchom `rigctld` z modelem, portem szeregowym i prędkością radia, np.:
   ```bash
   rigctld -m 3073 -r /dev/cu.usbserial-1420 -s 115200
   ```
   Bez radia można sprawdzić działanie na radiu udawanym: `rigctld -m 1`.
4. W OxiLog: Ustawienia → CAT, sposób sterowania „Przez rigctld”. Domyślny adres to `localhost`, port 4532 (domyślny port `rigctld`).

**Pamięć podręczna rigctld.** `rigctld` odpowiada z pamięci podręcznej (zwykle do 1 s), więc przy kręceniu gałką pole częstotliwości może się spóźniać. Opcja „Wyłącz pamięć podręczną rigctld” wysyła po połączeniu `\set_cache 0`, więc każdy odczyt pyta radio. Ustawienie dotyczy wszystkich programów podłączonych do tego `rigctld` i trwa do jego ponownego uruchomienia; OxiLog nie przywraca poprzedniej wartości. Domyślnie opcja jest wyłączona i OxiLog nie zmienia ustawień `rigctld`.

**Wspólne radio z programami cyfrowymi (np. WSJT-X):** do portu szeregowego radia może być podłączony tylko jeden program. Uruchom jeden `rigctld` i ustaw w obu programach połączenie przez niego: w WSJT-X jako radio wybierz „Hamlib NET rigctl” z adresem `localhost:4532`. Zalecana jest aktualna wersja Hamlib.

### Emisja

Emisja radia trafia do New QSO: USB i LSB jako USB i LSB, ogólne SSB jako SSB, CW, RTTY, AM i FM bez zmian. Tryby cyfrowe radia (PKTUSB, PKTLSB, PKTFM) nie zmieniają emisji, bo właściwą (np. FT8) zna program cyfrowy. Przestrojenie z innego okna ustawia zapisaną wstęgę USB albo LSB na każdym paśmie, a dla ogólnego SSB wybiera USB od 10 MHz w górę i na 60 m, poniżej LSB. W zawodach SSB łączności na USB i LSB liczą się jak SSB.

Pasek stanu pokazuje częstotliwość radia albo brak połączenia.

## DX Cluster

Okno Cluster (menu Okno → Cluster) pokazuje spoty z serwerów DX Cluster. Program łączy się przez telnet, także z kilkoma serwerami naraz, a spoty ze wszystkich trafiają do jednej tabeli bez powtórzeń.

1. Ustawienia → Cluster: po lewej lista serwerów i przycisk **Dodaj serwer**, po prawej pola wybranego serwera, które działają od razu. Na początku na liście są serwer SOTA (`cluster.sota.org.uk:7300`) i węzeł DXSpider GB7DJK (`gb7djk.dxcluster.net:7300`). Serwery można dodawać, zmieniać i usuwać. Opcja „Łącz z tym serwerem przy starcie” jest osobna dla każdego serwera.
2. **Znak logowania:** serwer wymaga znaku przy logowaniu. OxiLog wysyła znak logowania podany przy serwerze, a gdy pole jest puste, znak stacji aktywnego Profilu QSO. Bez żadnego z nich program się nie łączy. Sam z siebie program wysyła serwerowi tylko znak, polecenie włączające format spotów i polecenia po zalogowaniu; serwer wybiera użytkownik.
3. **Format spotów:** DX (zwykły tekst), CC11 (domyślnie) albo JSON. Program sam włącza wybrany format po każdym zalogowaniu; zmiana działa od następnego połączenia. JSON ma najwięcej danych, ale działa tylko na serwerach GoCluster. Różnice opisuje [docs/cluster.md](docs/cluster.md).
4. **Polecenia po zalogowaniu:** program wysyła je po każdym połączeniu, także ponownym, gdy serwer odpowie na znak, a bez odpowiedzi po 3 s. Gdy serwer pyta o hasło, program czeka, aż podasz je w konsoli. Zapis `\n` rozdziela kolejne polecenia. Domyślna wartość `sh/dx 5` pobiera pięć ostatnich spotów. Jeśli zapisane pole zawiera `set/ve7cc`, usuń je: format włącza teraz wybór powyżej. Puste pole wyłącza wysyłanie. Zmiana działa od następnego połączenia. Pole jest zapisane w `settings.ron` otwartym tekstem, więc nie wpisuj w nie hasła.
5. W oknie Cluster zaznacz serwer, żeby się połączyć, albo odznacz, żeby się rozłączyć. Po zerwaniu połączenia program sam łączy się ponownie (co 5 s, potem rzadziej, najwyżej co 60 s). Ikonka obok nazwy pokazuje stan, a dymek nad nią podaje go słowami:
   - pełna zielona kropka: połączony;
   - pusty pomarańczowy okrąg: łączenie;
   - czerwony trójkąt z „!”: brak połączenia, program je ponawia;
   - bez ikonki: serwer wyłączony.

**Rozpoznawanie formatu:** program czyta zwykły tekst (`DX de …` i odpowiedzi `sh/dx`), CC11 i JSON niezależnie od wyboru. CC11 ma pełny komentarz, datę, węzeł źródłowy oraz lokatory, stany i strefy stacji, a JSON dodatkowo pochodzenie emisji, raport i oceny serwera. Serwer, który nie zna wybranego formatu, odpowiada błędem w konsoli i dalej wysyła zwykły tekst. Dymek nad nazwą połączonego serwera podaje format ostatniego spotu.

Tabela pokazuje spoty z ostatnich 60 minut (najwyżej 1000), od najnowszych, z filtrem pasm (wszystkie, bieżące pasmo z New QSO albo wybrane). Kolumna Wiek pokazuje, ile minut temu stacja była zgłoszona, np. „5 min”, a przy spocie młodszym niż minuta „Teraz”. Referencje SOTA z komentarza (np. `OK/KR-001`) są w osobnej kolumnie, a kolumna Serwer mówi, z którego serwera przyszedł spot (spot z kilku serwerów ma ich nazwy po przecinku). Tabela wypełnia szerokość okna; w wąskim oknie przewija się w poziomie. Tekst, który nie mieści się w kolumnie, kończy się „…”; po poszerzeniu okna widać go w całości. Dwuklik albo Enter na spocie wpisuje znak, częstotliwość, pasmo, emisję i referencję SOTA do New QSO i przestraja połączone radio.

**Dymek spotu:** po zatrzymaniu kursora na wierszu dymek pokazuje dane spotu niezależnie od formatu: datę i godzinę UTC, referencję SOTA, kraj, kontynent i strefy obu stacji, azymut krótkiej drogi i odległość, serwery oraz znaczenie kolorów wiersza. Stany, lokatory i węzeł źródłowy są tylko wtedy, gdy podał je serwer. Kraj i strefy pochodzą z listy krajów programu, a bez niej od serwera. W formacie JSON dochodzą: człowiek albo automat, radiolatarnia, raport i prędkość CW, pewność znaku, propagacja, programy (np. POTA), częstotliwość zmierzona i miejsce na liście poszukiwanych Club Log. Kierunek liczony jest od lokatora aktywnego Profilu QSO do lokatora stacji; „≈” oznacza środek kraju albo lokator wyliczony przez serwer. Nieznane dane są pominięte.

**Ten sam spot z kilku serwerów** jest jednym wierszem. Program uzupełnia w nim brakujące dane i zastępuje skrócony komentarz pełnym, a z niego ustala od nowa emisję i referencję SOTA. Emisja podana wygrywa z ustaloną z częstotliwości.

**Czyszczenie spotów:** prawy przycisk myszy na spotach (poza nagłówkiem tabeli) otwiera menu z poleceniem „Wyczyść wszystkie spoty”. Usuwa ono z programu wszystkie spoty, ze wszystkich pasm i źródeł, także ukryte filtrem. Znikają więc również z Band Mapy, a okno DX-pedition traci oparte na nich wyróżnienia. Połączenia z serwerami, filtry i konsola zostają. Lista zapełnia się od nowa; ostatnie spoty można przywrócić poleceniem `sh/dx` w konsoli. Menu zamyka Esc albo kliknięcie obok niego.

**Emisja spotu:** program bierze ją z komentarza (np. `CW`, `FT8`), z danych JSON serwera albo z WSJT-X. Emisję, którą serwer tylko zgadł z częstotliwości, pomija. Gdy emisji nie ma, sprawdza typowe częstotliwości FT8 i FT4 (np. 7074 i 7047,5 kHz, do 3 kHz powyżej), a na końcu segment pasma z karty **Pasma i emisje** w Ustawieniach: CW, DIGI albo SSB. DIGI to nieznana emisja cyfrowa: wybranie takiego spotu nie zmienia emisji w New QSO ani w radiu. Stacja SSB na 7074–7077 kHz bez emisji w komentarzu zostanie uznana za FT8.

**Granice pasm:** spoty spoza granic z karty Pasma i emisje są ukryte w oknie Cluster i na Band Mapie, a skok po stacjach je pomija. Po poszerzeniu granic wracają od razu.

**Kolory w zawodach** są takie same w oknie Cluster i na Band Mapie. Czerwony znak oznacza stację, która da punkty. Nowy mnożnik ma zielone tło wiersza w Clusterze i zieloną ramkę na Band Mapie. Oznaczenia są niezależne: stacja warta 0 punktów, która da mnożnik (np. własny kraj w CQ WW), ma samą zieleń. Duplikat według reguł zawodów jest szary, a na Band Mapie ma też „✓” za znakiem; to te same stacje, które pomija skok po stacjach. Gdy punktów nie da się ustalić, stacja jest czerwona.

**Filtr emisji Band Mapy:** lista nad skalą wybiera, które spoty pokazuje Band Mapa: „Wszystkie emisje”, „CW”, „DIGI” (wszystkie cyfrowe) albo „PHONE” (SSB, USB, LSB, AM, FM i fonia cyfrowa). W trybie Contest wybór emisji w New QSO ustawia w filtrze jej grupę. Spot, którego emisji program nie zna, jest widoczny przy każdym wyborze. Wybór jest wspólny dla wszystkich pasm i zostaje po wyjściu z zawodów i po ponownym uruchomieniu. Okna Cluster nie zmienia.

**Czyszczenie Band Mapy:** prawy przycisk myszy na skali Band Mapy otwiera menu z dwoma poleceniami. „Wyczyść starsze niż 15 min” usuwa ze skali bieżącego pasma spoty rysowane bledziej, także spoza widocznego zakresu, a „Wyczyść wszystkie pasma” usuwa wszystkie. Oba polecenia obejmują też spoty ukryte przez filtr emisji i granice pasma. W oknie Cluster spoty zostają. Wyczyszczona stacja wraca na skalę, gdy przyjdzie jej nowszy spot, a po wyczyszczeniu spotów w oknie Cluster także wtedy, gdy przyjdzie ten sam. Menu zamyka Esc albo kliknięcie obok niego.

Konsola (przycisk „Konsola”) ma osobną historię dla każdego serwera. Wybór serwera przy polu poleceń przełącza historię i ustawia, dokąd idzie polecenie (np. `sh/dx 30`). Historia rozłączonego serwera zostaje do zamknięcia programu, ale polecenia można wysyłać tylko do połączonego. Polecenia po zalogowaniu też są w niej widoczne.

W trybie JSON konsola pokazuje zwykły tekst zamiast rekordów.

Dziennik podaje żądany format, np. `Requested CC11 spots from cluster GB7DJK (gb7djk.dxcluster.net:7300)`, a z poleceń po zalogowaniu tylko ich liczbę, np. `Sent 1 login command to cluster GB7DJK (gb7djk.dxcluster.net:7300)`. Z `--debug` podaje też rozpoznany format, np. `Spot format of cluster GB7DJK (gb7djk.dxcluster.net:7300): CC11`.

### Wysyłanie spotów

Przycisk **Spot** w New QSO (w układach Standard i Contest), polecenie **Log → Wyślij spot…** i skrót Ctrl+P (Cmd+P na macOS) otwierają okno Spot. Okno pokazuje znak, częstotliwość i komentarz, które można poprawić, oraz serwer i znak zgłaszającego. Spot jest publiczny i wychodzi dopiero po **Wyślij** albo Enterze; Esc i **Anuluj** zamykają okno bez wysłania.

- **Dane** pochodzą z bieżącego wpisu w New QSO. Gdy pole znaku jest puste, program bierze ostatnie QSO zapisane w New QSO od otwarcia logu; QSO z WSJT-X, importu i synchronizacji się nie liczą. Gdy jest częstotliwość odbioru (praca split), do spotu idzie ona, bo na niej nadaje stacja DX.
- **Komentarz** to emisja i referencje korespondenta z nazwami programów, np. `CW SOTA OK/KR-001`. Komentarz z QSO nie trafia do spotu. Serwery przyjmują tylko znaki ASCII, więc z polskimi literami program spotu nie wyśle.
- **Późniejsze zmiany** w New QSO i przestrojenie radia nie zmieniają danych w otwartym oknie.

**Serwer do spotów:** spot trafia do jednego serwera. Program wybiera pierwszy z listy, któremu po połączeniu wysłał już znak logowania. Jego nazwa jest w oknie Cluster pogrubiona. Inny serwer wskazuje się prawym przyciskiem myszy na nazwie i poleceniem „Wysyłaj spoty tutaj”. Program pamięta ten wybór także po ponownym uruchomieniu. Gdy wskazany serwer się rozłączy, spoty przejmuje pierwszy dostępny, a po powrocie znów idą do wskazanego. Bez żadnego serwera przycisk Spot jest nieaktywny, a program nie odkłada spotów na później.

**„Nie wysyłaj spotów”** w Ustawieniach na karcie Cluster wyłącza serwer z wysyłania; połączenie, odbiór i konsola działają dalej. Na nowej instalacji opcja jest zaznaczona przy serwerze SOTA, który spotów nie przyjmuje. **W ustawieniach zapisanych przez wcześniejszą wersję trzeba ją przy serwerze SOTA zaznaczyć samemu**, inaczej program może wybrać go do spotów.

**Wynik:** „Wysłano spot” na pasku stanu znaczy, że program przekazał polecenie serwerowi, a nie że serwer je przyjął. Polecenie `dx` i odpowiedź, np. o duplikacie, są w konsoli tego serwera. Gdy połączenie zerwie się przed przekazaniem, okno zostaje otwarte z danymi i błędem; program sam nie ponawia wysłania.

## DX-pedition

Okno **DX-pedition** (menu Okno → DX-pedition) pokazuje ekspedycje DX: podmiot, znak i daty (UTC). Lista obejmuje ekspedycje trwające i te, które zaczną się w ciągu 60 dni, od najwcześniejszej daty rozpoczęcia. Zakończone znikają same po zmianie dnia UTC. Trwająca ekspedycja bez znanego znaku nie jest pokazywana.

- **Niebieskie tło wiersza:** ekspedycja trwa.
- **Zielone tło wiersza, `●` i pogrubiony znak:** znak ekspedycji jest na liście spotów okna Cluster, także ze spotów WSJT-X. Filtr pasm i ukryte źródła Clustera nie mają na to wpływu. Wyróżnienie znika razem ze spotem, najpóźniej po 60 minutach. Dotyczy też ekspedycji, która zaczęła nadawać przed zapowiedzianą datą.

Znaki są porównywane w całości: kolejność części znaku łamanego nie ma znaczenia (`JD1/JG8NQJ` to `JG8NQJ/JD1`), a `/P`, `/M` i `/QRP` są pomijane. Spot domowego znaku operatora nie wyróżnia ekspedycji. Pusta kolumna znaku przy nadchodzącej ekspedycji oznacza, że zapowiedź podaje tylko prefiks.

Dane pochodzą z [Announced DX Operations (ADXO)](https://www.ng3k.com/Misc/adxo.html), które prowadzi Bill Feidt, NG3K. Program pobiera kanał `https://www.ng3k.com/adxo.xml` raz na dobę, także przy zamkniętym oknie, i zapisuje kopię w `cache/adxo.json`. Nazwy podmiotów są takie jak w ADXO. Przy wyłączonym łączeniu z internetem okno pokazuje ostatnią kopię, a czas jej pobrania jest w Dzienniku. Zasady pobierania opisuje rozdział [Dane z internetu](#dane-z-internetu-indeks-k-a-i-sfi).

## WSJT-X

OxiLog może odbierać komunikaty UDP z WSJT-X uruchomionego na tym samym komputerze. Dekody trafiają do okna Cluster, zalogowane w WSJT-X QSO trafiają do otwartego logu, a stacje z krajów DXCC bez QSO w logu są wyróżniane w oknie Band Activity WSJT-X.

1. OxiLog: Ustawienia → Ogólne → WSJT-X (na końcu karty). Zaznacz „Odbieraj komunikaty WSJT-X”. Domyślny port to 2237; OxiLog nasłuchuje tylko na `127.0.0.1`. Gdy port zajmuje inny program, ustawienia pokazują błąd: zmień port albo zamknij tamten program.
2. WSJT-X: File → Settings → Reporting, sekcja „UDP Server”: adres `127.0.0.1` i ten sam port co w OxiLog. Zaznacz „Accept UDP requests” (bez tego WSJT-X nie wyróżni znaków). Po zalogowaniu QSO WSJT-X sam wysyła na ten adres komunikat `LoggedADIF`; opcja „Secondary UDP Server” nie jest potrzebna.
3. Gdy na porcie 2237 słucha już inny program (np. JTAlert albo GridTracker), ustaw w OxiLog i w WSJT-X inny wspólny port albo skorzystaj z przekazywania UDP w tamtym programie.

**Spoty.** Każdy nowy dekod z rozpoznawalnym znakiem nadawcy (`CQ JA1ABC PM95`, `CQ DX JA1ABC PM95`, `SP9ABC JA1ABC -12`) staje się spotem: wiek, znak, częstotliwość sygnału (częstotliwość radia plus przesunięcie), emisja i treść dekodu z SNR, a w kolumnie Serwer „WSJT-X”. Dekod o niskiej pewności ma na końcu znak „?”. OxiLog pomija wolny tekst, nierozwiązane skróty znaków (`<...>`), dekody odtworzone z historii i dekody z odtwarzanego pliku audio. Spot wymaga wcześniejszego komunikatu `Status` z tej samej instancji WSJT-X, bo dopiero on podaje częstotliwość radia. Pole „WSJT-X” obok serwerów w oknie Cluster ukrywa albo pokazuje spoty pochodzące tylko z WSJT-X; nie wpływa na zapis QSO ani na wyróżnianie.

**Wyróżnianie.** Gdy wiarygodny dekod na żywo pochodzi od stacji z kraju DXCC bez żadnego QSO w otwartym logu, OxiLog odsyła do tej instancji `HighlightCallsign` (czerwone tło, raz na okres). Wymaga to listy krajów i wczytanego zestawienia DXCC logu. Po zapisaniu QSO z tym krajem kolejne dekody nie są już wyróżniane.

**Zapis QSO.** OxiLog zapisuje rekord z `LoggedADIF` w logu otwartym w chwili odbioru, z Profilem QSO aktywnym w tej chwili (albo bez profilu, gdy żaden nie jest wybrany), z czasem z ADIF. Przy profilu 16 danych własnej stacji (lista w [Import i eksport ADIF](#import-i-eksport-adif)) QSO zawsze dziedziczy z profilu, także pustą wartość. Bez profilu QSO dostaje dane stacji z rekordu. Moc (`TX_PWR`) zapisuje się w QSO w obu przypadkach, a pola nieobsługiwane (np. `MY_RIG`) zostają polami dodatkowymi. Gdy WSJT-X podał dane różne od profilu, w [dzienniku programu](#dziennik-programu) (konsola i okno Dziennik) pojawia się ostrzeżenie WARN ze znakiem, czasem QSO, profilem i polami, w których została wartość profilu, np. `WSJT-X station data differs from profile "Dom" for QSO with JA1ABC 2026-12-18T12:34:45Z; kept profile MY_GRIDSQUARE=JO90 (received JO90AB)`. Kraj DXCC uzupełnia lista krajów. Ponownie wysłany ten sam rekord (ten sam znak, czas, pasmo i emisja) nie tworzy drugiego QSO; komunikat `QSOLogged` jest pomijany. Gdy żaden log nie jest otwarty, OxiLog pokazuje komunikat, a QSO nie jest zapisywane później.

OxiLog obsługuje schematy 1–3 protokołu WSJT-X (WSJT-X 2.x i 3.x; sprawdzone z WSJT-X 3.0.2). Kilka instancji WSJT-X (np. z opcją `--rig-name`) może wysyłać na ten sam port; każda ma osobny stan.

## Dostępność

OxiLog nie obsługuje czytników ekranu (VoiceOver, NVDA, Orca).

## Pakowanie

```bash
cargo install cargo-packager --locked                                    # jednorazowo
cargo packager --release -p oxilog-app                                     # macOS: tworzy i podpisuje target/release/OxiLog.app
cargo packager --release --config crates/app/packager-windows.toml         # Windows: instalator target/release/oxilog_<wersja>_x64-setup.exe
cargo packager --release --config crates/app/packager-linux.toml           # Linux: target/release/oxilog_<wersja>_x86_64.AppImage
```

Konfiguracja paczki macOS jest w `crates/app/Cargo.toml` (`[package.metadata.packager]`), a paczek Windows i Linuksa w osobnych plikach `crates/app/packager-windows.toml` i `crates/app/packager-linux.toml`. Plik podany w `--config` zastępuje konfigurację z `Cargo.toml`, więc powtarza wspólne pola. Wersję programu trzeba w nim poprawić razem z `Cargo.toml`. Przed pakowaniem każda konfiguracja buduje program w wersji release i przygotowuje Hamlib w `target/hamlib-bundle` skryptem dla swojego systemu (opis niżej). Na Windows `cargo packager` pobiera przy pierwszym użyciu NSIS, a na Linuksie linuxdeploy i appimagetool (do `~/.cache/.cargo-packager`). Do pakowania na Linuksie potrzebne są też pakiety `libusb-1.0-0-dev` i `patchelf`. Konfiguracja Linuksa ustawia też prawa 0755 pobranego pliku `AppRun`: cargo-packager 0.11.8 zapisuje go z prawami 0764, a appimagetool odrzuca wtedy paczkę.

- **`setup.exe`**: instaluje bez praw administratora w katalogu `%LOCALAPPDATA%\OxiLog` plik `oxilog.exe` z `libhamlib-4.dll`, `libusb-1.0.dll` i `libwinpthread-1.dll` w tym samym katalogu, z licencjami w `LICENSES` i definicjami zawodów w `contests`. Odinstalowanie zostawia logi i ustawienia. Program z dawnego `.msi` odinstaluj przed instalacją `setup.exe`.
- **AppImage**: program jest w `usr/bin`, Hamlib i `libusb` w `usr/lib`, licencje w `usr/share/doc/oxilog/LICENSES`, a definicje zawodów w `usr/share/oxilog/contests`. Plik uruchamia się bez instalacji (`chmod +x oxilog_*.AppImage && ./oxilog_*.AppImage`). Systemowa Hamlib nie jest potrzebna.
- **`.app`**: definicje zawodów są w `Contents/Resources/contests`; Hamlib i podpis opisano niżej.

Definicje pochodzą z katalogu `contests` repozytorium, więc nowy plik `.ron` trafia do paczek bez zmiany konfiguracji. `scripts/check-contests.sh <katalog definicji w paczce>` porównuje je z repozytorium; przebieg „Build” uruchamia go dla każdej paczki.

Tylko w paczce `.app` menu aplikacji ma nazwę programu (OxiLog).

**Hamlib w paczce.** Przed pakowaniem `scripts/bundle-hamlib.sh` kopiuje `libhamlib.4.dylib` i jej zależność `libusb-1.0.0.dylib` z Homebrew albo MacPorts (pierwsza znaleziona; `HAMLIB_LIB=/ścieżka/libhamlib.4.dylib` wskazuje ją jawnie) do `target/hamlib-bundle`, zmienia ścieżki na `@loader_path` i podpisuje biblioteki (`CODESIGN_IDENTITY`, domyślnie podpis ad hoc). `cargo packager` umieszcza je w `OxiLog.app/Contents/Frameworks`. Do pakowania potrzebna jest więc Hamlib zainstalowana na komputerze budującym; do budowania i testów nie. Obecnie paczka zawiera Hamlib 4.7.2 (MacPorts). Komunikaty samej Hamlib (diagnostyka połączenia) włącza zmienna `OXILOG_HAMLIB_DEBUG` (0–5, 5 to TRACE), np. `open -W --env OXILOG_HAMLIB_DEBUG=4 --stderr hamlib.txt target/release/OxiLog.app`. Sprawdzenie, że paczka nie zależy od bibliotek z systemu budującego: `otool -L target/release/OxiLog.app/Contents/Frameworks/*.dylib`.

**Hamlib dla Windows i Linuksa.** Biblioteki do dołączenia obok programu przygotowują dwa skrypty; oba zapisują wynik w `target/hamlib-bundle` razem z licencjami w `LICENSES/`:
- `scripts/bundle-hamlib-linux.sh` buduje Hamlib 4.7.2 ze źródeł (suma SHA-256 sprawdzana), kopiuje `libhamlib.so.4` i `libusb-1.0.so.0` z systemu budującego, ustawia `RUNPATH` na `$ORIGIN` i kończy się błędem, gdy biblioteka zależy od czegoś spoza glibc, `libudev` i plików obok. Wymaga `build-essential pkg-config patchelf libusb-1.0-0-dev`. Budowanie na Ubuntu 22.04 daje bibliotekę działającą z glibc 2.35 i nowszą.
- `scripts/bundle-hamlib-windows.ps1` pobiera oficjalne wydanie `hamlib-w64-4.7.2.zip` (suma SHA-256 sprawdzana) i kopiuje `libhamlib-4.dll` z DLL, które ona importuje (`libusb-1.0.dll`, `libwinpthread-1.dll`). Zależności czyta z tabeli importów DLL i kończy się błędem, gdy różnią się od zapisanej listy. Uruchomienie: `powershell -ExecutionPolicy Bypass -File scripts\bundle-hamlib-windows.ps1`.

Sprawdzenie z prawdziwą biblioteką: `OXILOG_HAMLIB=target/hamlib-bundle/libhamlib.so.4 cargo test -p oxilog-app hamlib` (na Windows `target\hamlib-bundle\libhamlib-4.dll`).

**Podpis.** `cargo packager` podpisuje program, biblioteki z `Frameworks` i całą paczkę tożsamością `signing-identity` z `crates/app/Cargo.toml` (domyślnie `-`, podpis ad hoc, z hardened runtime). Notaryzację pomija, gdy nie ma danych konta Apple (`APPLE_ID` i pokrewne). Bez podpisu całej paczki macOS nie daje jej dostępu do sieci lokalnej, mimo zgody widocznej w Ustawieniach systemowych.

**Sieć lokalna.** `crates/app/macos/Info.plist` dodaje do paczki opis `NSLocalNetworkUsageDescription`. Bez niego macOS bez pytania blokuje połączenia `OxiLog.app` z adresami w sieci lokalnej (radio sieciowe, `rigctld` na innym komputerze, synchronizacja logów); program uruchomiony z Terminala korzysta z uprawnień Terminala, więc tam problemu nie widać. Przy pierwszym połączeniu system pyta o zgodę; zmienia się ją w Ustawienia systemowe → Prywatność i ochrona → Sieć lokalna.

**Czcionka naklejek.** Naklejki QSL drukowane są czcionką DejaVu, wbudowaną w program. Jej licencja jest w pliku `crates/app/assets/fonts/LICENSE-DejaVu.txt`.

**Licencja Hamlib.** Biblioteka Hamlib jest objęta licencją GNU LGPL 2.1 lub nowszą (źródła: <https://github.com/Hamlib/Hamlib>), podobnie jak dołączona `libusb` (<https://github.com/libusb/libusb>). OxiLog ładuje ją dynamicznie w czasie działania, nie linkuje jej. Bibliotekę można podmienić na własną wersję: zastąp `OxiLog.app/Contents/Frameworks/libhamlib.4.dylib` (po zmianie podpisz paczkę ponownie, np. `codesign --force --deep -s - OxiLog.app`) albo uruchom program ze zmienną `OXILOG_HAMLIB=/ścieżka/libhamlib.4.dylib`. Na Windows wystarczy podmienić `libhamlib-4.dll` obok programu, a na Linuksie (AppImage) wskazać własną bibliotekę zmienną `OXILOG_HAMLIB`. Teksty licencji Hamlib i `libusb` są w katalogu `LICENSES` obok programu (Windows) albo w `usr/share/doc/oxilog/LICENSES` w AppImage.

Przy ręcznej podmianie pliku programu w gotowej paczce najpierw usuń stary plik (`rm`), potem skopiuj nowy. Nadpisanie pliku w miejscu kończy się przy starcie zabiciem procesu przez macOS (`Killed: 9`), bo system pamięta podpis starego pliku.

## Instalacja z wydania

Paczki są na stronie [wydań](https://github.com/c3h9dx/OxiLog/releases). Nie mają certyfikatu wydawcy, dlatego system ostrzega przy pierwszym uruchomieniu. Kolejne wersje instaluje sam program: Pomoc → Sprawdź aktualizacje….

- **macOS** (Apple Silicon): rozpakuj `OxiLog-<wersja>-macos-arm64.app.tar.gz`, przenieś OxiLog do katalogu Aplikacje i wykonaj `xattr -cr /Applications/OxiLog.app`.
- **Windows** (x64): uruchom `OxiLog-<wersja>-windows-x64-setup.exe`. W ostrzeżeniu SmartScreen wybierz „Więcej informacji”, potem „Uruchom mimo to”. Plik `.zip` to wersja bez instalacji, która nie aktualizuje się sama.
- **Linux** (x64, glibc 2.35 lub nowsza): `chmod +x OxiLog-<wersja>-linux-x64.AppImage` i uruchom plik. Trzymaj go w katalogu z prawem zapisu, bo aktualizacja go podmienia.

## Wydanie nowej wersji

**Klucz aktualizacji (jednorazowo).** Program instaluje tylko paczki podpisane kluczem projektu.

1. Utwórz klucz z hasłem poza katalogiem repozytorium: `cargo packager signer generate --path ~/oxilog-update.key`.
2. Zapisz kopię klucza i hasła poza GitHubem. Bez nich wydane wersje nie przyjmą żadnej kolejnej aktualizacji.
3. Dodaj w ustawieniach repozytorium sekrety GitHub Actions: `CARGO_PACKAGER_SIGN_PRIVATE_KEY` (treść pliku klucza) i `CARGO_PACKAGER_SIGN_PRIVATE_KEY_PASSWORD`.
4. Skopiuj treść `~/oxilog-update.key.pub` do `crates/app/update-key.pub` i zatwierdź ten plik. Klucza prywatnego nigdy nie dodawaj do repozytorium.

**Przygotowanie i publikacja.**

1. Wpisz nową wersję w `Cargo.toml`, `crates/app/packager-linux.toml` i `crates/app/packager-windows.toml`, a w `CHANGELOG.md` dodaj sekcję `## [<wersja>]`. Jej treść zobaczą użytkownicy w oknie aktualizacji.
2. Sprawdź wersje: `scripts/check-version.sh v<wersja>`.
3. Wyślij tag: `git tag v<wersja> && git push origin v<wersja>`. Przebieg „Release” buduje i podpisuje paczki, a potem tworzy szkic wydania.
4. Sprawdź pliki w szkicu i opublikuj go. Dopiero wtedy program zobaczy nową wersję.

**Wycofanie.** Usuń wadliwe wydanie albo oznacz je jako „pre-release”: program znowu zobaczy poprzednie. Kto już zaktualizował program, dostanie poprawkę dopiero z wyższym numerem wersji.

## Pobieranie zbudowanego programu

Po każdym wysłaniu kodu na gałąź `dev` przebieg GitHub Actions „Build” (`.github/workflows/build.yml`) buduje program dla trzech systemów. Gotowe pliki są w zakładce **Actions** repozytorium: wybierz przebieg „Build” dla danego commita, a na dole strony, w sekcji **Artifacts**, są artefakty do pobrania. Pobieranie wymaga zalogowania na GitHubie.

| Artefakt | System | Zawartość |
|---|---|---|
| `oxilog-<wersja>-<commit>-macos-arm64` | macOS 11 lub nowszy, Apple Silicon | `.tar.gz` z paczką `OxiLog.app` (Hamlib w `Contents/Frameworks`, definicje zawodów w `Contents/Resources/contests`) |
| `oxilog-<wersja>-<commit>-windows-x64` | Windows 10 lub nowszy, x64 | `.zip` z plikiem `oxilog.exe`, bibliotekami Hamlib (`libhamlib-4.dll`, `libusb-1.0.dll`, `libwinpthread-1.dll`), licencjami w `LICENSES` i definicjami zawodów w `contests`, oraz instalator `setup.exe` |
| `oxilog-<wersja>-<commit>-linux-x64` | Linux x64 z glibc 2.35 lub nowszą (np. Ubuntu 22.04, Debian 12) | AppImage (Hamlib w `usr/lib`, definicje zawodów w `usr/share/oxilog/contests`) |

GitHub pakuje każdy artefakt w zip, więc pobrany plik to zip z paczką albo archiwum w środku. Każdy artefakt ma bibliotekę Hamlib do połączenia bezpośredniego z radiem; ikony, grafiki i tłumaczenia są wbudowane, a dane z internetu program pobiera sam. Paczki nie są podpisane certyfikatem wydawcy, dlatego system ostrzega przy pierwszym uruchomieniu.

**macOS**

```bash
unzip oxilog-…-macos-arm64.zip
tar xzf oxilog-…-macos-arm64.tar.gz
xattr -cr OxiLog.app   # zdjęcie kwarantanny z całej paczki z internetu
open OxiLog.app
```

Paczkę można przenieść do katalogu Aplikacje.

**Windows**

Rozpakuj pobrany plik. Uruchom z niego `setup.exe` albo rozpakuj drugie archiwum i uruchom `oxilog.exe` bez instalacji. Biblioteki DLL muszą zostać w tym samym katalogu co program. SmartScreen pokaże ostrzeżenie o nieznanym wydawcy: wybierz „Więcej informacji”, potem „Uruchom mimo to”. Wpisy programu pokazuje Pomoc → Dziennik; okno konsoli się nie otwiera.

**Linux**

```bash
unzip oxilog-…-linux-x64.zip
chmod +x oxilog-…-linux-x64.AppImage   # zip artefaktu nie przenosi prawa uruchamiania
./oxilog-…-linux-x64.AppImage
```

Program potrzebuje sterownika grafiki z Vulkan albo OpenGL oraz sesji X11 albo Wayland. Do portu szeregowego radia potrzebna jest grupa `dialout` (sekcja [Sterowanie radiem](#sterowanie-radiem-hamlib)).

## Ikona programu

Wzorem ikony jest grafika Księżyc QSL Koral z pliku `assets/ksiezyc-qsl-koral.icns`. Program i paczka korzystają z jej kopii `assets/icon.icns` (rozmiary od 16 do 1024 px, z przezroczystością). Z niej powstają pliki pochodne, które też są w repozytorium:

- `assets/icon-256.png`: ikona okien, wbudowana w program. Widać ją na pasku zadań i w tytułach okien na Windows i Linuksie;
- `assets/icon.ico` (16, 32, 48 i 256 px): ikona pliku `oxilog.exe`, wbudowywana przy budowaniu na Windows.

Na macOS ikona `.icns` trafia do paczki `OxiLog.app`. Program uruchomiony bez paczki (np. `cargo run`) sam ustawia ikonę w Docku.

Po zmianie wzoru skopiuj go do `icon.icns` i odtwórz pliki pochodne na macOS (`iconutil`, `sips`, `python3`):

```bash
cp assets/ksiezyc-qsl-koral.icns assets/icon.icns
assets/make-icons.sh
```

Wariant 48 px w `icon.ico` powstaje przez zmniejszenie obrazu 64 px, pozostałe rozmiary są kopiami obrazów z pliku `.icns`.

Jeśli ikony nie da się wczytać, program działa z ikoną domyślną systemu, a Dziennik ma wpis WARN z przyczyną.

## Testy i kontrola jakości

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

Te same polecenia wykonuje CI (`.github/workflows/ci.yml`).

Testy logu PostgreSQL potrzebują serwera i bez niego są pomijane. Zmienna `OXILOG_TEST_POSTGRES` wskazuje bazę, a testy scenariuszy rdzenia działają wtedy na niej zamiast w pamięci:

```bash
OXILOG_TEST_POSTGRES='postgres://użytkownik:hasło@serwer:5432/baza?tls=off' cargo test --workspace
```

Konto musi móc tworzyć schematy w tej bazie. Każdy test ma własny schemat `oxilog_test_…` i usuwa go na końcu; po przerwanych testach może zostać kilka do ręcznego usunięcia. Przy serwerze z szyfrowaniem podaj `tls=encrypt`. CI robi to na Linuksie.

### Eksport Cabrillo

W otwartym logu wybierz **Contest → Eksportuj Cabrillo…**. Wskaż profil danej edycji zawodów i kategorię (także CHECKLOG). Eksport obejmuje wszystkie własne QSO profilu, łącznie z duplikatami i łącznościami na innych pasmach niż deklarowane do klasyfikacji. Filtry okna Log nie wpływają na plik.

Uzupełnij pola oznaczone gwiazdką. W kategoriach wymagających rozróżnienia nadajników wybierz 0 lub 1 przy każdej łączności. **Zapisz .log…** sprawdza nagłówek i wymianę obu stron przed wyborem ścieżki. Jeśli komunikat wskazuje błędne QSO, popraw je w logu i otwórz eksport ponownie. Plik możesz następnie przesłać organizatorowi. Jeżeli profil nie ma dostępnego formatu, sprawdź jego CONTEST_ID i zaktualizuj plik RON w katalogu definicji zawodów.

## Licencja

© 2026 Kamil Palkowski (SQ8KFH)

OxiLog jest wolnym oprogramowaniem na licencji GNU General Public License wyłącznie w wersji 3 (`GPL-3.0-only`). Możesz go używać, zmieniać i rozpowszechniać na jej warunkach. Kto rozpowszechnia program albo jego przeróbkę, musi udostępnić odbiorcom kod źródłowy na tej samej licencji.

Program jest rozpowszechniany **bez żadnej gwarancji**, także bez domyślnej gwarancji przydatności handlowej albo do określonego celu. Pełny tekst licencji jest w pliku [LICENSE](LICENSE).
