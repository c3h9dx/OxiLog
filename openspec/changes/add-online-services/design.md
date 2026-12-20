# Design

## Context

Motywacja jest w proposal.md (sekcja Why). Stan obecny, który kształtuje rozwiązanie:

- `crates/app/src/online.rs` pobiera zbiory danych w tle według stałej listy `Dataset`. Ma czyste funkcje harmonogramu (`next_fetch`, `attempt`, `backoff`), które dają się testować bez sieci. Włączenie zależy od `Settings::online_data` (`app.rs`, lista subskrypcji).
- `crates/app/src/store.rs` zapisuje `Settings` jako RON (`<katalog danych>/oxilog/settings.ron`), atomowo, z `#[serde(default)]`.
- `reqwest` jest już zależnością `oxilog-app`.
- Tabela `qso` ma potwierdzenia otrzymane (`lotw_qsl_rcvd`, `eqsl_qsl_rcvd`, `qsl_rcvd` z datami) i kolumnę `adif_extra` na pola ADIF bez kolumny. Pola `*_SENT` z importowanych plików trafiają dziś do `adif_extra`. Migracje są w `crates/core/migrations/sqlite/` (ostatnia: `0008_adif_extra.sql`, która odtwarza widok `qso_effective`).
- Przed wersją 1.0.0 program nie zapewnia zgodności wstecz, ani bazy, ani pliku ustawień.

## Goals / Non-Goals

**Goals:**
- Wspólny szkielet działań serwisu (stan serwisu, obsługa błędów, wysyłka oczekujących QSO z raportem, pobieranie potwierdzeń, menu Log → Serwisy, wpisy w Dzienniku, jeden wspólny wyłącznik), na którym zmiany eQSL, Club Log, LoTW i callbooka dodają tylko własny protokół i sekcję Ustawień.
- Zaszyfrowane hasła i klucze w pliku ustawień.
- Stany wysłania w QSO z edycją i z poprawnym zapisem w ADIF.

**Non-Goals:**
- Żaden konkretny serwis i żadne połączenie sieciowe z serwisem w tej zmianie (polecenia w menu pojawią się, gdy kolejne zmiany dodadzą serwisy).
- Karta „Serwisy” w Ustawieniach. Doda ją pierwsza zmiana z serwisem: pusta karta nie ma sensu, a jej układ zależy od tego, czy dane logowania będą wspólne, czy osobne dla każdego znaku stacji (patrz Open Questions).
- Kolumna stanu wysłania w oknie Log i filtr „do wysłania”.
- Automatyczna wysyłka i automatyczne pobieranie potwierdzeń (decyzja: tylko ręcznie).
- Sejf systemowy (Keychain, Credential Manager, Secret Service).
- Nowa migracja schematu i przenoszenie pól `*_SENT` z `adif_extra` w istniejących bazach. Do wydania pierwszej wersji schemat zmienia się w miejscu, a migracje pojawią się dopiero po niej.

## Decisions

### D1. Szkielet serwisu w `crates/app/src/services.rs`

Nowy moduł z typami wspólnymi dla wszystkich serwisów:

- `ServiceId`: enum serwisów, na razie pusty albo z jednym wariantem testowym `#[cfg(test)]`. Kolejne zmiany dodają warianty.
- `ServiceState`: `Disabled | Ready | Busy | AuthRejected { at }`.
- `ServiceError`: `Offline` (wyłącznik), `Network`, `Timeout`, `Server(u16)`, `AuthRejected`, `Tls`, `Protocol(String)`.
- Czysta funkcja `on_result(state, result, now) -> (state, Vec<LogEntry>)`: przejścia stanu i wpisy w Dzienniku, testowana bez sieci, tak jak `online::attempt`.
- `guard(settings, service) -> Result<(), ServiceError>`: wspólne sprawdzenie przed każdym połączeniem (wyłącznik internetu, włączony serwis, stan `AuthRejected`, dostępne hasło).

Wszystkie działania serwisów wywołuje operator (wysyłka i pobieranie tylko ręcznie, callbook przy wyjściu z pola znaku), więc szkielet nie ma automatycznego ponawiania. `Busy` blokuje drugie działanie tego samego serwisu. `AuthRejected` jest stanem trwałym: czyści go tylko zmiana danych logowania albo przełącznika serwisu (handler `Message` ustawień). Dzięki temu konto nie zostanie zablokowane przez powtarzane złe hasło.

*Alternatywa:* rozszerzyć `online::Dataset` o wysyłkę. Odrzucona, bo `Dataset` to cykliczne pobieranie bez danych użytkownika, a serwisy mają działania wywoływane przez operatora, dane logowania i inną obsługę błędu 401/403.

### D2. Wspólny klient HTTP

