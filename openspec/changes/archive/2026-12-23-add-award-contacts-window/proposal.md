# Propozycja: okno łączności dyplomu

## Why

Okno Dyplomy pokazuje, że podmiot jest zrobiony, ale nie pokazuje, którymi łącznościami. Żeby je znaleźć, operator musi szukać ręcznie w oknie Log, które nie ma filtra kraju, strefy, stanu, referencji ani lokatora.

## What Changes

- **Nowe okno „Łączności dyplomu”:** lista QSO z tabelą i filtrami jak w oknie Log. Jest zawsze osobnym oknem systemowym, także w trybie jednookienkowym.
- **Filtr podmiotu:** oprócz filtrów okna Log nowe okno ma filtr podmiotu dyplomu, np. „DXCC: 1A”. Ustawia go okno Dyplomy, a operator może go usunąć.
- **Otwieranie z tabel dyplomów:** kliknięcie zrobionego podmiotu pokazuje wszystkie jego łączności. Dwuklik na literach w kolumnie pasma pokazuje łączności z tym podmiotem na tym paśmie. Działa tak samo w DXCC, WAZ, WAC, WAS, SOTA, POTA, WWFF i IOTA.
- **Otwieranie z VUCC:** dwuklik na zrobionym lokatorze, na mapie albo na liście pod nią, pokazuje łączności z tym lokatorem w wybranej kategorii.
- **Zmiana działania mapy VUCC:** dwuklik na zrobionym lokatorze nie wraca już do całego widoku mapy. Robi to nadal dwuklik poza zrobionymi lokatorami.
- **Edycja QSO** otwiera się z nowego okna tak jak z okna Log.
- Poza zakresem: filtr podmiotu w oknie Log, filtrowanie po grupie emisji, kilka takich okien naraz, otwieranie z podsumowań i z okna DXCC, eksport listy z nowego okna.

## Capabilities

### New Capabilities

- `award-contacts`: okno z łącznościami, które liczą się do wybranego podmiotu dyplomu: zawartość, filtry, tabela, otwieranie i zamykanie.

### Modified Capabilities

- `awards`: otwieranie łączności podmiotu z tabel dyplomów i lokatorów VUCC; nowe znaczenie dwukliku na mapie VUCC.
- `log-view`: Edycja QSO otwierana także z nowego okna.
- `workspace-windows`: nowe okno nie ma pozycji w menu i zachowuje stan otwarcia przy zmianie trybu pracy.

## Impact

- `crates/app`: nowe okno i jego stan, filtr podmiotu w `listview.rs`, trzecia tabela QSO w `table.rs`, `settings.rs` i `column_menu.rs`, kliknięcia w `awards_view.rs` i `gridmap.rs`, teksty pl/en.
- `settings.ron`: kolumny i szerokości nowego okna w polu `columns` oraz położenie okna. Starszy plik wczytuje się bez zmian.
- `crates/core`: bez zmian w bazie; używane są istniejące reguły VUCC.
- `README.md` i `docs/awards.md`: opis okna.
