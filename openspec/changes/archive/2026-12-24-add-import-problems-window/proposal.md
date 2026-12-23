# Propozycja: problematyczne wpisy z importu jako ADIF

## Why

Podsumowanie importu wypisuje problematyczne wpisy jako listę znaków z krótkim opisem. Z takiej listy nie widać całego rekordu i nie da się go poprawić ani zaimportować ponownie, a przy setkach duplikatów giną w niej ważne błędy.

## What Changes

- **Podsumowanie bez list wpisów:** zostają liczby, a pod nimi przycisk „Pokaż problematyczne (N)”, widoczny tylko wtedy, gdy są takie wpisy.
- **Nowe okno „Problematyczne wpisy”:** pole tekstowe tylko do odczytu z rekordami w postaci ADIF. Przed każdym rekordem jest komentarz z wyjaśnieniem problemu.
- **Tylko wpisy, których dane nie trafiły do logu:**
  - import ADIF: rekordy odrzucone, a po nich duplikaty,
  - pobranie logu przez sieć: QSO niezgodne i zalogowane na obu komputerach,
  - potwierdzenia z pliku, LoTW i eQSL: rekordy bez pasującego QSO.
- **„Kopiuj” i „Zapisz .adi…”:** oba przyciski obejmują wszystkie wpisy, także gdy pole pokazuje tylko pierwsze 500. Tekst jest poprawnym plikiem ADIF, więc po poprawieniu można go zaimportować.
- Poza zakresem: QSO zapisane z zastrzeżeniami (różnice od Profilu QSO, pola dodatkowe), eksport ADIF i SOTA, raporty wysyłki do serwisów, edycja i ponowny import wprost z okna, przechowywanie listy po zamknięciu podsumowania.

## Capabilities

### New Capabilities

### Modified Capabilities

- `adif-exchange`: podsumowanie importu bez listy wpisów; okno problematycznych wpisów, jego tekst, kopiowanie i zapis do pliku.
- `log-sync`: niezgodne i podwójnie zalogowane QSO jako problematyczne wpisy z danymi ze slave.
- `qsl-confirmations`: rekordy bez pasującego QSO jako problematyczne wpisy.

## Impact

- `crates/core`: rekord ADIF w wynikach importu potwierdzeń (`qsl.rs`) i synchronizacji (`sync.rs`); budowa tekstu z komentarzami obok zapisu ADIF (`adif.rs`). Bez zmian w bazie i w danych przesyłanych przez sieć.
- `crates/app`: raporty w `adif_app.rs`, `state.rs` i `sync_app.rs`, nowe okno w `ui.rs`, komunikaty w `app.rs`, teksty pl/en.
- `README.md`: import ADIF, potwierdzenia QSL i synchronizacja logów.