Jedna funkcja `services::client()` buduje `reqwest::Client` z HTTPS-only (`https_only(true)`), domyślną weryfikacją certyfikatów, limitem czasu (30 s) i nagłówkiem `User-Agent: OxiLog/<wersja>`, bez danych użytkownika. Serwisy dostają klienta tylko przez nią, więc nie da się przypadkiem połączyć przez `http://` ani wyłączyć sprawdzania certyfikatu.

### D3. Sekrety: `Secret` i klucz kopii programu

- Nowy moduł `crates/app/src/secret.rs`. Typ `Secret` trzyma jawną wartość w pamięci i ma ręczne `Debug`, które wypisuje `Secret(***)`. Serializuje się do RON jako tekst `enc:v1:<base64(nonce ‖ szyfrogram)>`.
- Szyfrowanie: ChaCha20-Poly1305 (crate `chacha20poly1305`), losowy 12-bajtowy nonce przy każdym zapisie, losowość z `getrandom`. AEAD wykrywa zły klucz, więc „nie da się odszyfrować” jest jednoznaczne.
- Klucz: 32 losowe bajty w `<katalog danych>/oxilog/secret.key`, tworzony przy pierwszym zapisie niepustego sekretu, zapisywany atomowo. Na Unixie ma uprawnienia `0600`, ustawione przy tworzeniu (`OpenOptions::mode`). Na Windows plik leży w profilu użytkownika (`%APPDATA%`), który ma domyślnie ACL tylko dla właściciela, więc zmiana nie dodaje własnych ACL.
- Odczyt: brak klucza albo błąd AEAD daje `Secret::Unavailable { service }`. Wartość jest wtedy traktowana jak niewpisana, a program dodaje WARN. Przy ponownym zapisie ustawień zaszyfrowany tekst zostaje bez zmian (nie jest kasowany), dopóki użytkownik nie wpisze nowego hasła. Gdy klucz wróci, hasło znów działa.
- Serde: zapis i odczyt `Secret` potrzebuje klucza. Klucz trafia do kontekstu wątku (`thread_local`) w `store::load_from` i `store::save_to`, a nie do każdego pola. Dzięki temu `Settings` dalej używa zwykłego `derive`.

*Alternatywy:*
- Klucz wbudowany w program (wariant b1): odrzucony, bo każdy, kto ma OxiLog, odszyfruje plik.
- Base64 bez szyfrowania: to tylko zaciemnienie.
- Sejf systemowy: przyjęty, ale jako późniejsza zmiana.

Spec uczciwie opisuje zakres ochrony, a interfejs pokazuje go przy polu.

### D4. Wyłącznik „Łącz się z internetem”

`Settings::online_data` zmienia nazwę na `Settings::internet` (domyślnie `true`). Stare pole `online_data` w pliku jest ignorowane, bez przenoszenia wartości, bo przed 1.0.0 nie ma zgodności wstecz. `guard` z D1 i lista subskrypcji w `app.rs` czytają to samo pole. Wpisy INFO (start z wyłączonym, przełączenie) dodaje handler `Message::Internet` i start programu.

### D5. Stany wysłania w bazie

Bez nowej migracji: kolumny trafiają wprost do istniejącego schematu, czyli do definicji tabeli `qso` w `0001_init.sql` i do widoku `qso_effective` w `0008_adif_extra.sql`, gdzie widok jest dziś zdefiniowany. Wersja schematu zostaje 8. Do wydania pierwszej wersji programu schemat zmienia się w miejscu, a migracje pojawią się dopiero po wydaniu. Kolumny `lotw_qsl_sent`, `lotw_qslsdate`, `eqsl_qsl_sent`, `eqsl_qslsdate`, `clublog_qso_upload_status` i `clublog_qso_upload_date` są typu TEXT, NULL = brak pola. Przechowują surową literę ADIF: `Y/N/R/Q/I` dla LoTW i eQSL, `Y/N/M` dla Club Log. Daty mają format `YYYYMMDD`, tak jak `*_qslrdate`.

W modelu (`model.rs`) jest `UploadStatus { lotw: SentState, eqsl: SentState, clublog: SentState }`, a `SentState { code: Option<char>, date: Option<String> }`. Stan dla interfejsu („do wysłania”, „wysłane”, „nie wysyłać”, „zmienione po wysłaniu”) wylicza funkcja zgodnie z mapowaniem ze spec `adif-exchange`.

Przechowywanie surowej litery zamiast enumu pozwala zachować R, Q i N w eksporcie bez dodatkowej kolumny.

Edycja z interfejsu zapisuje literę kanoniczną:
- „wysłane” → Y,
- „nie wysyłać” → I (LoTW, eQSL) albo N (Club Log),
- „zmienione” → M,
- „do wysłania” → NULL.

Nieruszony stan zostaje bez zmian (edycja przekazuje `Option<SentState>`, gdzie `None` znaczy „bez zmian”).

### D6. Oznaczanie `M` w Club Log

