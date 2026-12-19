# Propozycja

## Dlaczego

Po wejściu w tryb Contest okno Log ustawia filtr Profilu QSO na profil zawodów, ale operator może go zmienić albo wyczyścić. Wtedy lista miesza łączności z różnych profili, choć w zawodach operator spodziewa się widzieć tylko log bieżącej sesji.

## Co się zmienia

- W trybie Contest filtr Profilu QSO w oknie Log jest zablokowany na profilu zawodów: lista wyboru profilu jest nieaktywna, a Log pokazuje wyłącznie QSO tego profilu.
- Polecenie czyszczenia filtrów w trybie Contest czyści pozostałe filtry i wyszukiwanie, a filtr profilu zawodów zostawia.
- Pozostałe filtry (pasmo, emisja, operator, daty, wyszukiwanie) działają bez zmian.
- Po powrocie do trybu Standard program, jak dotąd, przywraca filtry sprzed wejścia i odblokowuje filtr profilu.

## Możliwości

### Nowe możliwości

### Zmieniane możliwości

- `log-view`: wymaganie „Log w trybie Contest” — zamiast możliwości zdjęcia filtra profilu filtr jest zablokowany na profilu zawodów do wyjścia z trybu Contest.

## Wpływ

- `crates/app`: widok filtrów okna Log (`ui.rs`), obsługa komunikatów `FilterProfile` i `ClearFilters` (`app.rs`) oraz testy sesji zawodów.
- Bez zmian w rdzeniu, bazie i ustawieniach. Kopiowanie danych stacji do nowego profilu w oknie „Zawody” już działa i nie jest częścią tej zmiany.
