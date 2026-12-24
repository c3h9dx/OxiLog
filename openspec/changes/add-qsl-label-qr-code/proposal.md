# Propozycja: kod QR i podgląd naklejki QSL

## Why

Na kartach z logo DARC są już kody QR z adresem karty i danymi łączności, a naklejka OxiLoga ma tylko tekst. Operator nie widzi też przed drukiem, jak będzie wyglądała naklejka: okno „Drukuj karty QSL” pokazuje tylko układ arkusza.

## What Changes

- Przełącznik **Kod QR** w oknie „Drukuj karty QSL”, obok pola „Droga”. Na początku wyłączony, zapamiętywany lokalnie.
- Po włączeniu każda naklejka ma kod QR z nadawcą, managerem, odbiorcą i łącznościami, w formacie programu [QSL_QR_Label](https://github.com/DM2PF/QSL_QR_Label).
- Z kodem QR naklejka mieści najwyżej 3 łączności zamiast 5, żeby kod i tabela były czytelne.
- **Podgląd naklejki** na samej górze prawej kolumny, nad wyborem arkusza: pokazuje naklejkę pozycji zaznaczonej kliknięciem na liście, dokładnie taką jak na wydruku, z kodem QR albo bez.

Poza zakresem: inne formaty kodu (ADIF, dwa kody z karty DARC, binarny szkic z 2014 roku), odczytywanie kodów, zmiana miejsca kodu na naklejce.

## Capabilities

### New Capabilities

### Modified Capabilities

- `qsl-labels`: kod QR na naklejce, mniejsza pojemność naklejki z kodem, podgląd naklejki i wpis o naklejkach bez kodu.

## Impact

- **Zależności:** wymaga `add-qsl-label-printing`, która wprowadza `qsl-labels`; ma być zarchiwizowana wcześniej.
- **Program** (`crates/app`): podział na naklejki, układ naklejki, okno druku, ustawienia lokalne, tłumaczenia pl i en.
- **Nowy pakiet:** `qrcode` (MIT/Apache 2.0), bez funkcji obrazów. Zmiana `add-third-party-licenses` ma objąć także ten pakiet.
- **Rdzeń i baza:** bez zmian.
- **Dokumentacja:** `README.md`.
