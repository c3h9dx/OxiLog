# Design

## Context

- `add-rig-control` dał klienta `rigctld` w `crates/app/src/rig.rs`: subskrypcja iced (`Subscription::run_with` z `RigSettings`), zdarzenia `RigEvent` (`Ready`, `State`, `Disconnected`), polecenia `RigCommand::Tune`, odczyt w stałym rytmie `poll_ms`, zdarzenie tylko przy zmianie, ponowne łączenie co 2, 4, 8, 10 s. Aplikacja (`App::on_rig`, `Entry::follow_rig`, `App::tune`, pasek stanu) nie zależy od tego, skąd pochodzi stan radia.
- D1 tamtej zmiany odrzucił linkowanie `libhamlib` (zależność natywna, LGPL przy linkowaniu statycznym).
- Pomiar u użytkownika: `rigctld -m 2047 -r 192.168.33.100:9200`, `\get_cache` = 1000 ms; odczyt `f`+`m` 0,3–1,3 ms (cache), po `\set_cache 0` 2–9 ms (radio). Opóźnienie pola częstotliwości 1–1,5 s wynika z cache, nie z OxiLog.
- Paczka macOS powstaje przez `cargo packager` (`crates/app/Cargo.toml`, format `app`); Hamlib nie jest dziś zainstalowany na maszynie deweloperskiej (Homebrew: `brew install hamlib`).
- Specyfikacja: `specs/rig-control` (delta do specyfikacji z `add-rig-control`).

## Goals / Non-Goals

**Goals:**
- Połączenie bezpośrednie z tymi samymi zdarzeniami i poleceniami co `rigctld`, bez zmian w reszcie aplikacji.
- Program buduje się i przechodzi testy bez Hamlib; brak biblioteki w czasie działania wyłącza tylko połączenie bezpośrednie.
- Świeży odczyt: przy połączeniu bezpośrednim bez cache, przy `rigctld` cache wyłączany na życzenie.

**Non-Goals:**
- Paczki Windows i Linux z Hamlib (w `add-platforms`).
- Serwer zgodny z `rigctld` udostępniający radio innym programom.
- Dodatkowe parametry konfiguracji modeli (np. adres CI-V), PTT, split, kilka radiotelefonów.

## Decisions

### D1. Ładowanie `libhamlib` w czasie działania (`libloading`)

- Biblioteka jest ładowana dynamicznie przy pierwszym użyciu połączenia bezpośredniego albo listy modeli. Kolejność szukania: zmienna `OXILOG_HAMLIB` (pełna ścieżka), katalog `Contents/Frameworks` paczki `OxiLog.app`, potem nazwy systemowe (`libhamlib.4.dylib` z `/opt/homebrew/lib` i `/usr/local/lib`, `libhamlib.so.4`, `libhamlib-4.dll`).
- Wymagana Hamlib 4.5 lub nowsza; brak którejkolwiek funkcji z D2 albo starsza wersja (`hamlib_version`) oznacza „niedostępne” z opisem (np. „brak biblioteki Hamlib”, „Hamlib 4.3 jest za stara, potrzebna 4.5”).
- Alternatywa: linkowanie przy budowaniu (`hamlib-sys`, `pkg-config`). Odrzucona: wymaga Hamlib u każdego budującego i w CI, a program bez biblioteki by się nie uruchomił. Ładowanie dynamiczne spełnia też LGPL: użytkownik może podmienić bibliotekę.

### D2. Wąska warstwa FFI

Tylko funkcje, bez dostępu do pól struktur poza pierwszym polem `rig_caps` (numer modelu):
- start: `rig_set_debug(RIG_DEBUG_NONE)`, `rig_load_all_backends`, `rig_list_foreach` (numer modelu z `caps->rig_model`), `rig_get_caps_cptr(model, RIG_CAPS_MFG_NAME_CPTR | RIG_CAPS_MODEL_NAME_CPTR)` (producent i nazwa do listy);
- połączenie: `rig_init(model)`, `rig_token_lookup` + `rig_set_conf` dla `rig_pathname` (port szeregowy albo `host:port`) i `serial_speed` (gdy ustawiona), `rig_open`, `rig_set_cache_timeout_ms(rig, HAMLIB_CACHE_ALL, 0)`;
- praca: `rig_get_freq` i `rig_get_mode` (VFO bieżące), `rig_strrmode` (nazwa emisji jak w `rigctld`, więc `log_mode_for_hamlib` działa bez zmian), `rig_set_freq`, `rig_parse_mode` + `rig_set_mode` (szerokość bez zmiany);
- koniec: `rig_close`, `rig_cleanup`.

