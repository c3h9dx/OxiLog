# Tasks

## 1. Ładowanie Hamlib (D1, D2)

- [ ] 1.1 Spike na Hamlib z Homebrew (`brew install hamlib`, za zgodą użytkownika): sprawdzenie sygnatur i stałych z D2 (`rig_list_foreach`, `rig_get_caps_cptr`, `rig_set_conf`, `rig_set_cache_timeout_ms`, `RIG_VFO_CURR`, `HAMLIB_CACHE_ALL`, wartość „szerokość bez zmiany”) w nagłówkach zainstalowanej wersji; wynik zapisany w komentarzu modułu FFI. Weryfikacja: krótki program w `spikes/` otwiera model Dummy (1), ustawia i odczytuje 14 025 000 Hz i CW.
- [ ] 1.2 Moduł `hamlib` w `crates/app`: ładowanie biblioteki (`libloading`) według kolejności z D1, sprawdzenie wersji i funkcji, lista modeli (numer, producent, nazwa), opis niedostępności. Weryfikacja: testy: brak biblioteki (ścieżka `OXILOG_HAMLIB` do nieistniejącego pliku) daje opis „brak biblioteki”, filtr listy modeli („7300” → IC-7300); test z prawdziwą biblioteką (lista zawiera model 1 „Dummy”) uruchamiany, gdy Hamlib jest dostępny, inaczej pomijany z komunikatem.

## 2. Połączenie bezpośrednie (D3, D4)

- [ ] 2.1 Wydzielenie wspólnej pętli z `rig.rs` nad `RigLink` (rytm, polecenia przed odczytem, zdarzenie przy zmianie, ponowne łączenie, jedno `Disconnected`); `rigctld` jako pierwsza implementacja. Weryfikacja: dotychczasowe testy `rig::tests` bez zmian w oczekiwaniach przechodzą; test pętli na udawanym `RigLink` (błąd otwarcia → kolejne odstępy 2, 4, 8, 10 s w czasie wirtualnym tokio).
- [ ] 2.2 Implementacja Hamlib w osobnym wątku: `rig_init`, konfiguracja `rig_pathname` i `serial_speed`, `rig_open`, cache 0, odczyt i przestrojenie, zamknięcie po sygnale końca bez czekania aplikacji. Weryfikacja: test integracyjny na modelu Dummy (gdy Hamlib dostępny): odczyt stanu, `Tune` zmienia częstotliwość i emisję, zmiana ustawień kończy wątek i zamyka radio.
- [ ] 2.3 Opcja `rigctld_no_cache`: `\set_cache 0` po połączeniu z `rigctld`, błąd odpowiedzi ignorowany. Weryfikacja: testy z udawanym `rigctld`: przy włączonej opcji serwer dostaje `\set_cache 0`, przy wyłączonej nie dostaje żadnego polecenia poza `f` i `m`.

## 3. Karta Radio i paczka (D5, D6)

- [ ] 3.1 `RigSettings`: `connection`, `model`, `device`, `speed`, `rigctld_no_cache`; karta Radio: sposób połączenia, wyszukiwanie modelu, urządzenie z podpowiedzią portów, prędkość, opcja cache z opisem, informacja o niedostępnym połączeniu bezpośrednim; tłumaczenia pl i en. Weryfikacja: test odczytu `settings.ron` z `add-rig-control` (bez nowych pól → `rigctld`, opcja cache wyłączona); test kluczy tłumaczeń; ręcznie scenariusze „Wybór modelu radia”, „Zmiana sposobu połączenia”, „Program bez Hamlib” (`OXILOG_HAMLIB=/nie/ma`).
- [ ] 3.2 Skrypt `scripts/bundle-hamlib.sh` i konfiguracja `cargo-packager`: Hamlib i jej zależności w `OxiLog.app/Contents/Frameworks`, poprawione ścieżki, podpis. README: połączenie bezpośrednie, wybór sposobu, cache `rigctld`, LGPL Hamlib i podmiana biblioteki. Weryfikacja: `otool -L` na bibliotekach w paczce nie wskazuje na `/opt/homebrew`; paczka uruchomiona po `brew uninstall hamlib` (albo z ukrytym katalogiem Homebrew) pokazuje listę modeli.

## 4. Sprawdzenie z radiem

- [ ] 4.1 Sprawdzenie na `OxiLog.app` z radiem użytkownika (połączenie bezpośrednie z modelem 2047 i adresem `192.168.33.100:9200`) oraz z `rigctld`: scenariusze „Radio sieciowe”, „Radio wyłączone”, „Kręcenie gałką przy połączeniu bezpośrednim” (odstęp 250 ms), „Pamięć podręczna rigctld wyłączona na prośbę użytkownika”, „Domyślnie bez zmian w rigctld” (`\get_cache` przed i po połączeniu); bezczynność procesora przy stałej częstotliwości (pomiar `ps`). Weryfikacja: wyniki w opisie przeglądu; `cargo test --workspace` i `cargo clippy --workspace --all-targets -- -D warnings` bez błędów.

## Workflow follow-up

- Zarchiwizować `add-rig-control` przed tą zmianą: delta `rig-control` zmienia wymaganie z tamtej specyfikacji.
- Paczki Windows i Linux z Hamlib dopisać do `add-platforms`.
