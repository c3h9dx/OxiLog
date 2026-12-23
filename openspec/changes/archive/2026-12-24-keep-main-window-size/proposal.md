# Propozycja: stały rozmiar okna głównego przy zmianie ramek

## Why

W trybie jednookienkowym przestawienie albo otwarcie ramki potrafi powiększyć całe okno programu, nawet do rozmiaru ekranu. Program podnosi wtedy minimum okna głównego tak, żeby ramka Mapy miała swoje minimum przy niezmienionych proporcjach ramek, a system od razu rozciąga okno. Użytkownik przestawia ramki i nie oczekuje, że zmieni się rozmiar okna.

## What Changes

- **Okno główne nie rośnie:** upuszczenie, otwarcie i zamknięcie ramki nie zmienia jego rozmiaru.
- **Miejsce dla Mapy z wnętrza okna:** gdy po takiej zmianie Mapa ma za mało miejsca, program przesuwa granice ramek o tyle, ile jej brakuje.
- **Mniejsza Mapa w ostateczności:** gdy miejsca nadal brakuje, ramka zostaje tam, gdzie ją upuszczono, a mapa jest mniejsza niż 300 × 150 px. Napisy, które się na niej nie mieszczą, znikają.
- **Bez zmian:** przesuwanie granic i ręczne zmniejszanie okna nadal zatrzymują się na minimum Mapy, a osobne okno Mapy w trybie wielookienkowym zachowuje swoje minimum.
- Poza zakresem: minimum dla innych ramek, zmiana podglądu miejsca upuszczenia, zapisany rozmiar okna dla trybów Standard i Contest.

## Capabilities

### New Capabilities

### Modified Capabilities

- `workspace-windows`: rozmiar okna głównego i granice ramek po zmianie układu.
- `map-view`: wyjątek od minimum Mapy w trybie jednookienkowym i napisy na małej mapie.

## Impact

- `crates/app`: dopasowanie proporcji w `dock.rs`, minimum okna głównego i moment dopasowania w `app.rs`, napisy w `map.rs`.
- Bez zmian w `crates/core`, bazie, pliku ustawień i zależnościach. Zmiana dotyczy tylko wyglądu, więc nie dodaje wpisów do Dziennika.
