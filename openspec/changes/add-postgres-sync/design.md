# Design

## Context

- `add-postgres-backend` daje `enum Store` z `SqliteStore` i `PgStore`, podział błędów na brak połączenia, odrzucone logowanie, TLS, uprawnienia i dane, zapis przez `ON CONFLICT (id) DO NOTHING` oraz testowe pośrednictwo TCP do zrywania połączeń.
- `Service` wykonuje polecenia po kolei i odpowiada tylko na polecenia. Nie ma dziś drogi na zdarzenia, o które interfejs nie prosił.
- Interfejs trzyma lekkie wiersze całego logu w pamięci. `AppCore::sync_changed` umie już wczytać od nowa QSO, profile i zestawienia po synchronizacji logów.
- `save_qso` nadaje UUID i czas przed zapisem.

## Goals / Non-Goals

**Goals:**
- Praca offline na istniejącym kodzie SQLite, bez drugiej wersji zestawień i duplikatów.
- Żadne potwierdzone operatorowi QSO nie przepada ani się nie dubluje.
- Bez nowych tabel i kolumn na serwerze.

**Non-Goals:**
- Scalanie zmian. Offline powstają tylko nowe rekordy, więc nie ma czego scalać.
- Pobieranie samych różnic po przerwie. Wymagałoby numerów zmian i śladu po usuniętych rekordach. Można je dodać, gdy pełne wczytanie okaże się za wolne.

## Decisions

### D1. Powiadomienia z triggera

Triggery na `qso`, `qso_profile` i `operator` wywołują `pg_notify('oxilog_log', ...)`. Działają raz na polecenie SQL, z tabelami przejściowymi, osobno dla `INSERT`, `UPDATE` i `DELETE`. Powiadomienie ma postać JSON: schemat bazy, tabela, rodzaj zmiany, identyfikator kopii programu i lista do 50 identyfikatorów. Przy większej liczbie zamiast listy jest znacznik „wczytaj od nowa”, bo powiadomienie ma limit 8000 bajtów. PostgreSQL wysyła powiadomienia dopiero po zatwierdzeniu transakcji i łączy identyczne.

Import zapisuje QSO osobnymi poleceniami, więc dałby tysiące powiadomień. Na czas masowego zapisu program ustawia w transakcji `oxilog.bulk`, trigger wtedy milczy, a program sam wysyła na końcu jedno „wczytaj od nowa”.

- Wysyłanie z programu zamiast triggera: nie byłoby widać zmian z innych programów.
- Odpytywanie co kilka sekund: stałe obciążenie, a zmian i tak nie dałoby się wskazać bez dodatkowych kolumn.

Triggery trafiają do `migrations/postgres/0001_init.sql`, zgodnie z zasadą sprzed pierwszego wydania. Bazy deweloperskie trzeba utworzyć od nowa.

### D2. Odbiór zmian

Osobne połączenie nasłuchuje powiadomień. Najpierw zaczyna się nasłuch, potem wczytanie logu, a powiadomienia z tego czasu czekają w kolejce, więc nic nie ginie między nimi. Po każdym zerwaniu samego nasłuchu program wczytuje log od nowa, bez przechodzenia w tryb offline.

Pętla `Service` czeka jednocześnie na polecenia i zdarzenia z tła, a interfejs dostaje je jako `Event` obok `Reply`: zmienione wiersze, usunięte identyfikatory, „wczytaj od nowa” i zmiana trybu. Zdarzenia są zbierane, a zestawienia przeliczane najwyżej raz na sekundę. Zdarzenia z czasu trwania polecenia idą po jego odpowiedzi, bo odpowiedź może być odczytem starszym niż one.

Program pomija w interfejsie powiadomienia o własnych zmianach, które już pokazał. Rozpoznaje je po identyfikatorze kopii programu ustawionym w parametrze sesji `oxilog.client`.

### D3. Jeden plik kopii i bufora

