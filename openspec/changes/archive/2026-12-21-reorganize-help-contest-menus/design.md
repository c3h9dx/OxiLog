# Menu Pomoc i Contest: projekt

## Kontekst

Menu powstaje w dwóch miejscach. Na Windows i Linuksie `menubar.rs` opisuje listę `MENUS` i pozycje każdego menu według indeksu; pasek nie ma podmenu. Na macOS `menu_macos.rs` buduje menu systemowe (`muda`): podmenu OxiLog, Log, Operator, Dyplomy i Okno. Stan pozycji (aktywność bez logu, znaczniki okien, Dziennik) synchronizuje `NativeMenu::sync`, a tłumaczenia odświeża lista `labels`. Polecenia `Command::ToggleWindow(WindowKind::AppLog)` i `Command::ToggleWorkMode` oraz ich skróty już istnieją.

## Cele i granice

- Zmiana dotyczy wyłącznie układu menu. Polecenia, skróty, okna i ustawienia zostają bez zmian.
- Nie dodajemy nowych pozycji do menu Contest ani Pomoc poza opisanymi w propozycji.

## Decyzje

- **Te same polecenia w nowym miejscu.** Pozycje Dziennika i przełącznika trybu przenosimy, nie tworzymy ich kopii. Dzięki temu znacznik Dziennika i aktywność przełącznika bez logu działają przez obecną synchronizację. Alternatywa z pozostawieniem pozycji także w menu Okno odpada, bo specyfikacja wymaga ich usunięcia stamtąd.
- **Wyszukiwanie menu po nazwie, nie po indeksie.** W `menubar.rs` pozycje menu wybieramy według klucza tytułu (np. `menu-contest`), a nie stałego indeksu. Nowe menu przesuwa indeksy, a testy i kod odwołujące się do „menu nr 3” łatwo by się rozjechały. Pomocnicza funkcja zwraca pozycje menu o danym kluczu.
- **Istniejące menu Contest.** Menu z kluczem `menu-contest` („Contest” w PL i EN) i eksportem Cabrillo dodała zmiana add-contest-cabrillo-export, na pasku między Ustawieniami a Pomocą. Przełącznik trybu trafia na jego początek, przed eksport Cabrillo, a menu przesuwa się za Operatora.
- **macOS: menu Pomoc jako menu pomocy systemu.** Podmenu Pomoc rejestrujemy przez `set_as_help_menu_for_nsapp`, tak jak menu Okno przez `set_as_windows_menu_for_nsapp`. System dokłada wtedy własne pole wyszukiwania poleceń, czego oczekują użytkownicy macOS. „O programie OxiLog” zostaje w menu OxiLog.
- **Kolejność menu w jednym miejscu na platformę.** Na Windows i Linuksie decyduje kolejność w `MENUS`, a na macOS kolejność dołączania podmenu. Test sprawdza obie listy z wymaganiem „Kolejność menu programu”.

## Ryzyka

- [Użytkownicy szukają poleceń w starym miejscu] → README opisuje nowe położenie, a skrót Ctrl+L / Cmd+L się nie zmienia.
- [Na macOS menu nie da się sprawdzić automatycznym testem bez sesji okienkowej] → test obejmuje kolejność i zawartość opisu menu, a wygląd w systemie sprawdzamy ręcznie.
