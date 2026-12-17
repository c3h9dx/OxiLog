# Tasks

## 1. Spike: okna systemowe na macOS

- [x] 1.1 Zbudować na gałęzi roboczej prototyp z dwoma dodatkowymi oknami systemowymi (`show_viewport_immediate`) obok okna głównego i sprawdzić na macOS: natywne menu (⌘O, ⌘, i menu „Okno”) przy fokusie w każdym oknie, drzewo dostępności dodatkowego okna (pola z nazwami w VoiceOverze) i zużycie procesora w bezczynności przy trzech otwartych oknach. Weryfikacja: wyniki wpisane do `design.md` (Risks); bezczynność 0 ms CPU w 10 s mierzone `ps`; kod prototypu usunięty po zapisaniu wyników.

## 2. Tłumaczenia (ui-localization)

- [x] 2.1 Dodać `fluent-bundle` i `sys-locale`, moduł tłumaczeń z plikami `locales/pl.ftl` i `locales/en.ftl` wbudowanymi w program, pomocnika `tr` z argumentami i zastępowaniem brakującego klucza wersją angielską (D5). Weryfikacja: testy jednostkowe: klucz istniejący w obu językach, klucz tylko po angielsku (zastępstwo), formy „1 łączność / 2 łączności / 5 łączności” po polsku.
- [x] 2.2 Usunąć teksty dla użytkownika z rdzenia: `Error` niesie rodzaj błędu i kolumnę pola, `STATION_FIELDS` traci etykiety, `Display` błędów po angielsku (D5). Weryfikacja: `cargo test --workspace` przechodzi; `grep` po polskich znakach w `crates/core/src` (poza komentarzami i testami) nie znajduje tekstów dla użytkownika.
- [x] 2.3 Przenieść wszystkie teksty aplikacji, w tym komunikaty błędów rdzenia, etykiety pól stacji i natywne menu macOS, do plików tłumaczeń po polsku i angielsku. Weryfikacja: test sprawdza, że oba pliki mają ten sam zestaw kluczy; ręcznie: aplikacja po angielsku nie pokazuje polskich tekstów (zrzuty ekranu w opisie przeglądu).

## 3. Ustawienia lokalne i okno Ustawień (app-settings)

- [x] 3.1 Zastąpić obecne ustawienia wersjonowaną strukturą z D4 (tryb okien, język, nazwa stanowiska, multi-op, ostatni log, układy okien obu trybów) z wartościami domyślnymi dla brakujących pól. Weryfikacja: test jednostkowy wczytuje ustawienia w formacie z `add-log-core` bez utraty multi-op i ostatniego logu; test odrzuca nazwę stanowiska dłuższą niż 32 znaki.
- [x] 3.2 Zbudować okno Ustawień z kartami Profile QSO, Stanowisko, Ogólne, wyświetlane jak pozostałe okna trybu; zmiany działają od razu; przy przełączniku trybu okien opis ograniczenia dostępności trybu wielookienkowego (D9). Weryfikacja: ręcznie na macOS według scenariuszy „Ustawienia w trybie jednookienkowym”, „Ustawienia w trybie wielookienkowym”, „Przełączenie kategorii”, „Ustawienie nazwy stanowiska” i „Zmiana trybu okien z Ustawień”.
- [x] 3.3 Przenieść zarządzanie Profilami QSO (lista, edytor, blokada, przywracanie, usuwanie obiema ścieżkami, wybór aktywnego) na kartę Profile QSO i usunąć panel profili z widoku roboczego. Weryfikacja: ręcznie scenariusze „Edycja profilu z Ustawień” i „Ustawienia bez otwartego logu”; testy rdzenia `qso_profiles` nadal przechodzą.
- [x] 3.4 Dodać wybór języka na karcie Ogólne z językiem systemu przy pierwszym uruchomieniu. Weryfikacja: ręcznie scenariusze „Zmiana języka w czasie pracy” (wszystkie otwarte okna i menu macOS) i „Pierwsze uruchomienie w systemie po polsku”.

