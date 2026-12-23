# Design

## Context

Motywacja: proposal.md, „Why”. Stan, który wyznacza rozwiązanie:

- `store::read` zamienia każdy błąd odczytu i składni na ustawienia domyślne i gubi przyczynę.
- `App::boot` wczytuje ustawienia przed `boot_with`, które dodaje wpis o starcie. Według app-log wpis o starcie jest pierwszy.
- Testy uruchamiają program przez `boot_with` z własnymi ustawieniami, bez czytania pliku.
- `settings.ron` zawiera hasła (zaszyfrowane, a po ręcznej edycji także jawne), a komunikaty błędów RON i serde mogą cytować wartości z pliku.

## Goals / Non-Goals

**Goals:**

- Wpis mówi, co się faktycznie stało, a nie tylko gdzie plik powinien być.

**Non-Goals:**

- Zmiana zachowania przy uszkodzonym pliku.

## Decisions

### D1. Wynik odczytu

Odczyt w `store.rs` zwraca ustawienia razem z wynikiem: odczytane, brak pliku, błąd z przyczyną albo brak katalogu danych. Brak pliku rozpoznaje `ErrorKind::NotFound`; każdy inny błąd wejścia-wyjścia to błąd z opisem systemu.

Rozważone: osobne sprawdzenie `store::exists()` przy starcie. Nie odróżnia pliku poprawnego od uszkodzonego.

### D2. Bez treści pliku

Z błędu RON do wpisu trafia tylko wiersz i kolumna, bez komunikatu biblioteki.

### D3. Miejsce wpisu

`App::boot` dodaje wpis ze źródłem `app` po `boot_with`, tak jak wpisy o nieznanych argumentach. Wpis o starcie zostaje pierwszy, a testy korzystające z `boot_with` nie dostają wpisu o pliku, którego nie czytały. Wpis trafia tylko do Dziennika, więc jest stałym tekstem po angielsku.

## Risks / Trade-offs

- [Ścieżka zawiera nazwę użytkownika systemu] → Wpis o starcie podaje już katalog danych, a Dziennik jest tylko w pamięci i na konsoli.
- [Wiersz i kolumna bez opisu błędu mówią mniej niż pełny komunikat] → Wystarczają do znalezienia błędu, a hasło nie trafi do Dziennika.
