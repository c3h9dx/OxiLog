# Tasks

## 1. Moduły bez UI niezależne od egui (D5, D11)

- [x] 1.1 Zastąpić w `settings.rs` i `windows.rs` typy `egui::{Rect, Vec2, pos2}` własnym typem prostokąta z polami `min`/`max` zgodnymi z zapisem `emath`. Weryfikacja: istniejące testy `settings` i `windows` przechodzą; nowy test: zapis `multi_layout` z wersji egui (RON z `min: (x, y: …)`) wczytuje się do nowego typu bez zmian wartości.
- [x] 1.2 Dodać `store.rs`: odczyt i atomowy zapis `<katalog danych>/hlog/settings.ron` (wersja 3) oraz jednorazowy import z `app.ron` eframe (klucz `SETTINGS_KEY`) z przeniesieniem języka, trybu, multi-op, nazwy stanowiska, ostatniego logu i układu trybu wielookienkowego, bez układu podokien MDI. Weryfikacja: testy na plikach tymczasowych: zapis i odczyt, import z przykładowego `app.ron` (pola przeniesione, `single_layout` domyślny, `app.ron` niezmieniony), brak obu plików → ustawienia domyślne, uszkodzony plik → ustawienia domyślne bez paniki.
- [x] 1.3 Dodać `dock.rs`: drzewo ramek (podział: oś, proporcja; liść: `WindowKind`), układ domyślny z D2, zamknięcie ramki z zapamiętaniem sąsiada, osi i strony, ponowne otwarcie według D2, konwersja do i z `pane_grid::Configuration`, zapis w `single_layout`. Weryfikacja: testy jednostkowe: układ domyślny (4 ramki, proporcje z D2), zamknięcie Mapy i ponowne otwarcie wraca po prawej stronie Logu, otwarcie po zamknięciu sąsiada trafia do krawędzi okna, pierwsza ramka w pustym drzewie wypełnia całość, zapis i odczyt RON zachowuje drzewo.

## 2. Szkielet aplikacji iced (D1, D6, D10)

- [x] 2.1 Zamienić w `crates/app` i w `Cargo.toml` obszaru roboczego zależności `eframe` i `egui_extras` na `iced` 0.14 (`canvas`, `tokio`, `advanced`), `dirs`; uruchomić `iced::daemon` z oknem głównym, kanałem `Wake` dla rdzenia, stanem logu przeniesionym z `app.rs` do `state.rs`, ekranem startowym i paskiem stanu; moduł stylów z D10. Weryfikacja: `cargo build --workspace` i `cargo test --workspace` przechodzą; ręcznie: start bez logu pokazuje ekran startowy, utworzenie i otwarcie logu działa (scenariusze `log-storage`), pasek stanu pokazuje backend, profil, operatora i liczbę QSO.
- [x] 2.2 Zapis ustawień przy zmianie z opóźnieniem 500 ms i brak stałego taktu (D5, D6). Weryfikacja: ręcznie: zmiana języka zapisuje `settings.ron` w ciągu 1 s; przy otwartym logu i wszystkich ramkach bez Mapy Monitor aktywności pokazuje 0% CPU w bezczynności przez 30 s.
- [x] 2.3 Menu macOS (`muda`) podpięte do poleceń, z odświeżaniem etykiet po zmianie języka i stanu okien; skróty, w tym Cmd+O dla operatora. Weryfikacja: ręcznie: każde polecenie menu działa, scenariusze „Zmiana operatora skrótem klawiszowym” z `operator-session`.
- [x] 2.4 Pasek menu w oknie głównym dla Windows i Linuksa (D8): przyciski menu, lista poleceń jako nakładka, zamykanie kliknięciem obok i Esc, skróty z klawiatury (Ctrl+O). Weryfikacja: na macOS uruchomienie z przełącznikiem testowym pokazującym ten pasek (np. zmienna środowiskowa) i sprawdzenie każdego polecenia; sprawdzenie na Windows i Linuksie w `add-platforms`.

## 3. Okna robocze (D7, D9)

- [x] 3.1 New QSO: profil, pola łączności, dane stacji z nadpisaniami i cofaniem, Tab/Shift+Tab, Enter, Esc i fokus według D9. Weryfikacja: ręcznie wszystkie scenariusze `qso-entry` i `qso-logging` dotyczące wpisu (zapis z klawiatury, pola zachowywane, brak aktywnego profilu, szybki wybór profilu, nadpisanie i cofnięcie).
- [x] 3.2 Tabela QSO z wirtualizacją wierszy, sortowaniem, wyróżnieniem nadpisań, zaznaczeniem i dwuklikiem (D7); okno Log z wyszukiwaniem i filtrami; okno Last QSO. Weryfikacja: ręcznie scenariusze `log-view`; na logu 100 000 QSO (generator `hlog-core --example generate`): filtrowanie i przewijanie bez widocznego opóźnienia, pamięć w Monitorze aktywności zapisana w opisie przeglądu i nie większa niż w wersji egui.
- [x] 3.3 Okno Mapa na `canvas` z pamięcią i odświeżaniem terminatora tylko przy otwartej Mapie (D6). Weryfikacja: ręcznie scenariusze `map-view` (azymut JO90 → JO62 około 300° i 471 km, terminator, praca bez sieci); przy otwartej Mapie najwyżej jedno przerysowanie na minutę w bezczynności.

