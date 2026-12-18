# Tasks

## 1. Usługa danych z internetu (online-data)

- [x] 1.1 Dodać moduł `online` w `crates/app`: opis zbioru danych, harmonogram `next_fetch` z ponawianiem (5, 15, 30, 60 min, … do odstępu zbioru), kopia lokalna w `cache/<id>.json` z zapisem atomowym i wczytaniem przy starcie (D3, D4). Pobieranie i czas wstrzykiwane. Weryfikacja: testy jednostkowe: start ze świeżą kopią (bez pobrania), start ze starą kopią (pobranie od razu), ciąg nieudanych prób (odstępy rosną, nie przekraczają odstępu zbioru), błąd parsowania zachowuje poprzednią kopię, uszkodzony plik kopii traktowany jak brak.
- [x] 1.2 Dodać `reqwest` (bez funkcji domyślnych, `rustls-tls`) i pobieranie przez HTTPS z limitem 20 s i nagłówkiem `User-Agent: HLog/<wersja>` (D2). Zadania tokio śpią do terminu i zgłaszają nowe dane przez kanał wybudzeń. Weryfikacja: test, że zbudowane zapytanie ma tylko adres zbioru i `User-Agent` (bez danych z Ustawień i logu); `cargo tree` pokazuje brak OpenSSL.

## 2. Indeks K i SFI (map-view)

- [x] 2.1 Parsery NOAA dla Kp i SFI (D1) z plikami wzorcowymi w `crates/app/tests/data` (pobrać je za zgodą użytkownika). Weryfikacja: testy: ostatni wiersz Kp i ostatni pomiar SFI z czasem, pominięcie nieczytelnych wierszy, nieznany format jako błąd.
- [x] 2.2 Napis K i SFI na mapie (prawy dolny róg, bez czasu pomiaru; zmiana po sprawdzeniu przez użytkownika), z oznaczeniem „nieaktualne” (Kp po 12 h, SFI po 48 h), bez napisu przy braku danych; wartości w stanie aplikacji, aktualizacja przy otwartej Mapie (D5). Tłumaczenia pl i en. Weryfikacja: test formatowania (aktualne, stare, brak); ręcznie scenariusze „Aktualne wartości”, „Brak danych” i „Nowe wartości przy otwartej Mapie” (krótki odstęp ustawiony zmienną środowiskową tylko w wersji debug).

## 3. Ustawienie i sprawdzenie całości (app-settings, online-data)

- [x] 3.1 Ustawienie „Pobieraj dane z internetu” na karcie Ogólne (`Settings.online_data`, domyślnie włączone); wyłączenie zatrzymuje zadania, włączenie je wznawia. Weryfikacja: test odczytu starego `settings.ron` bez pola (wynik `true`) i zapisu z polem; ręcznie scenariusz „Wyłączenie pobierania” (brak ruchu sieciowego sprawdzony `nettop` albo `lsof -i`).
- [x] 3.2 Sprawdzenie na paczce `HLog.app` z `HOME` w katalogu tymczasowym: scenariusze „Start bez sieci”, „Chwilowy brak sieci”, „Odświeżenie przy starcie”; bezczynność procesora przy zamkniętej Mapie (0 ms CPU w 10 s mierzone `ps`). README: źródła danych, ustawienie wyłączające, brak danych użytkownika w zapytaniach. Weryfikacja: wyniki zapisane w opisie przeglądu, `cargo test --workspace` i `cargo clippy --workspace --all-targets -- -D warnings` bez błędów.

## Workflow follow-up

- Wymaga wdrożonej i zarchiwizowanej zmiany `rework-map-window` (napis na mapie).
- `add-dxcc` dopisze do usługi `online` zbiór cty.csv.
- Sprawdzenie na Windows i Linuksie w zmianie add-platforms.
