# Proposal

## Why

W zawodach operator w trybie S&P przechodzi po stacjach z Band Mapy jedna po drugiej. Dziś każdą musi kliknąć myszą, choć resztę łączności prowadzi z klawiatury. Filtr emisji (`add-bandmap-mode-filter`) pozwoli zostawić na skali tylko potrzebne stacje, więc skok do następnej może być jednym skrótem. Skok zmienia jednak częstotliwość radia, więc operator, który wołał CQ, musi móc jednym klawiszem wrócić na swoje miejsce.

## What Changes

- W trybie Contest Ctrl+↑ i Ctrl+↓ (Cmd+↑ i Cmd+↓ na macOS) przeskakują do najbliższej stacji z Band Mapy o wyższej albo niższej częstotliwości.
- Skok działa jak kliknięcie stacji na skali: wpisuje znak, częstotliwość i emisję do New QSO i przestraja połączone radio.
- Skok obejmuje stacje z całego bieżącego pasma pasujące do filtra emisji, bez wyczyszczonych. Pomija duplikaty według reguły aktywnych zawodów.
- Skok przełącza New QSO na S&P i przerywa nadawany komunikat CW.
- Program zapamiętuje częstotliwość i emisję Run przy każdym wyjściu z Run: skokiem, skrótem albo przyciskiem S&P.
- Alt+Q (Option+Q na macOS) wraca do Run i przestraja radio na zapamiętaną częstotliwość.
- Alt+U (Option+U na macOS) przełącza Run i S&P tak jak przyciski w oknie, bez zmiany częstotliwości. Zastępuje dotychczasowy skrót Ctrl+R, który znika.

Poza zakresem: skok w trybie Standard, skok tylko po mnożnikach, przechodzenie na inne pasmo, zawijanie na krańcu pasma, zmiana skrótów w Ustawieniach, zmiana działania kliknięcia spotu, pamiętanie częstotliwości S&P i pamiętanie częstotliwości Run po zamknięciu programu.

## Capabilities

### New Capabilities

Brak.

### Modified Capabilities

- `band-map`: nowy skok po stacjach skrótem klawiszowym w trybie Contest.
- `qso-entry`: zapamiętana częstotliwość Run, powrót do Run i przełączanie trybu skrótami.

## Impact

- **Program** (`crates/app`): wybór następnej stacji w `bandmap.rs`, skróty, skok i pamięć Run w `app.rs`, przechwytywanie Alt+Q i Alt+U przed polami tekstowymi (osobna droga na macOS).
- **Rdzeń, baza, ustawienia i teksty interfejsu:** bez zmian.
- **Zależności:** tylko na macOS dodatkowe funkcje `objc2-app-kit` i `block2`, potrzebne do monitora zdarzeń.
- **Dokumentacja:** `README.md`, „Układ Contest w New QSO”.
- **Kolejność:** zmiana korzysta z filtra emisji, więc wdraża się ją po `add-bandmap-mode-filter`.