## 4. Warstwa okien (workspace-windows)

- [x] 4.1 Wprowadzić wspólny interfejs okna i dwa opakowania: podokno MDI (`egui::Window` w oknie głównym) i okno systemowe (viewport) (D1, D2), z rolą grupy i nazwą dla czytnika ekranu (D9). Weryfikacja: test jednostkowy stanu okien (otwarte, zamknięte, prostokąty) niezależnego od trybu; drzewo dostępności (narzędzie AX) pokazuje każde okno jako nazwaną grupę.
- [x] 4.2 Zaimplementować okno główne w obu rolach (D3): w trybie jednookienkowym obszar podokien z paskiem stanu, w wielookienkowym New QSO z paskiem stanu; menu egui na Windows i Linuksie; zamknięcie okna głównego kończy program, zamknięcie innego okna je ukrywa. Weryfikacja: ręcznie na macOS scenariusze „Podokna wewnątrz okna głównego”, „Okna jako osobne okna systemowe”, „Zamknięcie okna głównego”, „Pasek stanu w trybie wielookienkowym”.
- [x] 4.3 Dodać wspólną listę poleceń menu i menu „Okno” na macOS (pozycje okien, przełącznik trybu) oraz „Ustawienia…” z ⌘, (D8). Weryfikacja: ręcznie scenariusz „Otwarcie zamkniętego okna z menu” i przełączenie trybu z menu.
- [x] 4.4 Zapisywać i odtwarzać układ okien osobno dla każdego trybu, z przesunięciem okien spoza widocznego obszaru (D3). Weryfikacja: test jednostkowy przycinania prostokąta do obszaru ekranu; ręcznie scenariusze „Odtworzenie układu po ponownym uruchomieniu”, „Osobne układy obu trybów” i „Przełączenie zachowuje wpisane dane”.

## 5. Lokator korespondenta i edycja QSO (qso-logging, core)

- [x] 5.1 Dodać migrację 2: kolumna `qso.grid` i odtworzony widok `qso_effective` (D7); zaktualizować `docs/schema.md`. Weryfikacja: testy migracji (pusta baza → 2, baza w wersji 1 z QSO → 2 bez utraty danych, wersja 99 → błąd); dokument opisuje nową kolumnę i migrację 2.
- [x] 5.2 Dodać lokator korespondenta do zapisu QSO z walidacją Maidenhead i wielkimi literami. Weryfikacja: testy scenariuszy „Zapis lokatora korespondenta” i „Niepoprawny lokator” oraz przypadki 2, 4, 6, 8 znaków.
- [x] 5.3 Dodać operację edycji zapisanego QSO, z tą samą walidacją co zapis i bez zmiany operatora i profilu, dostępną przez usługę rdzenia. Weryfikacja: testy scenariuszy „Poprawka znaku” i „Usunięcie wymaganego pola”.
- [x] 5.4 Dodać zapytanie listy QSO zwracające lekkie wiersze z kolumnami okna Log, nazwą Profilu QSO i maską nadpisań (D6). Weryfikacja: test zgodności wartości wierszy z pełnym rekordem `Qso`; pomiar dla 100 000 QSO (przykład `generate`): czas wczytania i pamięć procesu zapisane w opisie przeglądu, pamięć poniżej 150 MB.

## 6. Okno New QSO (qso-entry)

