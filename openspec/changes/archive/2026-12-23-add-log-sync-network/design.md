# Design

## Context

Motywacja: proposal.md, „Why”. Reguły uzgadniania i polecenia rdzenia (`SyncSnapshot`, `SyncImport`, `ReceiveProfiles`, `journal()`): zmiana `add-log-sync-import`.

- Połączenia programu (radio, cluster, WSJT-X) to subskrypcje iced na `tokio`: usunięcie subskrypcji zamyka gniazdo (`wsjtx::events`).
- Log obsługuje jeden wątek rdzenia. Program wysyła polecenia i odbiera wyniki przez `Service`.
- Kopie programu na jednym koncie mają wspólny `settings.ron`, więc identyfikator zapisany w ustawieniach byłby wspólny.
- Pasek menu na Windows i Linuksie nie ma podmenu; macOS ma menu natywne (`menu_macos.rs`).
- `reqwest` i `serde_json` już są w programie. `NSLocalNetworkUsageDescription` jest w paczce i mówi tylko o radiu.

## Goals / Non-Goals

**Goals:**

- Wykrywanie i przesył rozdzielone: transfer potrzebuje tylko adresu i portu, więc działa bez mDNS.
- Format niezależny od Rusta i schematu bazy, z którego później skorzysta aplikacja mobilna.

**Non-Goals:**

- Ochrona przed kimś w tej samej sieci (proposal.md, „Poza zakresem”).
- Wymiana stanu na bieżąco. Robi to `add-station-presence`, która korzysta z tego samego modułu mDNS.

## Decisions

### D1. mDNS do wykrywania

Usługa `_oxilog-sync._tcp.local.`, biblioteka `mdns-sd`. Moduł mDNS przyjmuje rodzaj usługi i pola TXT jako parametry, bo użyje go też `add-station-presence`. Rekord TXT: `station` (pełna nazwa stanowiska) i `log` (nazwa pliku logu). Ogłaszanie trwa razem z udostępnianiem, a szukanie razem z oknem „Logi w sieci”. Przed pokazaniem pozycji master pyta o `GET /v1/info`, a przy kilku adresach używa pierwszego, który odpowie. To usuwa nieaktualne wpisy z pamięci podręcznej mDNS. Pozycje na liście są sprawdzane ponownie co 10 s.

Rozważone: broadcast UDP. Prostszy i bez nowej zależności, ale na iPhonie wymaga zgody Apple, a kilka kopii na jednym komputerze wymaga puli portów.

Biblioteka musi współdzielić port 5353 z usługą systemową, dlatego pierwsze zadanie to próba na trzech systemach. Jeśli na którymś się nie powiedzie, praca się zatrzymuje i wracamy do wyboru wykrywania.

Wyniki próby (`spikes/mdns`, `mdns-sd` 0.23.1):

| Sprawdzenie | macOS | Windows | Linux |
|---|---|---|---|
| Kilka kopii na jednym komputerze | działa | działa | działa |
| Działanie obok usługi systemowej, w obie strony | działa (`dns-sd`) | wykrywanie działa, usługi systemowej nie sprawdzono osobno | działa (Avahi) |
| Zniknięcie po wyłączeniu | działa, ok. 1–2 s | działa, ok. 1 s, także na macOS | działa, ok. 1 s, także na macOS |
| Wykrycie między dwoma komputerami | działa (z Windows i Linuksem) | działa (z macOS) | działa (z macOS) |

- Kopia zabita bez pożegnania zostaje na liście mDNS co najmniej kilkanaście sekund, więc sprawdzanie przez `/v1/info` jest potrzebne.
- Adres 127.0.0.1 widać tylko między kopiami na tym samym komputerze; na drugi komputer nie trafia.
- Pierwsze zgłoszenie usługi może nie mieć jeszcze adresów, a następne je uzupełnia.
- Pierwsze połączenie TCP z macOS do Windows się nie udało, a późniejsze z drugą kopią tak. Prawdopodobna przyczyna: zapora Windows czekała na zgodę użytkownika. Usługi, która nie odpowiada, nie wolno skreślać na stałe: trzeba ją sprawdzać ponownie.

### D2. Identyfikator kopii

Nazwa instancji mDNS: `<nazwa stanowiska>-<8 znaków szesnastkowych>`, np. `RUN1-7f3a9c2e`. Losowa część (`getrandom`) powstaje przy starcie i jest tylko w pamięci. Nazwa instancji mieści najwyżej 63 bajty, więc nazwa stanowiska jest przycinana do 54 bajtów na granicy znaku; pełna jest w TXT i w `/v1/info`. Własny log master rozpoznaje po identyfikatorze.

Identyfikator logu nie służy do ukrywania pozycji: slave może pracować na kopii pliku mastera, a wtedy oba logi mają ten sam `log_id`, choć różne QSO.

### D3. REST opisany w OpenAPI 3.1

