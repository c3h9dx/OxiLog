# Tasks

## 1. Weryfikacja ryzyk ze spike'a (przed kodem UI)

- [x] 1.2 Sprawdzić na macOS (interfejs dostępności używany przez VoiceOver), czy pola tekstowe panelu wpisu spike'a są dostępne i mają nazwy. Jeśli nie, znaleźć przyczynę i obejście. Weryfikacja: wynik i obejście opisane w `design.md` (Risks, „Pola tekstowe bez nazwy dla czytnika ekranu”).
- [x] 1.3 Wpisać wynik 1.2 do `design.md` (D1, Risks). Jeśli blokuje on wybór stosu, wstrzymać dalsze zadania i zaktualizować plan. Weryfikacja: `openspec validate add-log-core --strict` przechodzi, a ryzyko „czytnik ekranu” ma w `design.md` zapisany wynik dla macOS.

## 2. Szkielet projektu

- [x] 2.1 Utworzyć cargo workspace w katalogu głównym projektu z crate'ami `crates/core` (biblioteka, bez zależności od egui) i `crates/app` (binarka). Weryfikacja: `cargo build --workspace` przechodzi, a `cargo tree -p core` nie zawiera egui ani eframe.
- [x] 2.2 Dodać przypięte zależności z D1: w `core` sqlx (sqlite, runtime tokio), tokio, uuid (v7), serde; w `app` eframe 0.38, egui_extras 0.38, serde, a na macOS muda. Weryfikacja: `cargo build --workspace` przechodzi, a wersje są przypięte w `Cargo.toml` (bez zakresów pozwalających na nową wersję główną egui).
- [ ] 2.3 Skonfigurować CI (GitHub Actions; do zmiany, jeśli repozytorium będzie gdzie indziej) na macOS: budowanie, `cargo test --workspace`, `cargo clippy -- -D warnings`. Weryfikacja: przebieg CI kończy się sukcesem.
- [x] 2.4 Napisać `README.md` projektu: wymagania, budowanie i uruchamianie testów na macOS. Weryfikacja: polecenia z README wykonane na czystym klonie dają działającą aplikację i przechodzące testy.

## 3. Schemat bazy i migracje (core)

- [x] 3.1 Zdefiniować w `core` jedną listę pól stacji (nazwa kolumny, nazwa pola ADIF, typ) zgodną z D5. Weryfikacja: test jednostkowy sprawdza, że lista zawiera wszystkie pola ze specyfikacji `qso-profiles` (Pola Profilu QSO) i że nazwy kolumn są unikalne.
- [x] 3.2 Napisać migrację nr 1 dla SQLite (`migrations/sqlite/0001_*.sql`): tabele `log_meta`, `schema_meta`, `qso_profile`, `qso`, `operator`; typy według D4; klucz obcy `qso.profile_id` z `ON DELETE RESTRICT`; widok `qso_effective` z `COALESCE` dla każdego pola stacji. Weryfikacja: test zgodności sprawdza, że kolumny pól stacji w `qso_profile`, `qso` i `qso_effective` odpowiadają liście z 3.1.
- [x] 3.3 Zaimplementować własny mechanizm migracji (D8): pliki SQL osadzone w programie, stosowanie brakujących migracji w transakcji, odmowa pracy z czytelnym błędem przy wersji nowszej od znanej. Weryfikacja: testy na SQLite w pamięci dla trzech przypadków: pusta baza → wersja 1; baza w wersji 1 → bez zmian; baza w wersji 99 → błąd „nowsza wersja schematu”.
- [x] 3.4 Otwierać połączenie SQLite z `foreign_keys = ON` i trybem WAL przez opcje połączenia sqlx (D7). Weryfikacja: test pokazuje, że usunięcie profilu z powiązanym QSO bez wybranej ścieżki kończy się błędem klucza obcego, a `PRAGMA journal_mode` zwraca `wal` dla bazy plikowej.
- [x] 3.5 Opisać schemat jako kontrakt w `docs/schema.md`: tabele, typy, widok `qso_effective` jako zalecany sposób odczytu, `schema_meta` i zasady migracji. Weryfikacja: każda tabela, kolumna i widok z migracji nr 1 występuje w dokumencie (porównanie ręczne przy przeglądzie).

