# Design

## Context

Motywacja: patrz `proposal.md`. Stan kodu, na którym opiera się projekt:

- `services::menu_commands` pomija wyłączone serwisy oraz wysyłkę, gdy `Account.upload` jest puste. Tak jest w LoTW bez gotowego TQSL.
- `menubar::entries` zwraca płaską listę `Entry` bez kresek. Podmenu „Serwisy” udaje przedrostkiem w nazwie.
- `menu_macos` buduje menu raz, a podmenu Serwisy przebudowuje przy każdej zmianie listy poleceń.
- `Command::ImportConfirmations` otwiera okno wyboru rodzaju (`MainDialog::ImportQsl`, `OpenLog.import_dialog`), a dopiero ono otwiera wybór pliku.
- Menu QSL pochodzi z niezarchiwizowanej jeszcze `add-qsl-label-printing`.

## Goals / Non-Goals

**Goals:**
- Jedno źródło listy poleceń i ich dostępności dla menu w oknie i menu macOS.

**Non-Goals:**
- Prawdziwe podmenu w pasku menu w oknie.
- Kreski w innych menu paska w oknie.

## Decisions

### D1. Stała lista poleceń, zmienna dostępność
`menu_commands` zwraca zawsze te same polecenia w tej samej kolejności: LoTW i eQSL po dwa (wysyłka, pobranie), Club Log jedno (wysyłka). O tym, jakie polecenia ma serwis i w którym są menu, decyduje `ServiceId`, a nie `Account`. `Account` decyduje tylko o `enabled`: dotychczasowe warunki oraz `config.enabled` i obecność `upload` albo `confirmations`. Callbooki nadal nie mają poleceń.

Kolejność LoTW, eQSL jest podana wprost dla menu QSL, bo `ServiceId::ALL` ma eQSL przed LoTW, a używają go też inne miejsca.

Odrzucone: dopisywanie nieaktywnych pozycji osobno w każdym menu. Warunki byłyby w dwóch miejscach.

### D2. Import jako polecenie z rodzajem
`Command::ImportConfirmations(QslSource)` od razu otwiera asynchroniczny wybór pliku, tak jak `Command::ImportAdif`, a wynik trafia do istniejącego `Message::QslFile`. Znikają `Message::ImportQsl`, `MainDialog::ImportQsl`, `OpenLog.import_dialog`, widok okna i jego teksty. Wybór pliku musi zostać asynchroniczny: synchroniczne okno przerywa program na macOS (komentarz w obsłudze `Message::ImportQsl`).

Import zależy tylko od otwartego logu (`needs_log`), nie od `menu_commands`. Wpisy w Dzienniku i raport zostają bez zmian, bo powstają po `QslFile`.

Odrzucone: zostawienie okna wyboru z zaznaczonym rodzajem. To dodatkowe kliknięcie bez nowej informacji.

### D3. Kreski w menu w oknie
`Entry` dostaje pole mówiące, że przed pozycją jest kreska, a `menu_dropdown` rysuje ją jako poziomą linię. Lista nadal zawiera same polecenia, więc kod i testy, które szukają w niej poleceń, się nie zmieniają. Odrzucone: osobny wariant „kreska” w liście, bo wymagałby zmiany wszystkich odbiorców `entries`.

### D4. Stałe pozycje w menu macOS
Lista poleceń jest stała (D1), więc pozycje serwisów w menu QSL i Synchronizacja powstają raz przy instalacji, z kreskami `PredefinedMenuItem::separator()`. `sync` ustawia im tylko tekst i dostępność z `MenuState.services`. Tekst trzeba ustawiać tam, bo zawiera nazwę serwisu, a `relabel` obsługuje same klucze bez argumentów. Znika podmenu Serwisy, jego przebudowa i osobna mapa jego poleceń.

### D5. Club Log w menu Synchronizacja
Club Log nie dotyczy potwierdzeń, więc nie trafia do menu QSL. Jest w menu Synchronizacja (decyzja operatora), oddzielony kreską od synchronizacji logów w sieci lokalnej. Podmenu Log → Serwisy znika, bo byłoby puste. Drugie polecenie Club Log, planowane w `add-clublog-oqrs`, trafi do tej samej grupy.

## Risks / Trade-offs

- [`add-qsl-label-printing` nie jest zarchiwizowana, a delta zmienia jej wymaganie „Zawartość menu QSL”] → Najpierw archiwizować `add-qsl-label-printing`. W odwrotnej kolejności archiwizacja tej zmiany nie znajdzie wymagania.
- [Nieaktywna pozycja nie mówi dlaczego] → Przyczynę (brak TQSL, danych logowania) pokazuje karta Serwisy w Ustawieniach. Menu systemowe nie ma miejsca na wyjaśnienie.
- [Najdłuższe nazwy mogą się zawijać w rozwiniętym menu o szerokości 260 px] → Sprawdzić w oknie w obu językach i w razie potrzeby poszerzyć listę.
