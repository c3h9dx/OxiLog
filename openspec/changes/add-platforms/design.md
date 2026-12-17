# Design: Windows, Linux i CI

## Context

- **CI:** przebieg dla macOS jest napisany (`.github/workflows/ci.yml`), ale jeszcze nie działał, bo repozytorium nie jest na GitHubie.
- **Pakowanie:** `cargo-packager` buduje dziś `.app` (`crates/app/Cargo.toml`).
- **Kod tylko dla macOS:** natywne menu (`menu_macos.rs`, `muda`). Na Windows i Linuksie menu rysuje egui w oknie głównym.
- **Dostępność:** obejścia sprawdzone na macOS: `labelled_by` dla pól, rola grupy z nazwą dla paneli i okien (`add-log-core`, `design.md`, Risks).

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

### D3. Czytniki ekranu

- **Windows:** NVDA przez UI Automation.
- **Linux:** Orca przez AT-SPI.

Obejścia z macOS (nazwy pól i grup) działają w AccessKit na poziomie drzewa, więc powinny przenieść się na inne systemy. Sprawdzamy to, zamiast zakładać.

## Risks / Trade-offs

- **[Założenia tylko dla macOS w UI]** Na przykład skróty z ⌘ albo menu „Okno” istniejące tylko w `muda`. → Przy sprawdzaniu Windows i Linuksa poprawki trafiają do tej zmiany; wspólna lista poleceń menu z `add-workspace` (D8) ogranicza rozjazd.
- **[Brak dostępu do sprzętu]** Windows i Linux sprawdza użytkownik na własnym sprzęcie albo w maszynie wirtualnej. → Kryteria zapisane w zadaniach tak, żeby dało się je przejść bez znajomości kodu.
