# Design

## Context

- Ta zmiana opiera się na `add-online-services`, z którego wykorzystuje:
  - `services.rs`: `ServiceId`, `ServiceState`, `guard`, `on_result`, `client()`,
  - `secret.rs`: typ `Secret`,
  - pole sekretu w `ui.rs`,
  - wyłącznik `Settings::internet`.
- New QSO (układ Standard) jest w `ui.rs`. Pole znaku ma dziś obsługę Tab i Enter (`qso-entry`).
- `NAME` i `QTH` z importu trafiają dziś do `adif_extra`. Zgodnie z kontekstem projektu obsługiwane pola dostają kolumny.
- Przed pierwszym wydaniem schemat zmienia się w miejscu, bez migracji.

## Goals / Non-Goals

**Goals:**
- Dane z callbooka pojawiają się w polach, zanim operator dojdzie Tabem do imienia.
- Jeden wspólny interfejs callbooka, a pod nim dwóch dostawców.

**Non-Goals:**
- Trwała pamięć podręczna między sesjami (dane w callbookach się zmieniają, a ich regulaminy ograniczają przechowywanie).
- Sprawdzanie znaku w Edycji QSO, w Band Map i dla spotów DX Clustera.

## Decisions

### D1. Kolumny `name` i `qth`

Kolumny `name` i `qth` (TEXT, NULL = brak) trafiają do tabeli `qso` w `0001_init.sql` i do widoku `qso_effective` w `0008_adif_extra.sql`, bez nowej migracji. `adif/map.rs` przenosi `NAME` i `QTH` z pól dodatkowych do pól QSO. Istniejący scenariusz „Import i eksport” (`NAME` Hans) w `adif-exchange` dalej przechodzi, bo eksport pisze pola z kolumn.

### D2. Interfejs callbooka

W `crates/app/src/callbook.rs` jest trait `Provider` z metodami `login(&Credentials) -> Session` i `lookup(&Session, call) -> Result<Option<CallbookData>, ServiceError>`. `CallbookData` to `{ name, qth, grid }`.

Dostawcy:
- **QRZ.com XML** (sprawdzone w specyfikacji 1.34, 2026-12-20):
  - `https://xmldata.qrz.com/xml/current/` z parametrami `username`, `password`, `agent=OxiLog-<wersja>` (GET albo POST; separator `&` albo `;`), a potem `s=<klucz>` i `callsign=`,
  - korzeń `<QRZDatabase version="1.34" xmlns=…>`; dane w `<Callsign>`, stan w `<Session>` (`Key`, `Count`, `SubExp`, `GMTime`, `Message`, `Error`); program ignoruje nieznane węzły i nie zakłada kolejności,
  - imię z `nickname` (imię używane na pasmach, od 1.34), a gdy brak, z `fname`; pole `name` to **nazwisko** i nie jest używane. QTH z `addr2` (miejscowość), lokator z `grid`,
  - sesja: odpowiedź bez `<Key>` oznacza brak ważnej sesji (np. „Session Timeout”) i wymaga ponownego logowania; program rozpoznaje to po braku klucza, nie po treści błędu,
  - `<Error>` „Not found: <znak>” z kluczem oznacza `Ok(None)`,
  - `<Error>` przy logowaniu, bez klucza (np. „password incorrect”, „Connection refused”), oznacza `AuthRejected`; „Connection refused” blokuje logowanie na co najmniej 24 godziny,
  - konto bez subskrypcji: `SubExp` = „non-subscriber” i `Message` „A subscription is required to obtain the complete data”; mniej pól w `<Callsign>`. Treść `Message` po zalogowaniu trafia do Dziennika jako WARN (specyfikacja zaleca pokazać ją użytkownikowi).
- **HamQTH XML**:
  - `https://www.hamqth.com/xml.php?u=&p=`, a potem `?id=<session_id>&callsign=&prg=OxiLog`,
  - imię z `nick`, QTH z `qth`, lokator z `grid`,
  - „Session does not exist or expired” oznacza wygasłą sesję,
  - „Callsign not found” oznacza `Ok(None)`.
  - Sprawdzone w dokumentacji 2026-12-20 (interfejs XML w wersji 2.8, obok nowszego API v2 w JSON, którego nie używamy):
    - korzeń `<HamQTH version="2.8" xmlns="https://www.hamqth.com">`, sesja w `<session><session_id>`, błędy w `<session><error>`,
    - złe dane logowania to „Wrong user name or password” (`AuthRejected`),
    - sesja jest ważna godzinę,
    - wynik w `<search>`; lokator przychodzi małymi literami (`jo70gg`), więc program zamienia go na wielkie przed sprawdzeniem.