## 4. Log (log-storage)

- [x] 4.1 Zaimplementować tworzenie logu w `core`: nowy plik SQLite, zastosowanie migracji, zapis backendu w `log_meta` (tylko do odczytu). Weryfikacja: test dla scenariusza „Utworzenie logu SQLite” i test, że API nie udostępnia zmiany backendu („Brak zmiany backendu”).
- [x] 4.2 Zaimplementować otwieranie istniejącego logu. Weryfikacja: test dla scenariusza „Ponowne otwarcie logu”: zapis profilu i QSO, zamknięcie, ponowne otwarcie, porównanie danych.
- [x] 4.3 Generować identyfikatory UUID v7 w `core` dla QSO i Profili QSO, niezmienne przy edycji. Weryfikacja: testy dla scenariuszy „Identyfikatory nie kolidują między logami” i „Identyfikator nie zmienia się przy edycji”.

## 5. Profile QSO (qso-profiles, core)

- [x] 5.1 Zdefiniować cechę (trait) repozytorium Profili QSO i implementację dla SQLite: tworzenie, odczyt, lista, walidacja (nazwa i znak stacji wymagane, pola stacji opcjonalne). Weryfikacja: testy dla scenariuszy „Utworzenie Profilu QSO aktywacji” i „Brak znaku stacji”.
- [x] 5.2 Zaimplementować edycję profilu w dwóch krokach: wyliczenie liczby QSO, których dotyczy zmiana (QSO bez nadpisania zmienianego pola), i zapis po potwierdzeniu. Weryfikacja: testy dla scenariuszy „Poprawka lokatora po aktywacji” (28 z 30 QSO zmienionych) i „Rezygnacja po ostrzeżeniu”.
- [x] 5.3 Zaimplementować przywracanie danych z profilu (usunięcie nadpisań pól stacji we wszystkich QSO profilu) z wyliczeniem liczby QSO przed potwierdzeniem. Weryfikacja: test dla scenariusza „Usunięcie nadpisań”.
- [x] 5.4 Zaimplementować blokadę i zdjęcie blokady. Zablokowany profil odrzuca edycję, przywracanie danych i usunięcie, ale przyjmuje nowe QSO. Weryfikacja: testy dla scenariuszy „Próba edycji zablokowanego profilu”, „Zdjęcie blokady” i „Logowanie na zablokowanym profilu”.
- [x] 5.5 Zaimplementować usuwanie profilu w obu ścieżkach (D5), każdą w jednej transakcji: (a) razem z QSO, (b) z przepisaniem wartości efektywnych do QSO i `profile_id = NULL`. Weryfikacja: testy dla scenariuszy „Usunięcie profilu testowego” i „QSO zachowują dane usuniętego profilu”.
- [x] 5.6 Zaimplementować aktywny Profil QSO w sesji: nowe QSO wiąże się z aktywnym profilem; po usunięciu aktywnego profilu zapis QSO wymaga wskazania innego. Weryfikacja: testy dla scenariuszy „Przełączenie na Profil QSO aktywacji i z powrotem” i „Profil nie może być aktywny po usunięciu”.

## 6. QSO (qso-logging, core)

