# Design

## Context

- **Odczyt:** `Catalog::read(&Path)` (`crates/core/src/contest.rs`) czyta pliki `*.ron` z jednego katalogu. Kluczem definicji jest nazwa pliku bez rozszerzenia. Tę nazwę zapamiętuje też sesja zawodów w ustawieniach. Brak katalogu daje pustą listę, a błędy trafiają do `errors`.
- **Miejsca odczytu:** `App::boot_with` przy starcie i `toggle_contest` przy wejściu w Contest. Oba używają `contest_app::path()`, czyli `cache_dir().join("contests")`.
- **Błędy:** okno „Zawody” i pasek stanu pokazują `errors`. Do Dziennika nie trafiają.
- **Wzór:** `hamlib::candidates_for` szuka biblioteki względem `current_exe()` osobno dla każdego systemu i jest testowana dla wszystkich trzech systemów na jednym komputerze.
- **cargo-packager 0.11.8** (sprawdzone w źródłach i na katalogu `LICENSES`) umieszcza `resources` w `Contents/Resources` w `.app`, w `usr/lib/<program>` w AppImage i obok programu w `.msi`. `appimage.files` kopiuje plik albo cały katalog pod dowolną ścieżkę w AppImage, ale nie przyjmuje wzorców. Archiwum `.zip` dla Windows składa sam `build.yml`.

## Goals / Non-Goals

**Goals:**

- Jedna lista plików (`contests/*.ron`) zasila repozytorium i wszystkie paczki.
- Dobór ścieżek dla każdego systemu da się przetestować na dowolnym systemie.

**Non-Goals:**

- Wbudowanie definicji w plik programu przez `include_str!`.
- Automatyczne przenoszenie plików z `cache/contests`.

## Decisions

### D1. Katalog użytkownika

`contest_app::user_dir()` zwraca `store::dir().join("contests")`, a bez katalogu danych samo `contests`, tak jak dziś `cache/contests`. Kopie z internetu zostają w `cache`, więc można je skasować bez utraty plików użytkownika.

Program nie czyta starego katalogu ani niczego z niego nie przenosi: przed pierwszym wydaniem nie ma zgodności wstecz. Pliki przenosi się raz ręcznie, a `README.md` podaje polecenie.

### D2. Katalog w paczce względem programu

`package_dir_for(os, exe)` wyznacza jedną ścieżkę z położenia pliku programu:

| System | Ścieżka względem katalogu programu | W paczce |
|---|---|---|
| macOS | `../Resources/contests` | `OxiLog.app/Contents/Resources/contests` |
| Linux | `../share/oxilog/contests` | `usr/share/oxilog/contests` w AppImage |
| Windows | `contests` | obok `oxilog.exe` w `.zip` i `.msi` |

Wszystkie te miejsca wypełnia konfiguracja cargo-packager, a dla `.zip` krok w `build.yml`. Na Linuksie definicje są w `share`, bo to dane niezależne od architektury (FHS). Ta sama ścieżka względna pasuje też do zwykłej instalacji w `/usr` albo `/usr/local`. Program uruchomiony przez `cargo run` nie ma tego katalogu i korzysta tylko z katalogu użytkownika.

Odrzucone:
- `usr/lib/oxilog/contests` na Linuksie: tam trafiają `resources`, ale `lib` jest dla bibliotek i plików zależnych od architektury.
- `contests` obok programu na wszystkich systemach: w `OxiLog.app/Contents/MacOS` pliki danych utrudniają podpisanie paczki.
- Zgadywanie kilku ścieżek po kolei: `../share` albo `contests` obok programu na niewłaściwym systemie mogłyby wskazać przypadkowy katalog.
- `include_str!`: wymaganie zabrania definicji w kodzie, a pliku w paczce można użyć jako wzoru.

### D3. Składanie dwóch katalogów

`Catalog::read` zostaje bez zmian dla jednego katalogu. Nowa metoda `Catalog::overlay(&mut self, user: Catalog)` nakłada definicje użytkownika na definicje z paczki, dołącza błędy i zwraca posortowane nazwy zastąpionych definicji. Plik z błędem nie trafia do `definitions`, więc definicja z paczki zostaje.

