# Projekt: osobne okno na dialogi w trybie wielookienkowym

## Context

Motywacja: proposal.md, „Why”. Stan, który wyznacza rozwiązanie:

- `main_view` rysuje 12 okien dialogowych jako warstwy `modal`. `main_dialogs()` podaje, które są otwarte, a `main_dialog_focus` (D1–D3 z `raise-main-dialogs`) uaktywnia okno główne.
- Obsługa klawiszy okna Operator, Cabrillo i „Problematycznych wpisów” sprawdza `id == self.main_id`.
- `opaque` z iced zatrzymuje tylko naciśnięcia myszy. Klawisze nadal trafiają do pola z fokusem pod warstwą.
- iced pozwala ustawić przyciski minimalizowania i zamykania tylko przy otwieraniu okna. Możliwość zmiany rozmiaru można przełączać później (`window::set_resizable`).
- Na macOS `rfd` przyczepia wybór pliku do okna, które jest w tej chwili główne w systemie. Import potwierdzeń zamyka swoje okno dialogowe tuż przed wyborem pliku.
- `App::monitor` zna rozmiar jednego ekranu, bez jego położenia, a `clamp_to_monitor` zakłada początek w punkcie 0, 0.
- Część wysokości w oknach dialogowych liczy się z `main_size` (Operator, Cabrillo, „Problematyczne wpisy”).

## Goals / Non-Goals

**Goals:**

- Jedno miejsce decyduje, które okno dialogowe jest najwyższe i w którym oknie systemowym jest rysowane.
- Treść okien dialogowych jest wspólna dla obu trybów.

**Non-Goals:**

- Panele i arkusze macOS z własną treścią: iced ich nie udostępnia.
- Kilka okien dialogowych obok siebie.

## Decisions

### D1. Jedno okno poza układem okien

Identyfikator okna trzyma osobne pole `App`, a nie nowy `WindowKind`. `WindowKind` trafia do menu, układów trybów i `settings.ron`, a tego okna nie wolno tam zapisać. `after_update` otwiera okno, gdy w trybie wielookienkowym jest otwarte okno dialogowe, a zamyka, gdy nie ma żadnego albo zmienił się tryb.

Odrzucone: osobny rodzaj okna dla każdego z 12 okien dialogowych. Przy blokadzie New QSO nie daje nic poza większą liczbą stanów.

### D2. Najwyższe okno dialogowe

Wyliczenie `MainDialog` i funkcja `top_main_dialog()` zastępują tablicę pozycji. Kolejność jest taka jak warstwy w `main_view`, z Operatorem na wierzchu. Osobne okno rysuje tylko najwyższe okno dialogowe, a nie stos warstw, bo rozmiar ma pasować do tego, co widać. Stan niższego jest w `App`, więc wraca bez zmian; ginie tylko położenie przewijania.

`main_view` zachowuje w obu trybach tę samą liczbę warstw, żeby przełączenie trybu nie przebudowało drzewa widżetów.

### D3. Rozmiar z pomiaru treści

Treść ma stałą szerokość, taką jak dziś, i jest w `scrollable`, więc układa się w swojej naturalnej wysokości niezależnie od okna. `sensor` podaje tę wysokość, a program ustawia `window::resize`, nie więcej niż wysokość ekranu z marginesem. Ten sam `scrollable` daje przewijanie, gdy treść się nie mieści albo system zignoruje zmianę rozmiaru.

Wybór zawodów z listą definicji ma co najmniej 300 px wysokości, bo iced rysuje listę rozwijaną tylko wewnątrz okna.

„Problematyczne wpisy” mają własny rozmiar początkowy 760 × 560 px i minimum, bez pomiaru, a pole wypełnia okno. Na czas ich pokazywania działa `set_resizable(true)`.

Okno otwiera się z ostatnią zmierzoną wysokością danego okna dialogowego, a za pierwszym razem ze stałą przybliżoną, żeby ograniczyć widoczny skok. Zadanie 1.1 sprawdza to przed resztą prac. Jeśli pomiar miga albo jest zawodny, każde okno dialogowe dostaje stały rozmiar z przewijaniem, a wymaganie „Rozmiar i położenie okna dialogowego” trzeba wtedy uzgodnić na nowo.

### D4. Położenie

Okno otwiera się wyśrodkowane w poziomie nad New QSO, przy jego górnej krawędzi. Do ekranu dociska się je tylko wtedy, gdy New QSO leży w znanym ekranie; inaczej `clamp_to_monitor` przeniosłoby je z drugiego monitora na pierwszy. Kolejne okno dialogowe w otwartym już oknie zostaje w tym samym miejscu.