- [x] 6.1 Zaimplementować zapis QSO z walidacją pól wymaganych (znak korespondenta, czas UTC, pasmo lub częstotliwość, emisja) i czasem UTC chwili zapisu. Weryfikacja: testy dla scenariuszy „Zapis kompletnego QSO” i „Brak znaku korespondenta”.
- [x] 6.2 Zaimplementować dziedziczenie i nadpisywanie pól stacji: QSO zapisuje tylko wartości nadpisane, a odczyt zwraca wartości efektywne z `qso_effective` z informacją, które pola są nadpisane. Weryfikacja: testy dla scenariuszy „QSO dziedziczy referencję”, „Nadpisanie lokatora”, „Nadpisanie mocy” i „Rozróżnienie pól w podglądzie QSO” (flagi nadpisania w wyniku odczytu).
- [x] 6.3 Zaimplementować cofnięcie nadpisania wybranego pola w pojedynczym QSO. Weryfikacja: test dla scenariusza „Powrót do wartości z profilu”.

## 7. Operator (operator-session, core)

- [x] 7.1 Zaimplementować stan sesji operatora: operator opcjonalny, niezależny od Profilu QSO, zapisywany w każdym nowym QSO (także pusty). Weryfikacja: testy dla scenariuszy „QSO zapamiętuje operatora”, „QSO bez operatora”, „Zmiana operatora nie zmienia zapisanych QSO” i „Zmiana Profilu QSO”.
- [x] 7.2 Zaimplementować regułę startu sesji: przy multi-op wymagany wybór operatora przed zapisem QSO, bez multi-op operator pusty. Zaimplementować regułę, że „brak operatora” jest dozwolony tylko bez multi-op. Weryfikacja: testy dla scenariuszy „Start z włączonym multi-op”, „Start z wyłączonym multi-op”, „Powrót do pustego operatora” i „Multi-op wymaga operatora” (na poziomie reguł w `core`).
- [x] 7.3 Zaimplementować listę znanych operatorów logu, uzupełnianą o nowo wpisany znak. Weryfikacja: test dla scenariusza „Nowy operator”.

## 8. Komunikacja rdzenia z UI (D2)

- [x] 8.1 Zaimplementować w `core` usługę uruchamianą na środowisku tokio w osobnym wątku, przyjmującą polecenia przez kanał i odsyłającą wyniki z wywołaniem funkcji wybudzającej UI. Weryfikacja: test integracyjny wysyła polecenia (utworzenie logu, profilu, zapis QSO) i odbiera wyniki w kolejności, a funkcja wybudzająca jest wywoływana po każdym wyniku.

## 9. Minimalne UI aplikacji (app)

