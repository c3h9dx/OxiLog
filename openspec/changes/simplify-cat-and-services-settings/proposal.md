# Propozycja: prostsze karty CAT i Serwisy

## Why

Na karcie Radio włącznik sterowania i sposób połączenia to dwa osobne ustawienia, choć odpowiadają na jedno pytanie: czym program steruje radiem. Na karcie Serwisy to samo ostrzeżenie o hasłach powtarza się przy każdym polu, a lokalizacje TQSL są długimi wierszami tekstu, które trudno porównać.

## What Changes

- **Karta Radio nazywa się CAT**, w obu językach.
- **Jedna lista „Sposób sterowania”:** Brak, Przez rigctld, Bezpośrednio. Zastępuje pole „Sterowanie radiem (Hamlib)”. Przy „Brak” karta nie pokazuje parametrów połączenia.
- **Bezpośrednio bez modelu:** program nie próbuje się łączyć i prosi o wybór modelu.
- **Bez ostrzeżenia o ochronie haseł** na karcie Serwisy; informacja przechodzi do README. Prośba o ponowne wpisanie hasła, którego nie da się odszyfrować, zostaje.
- **Tabela lokalizacji TQSL** zamiast wierszy tekstu.
- Poza zakresem: szyfrowanie haseł, dobór lokalizacji do QSO, zapis danych stacji w raporcie wysyłki i Dzienniku, wybór portu szeregowego.

## Capabilities

### New Capabilities

### Modified Capabilities

- `app-settings`: nazwa karty CAT na liście kart.
- `rig-control`: sposób sterowania z wartością Brak, nazwa karty, połączenie bezpośrednie bez modelu.
- `online-services`: bez informacji o zakresie ochrony przy polach haseł.
- `lotw`: tabela lokalizacji stacji.
- `qso-entry`: nazwa karty CAT w scenariuszu makr.

## Impact

- `crates/app`: `ui.rs`, `app.rs`, `rig.rs`, `state.rs`, tłumaczenia pl i en; README.
- Bez zmian w `crates/core`, bazie, zależnościach i formacie pliku ustawień. Włączenie i wyłączenie sterowania ma te same wpisy w Dzienniku co dziś.
- Niezarchiwizowana zmiana `add-hamlib-platforms` wymienia kartę Radio, więc dostaje nową nazwę.