### D5. Blokada New QSO

W trybie wielookienkowym `main_view` rysuje samo przyciemnienie bez karty. Warstwa przechwytuje mysz i klawiaturę, zanim zdarzenie dotrze do pól pod nią, a naciśnięcie myszy wysyła prośbę o uaktywnienie okna dialogowego. Zamknięcie programu i zdarzenia okna przechodzą dalej. Na Windows i Linuksie pasek menu w New QSO jest zablokowany tak jak dziś.

### D6. Fokus i klawisze

`main_dialog_focus` uaktywnia okno dialogowe zamiast głównego. Kursor w polu Operator jest ustawiany dopiero, gdy okno już istnieje. Warunki `id == self.main_id` przy klawiszach okien dialogowych zastępuje funkcja zwracająca okno, w którym są rysowane.

Raport przy nieaktywnym programie nie otwiera okna od razu, bo na części systemów nowe okno przejmuje klawiaturę. Otwarcie czeka na `Focused`, tak jak dziś uaktywnienie. New QSO jest w tym czasie już przyciemnione, a kliknięcie w nie pokazuje raport. Jeśli okno jest już otwarte, np. przy imporcie, treść zmienia się bez uaktywniania.

Po zamknięciu ostatniego okna dialogowego, które miało fokus, program uaktywnia New QSO. Dotąd było ono aktywne samo, bo okno dialogowe było w nim.

### D7. Pasek tytułu

Tytuł okna dialogowego przechodzi do paska tytułu, a wiersz z tytułem i „×” jest rysowany tylko w trybie jednookienkowym. `CloseRequested` tego okna wykonuje to samo co „×” najwyższego okna dialogowego: dla wyboru zawodów „Anuluj”, a dla Operatora i trwających operacji nic. `minimizable` jest wyłączone na stałe, bo po schowaniu okna New QSO byłoby zablokowane bez widocznej przyczyny.

### D8. Wybór pliku

Program podaje okno arkusza jawnie (`window::run` i `set_parent`): jest nim otwarte okno dialogowe. Okno dialogowe zamyka się dopiero po wyborze albo anulowaniu. Dotyczy to też „Importu potwierdzeń”, który dotąd znikał przed wyborem pliku. `rfd` na macOS zapamiętuje aktywne okno i po wyborze pokazuje je ponownie, więc okno zamknięte wcześniej wracało na ekran jako martwe (wykryte w próbie 4.1).

### D9. Tryb jednookienkowy

`modal` umieszcza kartę w `scrollable`. Gdy karta się mieści, nic się nie zmienia. Dotyczy to 12 okien dialogowych; Ustawienia i Edytuj QSO przewijają swoją treść same, a drugie przewijanie psuło w nich przejście do wskazanego pola.

### Wynik próby 1.1 (macOS, `spikes/dialog-window`)

- Pomiar przychodzi, zanim system zgłosi otwarcie okna, a nowy rozmiar obowiązuje po ok. 40 ms od otwarcia. Przy zmianie treści trwa to 10–50 ms. Gdy wysokość jest już znana, okno otwiera się od razu w dobrym rozmiarze.
- `window::resize` działa też przy oknie bez zmiany rozmiaru, a lewy górny róg zostaje w miejscu.
- `set_resizable` włącza i wyłącza zielony przycisk w otwartym oknie. Przy `minimizable: false` okna nie da się zminimalizować.
- Po zmianie szerokości pierwszy pomiar dotyczy jeszcze starej szerokości i trzeba go pominąć.
- Arkusz wyboru pliku przyczepia się do okna dialogowego, które zostaje, a przy zamykanym do podanego New QSO.

Dopasowanie rozmiaru działa, więc wyjście awaryjne ze stałymi rozmiarami nie jest potrzebne.

## Risks / Trade-offs

- [Okno widocznie zmienia rozmiar tuż po otwarciu] → zapamiętana wysokość z D3; próba w zadaniu 1.1 i stałe rozmiary jako wyjście awaryjne.
- [Kafelkowe menedżery okien na Linuksie ignorują rozmiar i położenie, a Wayland także uaktywnianie] → przewijanie z D3 sprawia, że wszystkie przyciski są osiągalne.
- [Przewijana lista wewnątrz przewijanego okna dialogowego] → listy mają ograniczoną wysokość, a zewnętrzne przewijanie działa tylko, gdy brakuje miejsca; sprawdzenie w zadaniu 4.1.
- [Istniejące testy zakładają okna dialogowe w oknie głównym także w trybie wielookienkowym] → zmieniają się razem z zachowaniem; testy trybu jednookienkowego muszą przejść bez zmian.