- [ ] 9.1 Zbudować okno główne eframe połączone z usługą z 8.1 i ekran startowy: utworzenie logu z wyborem backendu (dostępny tylko SQLite) albo otwarcie istniejącego. Rysowanie tylko na zdarzenia, bez ciągłego odświeżania. Weryfikacja: ręczne przejście scenariuszy z `log-storage` (wybór backendu pokazany przed utworzeniem, backend widoczny i niezmienialny) oraz 0% CPU w bezczynności w pomiarze `ps`.
- [ ] 9.2 Zbudować panel Profili QSO: lista, tworzenie i edycja wszystkich pól, ostrzeżenie z liczbą QSO przed zapisem edycji i przed przywróceniem danych, blokada, usuwanie z wyborem ścieżki (a/b), wybór aktywnego profilu. Weryfikacja: ręczne przejście scenariuszy z `qso-profiles` w aplikacji.
- [ ] 9.3 Zbudować panel wpisu QSO: pola QSO, pola stacji pokazujące wartości efektywne, wizualne oznaczenie pól nadpisanych, nadpisanie i cofnięcie nadpisania pola. Weryfikacja: ręczne przejście scenariuszy z `qso-logging`, w tym „Rozróżnienie pól w podglądzie QSO”.
- [ ] 9.4 Zbudować tabelę QSO logu (`egui_extras::TableBuilder` z wirtualizacją) z podglądem wybranego QSO. Weryfikacja: log z 100 000 QSO (wygenerowanych w teście lub skryptem) przewija się płynnie, a podgląd pokazuje wartości efektywne.
- [ ] 9.5 Zbudować okno operatora (D6): Ctrl/Cmd+O, `egui::Modal` ignorujące Esc i kliknięcie obok, lista znanych operatorów, pole nowego znaku, pozycja „brak operatora” tylko bez multi-op, wymuszone otwarcie na starcie przy multi-op. Opcja multi-op w ustawieniach zapisana w lokalnym magazynie eframe. Weryfikacja: ręczne przejście scenariuszy z `operator-session`, w tym „Próba anulowania” i „Ustawienie dotyczy kopii programu” (dwie kopie programu na jednym logu).
- [ ] 9.6 Na macOS dodać natywny pasek menu przez muda z poleceniem „Zmień operatora…” (Cmd+O) przekazywanym kanałem do UI. Weryfikacja: menu widoczne na górze ekranu, a Cmd+O i polecenie z menu otwierają okno operatora.
- [ ] 9.7 Sprawdzić czytnikiem ekranu (VoiceOver) panel wpisu, panel Profili QSO i okno operatora w aplikacji, z obejściem ustalonym w 1.2. Weryfikacja: czytnik odczytuje etykiety i wartości wszystkich pól wpisu i przycisków okna operatora.
- [ ] 9.8 Sprawdzić w aplikacji na macOS kryteria pracy z oknem: wpis QSO z samej klawiatury, okno operatora, polskie znaki w polach, zapis i odtworzenie położenia i rozmiaru głównego okna po ponownym uruchomieniu. Dokowanie paneli i okna pływające należą do przyszłej zmiany „Środowisko pracy” (proposal, Poza zakresem, pkt 4). Weryfikacja: wynik każdego kryterium zapisany w opisie przeglądu zmiany; kryteria niespełnione opisane jako ryzyko w `design.md`.

## 10. Pakowanie i integracja

- [ ] 10.1 Skonfigurować pakowanie (`cargo-packager`) do `.app` na macOS. Weryfikacja: paczka się uruchamia, a menu aplikacji ma nazwę programu.
- [ ] 10.2 Przeprowadzić test integracyjny całej zmiany z paczki na macOS: utworzenie logu, Profile QSO (z aktywacją SOTA), QSO z nadpisaniami, edycja i blokada profilu, obie ścieżki usuwania, zmiana operatora, ponowne otwarcie logu. Weryfikacja: wszystkie kroki przechodzą, a wynik jest zapisany w opisie przeglądu zmiany.

## 11. Windows i Linux (później, po macOS)

- [ ] 11.1 Sprawdzić aplikację na Windows, Linux X11 i Linux Wayland według kryteriów z 9.8. Weryfikacja: wynik każdego kryterium dla tych platform wpisany do `design.md` (D1, Risks).
- [ ] 11.2 Sprawdzić panel wpisu, panel Profili QSO i okno operatora czytnikiem NVDA na Windows (interfejs UI Automation). Weryfikacja: NVDA odczytuje etykiety i wartości pól oraz przyciski okna operatora.
- [ ] 11.3 Rozszerzyć CI o Windows i Linux (na Linuksie z bibliotekami systemowymi winit/wgpu) i dopisać je do `README.md`. Weryfikacja: przebieg CI kończy się sukcesem na trzech systemach.
- [ ] 11.4 Rozszerzyć pakowanie o `.msi` (Windows) i AppImage (Linux). Weryfikacja: każda paczka instaluje się i uruchamia na swoim systemie.
- [ ] 11.5 Powtórzyć test integracyjny z 10.2 na Windows i Linuksie. Weryfikacja: wszystkie kroki przechodzą na obu systemach.

## Workflow follow-up

- Po przeglądzie sprawdzić zgodność kodu ze zmianą (`openspec-verify-change`, jeśli zostanie zainstalowany).
- Zarchiwizować zmianę `add-log-core` po spełnieniu wymagań przeglądu i sprawdzić, że specyfikacje trafiły do `openspec/specs/`.
