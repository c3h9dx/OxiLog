# Design: Windows, Linux i CI

## Context

- **CI:** przebieg dla macOS jest napisany (`.github/workflows/ci.yml`) i uruchamia się przy każdym wysłaniu kodu. Repozytorium ma zdalne `origin` na GitHubie (`c3h9dx/OxiLog`); czy przebieg kończy się sukcesem, sprawdza zadanie 1.1.
- **Plik programu:** wszystkie zasoby (ikony, grafiki okna O programie, mapa świata, tłumaczenia) są wbudowane w plik programu (`include_bytes!`, `include_str!`). Dane z internetu (listy krajów, Big CTY) program pobiera sam. Sam plik `oxilog` / `oxilog.exe` wystarcza więc do uruchomienia programu.
- **Zależności systemowe:** HTTPS przez rustls (bez OpenSSL), SQLite wkompilowane przez sqlx, okna wyboru plików przez `rfd` (na Linuksie portal XDG, bez GTK). Na Linuksie do budowania potrzebne są tylko biblioteki iced z D4.
- **Pakowanie:** `cargo-packager` buduje dziś `.app` (`crates/app/Cargo.toml`).
- **Kod tylko dla macOS:** natywne menu (`menu_macos.rs`, `muda`). Na Windows i Linuksie program ma pasek menu rysowany przez iced w oknie głównym (`menubar.rs`, zmiana `switch-to-iced`, D8). Na macOS ten pasek włącza zmienna `OXILOG_MENU_BAR=1`.
- **Interfejs:** iced 0.14 na winit i wgpu (zmiana `switch-to-iced`). Tryb jednookienkowy ma ramki dokowane obok siebie, Ustawienia i Edycja QSO są w nim oknami dialogowymi.

## Goals / Non-Goals

**Goals:**

- Zielone CI na trzech systemach przy każdym wysłaniu kodu.
- Program dla macOS (Apple Silicon), Windows i Linuksa do pobrania z artefaktów GitHub Actions po każdym wysłaniu kodu na `dev`.
- Spełnione na Windows i Linuksie te same kryteria, które sprawdziliśmy na macOS.

**Non-Goals:**

- Podpisywanie paczek i notaryzacja (osobna decyzja przy pierwszym wydaniu).
- Paczki inne niż `.msi` i AppImage (np. `.deb`, Flatpak).
- Instalator `.msi` w artefaktach przebiegu `build.yml`: Windows dostaje archiwum `.zip` (D7). `.msi` buduje się lokalnie (zmiana `build-packages`).
- Wydania (GitHub Releases), budowanie z tagów i ręczne uruchamianie przebiegu.
- Obsługa i sprawdzanie czytników ekranu (D3).
- macOS na procesorach Intel (x86_64) i paczka universal, Windows i Linux na ARM.

## Decisions

### D1. Kolejność: CI najpierw

Najpierw uruchamiamy CI na macOS, potem dodajemy Windows i Linux do macierzy. Budowanie i testy na każdym systemie wyłapują błędy kompilacji zależne od platformy, zanim zaczniemy ręczne sprawdzanie na sprzęcie.

### D2. Linux: sprawdzamy tylko X11

Decyzja użytkownika z 2026-12-24: Waylanda nie sprawdzamy w tej zmianie. winit go obsługuje, ale kompozytor może nie pozwalać programowi ustawić położenia okna, więc działanie na Waylandzie pozostaje niepotwierdzone.

### D3. Czytniki ekranu: poza zakresem

Decyzja użytkownika z 2026-12-24: obsługi czytników ekranu nie planujemy, więc zadanie 2.2 zostało usunięte, a numery pozostałych zadań się nie zmieniły.

### D4. Linux: biblioteki systemowe

iced korzysta z winit i wgpu. Na Linuksie CI i budowanie potrzebują bibliotek X11, Wayland i xkbcommon (pakiety typu `libxkbcommon-dev`, `libwayland-dev`, `libx11-dev`) oraz sterownika Vulkan albo OpenGL do uruchomienia. Dokładną listę pakietów ustalamy w zadaniu 1.2 na obrazie Ubuntu w CI i zapisujemy w `README.md`.

### D5. Osobny przebieg budowania, tylko dla gałęzi `dev`

