# Projekt wpisów o ważnych działaniach programu

## Context

`applog` jest globalny i bezpieczny wątkowo: wpis trafia do pamięci, na stderr i wybudza interfejs. Komunikaty paska stanu (`Core::info` i `Core::error`) są już wpisami INFO i ERROR ze źródłem `app`, więc otwarcie i zamknięcie logu, import i eksport oraz błędy rdzenia i zapisu ustawień są w Dzienniku. Zadania clustera, radia i WSJT-X działają w tle i przekazują zdarzenia do `App`:
- `ClusterEvent::Status(Connecting | Connected | Disconnected)`;
- `RigEvent::{Ready, State, Disconnected, MorseRejected}`;
- `WsjtxEvent::{Listening, Failed}`.

`App` zna przy tym nazwę serwera, adres i port z ustawień. Język tekstów jest ustawiany per wątek, a wątek interfejsu ma ustawiony język operatora.

## Goals / Non-Goals

**Goals**

- Wpisy tylko przy zmianie stanu, bez zalewania Dziennika przy ponowieniach.
- Wpisy składane w wątku interfejsu z istniejących zdarzeń, bez zmian protokołów zadań tła tam, gdzie to możliwe.
- Testy wpisów w istniejących testach integracyjnych `App`.

**Non-Goals**

- Zmiana poziomów lub treści istniejących wpisów paska stanu.
- Logowanie każdej linii clustera, każdego dekodu WSJT-X lub każdego odczytu radia (odczyty radia zostają na poziomie DEBUG).
- Zapis Dziennika na dysku.

## Decisions

### D1. Wpisy w obsłudze zdarzeń `App`

**Cluster.** `on_cluster` porównuje poprzedni i nowy `ClusterStatus` połączenia:
- `Connecting` po `Connected` → WARN „utracono połączenie z <nazwa>”;
- `Connecting` w innej sytuacji → INFO „łączenie z <nazwa> (host:port)”;
- `Connected` → INFO;
- `Disconnected` → INFO, gdy wynika z polecenia operatora, a WARN w pozostałych przypadkach.

Kolejne `Connecting` po nieudanej próbie nie zmieniają stanu, więc nie dają wpisu. Błąd `NoLoginCall` przy łączeniu daje WARN.

**Radio.** `on_rig` śledzi stan „połączone”:
- `State` po braku połączenia → INFO „połączono z rigctld host:port”;
- `Disconnected` po połączeniu → WARN „utracono połączenie”;
- pierwszy `Disconnected` bez wcześniejszego połączenia → WARN „nie można połączyć”, a kolejne bez zmiany stanu są pomijane;
- `MorseRejected` → WARN.

Wyłączenie sterowania przez operatora → INFO.

**WSJT-X.**
- `Listening` → INFO z portem;
- `Failed(e)` → ERROR z portem i przyczyną;
- wyłączenie integracji → INFO.

Źródła wpisów: `cluster`, `rig`, `wsjtx`.

### D2. Tryb pracy, profil i operator

- **Tryb pracy:** w `after_update`, obok sprawdzenia źródła DXCC, porównywany jest tryb pracy z poprzednim. Zmiana daje INFO, a przy Contest także nazwę zawodów i profilu z `active_contest`. Wpis powstaje po rozstrzygnięciu asynchronicznego wejścia w sesję, gdy `active_contest` jest ustawione.
- **Przywrócenie sesji:** nieudane przywrócenie (gałąź w `update_contest`, która ustawia Standard) daje WARN.
- **Profil i operator:** wpisy powstają po przyjęciu odpowiedzi rdzenia: `profile_changes` w `after_update` i odpowiedź `OperatorChosen`. Dzięki temu dotyczą stanu faktycznie przyjętego.
- **Źródła:** `mode`, `session`.

### D3. Start, zamknięcie i panika

- **Start:** w `boot_with` po ustawieniu `applog` powstaje INFO z `CARGO_PKG_VERSION`, `store::dir()` i trybem pracy.
- **Zamknięcie:** zamknięcie okna głównego (`CloseRequested` głównego okna, przed `iced::exit`) daje INFO.
- **Panika:** `std::panic::set_hook` w `main.rs` zapisuje ERROR ze źródłem `panic` (tekst i `location`), a następnie wywołuje domyślny hak. Domyślny hak nadal wypisuje ślad stosu na stderr, a wpis ERROR jest dodatkowo w oknie Dziennik.

Hak paniki nie używa tłumaczeń, bo może działać w dowolnym wątku i w nietypowym stanie. Tekst jest stały, po angielsku.

### D4. Dane we wpisach

Wpisy zawierają:
- nazwy serwerów, adresy, porty;
- nazwy zawodów i profili;
- znaki operatora.

To wszystko są dane widoczne w programie, bez haseł (ustawienia nie mają haseł). Login clustera nie jest dodawany do wpisów, bo nie jest potrzebny do diagnozy.

## Risks / Trade-offs

- [Niestabilny cluster daje wiele par WARN/INFO] → To rzeczywiste zdarzenia, a ponowienia bez połączenia nie dają wpisów. Limit Dziennika chroni pamięć.
- [Hak paniki w nieprawidłowym stanie programu] → Hak używa tylko `applog::add` (mutex) i nie panikuje przy zatrutym mutexie. Przy zatrutym mutexie wpis jest pomijany, a domyślny hak działa dalej.