Tożsamością jest nazwa pliku, a nie `CONTEST_ID` ani nazwa zawodów. Nazwa pliku jest już kluczem listy i zapamiętanej sesji. Po zastąpieniu definicji zapamiętana sesja działa więc dalej, a dwa warianty tych samych zawodów mogą istnieć obok siebie. Gdy dwa pliki mają ten sam `CONTEST_ID`, program jak dotąd nie wybiera zawodów z profilu sam, tylko pokazuje okno „Zawody”.

### D4. Wczytanie i Dziennik

`contest_app::load_catalog(&ContestDirs)` czyta oba katalogi, składa je i dodaje wpisy ze źródłem `contest`. Start i `toggle_contest` wołają tę samą funkcję. Ścieżki (`ContestDirs`) są ustalane raz przy starcie i trzymane w `App`, więc testy podstawiają własne katalogi.

Wpis INFO podaje obie ścieżki także przy zerowej liczbie definicji: pokazuje wtedy, gdzie program szukał. Gdy `current_exe()` zawiedzie, w miejscu ścieżki paczki jest `unknown`. Treść WARN to napis z `errors`, ten sam co w oknie.

Okno „Zawody” zostaje bez zmian. Ścieżkę katalogu użytkownika pokazuje tylko przy pustej liście, a poza tym podają ją Dziennik i `README.md`.

### D5. Pakowanie

- `crates/app/Cargo.toml` i `packager-windows.toml`: wpis `{ src = "../../contests/*.ron", target = "contests" }` w `resources`. Wzorzec obejmuje nowe pliki, a pomija `contests/README.md`.
- `packager-linux.toml`: wpis `"../../contests" = "usr/share/oxilog/contests"` w `appimage.files`. Kopiowany jest cały katalog, więc nowe pliki też trafiają do paczki. Razem z nimi trafia `README.md` z opisem formatu, który program pomija.
- `.zip` dla Windows w `build.yml`: kopia `contests/*.ron` do `dist/contests`.
- Sprawdzenie w `build.yml` przed wysłaniem artefaktu: lista nazw `*.ron` w paczce musi być taka sama jak w repozytorium. Na Linuksie krok rozpakowuje gotowy plik przez `--appimage-extract`, co nie wymaga FUSE.

Na macOS definicje są objęte podpisem paczki. Zmiana pliku wewnątrz `OxiLog.app` psuje podpis, więc `README.md` każe zmieniać kopię w katalogu użytkownika.

### D6. Licencje w AppImage

`packager-linux.toml` dostaje w `appimage.files` wpis `"../../target/hamlib-bundle/LICENSES" = "usr/share/doc/oxilog/LICENSES"`, a wpis `resources` znika, bo nic innego z niego nie korzysta. Miejsce wynika z tej samej zasady co w D2: `share/doc/<program>` jest dla dokumentacji i licencji. Katalog tworzy hak `before-packaging-command`, zanim packager kopiuje pliki, tak jak biblioteki z tej samej listy.

Program nie czyta tych plików, więc kod się nie zmienia. Skrypt `bundle-hamlib-linux.sh` nadal zapisuje je w `target/hamlib-bundle/LICENSES`. Zmiana aktualizuje D7 z `add-hamlib-platforms`.

## Risks / Trade-offs

- [Stara kopia w katalogu użytkownika zasłania poprawioną definicję z nowszej paczki] → `README.md` zaleca kopiować tylko zmieniane pliki, a wpis INFO wymienia zastąpione definicje.
- [Po aktualizacji znikają własne definicje z `cache/contests`] → `README.md` podaje polecenie przeniesienia, a pliki zostają na dysku.
- [Zawodów z paczki nie da się usunąć z listy] → świadome ograniczenie; można je tylko zastąpić.
- [Paczki dla Windows i Linuksa nie da się uruchomić na komputerze deweloperskim z macOS] → testy ścieżek dla trzech systemów, sprawdzenie zawartości w `build.yml` i próba ręczna z pobranych artefaktów.
- [Dowiązanie do programu poza paczką może zmienić wynik `current_exe()`] → jak przy Hamlib; wpis INFO pokazuje wtedy ścieżkę i zero definicji.
