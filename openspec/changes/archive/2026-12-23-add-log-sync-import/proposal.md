# Proposal

## Why

Łączności z aktywacji powstają na laptopie (log terenowy, slave), a główny log jest na innym komputerze (master). Dziś można je przenieść tylko przez ADIF, który gubi identyfikatory QSO i Profili QSO. Ponowny import nie pokazuje więc, które QSO zmieniono od poprzedniego razu, a profil przygotowany w domu wraca jako dopasowany po polach, a nie jako ten sam profil.

Ta zmiana ustala reguły uzgadniania dwóch logów, zanim powstanie połączenie sieciowe i okna.

## What Changes

- **Profile master → slave:** slave tworzy brakujące profile z tym samym identyfikatorem i blokuje je przed edycją. Profil o tym samym identyfikatorze i innych danych jest błędem i nic nie zostaje zapisane.
- **Profile slave → master przy imporcie QSO:** master tworzy brakujące profile. Gdy profil o tym samym identyfikatorze ma inne dane, użytkownik anuluje import albo zgadza się na kopię profilu ze slave. Następny import używa tej kopii bez pytania.
- **Import QSO slave → master:** każde QSO jest nowe, ponownie zaimportowane, podwójnie zalogowane albo niezgodne. Zapisywane są tylko nowe. QSO, które już jest na masterze, nigdy nie jest zmieniane.
- **Raport:** liczby wszystkich grup, lista podwójnie zalogowanych i lista niezgodnych z różnicami, z identyfikatorami QSO.
- **Dziennik:** wpisy o wyniku importu i wysyłki profili.

Poza zakresem (osobne zmiany):

- wykrywanie programów w sieci, połączenie, format przesyłania, menu „Synchronizacja” i okna (`add-log-sync-network`); do tego czasu użytkownik nie ma dostępu do tej funkcji,
- okno pokazujące grupę QSO (dla raportu i dla kategorii dyplomów),
- aktualizacja QSO już zaimportowanych i przenoszenie usunięć.

## Capabilities

### New Capabilities

- `log-sync`: uzgadnianie Profili QSO i QSO między logiem terenowym (slave) a głównym (master): wysyłka profili, import QSO, raport i wpisy w Dzienniku.

### Modified Capabilities

Brak.

## Impact

- **Rdzeń** (`crates/core`): nowy moduł uzgadniania, odczyt migawki logu i zapis w jednej transakcji w `store.rs`, metody w `logbook.rs`, polecenia i odpowiedzi w `service.rs`.
- **Program** (`crates/app`): tylko komunikaty dwóch nowych błędów rdzenia (pl i en) i pominięcie nowych odpowiedzi, bez zmian dla użytkownika.
- **Baza i zależności:** bez zmian; wystarczą istniejące identyfikatory UUID.
- **Następna zmiana (sieć i okna):** korzysta z gotowych poleceń rdzenia.
