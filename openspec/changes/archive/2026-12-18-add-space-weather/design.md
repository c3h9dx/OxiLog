# Design

## Context

- Program nie ma dziś żadnego kodu sieciowego ani klienta HTTP. Aplikacja działa na iced 0.14 z tokio; zadania w tle zgłaszają się do pętli iced przez `Subscription` albo `Task`.
- Bezczynność procesora jest wymaganiem (add-workspace 9.2, switch-to-iced): program nie ma stałego taktu, a Mapa przerysowuje się co 60 s tylko wtedy, gdy jest otwarta.
- Ustawienia tej kopii programu są w `settings.ron` (`dirs::data_dir()/hlog`), struktura `Settings` z `#[serde(default)]`, więc nowe pole z wartością domyślną nie wymaga migracji formatu.
- Po `rework-map-window` okno Mapa nie ma tekstu pod mapą; azymut i odległość są napisem w rogu mapy, zawsze widocznym; okno i ramka Mapy nie dają się zmniejszyć poniżej mapy 300 × 150 px.
- Specyfikacje: `specs/online-data`, `specs/map-view`, `specs/app-settings`.

## Goals / Non-Goals

**Goals:**
- Jedna, mała usługa „dane z internetu”, którą kolejne zmiany rozszerzą o nowe zbiory (cty.csv w `add-dxcc`) bez zmian w jej logice.
- Logika harmonogramu, ponawiania i kopii lokalnej testowalna bez sieci i bez czekania (czas i pobieranie wstrzykiwane).
- Brak wybudzeń procesora poza zaplanowanymi pobraniami.

**Non-Goals:**
- Ręczny przycisk „Odśwież teraz” (można dodać później; harmonogram wystarcza).
- Pośrednik HTTP (proxy) konfigurowany w programie.
- Historia i wykresy K/SFI, prognozy, indeks A.

## Decisions

### D1. Źródło danych: NOAA SWPC (JSON)

- Kp: `https://services.swpc.noaa.gov/products/noaa-planetary-k-index.json`. Ostatni wiersz daje Kp i czas końca 3-godzinnego okresu.
- SFI: `https://services.swpc.noaa.gov/json/f107_cm_flux.json`. Ostatni pomiar dzienny (obserwowany strumień 10,7 cm).

NOAA to pierwotne źródło tych wskaźników, dane są w domenie publicznej i nie wymagają klucza ani rejestracji. Parsery są odporne: szukają kolumn po nazwach i pomijają wiersze, których nie da się odczytać; testy działają na plikach wzorcowych zapisanych w repozytorium.

- Alternatywa: `hamqsl.com/solarxml.php` (N0NBH), jeden plik XML ze wszystkim. Odrzucona jako podstawowa: pośrednik prywatny, bez gwarancji dostępności; NOAA jest źródłem dla N0NBH.

### D2. Klient HTTP: `reqwest` z `rustls`

`reqwest` z wyłączonymi funkcjami domyślnymi, z `rustls-tls` i `json`. Działa na tokio, które program już ma, bez OpenSSL (prostsze paczki na Linuksie i Windows w `add-platforms`).

- Nagłówek `User-Agent: HLog/<wersja>`; żadnych innych danych (wymaganie „Zapytania bez danych użytkownika”).
- Limit czasu 20 s na zapytanie.
- Alternatywa: `ureq` (blokujący, mniejszy). Odrzucona: wymaga osobnych wątków obok tokio, a rozmiar różni się niewiele przy TLS.

### D3. Usługa `online` w aplikacji: zbiory danych i harmonogram

Moduł `online` w `crates/app` z opisem zbioru danych:

```
Dataset { id: "space-weather", interval: 3 h, fetch: fn -> Future<Result<Bytes>>, parse: fn(&[u8]) -> Result<T> }
```

- Harmonogram jest czystą funkcją: `next_fetch(now, last_ok, failures, interval) -> Instant`. Ponawianie po błędzie: 5 min, 15 min, 30 min, 60 min, … nie dłużej niż `interval`.
- Jedna subskrypcja iced na zbiór (`Subscription::run_with`, jak radio i cluster) z pętlą, która śpi do `next_fetch` (`tokio::time::sleep`), pobiera, parsuje, zapisuje kopię i przekazuje aplikacji nowe dane jako komunikat. Uśpiona pętla nie zużywa procesora. (Plan zakładał kanał wybudzeń; subskrypcja daje to samo, a jej usunięcie przy wyłączeniu pobierania kończy pętlę bez dodatkowego kodu.)
- Wyłączenie pobierania w Ustawieniach przerywa zadania; włączenie uruchamia je z harmonogramem liczonym od ostatniej kopii.
- Pobieranie i czas są wstrzykiwane, więc testy jednostkowe sprawdzają harmonogram, ponawianie i zachowanie kopii bez sieci.

### D4. Kopia lokalna: plik na zbiór w `cache`

`dirs::data_dir()/hlog/cache/<id>.json`: pobrane i już odczytane wartości oraz chwila pobrania. Zapis atomowy (plik tymczasowy, potem zmiana nazwy), więc przerwany zapis nie psuje kopii. Przy starcie program wczytuje kopię przed pierwszym pobraniem, więc okno Mapa od razu ma wartości. Kopia uszkodzona jest traktowana jak brak kopii.

### D5. Ustawienie i wyświetlanie

- `Settings.online_data: bool`, domyślnie `true` (brak pola w starym `settings.ron` daje `true`).
- Napis na mapie „K 3 · SFI 145” w prawym dolnym rogu, po przeciwnej stronie niż napis z azymutem, żeby się nie nakładały; bez czasu pomiaru (decyzja użytkownika 2026-12-18 po sprawdzeniu, wcześniej plan zakładał czas UTC w lewym rogu nad azymutem). Dopisek „nieaktualne” i stonowany kolor, gdy Kp jest starszy niż 12 h albo SFI starszy niż 48 h (SFI mierzy się raz dziennie i najnowszy pomiar ma zwykle 12–30 h; wspólny próg 12 h dawałby prawie zawsze „nieaktualne”, decyzja użytkownika 2026-12-18); bez danych napisu nie ma.
- Wartości są w stanie aplikacji, nie w oknie Mapa, więc dane pobrane przy zamkniętej Mapie są gotowe po jej otwarciu.

## Risks / Trade-offs

- [NOAA zmienia format plików JSON (zdarzało się)] → Parsery szukają kolumn po nazwach; nieznany format kończy się błędem pobierania i zachowaniem starej kopii, nie awarią. Pliki wzorcowe w testach pokazują, kiedy format się zmienił.
- [Nowa zależność z TLS zwiększa rozmiar programu] → Zmierzone 2026-12-18: binarka release z 17,6 MB do 22,6 MB (+5 MB, głównie `aws-lc-rs` w `rustls` reqwest 0.13; plan zakładał 1–2 MB). Akceptowalne; ta sama zależność obsłuży kolejne zbiory danych. Mniejszy dostawca kryptografii (`ring`) do rozważenia w add-platforms.
- [Pierwsze połączenie wychodzące może wywołać pytanie zapory (Windows, Little Snitch)] → Ustawienie wyłączające pobieranie; opis w README.
- [Uśpione zadania tokio przy uśpieniu komputera: po wybudzeniu termin może już minąć] → Po wybudzeniu `sleep` kończy się od razu i pobranie następuje natychmiast; to pożądane.

## Open Questions

Brak.