| Żądanie | Odpowiedź |
|---|---|
| `GET /v1/info` | identyfikator kopii, nazwa stanowiska, nazwa logu, `log_id`, wersja programu, liczba QSO |
| `GET /v1/snapshot` | wersja programu, profile i QSO |
| `POST /v1/profiles` | `200`: liczby utworzonych i obecnych; `409`: niezgodność albo potrzebna zgoda |

`POST` niesie profile i listę zatwierdzonych pytań; po zgodzie użytkownika master wysyła to samo żądanie z tą listą. Błędy mają format RFC 9457 (`application/problem+json`) z typem `urn:oxilog:problem:<nazwa>`: `profiles-differ`, `approval-required`, `invalid-data`, `log-closed`, a dla samego żądania `format-mismatch` (dane o innej budowie), `not-found`, `method-not-allowed`, `unsupported-media-type` i `internal-error`.

Pola QSO i profilu nazywają się jak kolumny bazy, a pola dodatkowe ADIF to lista `{name, value}`, a nie wewnętrzny zapis kolumny.

Rozważone: JSON-RPC (traci kody HTTP i proste sprawdzanie), JSON:API (większe dane, a zapis kilku profili naraz wymaga rozszerzenia), gRPC (generowanie kodu dla trzech operacji).

### D4. Ścisły format zamiast wersjonowania

Do wydania 1.0 obowiązuje ta sama zasada co dla schematu bazy: format zmienia się w miejscu, a `/v1` zostaje. Nie ma numeru wersji formatu do porównania, bo nikt by go nie podnosił. Zamiast tego odczyt jest ścisły: `deny_unknown_fields`, a każde pole jest wymagane, także puste (`null`). `serde` domyślnie traktuje brak pola `Option` jak `None`, więc pola opcjonalne potrzebują własnego odczytu, a test sprawdza to dla każdego pola.

Niezgodność struktury daje komunikat z wersjami obu programów. Bez tego QSO weszłoby niepełne, a kolejny import już by go nie poprawił.

### D5. Typy JSON w programie

Typy przesyłu są w `crates/app/src/sync_api.rs` z zamianą na `LogSnapshot` i z powrotem. Rdzeń nie dostaje `serde` w modelu domeny, a zmiana nazwy pola w Ruście nie zmienia formatu. Zamiana rozkłada struktury bez `..`, więc nowe pole QSO nie skompiluje się bez decyzji.

`docs/sync-api.json` to opis OpenAPI pisany ręcznie. JSON zamiast YAML, żeby test czytał go przez `serde_json`; test sprawdza odpowiedzi serwera ze schematami przez `jsonschema`.

### D6. Serwer jako subskrypcja

`axum` na `0.0.0.0` i wolnym porcie wybranym przez system, tylko IPv4. Subskrypcja istnieje, dopóki log jest udostępniony, a jej kluczem jest numer włączenia razem z `log_id`, nazwą logu i stanowiska z chwili włączenia. Program kończy udostępnianie po każdym otwarciu albo zamknięciu logu, więc zamyka to też serwer i ogłoszenie. Serwer nie ma dostępu do bazy: zamienia żądanie na zdarzenie z kanałem odpowiedzi, a `App` wysyła polecenie do rdzenia. Po `ReceiveProfiles` program odświeża listę profili jak po zwykłej zmianie.

`POST` wymaga `Content-Type: application/json`, a serwer nie wysyła nagłówków CORS, więc strona w przeglądarce nie odczyta logu ani nie wyśle profilu.

### D7. Klient i okna

Klient to osobny `reqwest::Client`: bez proxy i przekierowań, 3 s na połączenie i 30 s bez nowych danych. Nie zależy od opcji „Pobieraj dane z internetu”, bo nie łączy się z internetem. Polecenie importu niesie `log_id` z chwili wybrania „Pobierz log”, więc zmiana logu w trakcie daje `Error::LogChanged`.

Okna synchronizacji są oknami dialogowymi okna głównego (`workspace-windows`: „Okna dialogowe okna głównego na wierzchu”). Raport używa wspólnego okna raportu, jak import potwierdzeń; pozycje podwójnie zalogowanych i niezgodnych zachowują identyfikatory QSO dla przyszłego okna grupy QSO.

## Risks / Trade-offs

- [Każdy w sieci może pobrać udostępniony log] → Udostępnianie domyślnie wyłączone, ostrzeżenie w oknie, stan na pasku i adres pobierającego w Dzienniku. Zabezpieczenia w osobnej zmianie.
- [Sieć izoluje urządzenia albo zapora blokuje mDNS] → Adres ręczny, podpowiedź przy pustej liście, opis zapór w README.
- [macOS odmawia dostępu do sieci lokalnej bez błędu] → Podpowiedź przy pustej liście wspomina o zgodzie „Sieć lokalna”.
- [Duży log to duży JSON w pamięci obu programów] → Przyjęte: log terenowy ma zwykle od kilkudziesięciu do kilku tysięcy QSO.
- [Port zmienia się przy każdym udostępnieniu, więc zapamiętany adres może być nieaktualny] → Błąd połączenia prosi o sprawdzenie portu w oknie na slave.
