# Design: Windows, Linux i CI

## Context

- **CI:** przebieg dla macOS jest napisany (`.github/workflows/ci.yml`), ale jeszcze nie działał, bo repozytorium nie jest na GitHubie.
- **Pakowanie:** `cargo-packager` buduje dziś `.app` (`crates/app/Cargo.toml`).
- **Kod tylko dla macOS:** natywne menu (`menu_macos.rs`, `muda`). Na Windows i Linuksie program ma pasek menu rysowany przez iced w oknie głównym (`menubar.rs`, zmiana `switch-to-iced`, D8). Na macOS ten pasek włącza zmienna `OXILOG_MENU_BAR=1`.
- **Interfejs:** iced 0.14 na winit i wgpu (zmiana `switch-to-iced`). Tryb jednookienkowy ma ramki dokowane obok siebie, Ustawienia i Edycja QSO są w nim oknami dialogowymi.
- **Dostępność:** iced nie obsługuje jeszcze czytników ekranu. Zmiana `switch-to-iced` odłożyła dostępność na później, więc sprawdzenie czytnikami jest wstrzymane (D3).

## Goals / Non-Goals

**Goals:**

- Zielone CI na trzech systemach przy każdym wysłaniu kodu.
- Spełnione na Windows i Linuksie te same kryteria, które sprawdziliśmy na macOS.

**Non-Goals:**

- Podpisywanie paczek i notaryzacja (osobna decyzja przy pierwszym wydaniu).
- Paczki inne niż `.msi` i AppImage (np. `.deb`, Flatpak).

## Decisions

### D1. Kolejność: CI najpierw

Najpierw uruchamiamy CI na macOS, potem dodajemy Windows i Linux do macierzy. Budowanie i testy na każdym systemie wyłapują błędy kompilacji zależne od platformy, zanim zaczniemy ręczne sprawdzanie na sprzęcie.

### D2. Linux: X11 i Wayland osobno

winit obsługuje oba systemy okien, ale zachowanie okien systemowych (położenie, wiele viewportów) różni się na Wayland: kompozytor może nie pozwalać programowi ustawić położenia okna. Wynik kryterium „zapamiętanie położenia okien” zapisujemy dla każdego z nich osobno. Ograniczenie Waylanda opisujemy jako ryzyko, nie jako błąd programu.

### D3. Czytniki ekranu: wstrzymane

Sprawdzenie NVDA (Windows, UI Automation) i Orca (Linux, AT-SPI) czeka, aż iced dostanie obsługę dostępności. Do tego czasu zadanie 2.2 pozostaje otwarte i nie blokuje pozostałych zadań tej zmiany.

### D4. Linux: biblioteki systemowe

iced korzysta z winit i wgpu. Na Linuksie CI i budowanie potrzebują bibliotek X11, Wayland i xkbcommon (pakiety typu `libxkbcommon-dev`, `libwayland-dev`, `libx11-dev`) oraz sterownika Vulkan albo OpenGL do uruchomienia. Dokładną listę pakietów ustalamy w zadaniu 1.2 na obrazie Ubuntu w CI i zapisujemy w `README.md`.

## Risks / Trade-offs

- **[Założenia tylko dla macOS w UI]** Na przykład skróty z ⌘ albo menu „Okno” istniejące tylko w `muda`. → Przy sprawdzaniu Windows i Linuksa poprawki trafiają do tej zmiany; wspólna lista poleceń menu z `add-workspace` (D8) ogranicza rozjazd.
- **[Brak dostępu do sprzętu]** Windows i Linux sprawdza użytkownik na własnym sprzęcie albo w maszynie wirtualnej. → Kryteria zapisane w zadaniach tak, żeby dało się je przejść bez znajomości kodu.
