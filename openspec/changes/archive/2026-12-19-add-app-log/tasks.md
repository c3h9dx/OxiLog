# Zadania

## 1. Dziennik

- [x] 1.1 Dodać moduł `applog` (D1–D3, D5): wpisy, bufor 5000, wyjście na stderr, przełącznik DEBUG. Testy: kolejność i limit, próg poziomów, brak wpisów DEBUG bez przełącznika, format linii konsoli.
- [x] 1.2 Dodawać wpisy z `Core::info` i `Core::error` bez zmiany paska stanu (D4); zastąpić `HLOG_RIG_DEBUG` wpisami DEBUG w `rig.rs`. Test: błąd i informacja dają wpisy ERROR i INFO, a `status` zachowuje się jak dotąd.
- [x] 1.3 Dodać `parse_args` (`--debug`, ścieżka logu, nieznany argument) i użyć go przy starcie. Testy kombinacji argumentów, w tym `hlog --debug` bez ścieżki i `hlog log.hlog --debug`.

## 2. Okno

- [x] 2.1 Dodać `WindowKind::AppLog` (D6) z pozycją „Dziennik” w menu Okno na macOS i na pasku menu, tytułem i tłumaczeniami PL/EN. Okno zawsze osobne, także w trybie jednookienkowym, i dostępne bez logu. Testy: otwarcie w obu trybach bez ramki, filtr progu, pozycja w menu bez otwartego logu.
- [x] 2.2 Opisać w README okno Dziennik i argument `--debug`. Sprawdzić ręcznie na macOS: okno w obu trybach, dopisywanie wpisów w trakcie pracy, filtr i wpisy DEBUG radia z `--debug`.
