# New QSO podczas zawodów

## Uzasadnienie

Operator odbiera wymianę jako jedną grupę. Obecnie musi rozdzielać ją między kontrolki, a własnej wymiany szukać w wierszu częstotliwości. Nowy układ skupia wpis łączności w jednym wierszu i pokazuje kierunek anteny przy profilu.

## Zakres zmian

- W nagłówku pokazać po prawej azymuty SP i LP oraz odległość krótką drogą w km.
- W drugim wierszu umieścić znak, nadany RST, jedną grupę nadawaną, odebrany RST i jedną grupę odebraną. Skład i kolejność wartości określają aktywne zawody.
- Przy zapisie rozdzielać każdą grupę na numer łączności i pozostały tekst w istniejących kolumnach tabeli QSO.
- Uzupełniać własną grupę z Profilu QSO i istniejącego licznika. Pozwolić wpisać odebraną grupę ze spacjami. Tab z jej pola wraca do znaku.
- Pokazać Run/S&P jako dwa przyciski radiowe obok częstotliwości, pasma i emisji, a w następnym wierszu F1–F8.

## Funkcje

### Nowe funkcje

### Zmieniane funkcje

- `qso-entry` — formularz Contest, obsługa fokusu, edycja wymiany i informacja o trasie.

## Wpływ

Zmiana obejmuje widok iced, stan wpisywanego QSO, obsługę klawiatury, tłumaczenia i testy. Wykorzystuje istniejące definicje RON, reguły ADIF, numerację zawodów oraz pozycje wyznaczane dla mapy.
