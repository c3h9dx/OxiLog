# Design

## Context

Motywacja: proposal.md, „Why”. Zachowanie: `specs/log-sync`.

- QSO i Profile QSO mają stałe UUID v7. `QsoRecord` (`model.rs`) zawiera wszystko, co trzeba zapisać: surowe nadpisania, potwierdzenia, stany wysłania i `adif_extra`. Odczyt zwraca dziś `Qso` z wartościami efektywnymi, bez `adif_extra`.
- `insert_import` (`store.rs`) zapisuje profile i QSO w jednej transakcji `BEGIN IMMEDIATE`. Okno duplikatu (`DUPLICATE_WINDOW_SECS`, 300 s) i `dup_keys` są w `logbook.rs` i `store.rs`.
- Baza nie ma czasu ostatniej zmiany ani śladu po usuniętych QSO. Nie da się więc ustalić, po której stronie zmieniono QSO; „niezgodne” znaczy „różnią się”.
- Rdzeń nie pisze do Dziennika. Wpisy import ADIF zwraca jako teksty, a zapisuje je program (`ImportSummary::warnings`).

## Goals / Non-Goals

**Goals:**

- Reguły jako czysta funkcja bez bazy i sieci, testowana na danych w pamięci.
- Interfejs rdzenia, którego sieć użyje bez zmian w regułach.

**Non-Goals:**

- Format przesyłania i serializacja migawki (zmiana z siecią).
- Teksty dla użytkownika i tłumaczenia.

## Decisions

### D1. Migawka logu

`LogSnapshot { profiles: Vec<QsoProfile>, qsos: Vec<QsoRecord> }` w nowym module `sync.rs`. `SqliteStore::snapshot()` czyta profile i QSO w jednej transakcji, więc logowanie na slave w tym czasie nie daje QSO bez profilu. QSO mają surowe nadpisania, nie wartości efektywne.

Rozważone: ADIF jako nośnik. Nie ma identyfikatorów ani rozróżnienia nadpisania od wartości z profilu.

### D2. Plan jako czysta funkcja

`plan(master: &LogSnapshot, slave: &LogSnapshot) -> Result<SyncPlan>`:

1. Sprawdza spójność danych slave: powtórzone identyfikatory, brakujące profile, poprawność QSO i profili istniejącą walidacją z `logbook.rs`. Dane różniące się od wyniku walidacji są odrzucane, nie poprawiane.
2. Mapuje każdy profil slave na `Same(id)`, `Missing` albo `NeedsCopy`. Przy kilku takich samych profilach wybiera najmniejszy identyfikator.
3. Dzieli QSO. Dla obecnego identyfikatora porównuje dane i zmapowany profil; `Missing` i `NeedsCopy` dają niezgodność.
4. Dla nowych QSO zbiera używane profile, a z nich pytania: kopie (`NeedsCopy`) i duplikaty (`Missing`, gdy master ma taki sam profil o innym identyfikatorze).

Mapowanie jest przed podziałem QSO, a pytania po nim. Gdyby pytać od razu, poprawka profilu na slave bez nowych QSO tworzyłaby pusty profil.

### D3. Wartości efektywne i zmapowane id profilu

QSO są takie same, gdy zgadzają się ich własne pola, wartości efektywne pól stacji i zmapowany profil. Zmapowany profil wykrywa przepięcie QSO do innego profilu, np. innej edycji zawodów. Nadpisanie równe wartości profilu nie jest różnicą, bo dane QSO są te same.

Rozważone: porównanie samych wartości efektywnych. Nie widzi przepięcia między profilami o takich samych polach stacji.

Do raportu różnice pól stacji liczy się z wartości efektywnych obu stron (użytkownik widzi lokator, a nie identyfikator). Gdy różni się tylko profil, różnicą jest pole `PROFILE` z nazwami obu profili, a przy takich samych nazwach także z ich identyfikatorami. Gdy to ten sam profil, zmieniony w polu, które QSO nadpisuje, raport podaje pola profilu z przedrostkiem `PROFILE.`.

### D4. Pola pomijane

Pomijane są `qsl`, `upload` i `dxcc`, a w `adif_extra` pola ADIF stanów i dat wysłania oraz potwierdzeń: `mark_uploaded` usuwa z niego niepoprawne wartości tych pól. Każda inna różnica to niezgodność.

