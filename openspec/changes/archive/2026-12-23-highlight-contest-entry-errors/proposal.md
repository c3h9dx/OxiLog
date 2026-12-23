# Proposal

## Why

W trybie Contest błąd we wpisie widać tylko jako komunikat na pasku stanu, i to dopiero przy zapisie QSO. Operator musi go przeczytać i sam znaleźć pole, a komunikat o paśmie, emisji lub kraju nie mówi nawet, która z tych trzech rzeczy się nie zgadza. W zawodach kosztuje to czas.

## What Changes

- Błędne pole New QSO w układzie Contest dostaje czerwoną ramkę. Dotyczy to znaku, obu RST, obu grup, częstotliwości i listy emisji.
- Próba zapisu oznacza wszystkie błędne pola naraz, także puste pola wymagane.
- Pole wypełnione błędnie dostaje ramkę już po wyjściu z niego: Tabem, spacją, Enterem albo myszą. Pole puste czeka do próby zapisu.
- Częstotliwość spoza pasm zawodów oznacza pole częstotliwości, bo układ Contest nie ma pola pasma.
- Enter, który nie zapisuje QSO, bo odebrana wymiana jest zaczęta, ale niepełna, oznacza brakujące miejsce. Komunikaty CW i przejście kursora zostają bez zmian.
- Ramka znika, gdy operator zmieni pole albo gdy wartość stanie się poprawna z innego powodu, np. po przestrojeniu radia.

Poza zakresem: układ Standard i inne okna, sprawdzanie w trakcie pisania, przenoszenie kursora do błędnego pola, nowe komunikaty i zmiana reguł, według których program przyjmuje albo odrzuca QSO.

## Capabilities

### New Capabilities

Brak.

### Modified Capabilities

- `qso-entry`: nowe wymagania o oznaczaniu błędnych pól w układzie Contest. Dotychczasowe wymagania się nie zmieniają.

## Impact

- **Program** (`crates/app`): ustalenie błędu pola w `contest_app.rs`, stan oznaczeń w `state.rs`, wyjście z pola i próba zapisu w `app.rs`, ramka w `ui.rs` i `style.rs`.
- **Rdzeń** (`crates/core/src/contest.rs`): warunki pasma i kraju dostępne osobno; wynik `allows` bez zmian.
- **Baza, ustawienia, teksty interfejsu i zależności:** bez zmian.
- **Dokumentacja:** `README.md`, „Układ Contest w New QSO”.
- **Kolejność:** zmiana zakłada układ z `improve-contest-entry-mode` (lista emisji, pasmo z częstotliwości), więc wdraża się ją po niej.