Budowanie plików programu jest w nowym pliku `.github/workflows/build.yml`, a nie w `ci.yml`. CI (testy, Clippy) zostaje szybkie i działa na każdej gałęzi. Budowanie wersji release trwa dłużej i jest potrzebne tylko dla `dev`.

- Wyzwalacz: `push` na gałąź `dev` (decyzja użytkownika). Bez tagów, `pull_request` i ręcznego uruchamiania.
- `concurrency` z grupą zależną od gałęzi i `cancel-in-progress: true`: nowe wysłanie kodu przerywa poprzednie budowanie. Liczy się plik z najnowszego commita, a minuty runnerów nie idą na stare wersje.
- Budowanie nie czeka na CI. Plik programu powstaje nawet wtedy, gdy test w `ci.yml` nie przechodzi; stan testów widać obok na stronie commita. Dzięki temu da się pobrać i sprawdzić wersję, w której test jest czerwony z powodu innego systemu.

Alternatywa: zadanie w `ci.yml` z `needs: test`. Odrzucona: budowanie czekałoby na najwolniejszy system, a każda gałąź robiłaby wersję release.

### D6. Systemy i cele

Macierz trzech runnerów GitHub, po jednym celu na system:

| System | Runner | Cel |
|---|---|---|
| macOS | `macos-latest` | `aarch64-apple-darwin` (Apple Silicon) |
| Windows | `windows-latest` | `x86_64-pc-windows-msvc` |
| Linux | `ubuntu-22.04` | `x86_64-unknown-linux-gnu` |

Linux budujemy na najstarszym dostępnym Ubuntu: plik wymaga glibc w wersji nie nowszej niż system, na którym powstał. Z Ubuntu 22.04 (glibc 2.35) działa na Ubuntu 22.04 i nowszych, Debianie 12 i porównywalnych dystrybucjach. Biblioteki systemowe Linuksa jak w D4.

Budowanie: `cargo build --release --locked -p oxilog-app` z `Swatinem/rust-cache`. `--locked` pilnuje, żeby plik powstał z wersji zależności zapisanych w `Cargo.lock`.

### D7. Artefakty i ich nazwy

Decyzja użytkownika (zmieniona w `add-hamlib-platforms`): artefaktem jest paczka tam, gdzie da się ją uruchomić bez instalacji, a na Windows archiwum.

- macOS: paczka `OxiLog.app` z `cargo packager` (podpisana ad hoc, z Hamlib w `Frameworks`), spakowana w `.tar.gz`. `actions/upload-artifact` pakuje pliki do zip bez uprawnień i dowiązań, a tar je zachowuje.
- Linux: AppImage z `cargo packager --config crates/app/packager-linux.toml`, wysyłany bez dodatkowego archiwum. Prawo uruchamiania znika przy pobraniu, więc po pobraniu trzeba je nadać (`chmod +x`), jak każdemu AppImage pobranemu z internetu.
- Windows: `.zip` z `oxilog.exe`, bibliotekami Hamlib obok i licencjami (`add-hamlib-platforms` D3, D7).

Nazwa pliku i artefaktu: `oxilog-<wersja>-<7 znaków SHA commita>-<system>` z rozszerzeniem `.tar.gz`, `.AppImage` albo `.zip`, np. `oxilog-0.1.0-cd8cac3-macos-arm64.tar.gz`, `oxilog-0.1.0-cd8cac3-linux-x64.AppImage`, `oxilog-0.1.0-cd8cac3-windows-x64.zip`. Wersja z `Cargo.toml`, SHA odróżnia kolejne budowania tej samej wersji. GitHub przy pobieraniu i tak pakuje artefakt w zip, więc pobrany plik to zip z paczką albo archiwum w środku. Czas przechowywania artefaktów: domyślny ustawiony w repozytorium (bez `retention-days`).

### D8. Niepodpisany plik programu

Paczki i pliki nie są podpisane certyfikatem wydawcy (podpis i notaryzacja to Non-Goal; `.app` ma tylko podpis ad hoc). Konsekwencje opisujemy w `README.md`:

