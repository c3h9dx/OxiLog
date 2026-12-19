# Projekt

## Kontekst

Komunikaty paska stanu przechodzą przez dwa miejsca: `Core::info` i `Core::error` w `crates/app/src/state.rs`, które ustawiają `Core::status`. Diagnostyka radia używa `eprintln!` przy zmiennej `HLOG_RIG_DEBUG` w zadaniu tokio (`crates/app/src/rig.rs`). Okna `Settings` i `EditQso` nie są ramkami (`WindowKind::is_frame`): w trybie wielookienkowym są oknami systemowymi, a w jednookienkowym oknami dialogowymi nad oknem głównym. `App::new` bierze pierwszy argument wywołania jako ścieżkę logu. Program nie używa biblioteki dziennika (`log`, `tracing`).

## Cele i zakres

**Cele:** dziennik sesji w pamięci, wyjście na konsolę, okno z filtrem progu, DEBUG z `--debug`.

**Poza zakresem:** zapis do pliku, filtr źródła i wyszukiwanie tekstu, kopiowanie i eksport wpisów, komunikaty bibliotek, nowe wpisy o zdarzeniach połączeń (Cluster, radio, WSJT-X) poza obecnymi komunikatami paska stanu.

## Decyzje

1. **Własny moduł zamiast biblioteki.** Moduł `crates/app/src/applog.rs` z globalnym dziennikiem (`OnceLock<Mutex<…>>`) i funkcjami `debug`, `info`, `warn`, `error(źródło, tekst)`. Globalny dostęp jest potrzebny, bo wpisy powstają też w zadaniach tokio (radio, WSJT-X). Fasada `log` przyjęłaby także komunikaty bibliotek (sqlx, wgpu, iced), których dziennik ma nie zawierać; własny moduł jest mniejszy i wystarczy na cztery poziomy.
2. **Wpis i bufor.** Wpis: czas UTC (sekundy), poziom, źródło (`&'static str`, np. `app`, `rig`, `wsjtx`), treść. Bufor `VecDeque` z limitem 5000 wpisów. Dziennik nie zapisuje niczego na dysku.
3. **Konsola.** Funkcja dodająca wpis wypisuje go od razu na stderr w formacie `2026-12-19T12:34:56Z WARN  wsjtx: treść`.
4. **Pasek stanu.** `Core::info` i `Core::error` dalej ustawiają `status` i dodatkowo dodają wpis INFO albo ERROR ze źródłem `app`. Wpisy mają treść w języku interfejsu, tak jak komunikat na pasku.
5. **DEBUG.** `applog::set_debug(bool)` przy starcie; przy wyłączonym DEBUG `debug(…)` nie tworzy wpisu ani nie pisze na konsolę. Argumenty wywołania czyta funkcja `parse_args`: `--debug` w dowolnym miejscu, pierwszy argument bez `--` to ścieżka logu, nieznany argument z `--` daje wpis WARN i jest pomijany. Zadanie radia używa `applog::debug("rig", …)` w miejscu `eprintln!`, a `HLOG_RIG_DEBUG` znika.
6. **Okno.** Nowy `WindowKind::AppLog`, nie-ramka, `needs_log` = false, z nową regułą `own_window`: okno systemowe także w trybie jednookienkowym (w tym trybie jedyne okno systemowe obok głównego), domyślny rozmiar ok. 720×420. Pozycja „Dziennik” w menu Okno pod listą okien roboczych: na macOS zwykła pozycja menu, na pasku menu Windows/Linux zwykły wpis. Treść okna: wybór progu (`pick_list`) i lista wpisów w `scrollable` przyklejonym do dołu (nowe wpisy widoczne bez przewijania), czcionka stała, poziom oznaczony kolorem z palety motywu (ERROR — danger, WARN — warning). Próg okna jest stanem okna na czas sesji (domyślnie INFO, z `--debug` DEBUG) i nie jest zapisywany w ustawieniach. Iced przerysowuje okna po każdym komunikacie; wpis dodany z zadania tokio wybudza pętlę iced istniejącym mechanizmem `wake` (`applog::set_waker`).

## Ryzyka i kompromisy

- Przy `--debug` odczyty radia (kilka na sekundę) wypychają starsze wpisy z bufora; bez `--debug` problem nie występuje.
- Mutex dziennika jest blokowany przez zadania tokio i wątek interfejsu; wpisy są krótkie, więc rywalizacja jest pomijalna.
- Program uruchomiony z Findera nie ma widocznej konsoli; wtedy wpisy są dostępne tylko w oknie Dziennik.
