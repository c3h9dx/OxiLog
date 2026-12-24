# Propozycja: wysyłanie spotów z New QSO

## Why

Program odbiera spoty z DX Clustera, ale własny spot można wysłać tylko poleceniem `dx` wpisanym ręcznie w konsoli okna Cluster. Znak, częstotliwość, emisja i referencje są już w New QSO, więc operator przepisuje je i łatwo się przy tym myli.

## What Changes

- **Polecenie Spot:** przycisk w New QSO w układach Standard i Contest, pozycja „Wyślij spot…” w menu Log i skrót Ctrl+P (Cmd+P na macOS).
- **Okno z podglądem, zawsze:** program pokazuje znak, częstotliwość, komentarz, serwer i znak zgłaszającego. Spot wychodzi dopiero po „Wyślij” albo Enterze.
- **Źródło danych:** bieżący wpis New QSO, a przy pustym znaku ostatnie QSO zapisane w New QSO od otwarcia logu. Gdy jest częstotliwość odbioru, do spotu idzie ona, bo na niej nadaje DX.
- **Komentarz:** program podpowiada emisję i referencje. Komentarz z QSO nie trafia do spotu.
- **Jeden serwer do spotów:** program wybiera pierwszy z listy, który może przyjąć spot. Prawy przycisk myszy na nazwie serwera w oknie Cluster pozwala wskazać inny. Nazwa aktywnego serwera jest pogrubiona.
- **„Nie wysyłaj spotów”:** nowa opcja serwera na karcie Cluster, na nowej instalacji zaznaczona dla serwera SOTA, który spotów nie przyjmuje.
- **Rozłączenie:** gdy aktywny serwer się rozłączy, program bez pytania przechodzi na następny, także przy otwartym oknie Spot. Gdy żaden nie może przyjąć spotu, wysłanie jest zablokowane z podaną przyczyną.
- Poza zakresem: wysyłanie do kilku serwerów naraz, kolejka spotów bez połączenia, spoty przez SOTAwatch i POTA, automatyczne spoty oraz rozpoznawanie odmowy serwera (odpowiedź widać w konsoli).

## Capabilities

### New Capabilities

### Modified Capabilities

- `dx-cluster`: okno Spot, wysłanie spotu, wybór i oznaczenie serwera do spotów, opcja „Nie wysyłaj spotów”.
- `qso-entry`: polecenie Spot w New QSO i przycisk w układzie Contest.
- `app-log`: wpisy o wysłanych i niewysłanych spotach.

## Impact

- `crates/core`: `spot.rs` (treść polecenia i komentarza).
- `crates/app`: `cluster.rs`, `cluster_view.rs`, `app.rs`, `state.rs`, `ui.rs`, `main_dialogs.rs`, `menubar.rs`, `menu_macos.rs`, `locales/*.ftl`.
- Ustawienia: dwa nowe pola z wartościami domyślnymi. W już zapisanych ustawieniach „Nie wysyłaj spotów” przy serwerze SOTA trzeba zaznaczyć ręcznie.
- `README.md`: rozdział DX Cluster, New QSO i Dziennik.
- Bez zmian w bazie i zależnościach.
