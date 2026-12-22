# Tasks

## 1. Dane z ADXO

- [x] 1.1 Dodać `crates/app/src/dxpedition.rs` z typem `Expedition` i odczytem kanału RSS: podmiot, trzy postaci zakresu dat i pojedynczy dzień, pomijanie nieczytelnych wpisów z jednym WARN, błąd przy braku czytelnych wpisów (design D2). Próbkę kanału z 2026-12-22 zapisać jako dane testowe, skróconą do wpisów użytych w testach. Weryfikacja: testy wszystkich postaci dat, daty niemożliwej, końca przed początkiem oraz scenariuszy „Jeden błędny wpis” i „Zmieniony format kanału”.
- [x] 1.2 Wyłuskiwanie znaków ekspedycji według design D3. Weryfikacja: testy scenariuszy „Znak łamany z opisu”, „Kilka znaków jednej ekspedycji” i „Znak jeszcze nieznany” oraz testy wpisów `T8` (T88RU, T88SM, T88HS), `JD1` (JJ0XMT/JD1), `5X7W` (także 5X1Q) i `J6` (bez J68HZ).
- [x] 1.3 Zbiór `adxo` z odstępem 24 h i limitem 1 MB, wczytanie kopii przy starcie, `"adxo"` w `online_feeds`, subskrypcja i stan w `app.rs` (design D2). Weryfikacja: test `online_feeds` przy włączonym i wyłączonym `internet`, test adresu i nagłówków zapytania bez danych użytkownika, testy scenariuszy `app-log` „Nieudane pobranie ekspedycji” i „Aktualizacja ekspedycji” oraz test, że nieudane pobranie zostawia poprzednią listę.

## 2. Wybór wierszy i dopasowanie spotów

- [x] 2.1 Funkcja wybierająca wiersze dla podanego dnia: zakres 60 dni, kolejność i znacznik „trwa”. Weryfikacja: testy scenariuszy „Granica 60 dni”, „Kolejność”, „Koniec ekspedycji o północy”, „Pierwszy dzień ekspedycji”, „Ekspedycja nadchodząca” i „Dwa pobyty z tym samym znakiem”.
- [x] 2.2 `call_key` i wyznaczanie wierszy ze spotem (design D5). Weryfikacja: testy scenariuszy „Odwrotna kolejność części znaku”, „Znak domowy operatora”, „Ten sam znak w dwóch wierszach”, „Spot wygasa”, „Spot ukryty filtrem pasma” i „Ekspedycja zaczęła wcześniej” oraz test dodatków `/P`, `/M` i `/QRP`.

## 3. Okno DX-pedition

- [x] 3.1 `WindowKind::Dxpeditions` w `settings.rs`, `windows.rs`, `dock.rs` i `ui.rs`, z tytułem w `pl.ftl` i `en.ftl` (design D6). Weryfikacja: test otwarcia i zamknięcia z menu, test odtworzenia okna z zapisanych ustawień i test kompletności tłumaczeń.
- [x] 3.2 `dxpedition_view.rs`: tabela, zaznaczenie trwających, wyróżnienie ze spotem, komunikaty o braku danych i braku ekspedycji zamiast tabeli, nic pod tabelą (design D6). Weryfikacja: testy wyboru komunikatu dla scenariuszy „Pierwsze uruchomienie bez zgody na internet” i „Pusty zakres”, test formatu dat ze scenariusza „Wiersz ekspedycji” i test kontrastu kolorów wyróżnienia na obu tłach wiersza w jasnym i ciemnym wyglądzie.
- [x] 3.3 Przerysowanie co 60 s tylko przy otwartym oknie. Weryfikacja: test, że subskrypcja jest przy otwartym oknie, a przy zamkniętym jej nie ma.
- [x] 3.4 Opisać w `README.md` okno DX-pedition, źródło ADXO, odstęp pobierania, kopię `cache/adxo.json` i oba oznaczenia. Weryfikacja: opis zgodny ze spec `dxpeditions`.
- [x] 3.5 Poprawki po próbie okna: pomijać trwające ekspedycje bez znaku (design D7) i dać zielone tło całemu wierszowi ekspedycji ze spotem (design D6), z opisem w `README.md`. Weryfikacja: test scenariusza „Trwająca ekspedycja bez znaku” oraz test różnych teł i kontrastu tekstu w jasnym i ciemnym wyglądzie.

## 4. Sprawdzenie całości

- [x] 4.1 Uruchomić `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` i `openspec validate add-dxpedition-window --strict`. Weryfikacja: wszystkie trzy przechodzą.
- [x] 4.2 Ręcznie, z dostępem do internetu i połączonym Clusterem: otworzyć okno w obu trybach okien i obu wyglądach, porównać kilka wierszy ze stroną ADXO, poczekać na spot jednej z ekspedycji, potem wyłączyć „Łącz się z internetem” i uruchomić program ponownie. Weryfikacja: operator potwierdza zgodność wierszy, oba oznaczenia, listę z kopii i brak wpisów o pobieraniu ADXO w Dzienniku po wyłączeniu.
