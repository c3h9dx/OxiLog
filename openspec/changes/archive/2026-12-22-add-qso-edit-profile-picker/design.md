# Design

## Context

Motywacja: proposal.md, „Why”. Stan, który wyznacza rozwiązanie:

- W tabeli `qso` pole stacji równe NULL oznacza wartość z profilu, inna wartość jest nadpisaniem. QSO bez profilu trzyma wszystkie dane stacji u siebie.
- Edycja QSO zapisuje pola łączności jednym `UPDATE` (`update_qso`), a potem osobno każde zmienione nadpisanie pola niechronionego (`SetQsoOverride`, `ClearQsoOverride`).
- `edit_qso_checked` ustala też stan Club Log „zmienione po wysłaniu”.
- Po zapisie program pobiera wiersz QSO od nowa, a to odświeża listy, aktywne zawody i VUCC.

## Goals / Non-Goals

**Goals:**

- Profil, usunięcie wyjątków i pola łączności w jednym zapisie.
- Istniejące edycje bez wskazanego profilu działają jak dotąd.

**Non-Goals:**

- Odpinanie QSO od profilu i przenoszenie wielu QSO naraz.

## Decisions

### D1. Profil jako część `QsoEdit`

`QsoEdit` dostaje `profile_id: Option<Uuid>`, gdzie `None` znaczy „bez zmian”; `to_edit()` zwraca `None`. Rdzeń traktuje obecny profil QSO tak samo jak `None`. Przy innym profilu `update_qso` w tym samym `UPDATE` ustawia `profile_id` i zeruje kolumny pól chronionych z `STATION_FIELDS`. Nieistniejący profil daje `ProfileNotFound` przed zapisem.

Rozważone: osobne polecenie wysyłane po edycji, jak nadpisania. Błąd pola łączności zatrzymywałby wtedy tylko część zmian, a stan Club Log trzeba by liczyć w dwóch miejscach.

### D2. Pozostałe nadpisania zostają bez porównania z profilem

Moc, antena i inne pola niechronione opisują tę jedną łączność, więc ich wartości zostają nawet wtedy, gdy są równe wartościom nowego profilu. Użytkownik może je cofnąć w tym samym formularzu przez ↺: zmiany nadpisań idą po zapisie QSO, gdy nowy profil już obowiązuje.

### D3. Formularz liczy dane stacji z wybranego profilu

`EditQso` dostaje wybrany `profile`. Czy pole jest tylko do odczytu, zależy od wybranego profilu, a nie od zapisanego. Przy zmienionym profilu wartości dziedziczone pochodzą z listy profili logu, bez oznaczenia wyjątku. Powrót do pierwotnego profilu pokazuje znowu zapisane QSO z jego wyjątkami. Lista stoi na początku części z danymi stacji, żeby skutek wyboru był widoczny obok.

Lista nie ma pozycji „brak”: QSO bez profilu wymagałoby skopiowania do niego wszystkich danych stacji.

### D4. Club Log

Znak stacji przed zmianą (efektywny, z wyjątkiem QSO) jest porównywany ze znakiem nowego profilu, bez rozróżniania wielkości liter. Różnica działa tak jak zmiana pola łączności, z tym samym wpisem INFO. Innych wpisów zmiana profilu nie dodaje, tak jak pozostałe edycje pojedynczego QSO.

### D5. Specyfikacja obok `add-qso-propagation-entry`

Tamta zmiana ma własną wersję wymagania „Nadpisanie danych stacji w pojedynczym QSO”. Wyjątek od zachowania wyjątków importu jest więc w nowym wymaganiu „Dane stacji po zmianie profilu”, a nie w drugiej wersji tamtego tekstu.

## Risks / Trade-offs

- [Zmiana profilu usuwa wyjątki z importu bezpowrotnie] → Formularz pokazuje nowe wartości przed zapisem.
- [Przeniesienie QSO zmienia wynik zawodów i dyplomów] → Zamierzone; program przelicza je po zapisie.
- [LoTW i eQSL mają u siebie dawne dane stacji] → Bez zmian względem innych edycji; stan wysłania można zmienić ręcznie w tym samym oknie.
- [Dwa profile o tej samej nazwie są na liście nie do odróżnienia] → Tak jest na wszystkich listach profili; po wyborze widać dane stacji.