Sygnatury ze sprawdzeniem na Hamlib z Homebrew w zadaniu 1.1 (spike); kody błędów `RIG_E*` < 0 traktowane jak utrata połączenia przy odczycie i ignorowane przy przestrajaniu (jak `RPRT -n` w `rigctld`).

### D3. Wątek radia i wspólna pętla

- Wywołania Hamlib są blokujące (do limitu czasu Hamlib), więc połączenie bezpośrednie ma własny wątek systemowy, który trzyma uchwyt radia przez całe połączenie (uchwyt nie przechodzi między wątkami).
- Logika pętli (rytm `poll_ms`, polecenia przed odczytem, zdarzenie tylko przy zmianie, kolejne odstępy ponownego łączenia, jedno `Disconnected` na utratę) jest wspólna dla obu sposobów: wydzielona z `rig.rs` jako funkcja nad cechą (trait) `RigLink { open, read_state, apply, close }`, z implementacją `rigctld` (asynchroniczną jak dziś) i Hamlib (blokującą, w wątku). Testy pętli używają udawanego `RigLink`.
- Subskrypcja dalej startuje od `RigSettings`; zmiana sposobu albo parametrów to nowy strumień, a stary wątek dostaje sygnał końca i zamyka radio sam (aplikacja nie czeka na `rig_close`).

### D4. Cache

- Połączenie bezpośrednie: zawsze `rig_set_cache_timeout_ms(..., 0)` po `rig_open`.
- `rigctld`: gdy włączona opcja `rigctld_no_cache`, po połączeniu polecenie `\set_cache 0` (odpowiedź `RPRT 0`; błąd ignorowany, np. starsza wersja bez polecenia). OxiLog nie przywraca poprzedniej wartości po rozłączeniu: README opisuje, że ustawienie trwa do restartu `rigctld`.

### D5. Ustawienia i karta Radio

`RigSettings` dostaje pola z `#[serde(default)]`: `connection: Rigctld | Direct` (domyślnie `Rigctld`), `model: Option<u32>`, `device: String` (port szeregowy albo `host:port`), `speed: Option<u32>` (`None`: domyślna prędkość modelu), `rigctld_no_cache: bool`. Karta Radio:
- przełącznik sposobu połączenia; przy niedostępnej bibliotece wybór „bezpośrednio” wyłączony z opisem z D1;
- model: pole wyszukiwania i lista pasujących modeli „producent nazwa (numer)”, filtr po producencie, nazwie albo numerze;
- urządzenie: pole tekstowe z podpowiedzią listy portów szeregowych (`/dev/cu.*` na macOS) i przykładem adresu sieciowego;
- prędkość: lista (domyślna modelu, 4800–115200).

### D6. Paczka macOS

Skrypt `scripts/bundle-hamlib.sh` (wywoływany przed `cargo packager`) kopiuje `libhamlib.4.dylib` i jej zależności spoza systemu (np. `libusb-1.0`) z Homebrew do `Contents/Frameworks`, poprawia ścieżki (`install_name_tool`, `@loader_path`) i podpisuje biblioteki tak jak program. Wersja Hamlib w paczce zapisana w README razem z informacją o LGPL, źródłach i podmianie biblioteki.

## Risks / Trade-offs

- [Zmiany ABI Hamlib między wersjami] → Tylko wywołania funkcji i pierwsze pole `rig_caps`; minimalna wersja 4.5 sprawdzana przy ładowaniu; test integracyjny na modelu Dummy (1) z biblioteką z Homebrew.
- [Radio zajęte przez OxiLog nie jest dostępne dla WSJT-X] → Przy pracy cyfrowej zostaje `rigctld`; karta Radio i README to opisują.
- [Blokujące wywołanie przy zrywanym połączeniu wstrzymuje wątek radia na limit czasu Hamlib] → Wątek osobny od interfejsu; nowe ustawienia nie czekają na jego koniec.
- [Wyłączenie cache w `rigctld` zwiększa liczbę zapytań do radia także od innych programów] → Opcja domyślnie wyłączona, z opisem na karcie.
- [Niektóre modele wymagają dodatkowej konfiguracji (adres CI-V, protokół)] → Poza zakresem; dla nich zostaje `rigctld` z pełną konfiguracją.

## Open Questions

Brak.