Parser XML to `quick-xml` z deserializacją `serde`. Odpowiedzi testowe trzymamy jako pliki w `crates/app/tests/data/callbook/`.

*Alternatywa:* parsowanie wyrażeniami regularnymi. Odrzucona, bo XML z encjami i CDATA da się tak przeczytać tylko częściowo.

### D3. Kolejka zapytań i nieaktualne wyniki

Sprawdzenie zaczyna się w handlerze utraty fokusu pola znaku (`Message::CallBlur`), tylko w układzie Standard. iced 0.14 nie zgłasza utraty fokusu pola tekstowego, więc `CallBlur` wysyła obsługa Tab i Shift+Tab, gdy fokus był w polu znaku (`operation::is_focused` przed przejściem), a po opuszczeniu pola myszą sprawdzenie zaczyna pierwszy wpis w innym polu New QSO. Znak danej generacji jest sprawdzany najwyżej raz (`Entry::looked_up`). Zapytanie to `Task` iced z tokenem `(znak, generacja formularza)`. Generacja rośnie przy zapisie, wyczyszczeniu (Esc) i każdej zmianie znaku. Wynik z innym tokenem jest pomijany (spec „Wynik dla nieaktualnego znaku”).

Uzupełnianie działa na formularzu, nie na QSO. Pole jest „puste”, gdy jego tekst po obcięciu spacji jest pusty.

### D4. Kolejność dostawców i pamięć podręczna

Funkcja `resolve(call, providers)` przechodzi po dostawcach w kolejności QRZ.com, HamQTH. Pomija dostawcę wyłączonego, z niespełnionym `guard` albo z błędem i przechodzi do następnego. Kończy na pierwszym `Some`.

Pamięć podręczna to `HashMap<String, Option<CallbookData>>` (znak wielkimi literami) w stanie aplikacji. Jest czyszczona przy zmianie ustawień dowolnego callbooka. Błędy nie trafiają do pamięci, więc następne wyjście z pola spróbuje ponownie. To nie jest automatyczne ponawianie: zapytanie wyzwala znowu operator.

Sesja (klucz QRZ.com, `session_id` HamQTH) jest trzymana w pamięci jako `Secret`, więc nie wypisze się w `Debug`.

### D5. Karta „Serwisy”

Nowa karta w `ui.rs` z sekcjami w kolejności QRZ.com, HamQTH, a potem kolejne serwisy z następnych zmian. Sekcja ma przełącznik, login (jawny) i hasło (pole sekretu z `add-online-services`). Ustawienia dostają `services: ServicesSettings { qrz: Account, hamqth: Account, … }`, gdzie `Account { enabled, login, password: Secret }`. Ten sam typ wykorzystają kolejne serwisy. W kodzie nazywa się `settings::ServiceLogin`, bo nazwa `services::Account` oznacza już konto z protokołami ze szkieletu `add-online-services`.

## Risks / Trade-offs

- [QRZ.com bez subskrypcji XML zwraca tylko część pól (często bez `grid` i `addr2`)] → Sekcja w Ustawieniach to mówi. Program uzupełnia tyle, ile dostanie, i nie przechodzi wtedy do HamQTH, bo znak został znaleziony.
- [Opóźnienie callbooka (1–2 s) zdarza się po przejściu operatora do kolejnych pól] → Uzupełniane są tylko pola puste, więc wpis operatora wygrywa nawet wtedy, gdy wynik przyjdzie później.
- [Format XML dostawcy może się zmienić] → Testy na zapisanych odpowiedziach. Błąd parsowania to `Protocol` z wpisem WARN, bez wpływu na wpisywanie QSO.
- [Istniejące logi deweloperskie nie mają kolumn `name` i `qth`] → Tworzy się je od nowa, zgodnie z zasadą projektu przed pierwszym wydaniem.

## Migration Plan

Nie dotyczy: przed pierwszym wydaniem schemat zmienia się w miejscu, bez migracji.
