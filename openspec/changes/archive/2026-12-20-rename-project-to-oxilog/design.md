# Projekt zmiany nazwy

## Kontekst

Nazwy produktu występują w manifestach aplikacji, rdzenia i generatora map, w katalogu danych, tłumaczeniach oraz w kilku formatach wymiany. `store.rs` zawiera również import ustawień eframe z klucza `hlog.settings`. Widok About w iced ma stały obszar 500 × 400 i skaluje grafikę do miejsca pozostałego nad podpisem.

## Cele i granice

Nowa instalacja ma własną tożsamość w systemie i własny katalog danych. Zmiana dotyczy lokalnego projektu. Publikacja repozytorium i zmiany w usłudze GitHub są poza jej zakresem. Adres w oknie jest linkiem: kliknięcie otwiera go w domyślnej przeglądarce systemu (`open` na macOS, `rundll32 url.dll,FileProtocolHandler` na Windows, `xdg-open` na Linuksie). Okno „O programie” ma w pasku tytułu samą nazwę „OxiLog”.

## Decyzje

- Stosować nazwę produktu OxiLog, binarium `oxilog`, pakiety `oxilog-app`, `oxilog-core`, `oxilog-mapdata` oraz identyfikator pakietu `pl.oxilog.desktop`. Włączyć adres GitHub do metadanych Cargo i użyć tej wartości w widoku About. Wersja nadal pochodzi z Cargo.
- W `about_view.rs` umieścić adres w osobnym wierszu pod wersją. Pozostawić grafice elastyczną wysokość, dzięki czemu zachowa proporcje, maskę krawędzi i oba warianty motywu. Sprawdzić również, czy same grafiki zawierają dawny napis, i w razie potrzeby go zaktualizować.
- Zmienić katalog używany przez ustawienia, cache i definicje zawodów oraz prefiks zmiennych środowiskowych na `OXILOG_`. Usunąć ścieżkę importu HLog. Test pierwszego uruchomienia ma używać izolowanych katalogów. Dane użytkownika nie wymagają operacji na dysku podczas wdrożenia.
- W dialogach plików zastąpić rozszerzenie `hlog` rozszerzeniem `oxilog`, zachowując istniejący niezależny filtr SQLite. Brak wsparcia dla starych logów nie wymaga modyfikacji formatu bazy ani mechanizmu wykrywania i blokowania baz z poprzednich wersji.
- Zmienić nagłówek eksportu ADIF i PROGRAMID, User-Agent żądań oraz tekst wersji w heartbeat. Zachować identyfikator instancji WSJT-X używany do adresowania odpowiedzi.

## Ryzyka i weryfikacja

Stare nazwy mogą pozostać w poleceniach pakowania, tekstach obu języków lub aktywnych planach. Sprawdzić wynik `cargo metadata`, zbudować workspace, uruchomić testy i przejrzeć wyszukanie starej nazwy w bieżących źródłach i dokumentacji. W aktywnej zmianie `add-about-window` uzgodnić literalny wymóg „HLog” z OxiLog przed archiwizacją. Historyczne archiwum OpenSpec dokumentuje wcześniejsze wydania.