Dla każdego logu jest plik SQLite `offline/<log_id>.oxicache` w katalogu danych programu. Ma zwykły schemat logu SQLite i trzy własne tabele:

| Tabela | Zawartość |
|---|---|
| `copy_state` | czas ostatniej aktualizacji; bez niego kopia nie jest gotowa i nie otwiera się offline |
| `pending_qso` | identyfikator QSO, stan (`waiting`, `uncertain`, `rejected`), przyczyna odrzucenia |
| `pending_upload` | identyfikator QSO, serwis, data wysłania |

QSO z bufora jest zwykłym wierszem tabeli `qso`, a `pending_qso` tylko je oznacza. Oba wpisy powstają w jednej transakcji. Duplikaty, zawody, dyplomy i eksport liczą się więc offline istniejącym `SqliteStore`, od razu z buforem.

- Osobny plik bufora: brak wspólnej transakcji i konieczność łączenia dwóch źródeł w każdym zapytaniu.
- Bufor w pliku tekstowym: trzeba by osobno dodać go do każdego zestawienia.

W `log_meta` kopii jest `log_id` serwera i backend `postgres`. `open_sqlite` odrzuca plik z takim backendem.

Plik jest w katalogu danych, a nie w `cache`, bo może zawierać QSO, których nie ma nigdzie indziej. Program MUST NOT usuwać ani zakładać go od nowa, dopóki ma wiersze w `pending_qso` lub `pending_upload`. Pliku, którego nie da się odczytać, nie usuwa, tylko zmienia mu nazwę i zapisuje ją w Dzienniku. Kopia jest nieszyfrowana, tak jak log SQLite.

### D4. Aktualizacja kopii

- Pierwsze otwarcie: program pobiera migawkę logu (`REPEATABLE READ`), zapisuje kopię, a dopiero potem otwiera log.
- Kolejne otwarcie: log otwiera się od razu z serwera, a kopia odświeża się w tle.
- Odświeżenie: jedna transakcja zapisuje różnice między kopią a migawką, z pominięciem bufora i profili, których używa, więc krótko wstrzymuje zapis nowych QSO. Przerwane zostawia poprzednią kopię.
- W trakcie pracy: własne nowe QSO trafia do kopii zaraz po potwierdzeniu przez serwer, a pozostałe zmiany, własne i cudze, z powiadomień.

Online odczyty nadal idą do serwera, jak w `add-postgres-backend`. Z kopii dochodzą wtedy tylko odrzucone QSO w liście, edycji i eksporcie. Poza nimi kopia służy do pracy offline.

### D5. Tryby

```
            brak połączenia / limit czasu
   ONLINE ---------------------------------> OFFLINE
     ^                                          |
     |                                          | próba co 10 s albo na polecenie
     |   log wczytany                           v
     +------------------ WYSYŁANIE <--- ten sam log_id i schemat
                              |
                              +--- zerwanie ---> OFFLINE
```

`LogStore` dla PostgreSQL składa się z `PgStore`, `SqliteStore` kopii i bieżącego trybu. Tryb decyduje, gdzie trafia wywołanie. Zapisy inne niż nowe QSO i operacje na buforze dają offline `Error::Offline`, więc blokada działa także wtedy, gdy interfejs przepuści polecenie.

Utratę połączenia wykrywa nieudane działanie, zerwany nasłuch albo brak odpowiedzi na sprawdzenie wysyłane co 10 s z limitem 3 s. Do braku połączenia zaliczają się też klasy SQLSTATE 08, 53 i 57 (np. zamykany serwer, brak wolnych połączeń). Sprawdzenia i próby działają poza kolejką poleceń, więc nie wstrzymują pracy. Pierwsza próba powrotu jest po 2 sekundach, następne co 10. Log otwarty z niewysłanymi danymi z poprzedniej sesji zaczyna offline i od razu je wysyła.

### D6. Zapis nowego QSO