- [x] 6.1 Zbudować okno New QSO w układzie Standard: pola łączności z lokatorem korespondenta, rozwijana sekcja danych stacji z podpowiedziami z aktywnego profilu (pola o pełnej szerokości), wybór aktywnego Profilu QSO z listy. Weryfikacja: ręcznie scenariusze „Pola okna New QSO” i „Zmiana profilu na SOTA”.
- [x] 6.2 Zapewnić pracę z klawiatury i czyszczenie pól po zapisie: Tab, Enter zapisuje, Esc czyści, kursor wraca do znaku, zachowane częstotliwość, pasmo i emisja. Weryfikacja: ręcznie scenariusze „Zapis Enterem” i „Kolejne QSO na tej samej częstotliwości”.
- [x] 6.3 Obsłużyć brak aktywnego Profilu QSO: informacja w oknie i wskazanie karty Profile QSO. Weryfikacja: ręcznie scenariusz „Próba zapisu bez profilu”.

## 7. Okna Log, Last QSO i Edycja QSO (log-view)

- [x] 7.1 Zbudować okno Log na wspólnej liście wierszy (D6): tabela z kolumnami ze specyfikacji, wyróżnienie nadpisań, liczba QSO z odmianą, aktualizacja po zapisie QSO. Weryfikacja: ręcznie scenariusz „Nowe QSO na liście”.
- [x] 7.2 Dodać sortowanie po kolumnach, wyszukiwanie po fragmencie znaku i filtry (pasmo, emisja, Profil QSO, operator, zakres dat) z czyszczeniem jednym poleceniem; logikę umieścić w module testowalnym bez UI. Weryfikacja: testy jednostkowe scenariuszy „Sortowanie według znaku”, „Wyszukanie fragmentu znaku”, „Filtr pasma i emisji”, „Wyczyszczenie filtrów”; test wydajności: sortowanie i filtr na 100 000 wierszy poniżej 0,5 s w wersji release.
- [x] 7.3 Zbudować okno Last QSO z dokładnym dopasowaniem znaku wpisanego w New QSO, aktualizowane podczas pisania. Weryfikacja: test jednostkowy doboru wierszy; ręcznie scenariusz „Wcześniejsze łączności ze stacją”.
- [x] 7.4 Zbudować okno Edycja QSO otwierane dwukrotnym kliknięciem w Log i Last QSO: pola łączności, nadpisania danych stacji, cofnięcie nadpisania. Weryfikacja: ręcznie scenariusze „Cofnięcie nadpisania w Edycji QSO” i „Poprawka znaku” z poziomu UI.

## 8. Start z ostatnim logiem (log-storage)

- [ ] 8.1 Przy starcie otwierać ostatnio używany log; przy braku pliku albo błędzie pokazać ekran wyboru logu z przyczyną; log z argumentu ma pierwszeństwo i zostaje zapamiętany. Weryfikacja: ręcznie trzy scenariusze wymagania „Otwieranie ostatnio używanego logu przy starcie”.

## 9. Integracja na macOS

- [ ] 9.1 Zbudować paczkę (`cargo packager --release -p hlog-app`) i przejść na niej w obu trybach okien: utworzenie logu, profile w Ustawieniach, QSO z klawiatury z lokatorem korespondenta, Log z sortowaniem i filtrem, Last QSO, Edycja QSO, przełączenie trybu i języka, ponowne uruchomienie z ostatnim logiem. Weryfikacja: wynik każdego kroku zapisany w opisie przeglądu (`review.md` zmiany).
- [ ] 9.2 Sprawdzić VoiceOverem w trybie jednookienkowym okna New QSO, Log, Ustawienia (wszystkie karty) i Edycja QSO, a w wielookienkowym okno główne New QSO (ograniczenie z D9), oraz bezczynność procesora przy wszystkich oknach otwartych na logu ze 100 000 QSO. Weryfikacja: VoiceOver czyta nazwy okien, pól i przycisków; 0 ms CPU w 10 s; wynik w opisie przeglądu.

## Workflow follow-up

- Przed rozpoczęciem zadań zarchiwizować zmianę `add-log-core` (ta zmiana dodaje wymagania do jej możliwości `qso-logging` i `log-storage`).
- Weryfikacja na Windows i Linuksie w zmianie `add-platforms` (zadanie 2.3).
