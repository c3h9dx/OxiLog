# Projekt: porządek w oknie Ustawień

## Context

- `settings_contents` w `ui.rs` rysuje rząd przycisków z `.wrap()` i jedno wspólne przewijanie dla każdej karty.
- W trybie jednookienkowym karta Ustawień ma 620 px (588 px na treść), a osobne okno domyślnie 520 px.
- `LogState.editor: Option<ProfileEditor>` oznacza dziś otwarte okno „Profil QSO”. Korzystają z tego `settings_dialogs`, `window_dialog_close` (Esc), `dialog_open` (blokada skrótów) i `focus_macro`. Udany zapis ustawia `editor = None`.
- Zakładki z podkreśleniem są sprawdzone w `spikes/iced-widgets` (`underlined_tabs`).

## Goals / Non-Goals

**Goals:**

- Zakładki bez nowej zależności.
- Edycja profilu, która nie jest oknem dialogowym.

**Non-Goals:**

- Ogólny widżet zakładek dla innych okien.
- Zmiana żądań do `crates/core`.

## Decisions

### D1. Zakładki z przycisków

Zakładka to przycisk bez tła i kreska 2 px w kolorze głównym motywu pod wybraną, a pod całym rzędem linia pozioma, tak jak w próbie. Rząd nie zawija się, tylko jest w poziomym przewijaniu, którego pasek nie zasłania zakładek.

Alternatywy:

- `iced_aw::Tabs`: nowa zależność dla kilkunastu linii kodu.
- Lista kart po lewej: zabiera szerokość, której potrzebuje karta Profile QSO.

### D2. Karty

`SettingsTab` traci `Station`, a `Modes` i `Qrg` zastępuje `Bands`. Kolejność w enumie i w rzędzie jest ta sama. Domyślna zostaje `General`.

Karta `Bands` pokazuje najpierw emisje, bo są niskie, a pod nimi tabelę granic. Uwaga o ustawieniach lokalnych jest raz. `leave_qrg` działa przy wyjściu z `Bands`, czyli zaznaczanie emisji nie porzuca niedokończonego wpisu w tabeli.

Na karcie Ogólne kolejność to: język, tryb okien, stanowisko (nazwa i multi-op), internet.

### D3. Rozmiar

Osobne okno ma domyślnie 620 × 560 px. Siedem zakładek zajmuje według szacunku ok. 560 px; test mierzy to w obu językach.

### D4. Karta Profile QSO

- Po lewej lista o stałej szerokości ok. 170 px: nazwa, znak, kłódka i wybór aktywnego profilu, a nad listą „Nowy profil”. Po prawej pola, a pod nimi przyciski.
- Lista i pola przewijają się osobno, a przyciski są zawsze widoczne. Dlatego ta karta nie korzysta ze wspólnego przewijania.
- Pola wypełniają szerokość po etykiecie zamiast stałych 240 px.
- Profil otwarty w polach ma tło wyróżnienia, a aktywny znacznik wyboru. To dwie różne rzeczy: kliknięcie nazwy nie zmienia aktywnego profilu.

### D5. Stan edycji

`editor` oznacza teraz profil pokazany po prawej, a nie okno. Znika więc z `settings_dialogs`, `window_dialog_close`, `dialog_open` i `focus_macro`.

- Wejście na kartę bez `editor` wybiera profil aktywny, a gdy go nie ma, pierwszy z listy. Bez profili pokazuje pusty formularz nowego.
- Po zapisie i utworzeniu `editor` jest budowany od nowa z zapisanego profilu. Po usunięciu wybór jest taki jak przy wejściu.
- Po odświeżeniu listy profili `editor` bez zmian użytkownika bierze nowe dane, a ze zmianami zostaje.

### D6. Niezapisane zmiany

`ProfileEditor` pamięta wartości początkowe, więc „zmieniony” to porównanie z nimi, a wpisanie i cofnięcie tekstu nie jest zmianą.

- Inny profil, nowy profil i zamknięcie Ustawień przy zmianach otwierają pytanie „Odrzucić niezapisane zmiany profilu „Dom”?” z przyciskami „Tak” i „Nie”. Esc znaczy „Nie”. Pytanie pamięta, co zrobić po „Tak”.
- Zamknięcie osobnego okna przyciskiem systemowym idzie tą samą drogą.
- Przejście na inną kartę zostawia zmiany bez pytania.
- „Zablokuj” i „Przywróć dane z profilu w QSO…” są nieaktywne przy zmianach, bo działają na zapisanym profilu.

Alternatywy:

- Trzeci przycisk „Zapisz”: zapis może pokazać błąd albo osobne potwierdzenie liczby QSO, więc wymagałby łańcucha pytań.
- Zapis od razu, jak w innych ustawieniach: każda zmiana pola dotyczy powiązanych QSO i wymaga potwierdzenia.

## Risks / Trade-offs

- [Dłuższe nazwy po angielsku albo nowe karty nie zmieszczą się w rzędzie] → przewijanie w poziomie i test szerokości w obu językach.
- [Zmiany profilu przepadają przy zamknięciu programu albo logu] → tak jest dziś w oknie Profil QSO; poza zakresem.
- [Edycja profilu nie blokuje już skrótów zawodów w trybie wielookienkowym] → działają wtedy tak samo jak przy pozostałych kartach Ustawień.