```
 INSERT --> OK ------------------> kopia, potwierdzenie
        --> odrzucone dane ------> błąd, wpis zostaje
        --> nie udało się połączyć --> bufor: waiting    --+
        --> zerwanie / 3 s --------> bufor: uncertain  --+--> OFFLINE
```

Limit nowego QSO skraca się z 10 do 3 sekund, a ponowienie i `Error::SaveUnknown` z `add-postgres-backend` D7 znikają, bo zastępuje je bufor. Offline QSO idzie od razu do bufora jako `waiting`.

QSO z WSJT-X offline przechodzi ochronę przed powtórzonym komunikatem na lokalnej kopii.

### D7. Wysyłka bufora

1. Sprawdzenie `log_id` i wersji schematu. Niezgodność zostawia program offline z komunikatem.
2. QSO od najstarszego, każde w osobnej transakcji: brakujący operator, brakujący profil z kopii (`ON CONFLICT DO NOTHING`), QSO (`ON CONFLICT (id) DO NOTHING`).
3. Przed wysłaniem stan zmienia się na `uncertain`, a po potwierdzeniu wiersz znika z `pending_qso`. Awaria w dowolnej chwili zostawia QSO, które można bezpiecznie wysłać jeszcze raz.
4. Odrzucenie zmienia stan na `rejected` z przyczyną i wysyłka idzie dalej. Zerwanie wraca do trybu offline.
5. Stany „wysłane” z `pending_upload`.
6. Migawka z serwera, odświeżenie kopii i okien, tryb online.

Nowe QSO zapisywane w trakcie wysyłki trafiają do bufora i są wysyłane w tym samym przebiegu.

### D8. Interfejs

- Pasek stanu: „Offline”, liczba czekających i odrzuconych. Kliknięcie próbuje połączyć się od razu i ponownie wysyła odrzucone.
- Okno Log: ikona stanu bufora w pierwszej kolumnie wiersza, bo każdą inną można ukryć, z opisem po najechaniu.
- Polecenia menu dostają obok `needs_log` warunek `needs_online`.
- Udostępnianie logu włączone przed utratą sieci odpowiada błędem do czasu powrotu połączenia.
- Zdarzenia aktualizują wiersze w miejscu, a zaznaczenie i przewinięcie są trzymane po identyfikatorze QSO.

### D9. Otwarcie bez sieci

Zapamiętane połączenie dostaje `log_id` ostatnio otwartego w nim logu. Gdy łączenie kończy się brakiem połączenia i istnieje kopia o tym identyfikatorze, log otwiera się offline. Inne błędy nie otwierają kopii, bo wymagają działania użytkownika.

## Risks / Trade-offs

- [Utrata pliku kopii z czekającymi QSO, np. awaria dysku] → To samo ryzyko co przy logu SQLite. Pasek stanu stale pokazuje, że QSO nie są jeszcze na serwerze, a log można wyeksportować offline.
- [QSO o niepewnym wyniku usunięte przez inną stację przed ponowną wysyłką wróci na serwer] → Bardzo rzadki zbieg zdarzeń i widoczny skutek. Akceptowane.
- [Pełne wczytanie po każdej przerwie jest wolne przy dużym logu i słabym łączu] → Działa w tle, a okna pokazują kopię. Pobieranie różnic można dodać później.
- [Częste krótkie przerwy powodują częste wczytywanie] → Powrót do trybu online dopiero po dwóch udanych sprawdzeniach z rzędu.
- [Powiadomienia nie działają przez pośrednika połączeń w trybie transakcji, np. PgBouncer] → `docs/postgresql.md` wymaga połączenia bezpośredniego.
- [Dwie stacje offline zrobią ten sam duplikat] → Nieuniknione bez łączności; po powrocie sieci duplikat widać w logu.

## Migration Plan

Nie dotyczy przed pierwszym wydaniem: triggery wchodzą do pliku początkowego schematu, a logi deweloperskie PostgreSQL tworzy się od nowa.
