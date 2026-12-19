# Zadania

## 1. Blokada filtra profilu w trybie Contest

- [x] 1.1 W obsłudze komunikatów okna Log blokować filtr Profilu QSO, gdy trwa sesja zawodów: `FilterProfile` nie zmienia filtra, a `ClearFilters` czyści pozostałe filtry i wyszukiwanie, zostawiając profil zawodów. Blokadę wymusza stan, nie tylko wyszarzona lista. Test sesji zawodów sprawdza, że próba zmiany i zdjęcia filtra profilu nic nie zmienia, czyszczenie zostawia filtr profilu i pokazuje wszystkie QSO profilu zawodów, a po powrocie do Standard wraca filtr sprzed wejścia i zmiana filtra profilu znów działa.
- [x] 1.2 W widoku filtrów okna Log pokazać w trybie Contest profil zawodów w nieaktywnej liście wyboru profilu, a przycisk czyszczenia filtrów udostępniać tylko wtedy, gdy jest co czyścić poza profilem. Sprawdzić ręcznie w obu trybach okien: lista profilu jest wyszarzona w zawodach i znów aktywna po powrocie do Standard. Uzupełnić opis trybu Contest w README.