`Logbook::edit_qso` porównuje pola łączności przed i po edycji (znak, czas, częstotliwość, pasmo, emisja, raporty, lokator, referencje, wymiana). Gdy coś się zmieniło, a `clublog_qso_upload_status = 'Y'`, w tym samym `UPDATE` ustawia `M` i zwraca znacznik, na którego podstawie aplikacja dodaje wpis INFO.

Pola stacji zmieniane edycją Profilu QSO nie ustawiają `M`. Zmiana profilu dotyczy wielu QSO naraz i nie wiadomo jeszcze, czy Club Log ma je dostać ponownie. Decyzję zostawiamy zmianie Club Log.

LoTW i eQSL nie przyjmują poprawek wysłanych QSO, więc ich stanów edycja nie zmienia.

### D7. ADIF

`adif/map.rs` przenosi sześć pól z „dodatkowych” do pól QSO. Wartość spoza enumu danego pola zostaje w `adif_extra`, a stan jest wtedy „do wysłania”, tak jak dziś przy niepoprawnych wartościach innych pól. Eksport pisze literę i datę z kolumn.

Kolejność pól w rekordzie: po polach potwierdzeń (`push_qsl`).

Gdy QSO ma w `adif_extra` niepoprawną wartość pola stanu (np. `LOTW_QSL_SENT` X), a użytkownik ustawi ten stan w Edycji QSO, zapis usuwa to jedno pole z `adif_extra`, żeby eksport nie zawierał go dwa razy. Pozostałe pola dodatkowe zostają bez zmian.

### D8. Wspólna wysyłka, raport i pobieranie potwierdzeń

Ustalenia z planowania: jedno konto na serwis, a wysyłka i pobieranie potwierdzeń tylko ręcznie. Zmiany serwisów (`add-eqsl-sync`, `add-clublog-upload`, `add-lotw-sync`) dostarczają tylko protokół, czyli implementację traitu `Uploader` (`upload(&[QsoForUpload]) -> UploadOutcome` z wynikiem dla każdego QSO: przyjęte, już obecne, odrzucone z przyczyną) i `ConfirmationSource` (`download(since) -> Vec<u8>` z ADIF). Resztę robi ta zmiana:
- **Wybór QSO:** zapytanie `Logbook::pending_uploads(service, station_call)` zwraca QSO „do wysłania” (dla Club Log także `M`) z efektywnym znakiem stacji równym znakowi konta (`UPPER`). Zwraca też liczbę pominiętych z innym znakiem.
- **Zapis wyniku:** `Logbook::mark_uploaded(service, ids, date)` w jednej transakcji.
- **Raport:** `UploadReport` pokazywany tak jak raport importu ADIF.
- **Pobieranie:** pobrany ADIF przechodzi przez istniejące `qsl::plan` i `set_confirmations`, więc dopasowanie i raport są te same co przy imporcie z pliku. Chwila ostatniego pobrania jest w nowej tabeli `service_sync (service TEXT PRIMARY KEY, last_download TEXT)` w `0001_init.sql`, bez migracji. Jest w logu, a nie w ustawieniach, bo opisuje stan danych logu: dwie kopie programu na jednym logu widzą tę samą chwilę. Zapis następuje dopiero po udanym zastosowaniu potwierdzeń, w tej samej transakcji.
- **Menu:** podmenu Log → Serwisy, budowane z listy włączonych serwisów (`menubar.rs` i `menu_macos.rs`).

## Risks / Trade-offs

- [Zaszyfrowane hasło da się odczytać, mając plik ustawień i `secret.key`, na przykład z kopii zapasowej całego katalogu danych] → spec i interfejs mówią to wprost. Docelowo hasła przejmie sejf systemowy.
- [Utrata `secret.key` przy przenoszeniu ustawień na nowy komputer] → hasło jest wtedy „niewpisane” z wyraźnym WARN i podpowiedzią w Ustawieniach. Program nie wysyła pustego hasła i nie kasuje zaszyfrowanej wartości.
- [`thread_local` z kluczem w serde jest mniej oczywisty niż jawny parametr] → ograniczony do `store.rs`, z testami zapisu i odczytu bez klucza i z kluczem.
- [Szkielet bez żadnego serwisu może nie pasować do pierwszego prawdziwego protokołu] → `ServiceId` i `on_result` są małe. Zmiana eQSL je zweryfikuje i może poprawić bez zmian w spec.
- [Zmiana nazwy pola wyłącznika resetuje wyłączony wyłącznik u osób, które go wyłączyły] → akceptowane przed 1.0.0. Wpis INFO przy starcie pokazuje stan.

## Migration Plan

Nie dotyczy: przed wydaniem pierwszej wersji nie ma zgodności wstecz ani migracji. Istniejące logi deweloperskie w wersji 8 nie dostaną nowych kolumn i trzeba je utworzyć od nowa, na przykład przez nowy log i ponowny import pliku ADIF.

