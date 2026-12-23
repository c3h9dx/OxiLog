# Proposal

## Why

Kolumny tabel w oknach Log i Last QSO mają stałe szerokości podstawowe. Długi komentarz albo nazwa Profilu QSO są ucięte, a krótkie dane zajmują zbędne miejsce, co przy wyborze z 58 kolumn i wąskiej ramce Last QSO szczególnie przeszkadza.

## What Changes

- Przeciągnięcie krawędzi kolumny w nagłówku tabeli Log albo Last QSO zmienia jej szerokość.
- Kolumna ustawiona ręcznie trzyma swoją szerokość także po zmianie rozmiaru okna. Wolne miejsce w szerokim oknie biorą pozostałe kolumny.
- Chwycenie krawędzi nie sortuje listy.
- Dwuklik na krawędzi przywraca domyślną szerokość tej kolumny.
- „Przywróć domyślne” w menu kolumn przywraca także szerokości w danym oknie.
- Szerokości są zapamiętane w ustawieniach tej kopii programu, osobno dla Log i Last QSO.

Założenia:

- Ręczna szerokość ma od 40 do 1000 px.
- Ukryta kolumna zachowuje ręczną szerokość i ma ją po ponownym pokazaniu.
- Szerokości są wspólne dla trybów Standard i Contest oraz dla obu trybów okien, tak jak wybór kolumn.
- Gdy wszystkie widoczne kolumny są ustawione ręcznie i węższe niż okno, po prawej zostaje puste miejsce w tle wierszy.

Poza zakresem:

- zmiana kolejności kolumn,
- dopasowanie szerokości do najdłuższej wartości,
- przewijanie tabeli w trakcie przeciągania i anulowanie przeciągania klawiszem Esc,
- tabele spotów, DX-pedycji, DXCC i dyplomów.

Zależność: zmiana rozszerza `add-qso-table-columns`, która musi być wcześniej zarchiwizowana.

## Capabilities

### New Capabilities

Brak.

### Modified Capabilities

- `log-view`: ręczna szerokość kolumn w oknach Log i Last QSO, podział wolnego miejsca przy kolumnach ustawionych ręcznie, przywracanie i zapamiętanie szerokości.

## Impact

- **Program** (`crates/app`): tabela QSO (`table.rs`), uchwyty w nagłówku (nowy widżet), ustawienia (`settings.rs`), komunikaty i stan przeciągania (`app.rs`), menu kolumn (`column_menu.rs`), podpowiedź nagłówka w tłumaczeniach pl i en.
- **Plik ustawień:** nowe pole z szerokościami; plik bez niego daje szerokości domyślne.
- **Dokumentacja:** `README.md`.
- **Rdzeń, baza, API synchronizacji i zależności:** bez zmian.
