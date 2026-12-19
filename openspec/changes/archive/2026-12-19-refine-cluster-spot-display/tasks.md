# Tasks

## 1. Tabela i tryb Standard

- [x] 1.1 Usunąć kolumnę Pasmo z szerokości, nagłówków i danych tabeli w `cluster_view.rs`. Sprawdzić zgodność nagłówków z danymi w szerokim i wąskim oknie, filtrowanie po paśmie oraz wypełnianie New QSO po wybraniu spotu.
- [x] 1.2 Zastosować kolory tekstu do znaku DX, częstotliwości, emisji i SOTA zgodnie ze stanem `SpotMarks`. Sprawdzić oba stopnie nowości, brak danych DXCC, niezależne oznaczenie SOTA oraz zachowanie zwykłego tła i zaznaczenia w jasnym i ciemnym motywie.

## 2. Tryb Contest

- [x] 2.1 Po udostępnieniu oceny spotu przez `add-contests` połączyć status nowej stacji z kolorem znaku DX, a status nowego mnożnika z tłem wiersza w Clusterze. Sprawdzić nową stację bez mnożnika, mnożnik, duplikat i nieznaną wartość mnożnika, a także zaznaczenie wiersza z mnożnikiem.
- [x] 2.2 Sprawdzić zmianę oznaczeń już widocznych spotów po przełączeniu trybu lub profilu oraz po zapisie, edycji i usunięciu QSO w profilu zawodów.

## Weryfikacja

- Testy rdzenia obejmują nową stację bez mnożnika, nowy mnożnik, duplikat i spot z nieznaną wartością mnożnika.
- Test stylu sprawdza tło mnożnika i obrys zaznaczenia w jasnym i ciemnym motywie.
- Test sesji sprawdza oznaczenia tych samych spotów w Standard i Contest, po zmianie profilu zawodów oraz po zapisie, edycji i usunięciu QSO. Zachowuje także identyfikator i zaznaczenie widocznego spotu.