- macOS: paczka z przeglądarki ma atrybut kwarantanny i system ją zablokuje. Trzeba go zdjąć z całej paczki: `xattr -cr OxiLog.app` (tar przenosi kwarantannę z archiwum na rozpakowane pliki).
- Windows: SmartScreen pokaże ostrzeżenie; uruchomienie przez „Więcej informacji → Uruchom mimo to”.
- Linux: `chmod +x oxilog-…-linux-x64.AppImage`, potem uruchomienie pliku; potrzebny jest działający sterownik Vulkan albo OpenGL (D4).

### D9. Bez zmian w programie i bez wpisów w Dzienniku

Budowanie w GitHub Actions nie zmienia działania programu, więc ta część zmiany nie dodaje wpisów w Dzienniku ani specyfikacji. Poprawki kodu, jeśli budowanie na Windows albo Linuksie ich wymaga (błędy kompilacji, ostrzeżenia Clippy), realizują istniejące wymagania i muszą zachować istniejące wpisy w Dzienniku.

### D10. Windows: wersja release bez okna konsoli

Decyzja użytkownika: `main.rs` ma `windows_subsystem = "windows"` w wersji release, więc obok okna programu nie otwiera się konsola. Wpisy Dziennika są w oknie Dziennik, a program nadal wypisuje je na standardowe wyjście błędów. Wersja debug zachowuje konsolę. Polecenia uruchamiane przez program nie otwierają własnych konsol: `rundll32` jest programem okienkowym, a TQSL dostaje `CREATE_NO_WINDOW`.

### D11. Wygląd System tylko na macOS

Decyzja użytkownika z 2026-12-24: na Windows i Linuksie menu ma tylko wygląd Jasny i Ciemny, a domyślny jest Jasny. Ustawienie System z pliku `settings.ron` program zamienia tam przy starcie na Jasny.

Powód: na Windows przejście na System zostawiało poprzedni motyw. iced 0.14 zakłada wtedy, że poprzedni motyw jest motywem systemu, i czeka na powiadomienie o różnicy, a winit na Windows go nie wysyła. Odrzucone: własne śledzenie motywu systemu w programie.

## Risks / Trade-offs

- **[Założenia tylko dla macOS w UI]** Na przykład skróty z ⌘ albo menu „Okno” istniejące tylko w `muda`. → Przy sprawdzaniu Windows i Linuksa poprawki trafiają do tej zmiany; wspólna lista poleceń menu z `add-workspace` (D8) ogranicza rozjazd.
- **[Pierwsze budowanie na Windows i Linuksie]** Kod nie był jeszcze kompilowany na tych systemach. → Błędy kompilacji poprawiamy w zadaniu 4.1; to te same poprawki, których wymaga CI z zadania 1.2.
- **[Ubuntu 22.04 zniknie z runnerów GitHub]** → Wtedy przechodzimy na najstarszy dostępny obraz i poprawiamy w `README.md` minimalną wersję glibc.
- **[Wersja release na Windows bez konsoli]** Błąd, który zamyka program przed otwarciem okna Dziennik, nie jest nigdzie widoczny. → Do diagnozy służy wersja debug, która nadal ma konsolę.
- **[Limit miejsca na artefakty]** Każde wysłanie na `dev` dodaje trzy artefakty (kilkadziesiąt MB). → Domyślny czas przechowywania usuwa stare; w razie potrzeby można ustawić krótszy w ustawieniach repozytorium.
- **[Brak dostępu do sprzętu]** Windows i Linux sprawdza użytkownik na własnym sprzęcie albo w maszynie wirtualnej. → Kryteria zapisane w zadaniach tak, żeby dało się je przejść bez znajomości kodu.
- **[Wyniki zadania 2.1]** Operator potwierdził 2026-12-24 na Windows i Linuksie X11 wszystkie kryteria: wpis QSO z samej klawiatury, okno operatora (zmiana operatora w teście z zadania 3.2), polskie znaki w polach oraz zapis i odtworzenie położenia i rozmiaru głównego okna. Wayland niesprawdzony (D2).
- **[Wyniki zadania 2.3]** Operator potwierdził 2026-12-24 na Windows i Linuksie X11 działanie każdego punktu: ramki dokowane (przeciąganie na krawędź, zmiana proporcji, zamknięcie i ponowne otwarcie), osobne okna systemowe, pasek menu ze skrótami `Ctrl+O` i `Ctrl+,`, Ustawienia i Edycja QSO jako okna dialogowe oraz zapamiętanie układu ramek i okien.
