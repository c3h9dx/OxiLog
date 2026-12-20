# Proposal

## Why

Wpisy Dziennika służą do diagnozowania programu, a dziś są w języku interfejsu: ten sam problem opisany przez operatora z polskim i angielskim interfejsem daje różne wpisy. Trudniej je porównać, wyszukać i przesłać do zgłoszenia błędu. Nowa wytyczna projektu mówi, że wpisy trafiające tylko do Dziennika są po angielsku, bez tłumaczenia.

## What Changes

- Wpisy, które trafiają tylko do Dziennika, są stałymi tekstami po angielsku w kodzie, niezależnie od języka interfejsu. Dotyczy to wpisów o:
  - starcie i zamknięciu programu, karcie graficznej i nieznanym argumencie;
  - pobieraniu danych z internetu i kopiach lokalnych, a także o wyłączniku internetu;
  - połączeniach z radiem, DX Clusterem i nasłuchu WSJT-X;
  - zmianie trybu pracy, profilu, operatora i źródła DXCC;
  - serwisach i callbookach: start działania, odrzucone QSO, logowanie, błędy, włączenie i wyłączenie;
  - kluczu szyfrowania haseł, ikonie programu, polach stacji z WSJT-X i QSO zmienionym po wysłaniu do Club Log.
- Wpisy DEBUG pisane dziś po polsku w kodzie (`cty.rs`, `rig.rs`) też przechodzą na angielski.
- Komunikaty pokazywane także na pasku stanu albo w oknie (np. błąd zapisu QSO, odmowa działania serwisu, brak logowania do clustera, odrzucenie CW przez radio) dalej trafiają do Dziennika w tej samej, przetłumaczonej postaci. Pasek stanu i okna bez zmian.
- Klucze plików tłumaczeń używane tylko przez wpisy Dziennika znikają z `pl.ftl` i `en.ftl`.
- Przyczyny błędów serwisów we wpisach tylko do Dziennika mają angielski opis, osobny od przetłumaczonego opisu na pasku stanu.

## Capabilities

### New Capabilities

Brak.

### Modified Capabilities

- `app-log`: nowe wymaganie o języku wpisów Dziennika.
- `ui-localization`: wymaganie „Teksty interfejsu z tłumaczeń” dostaje wyjątek dla treści wpisów trafiających tylko do Dziennika.

## Impact

- Kod: `app.rs`, `state.rs`, `online.rs`, `services.rs`, `callbook.rs`, `contest_app.rs`, `cty.rs`, `rig.rs`, `icon.rs`, `secret.rs`, `store.rs`, `wsjtx.rs`.
- Pliki tłumaczeń: usunięcie kluczy `log-*`, `online-*` i innych używanych tylko przez wpisy Dziennika.
- Testy sprawdzające treść wpisów po polsku dostają angielskie teksty.
- Zmiana `add-callbook-lookup` (jeszcze niezarchiwizowana) ma wpisy INFO, WARN i ERROR z plików tłumaczeń; ta zmiana przenosi je na angielski.
- Bez zmian w bazie, ustawieniach i rdzeniu (`oxilog-core`).