## 4. Ramki dokowane i okna dialogowe (D2, D3)

- [x] 4.1 Tryb jednookienkowy na `pane_grid` z drzewem z `dock.rs`: pasek tytułu ramki z zamknięciem, przesuwanie granic, przeciąganie na krawędź z podświetleniem miejsca, zamiana na środku, minimalne rozmiary; otwieranie i zamykanie z menu Okno. Weryfikacja: ręcznie scenariusze „Podokna wewnątrz okna głównego”, „Zmiana proporcji ramek”, „Zamknięcie ramki”, „Mapa przeniesiona na prawo od Logu”, „Podgląd miejsca upuszczenia”, „Mapa wraca na swoje miejsce”, „Pierwsza ramka po zamknięciu wszystkich” (`workspace-windows`).
- [x] 4.2 Okna dialogowe nad ramkami (D3): Ustawienia z kartami, Edycja QSO, edytor Profilu QSO, usuwanie i potwierdzenia, okno operatora, informacje o logu; warstwy zawsze obecne w drzewie, Esc zamyka. Weryfikacja: ręcznie scenariusze „Ustawienia w trybie jednookienkowym” i „Edycja QSO w trybie jednookienkowym”, scenariusze `app-settings`, `qso-profiles` i `operator-session`; po zamknięciu dialogu fokus i przewinięcie ramek bez zmian.
- [x] 4.3 Zapamiętanie układu ramek i okna głównego (D5). Weryfikacja: ręcznie scenariusz „Odtworzenie układu ramek”: przestawiony układ i proporcje wracają po ponownym uruchomieniu.

## 5. Tryb wielookienkowy i przełączanie (D4)

- [x] 5.1 Okna systemowe dla okien roboczych, Ustawień i Edycji QSO, śledzenie położenia i rozmiaru, zamknięcie okna głównego kończy program, okna potwierdzeń jako nakładki w oknie źródłowym. Weryfikacja: ręcznie scenariusze „Okna jako osobne okna systemowe”, „Zamknięcie okna głównego”, „Ustawienia w trybie wielookienkowym”, „Pasek stanu w trybie wielookienkowym”, „Odtworzenie układu po ponownym uruchomieniu”.
- [x] 5.2 Przełączanie trybu w czasie pracy z odtworzeniem układu po ustaleniu rozmiaru okna głównego (D4). Weryfikacja: ręcznie scenariusze „Przełączenie zachowuje wpisane dane” i „Osobne układy obu trybów”; trzykrotne przełączenie w obie strony nie zmienia zapisanych układów (porównanie `settings.ron`).

## 6. Pakowanie, dokumentacja i sprzątanie

- [x] 6.1 Usunąć z `crates/app` kod egui (`host.rs`, widoki egui) i zależności; zaktualizować `README.md` (budowanie, ustawienia w `settings.ron`, brak dostępności dla czytników) i opis pakietu w `Cargo.toml`. Weryfikacja: `cargo build`, `cargo test --workspace` i `cargo clippy --workspace --all-targets -- -D warnings` przechodzą; `cargo tree -p hlog-app` nie zawiera `eframe` ani `egui`.
- [x] 6.2 Pakowanie `cargo packager --release -p hlog-app` do `.app`; zapisać w `README.md` uwagę o ręcznym kopiowaniu pliku programu do pakietu (Risks). Weryfikacja: paczka instaluje się i uruchamia; pierwsze uruchomienie importuje ustawienia z `app.ron` wersji egui (kopia zapasowa `app.ron` przed testem i przywrócenie po nim).
- [x] 6.3 Zaktualizować zmianę `add-platforms`: zadanie 2.2 (NVDA, Orca) oznaczone jako wstrzymane do czasu dostępności w iced, zadanie 2.3 o ramki dokowane i pasek menu z D8, biblioteki systemowe iced w CI. Weryfikacja: `openspec validate add-platforms` przechodzi.

## 7. Test integracyjny

- [x] 7.1 Test integracyjny z paczki na macOS według zadania 10.2 zmiany `add-log-core` oraz obu trybów okien, z logiem 100 000 QSO. Weryfikacja: wszystkie kroki przechodzą; wynik, zużycie pamięci i CPU w bezczynności zapisane w opisie przeglądu.

## Workflow follow-up

- Po zakończeniu: przegląd i archiwizacja zmiany `switch-to-iced` (zmiany w specyfikacjach `workspace-windows`, `log-view`, `map-view`).
- Spike'i `spikes/qt-app` i `spikes/iced-app` zostają poza repozytorium; usunąć je po archiwizacji, jeśli nie będą już potrzebne.