Rozważone: pomijanie pól, które na masterze uzupełniają potwierdzenia LoTW (lokator, stan, hrabstwo i inne), gdy na slave są puste. Odrzucone: niezgodność niczego nie zmienia w logu, a zasada bez wyjątków jest prostsza.

### D5. Zgoda na kopie i duplikaty

`SyncPlan::questions` to posortowana lista `ProfileQuestion` (identyfikator profilu slave, rodzaj, dane obu profili). `Logbook::sync_import(slave, approved: &[ProfileQuestion])` w transakcji `BEGIN IMMEDIATE` czyta migawkę mastera, liczy plan i:

- gdy `questions` jest puste albo równe `approved`, zapisuje i zwraca `SyncOutcome::Done(SyncReport)`,
- w przeciwnym razie wycofuje transakcję i zwraca `SyncOutcome::NeedsApproval(questions)`.

Pierwsze wywołanie ma pustą listę. Anulowanie to brak drugiego wywołania. Pytanie zawiera dane profili, więc zmiana profilu po pytaniu powoduje następne pytanie. Porównanie pytań pomija blokadę i ma tolerancję liczb rzeczywistych jak porównanie profili, bo zgoda przejdzie przez JSON.

Rozważone: osobne „przygotuj” i „zapisz” z planem trzymanym w rdzeniu. Plan mógłby się zestarzeć, a rdzeń musiałby pamiętać stan między poleceniami.

### D6. Kopia ma nazwę ze slave

Kopia dostaje nowy UUID i dokładnie nazwę ze slave, choć na liście są wtedy dwa profile o tej samej nazwie (program na to pozwala). Dzięki temu kolejny import znajduje ją przez zwykłe porównanie danych.

Rozważone: numer w nazwie (kolejny import nie rozpozna kopii) i kolumna z identyfikatorem profilu źródłowego (zmiana schematu i dodatkowe reguły po zmianie kopii). Po zmianie nazwy albo danych kopii następny import z nowymi QSO zapyta ponownie.

### D7. Wysyłka profili

`Logbook::receive_profiles(profiles, approved)` działa na slave według tego samego wzoru, z wynikiem `Done { created, already_present }` albo `NeedsApproval`. Niezgodność to `Error::SyncProfilesDiffer(Vec<ProfileDiff>)`: kopii nie ma, bo na slave użytkownik poprawia profil albo zakłada nowy log. Dzięki temu na slave nie powstają kopie, które wracałyby na master jako kolejne profile.

Utworzony profil jest zablokowany (`locked = true`), żeby przypadkowa zmiana na slave nie dała niezgodności przy wysyłce ani pytania o kopię przy imporcie. To zwykła blokada Profilu QSO: logowanie działa, a użytkownik może ją zdjąć. Profil już obecny nie jest blokowany ponownie, bo zdjęcie blokady było decyzją użytkownika.

### D8. Usługa i Dziennik

`service.rs` dostaje polecenia `SyncSnapshot`, `SyncImport` i `ReceiveProfiles`. `SyncImport` i `ReceiveProfiles` niosą `log_id` logu, którego dotyczyło pytanie; inny otwarty log daje istniejący `Error::LogChanged`.

Treść i poziom wpisów Dziennika tworzy `sync.rs` (`journal()` dla wyników, `import_failed` i `profiles_failed` dla błędów), a testy sprawdzają je w rdzeniu. Zapisuje je program po wywołaniu polecenia, co dojdzie w zmianie z siecią.

## Risks / Trade-offs

- [Migawka mastera wczytuje cały log do pamięci i trzyma blokadę zapisu] → Import jest rzadki i wywołany przez użytkownika. Usługa rdzenia i tak wykonuje polecenia po kolei.
- [Nowe pole QSO dodane później nie trafi do porównania] → Porównanie rozkłada `NewQso` bez `..`, więc nowe pole nie skompiluje się bez decyzji.
- [Kod bez użytkownika do czasu zmiany z siecią] → Polecenia są publicznym API rdzenia i mają testy. Zmianę z siecią planujemy zaraz po tej.
- [Po pobraniu potwierdzeń LoTW na masterze wiele QSO może być niezgodnych] → Przyjęte; raport podaje różniące się pola, a dane mastera się nie zmieniają.
- [Usunięte QSO wraca przy kolejnym imporcie] → Przyjęte; pamiętanie usunięć wymaga zmiany schematu.
