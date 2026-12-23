# Design

## Context

- Okna zawsze osobne (Dziennik, Dyplomy, O programie) opisuje `WindowKind` w `windows.rs`: `own_window`, `needs_log`, `in_work_layout`, `default_size`. Tworzy je wspólny kod w `app.rs`, a treść wybiera `contents` w `ui.rs`.
- Polecenie `ShowWindow` otwiera okno albo przenosi je na wierzch (Dyplomy), a `ToggleWindow` zamyka otwarte (Dziennik, O programie).
- `Message::OpenUrl` przyjmuje tylko `&'static str`, a adresy z dokumentu są tekstem odczytanym w czasie pracy.
- Widżet Markdown z `iced` 0.14 wymaga funkcji `markdown`. W próbie w `spikes/iced-widgets` domyślna czcionka dawała na macOS pogrubienie krojem o stałej szerokości.

## Goals / Non-Goals

**Goals:**

- Jeden widok dla obu dokumentów.
- Brak plików do odczytania w czasie pracy.

**Non-Goals:**

- Ogólna przeglądarka plików Markdown.
- Kolorowanie składni w blokach kodu.

## Decisions

### D1. Dokumenty wbudowane w program

`include_str!` dla obu plików. Treść zawsze odpowiada wersji programu, a pakowanie na trzy systemy się nie zmienia. Odrzucone: pliki obok programu, bo na każdym systemie leżą gdzie indziej i mogłoby ich zabraknąć; pobieranie z GitHuba, bo wymaga internetu.

### D2. Dwa nowe rodzaje okien

`WindowKind::Help` i `WindowKind::Changelog` z zachowaniem jak Dyplomy (osobne okno, polecenie `ShowWindow`, brak znacznika w menu), ale bez wymagania logu. Domyślny rozmiar 760 × 640. Zamknięcie, położenie i odtworzenie przy starcie działają jak w innych osobnych oknach. Odrzucone: jedno okno z dwiema kartami, bo polecenia menu są dwa, a dokumentów nie dałoby się czytać obok siebie.

### D3. Rozbiór dokumentu raz

Widok pożycza rozebrane elementy, więc muszą żyć dłużej niż jedno rysowanie. Trzyma je `thread_local` w module widoku, z pamięcią zajętą do końca programu; `LazyLock`, jak przy grafice okna O programie, odpada, bo elementy Markdown nie są `Sync`. Okna rysuje jeden wątek, więc w programie jest jeden rozbiór. Rozbiór następuje przy pierwszym otwarciu, więc nie wydłuża startu.

### D4. Wygląd z ustawień programu

- Czcionka tekstu to `UI_FONT` z `table.rs`, która ma działające pogrubienie z polskimi znakami. Rozmiar tekstu 14.
- Bloki kodu mają krój o stałej szerokości w rozmiarze 12. Wymaga to własnego `Viewer`, bo widżet daje ich wierszom czcionkę zwykłego tekstu.
- Kolor odnośników i kodu widżet dostaje z góry, a nie z motywu okna. Przy wyglądzie System program nie zna motywu, ale `Theme::Light` i `Theme::Dark` mają ten sam kolor podstawowy, a kod w tekście ma własne ciemne tło. Wystarczy więc jeden zestaw. Zwykły tekst bierze kolor z motywu okna.
- Przewijanie przez istniejące `vscroll`.

### D5. Jedna wiadomość dla adresów

`Message::OpenUrl` przyjmuje `Cow<'static, str>`: okno O programie nadal podaje stałe, a dokumenty tekst. O tym, czy odnośnik otworzyć, decyduje funkcja sprawdzająca początek `http://` albo `https://` bez względu na wielkość liter, wywoływana w obsłudze wiadomości. Dzięki temu polecenie systemu nigdy nie dostanie ścieżki ani innego schematu. Błąd uruchomienia używa istniejącego komunikatu `about-open-failed`.

### D6. Dziennik

Samo otwarcie okna Pomoc albo Lista zmian nie jest zapisywane, tak jak otwarcie innych okien. Wpisy powstają tylko przy odnośniku, którego program nie otwiera, i przy błędzie przeglądarki.

## Risks / Trade-offs

- [Odnośniki względne, np. do `shortcuts.md`, działają na GitHubie, ale nie w programie] → wpis WARN w Dzienniku; w treści pomocy trzeba używać pełnych adresów albo opisać rzecz na miejscu.
- [Widżet nie pokazuje obrazów, tylko ich opis] → poza zakresem; pomoc pisać bez obrazów.
- [Program po angielsku pokaże polską treść] → świadome ograniczenie: jest po jednym pliku.
- [Szeroka tabela albo długi wiersz bloku kodu nie zawija się, tylko przewija w poziomie w swoim obszarze] → treść i tak jest dostępna w całości; w pomocy pisać krótkie komórki.
- [Brak jednego z plików przerwie kompilację] → oba trafiają do repozytorium razem z kodem.
- [Długi dokument rysuje się w całości] → oba są krótkie; przy setkach ekranów tekstu trzeba by to zmienić.
