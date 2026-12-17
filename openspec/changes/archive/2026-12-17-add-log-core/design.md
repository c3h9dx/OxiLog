# Design: rdzeń logu

## Context

Projekt startuje od zera: nie ma jeszcze kodu. Motywacja i zakres są w `proposal.md`, a wymagania w `specs/`.

Ograniczenia, które kształtują to rozwiązanie:

- Desktop na Windows, macOS i Linux, wielookienkowy (w stylu RUMloga), z szybkim, klawiaturowym wprowadzaniem danych (w stylu N1MM).
- Język i stos: Rust + egui/eframe (D1), wybrane po spike'ach porównawczych.
- Dokowanie paneli w obrębie głównego okna jest wymagane. Pływające okna systemowe są dodatkową możliwością.
- Brak serwera pośredniczącego. Kolejne zmiany dodadzą backend PostgreSQL, z którym aplikacja łączy się bezpośrednio. Z tej samej bazy będą korzystać przyszła aplikacja mobilna i osobny projekt WWW. **Schemat bazy jest więc publicznym kontraktem** i musi dać się odwzorować w SQLite i PostgreSQL bez zmiany struktury logicznej.

## Goals / Non-Goals

**Goals:**

- Wybrać stos technologiczny dla całego projektu, nie tylko dla tej zmiany.
- Rozdzielić rdzeń (logika domeny i dostęp do danych) od UI, tak żeby rdzeń dało się testować bez interfejsu i użyć ponownie (np. w aplikacji mobilnej).
- Zaprojektować schemat i konwencje typów zgodne z SQLite i PostgreSQL, z wersjonowaniem od pierwszego dnia.
- Odwzorować model dziedziczenia danych z Profilu QSO i dwie ścieżki usuwania profilu.

**Non-Goals:**

- Backend PostgreSQL, synchronizacja, bufor offline i role. Schemat jest jednak projektowany tak, żeby ich nie blokować.
- Okna w stylu N1MM, Profile (ustawienia programu) i układy okien. W tej zmianie wystarczy minimalne UI pozwalające realizować wymagania.
- Integracje: hamlib, WSJT-X, DX Cluster, ADIF.

## Decisions

### D1. Stos technologiczny: Rust + egui + eframe

| Obszar | Wybór |
|---|---|
| Język, budowanie | Rust (edycja 2024), cargo |
| UI | `eframe` (backend wgpu), `egui` |
| Dokowanie paneli | `egui_dock` |
| Tabele | `egui_extras` (`TableBuilder` z wirtualizacją wierszy) |
| Natywny pasek menu macOS | `muda` |
| Baza danych | `sqlx` (SQLite teraz, PostgreSQL w kolejnej zmianie), środowisko `tokio` |
| Identyfikatory | `uuid` (v7) |
| Serializacja ustawień | `serde` |

Wersje egui, eframe i egui_dock są przypięte i aktualizowane świadomie, razem, bo `egui_dock` musi pasować do wersji egui.

**Dlaczego.** Jeden język i jedno narzędzie budowania. Sterownik PostgreSQL w czystym Ruście, więc nie trzeba dołączać `libpq`. Dostęp do bazy asynchroniczny od początku. Licencje MIT/Apache. Pełna kontrola nad klawiaturą w immediate mode, potrzebna do wpisu w stylu N1MM (spacja, skróty, fokus).

**Dowody ze spike'ów** (prototypy egui i Qt; kod spike'ów usunięto po podjęciu decyzji, wyniki zachowano poniżej):

- Wydajność danych i UI z dużym zapasem: klatka UI z tabelą 100 000 QSO to 0,22 ms CPU, sortowanie 100 000 QSO 1–16 ms, sprawdzenie duplikatu 0,45 ms.
- Bezczynna aplikacja nie rysuje nic (~0% CPU). Przy interakcji egui przerysowuje całe okno: ruch myszy 60/s to ~9% rdzenia (Qt Widgets ~5%), aktualizacja częstotliwości 20/s to ~5,4% (Qt ~4,4%).
- Dokowanie przez `egui_dock` działa. Natywny pasek menu macOS przez `muda` działa, łącznie ze skrótem Cmd+O i systemowym menu okien.
- AccessKit udostępnia czytnikom ekranu zakładki, tabelę i okno operatora.

**Co trzeba napisać samemu** (ustalone w spike'u):

- **Wyciąganie panelu do osobnego okna systemowego.** `egui_dock` wyciąga panele tylko do pływających okien wewnątrz głównego okna. Wyciąganie do okna systemowego (viewport egui) i wkładanie z powrotem to własny kod, wywoływany z menu. Nie da się utworzyć okna systemowego przeciągnięciem zakładki poza główne okno.
- **Modalność obejmująca kilka okien.** `egui::Modal` blokuje jedno okno systemowe. Blokadę pozostałych trzeba zrobić samemu (D6).
- **Natywne menu macOS** przez `muda`. Zdarzenia menu przychodzą spoza pętli egui, więc są przekazywane kanałem z wybudzeniem UI (D2).

**Odrzucone alternatywy:**

- **C++20 + Qt 6 Widgets.** Porównane w spike'u. Lepsze w kilku miejscach: przy ruchu myszy zużywa około 40% mniej CPU (przerysowuje tylko zmienione obszary), doki wyciąga się przeciągnięciem do okien systemowych bez własnego kodu, natywne menu macOS i zapis układu okien są wbudowane. Ma za to `libpq` do dołączenia przy PostgreSQL, synchroniczny QtSql (dostęp do bazy trzeba przenosić do wątku roboczego), licencję LGPL i budowanie przez CMake z wdrażaniem bibliotek Qt na trzech systemach. Jest też wolniejsze przy przetwarzaniu danych (1,5–4 razy w spike'u), choć to bez praktycznego znaczenia.
- **Rust + cxx-qt + QML**: dwa języki, dwa systemy budowania, a QML słabiej pasuje do gęstych interfejsów desktopowych.
- **Hybryda: Qt Widgets (C++) + rdzeń w Ruście**: najwyższa złożoność budowania i most między językami przy każdej zmianie API rdzenia.
- **Tauri 2, .NET + Avalonia, Compose Multiplatform**: w grę wchodziły tylko C++ i Rust.
- **Flutter**: słaba obsługa wielu okien na desktopie.

Na Linuksie z Waylandem żadna aplikacja nie może sama ustawiać pozycji okien, więc odtwarzanie układu pływających okien będzie tam ograniczone. Dokowanie w głównym oknie działa wszędzie i dlatego jest wymagane.

### D2. Podział na rdzeń i aplikację

```
  Cargo workspace
  crates/core/   rdzeń: domena, repozytoria, migracje, reguły; sqlx + tokio; bez egui
  crates/app/    aplikacja: eframe/egui, okna, dok, dialogi, skróty, menu; zależy od core
```

Wszystkie reguły ze specyfikacji, czyli dziedziczenie, propagacja, blokada, usuwanie i zasady wyboru operatora, są realizowane i testowane w `core`. UI tylko je wywołuje. Dzięki temu przyszły klient mobilny może użyć tego samego rdzenia, niezależnie od wybranego tam UI.

API `core` jest asynchroniczne. Aplikacja uruchamia środowisko tokio w osobnym wątku i komunikuje się z rdzeniem przez kanały: UI wysyła polecenia, a wyniki wracają razem z wybudzeniem UI (`request_repaint`). Ten sam wzorzec obsługuje zdarzenia natywnego menu i w przyszłości dane na żywo (CAT, cluster). Kod rysujący nigdy nie czeka na bazę.

### D3. Dostęp do danych: sqlx i ręczny SQL, bez ORM

SQL jest pisany ręcznie w warstwie repozytoriów. Skoro schemat jest kontraktem z innymi projektami, chcemy mieć pełną kontrolę nad zapytaniami i strukturą.

Repozytorium to cecha (trait) z implementacją dla SQLite w tej zmianie i dla PostgreSQL w kolejnej. Zapytania są sprawdzane w czasie działania (`sqlx::query`, `query_as`), a nie w czasie kompilacji (makra `query!`). Przy dwóch dialektach kompilacja wymagałaby dwóch baz albo dwóch zestawów metadanych offline. Poprawność zapytań zapewniają testy repozytoriów na każdym dialekcie.

Używamy przenośnego podzbioru SQL. Miejsca, w których dialekty się różnią, są zamknięte w implementacjach repozytoriów albo w osobnych plikach migracji dla każdego dialektu.

Alternatywy:

- `rusqlite`: tylko SQLite i tylko synchronicznie, więc dla PostgreSQL potrzebna byłaby druga biblioteka z innym API.
- Diesel, SeaORM: ORM ukrywa schemat, który i tak musimy znać i wersjonować.
- Sterownik `Any` w sqlx (backend wybierany w czasie działania): ograniczony zestaw typów, a i tak różnice dialektów wymagają osobnego kodu.

### D4. Konwencje typów zgodne z SQLite i PostgreSQL

| Dane | SQLite | PostgreSQL | Uwagi |
|------|--------|------------|-------|
| Identyfikator | `TEXT` (UUID) | `uuid` | UUID v7, generowany przez aplikację (porządek czasowy sprzyja indeksom) |
| Czas | `TEXT` ISO 8601 UTC (`YYYY-MM-DDTHH:MM:SSZ`) | `timestamptz` | zawsze UTC |
| Częstotliwość | `INTEGER` (Hz) | `bigint` (Hz) | bez liczb zmiennoprzecinkowych |
| Wartość logiczna | `INTEGER` 0/1 | `boolean` | |
| Tekst (znaki, lokator, referencje) | `TEXT` | `text` | znaki i lokatory zapisywane wielkimi literami |

Identyfikatory są generowane po stronie aplikacji, a nie przez bazę. To spełnia wymaganie globalnej unikalności i jest warunkiem przyszłej pracy offline oraz przenoszenia QSO między logami.

### D5. Model dziedziczenia: pole puste oznacza „dziedzicz”

```
  qso_profile                         qso
  +------------------+               +---------------------------+
  | id (uuid)        |<--------------| profile_id (uuid, NULL)   |
  | name             |   ON DELETE   | operator       (NULL ok)  |
  | locked           |   RESTRICT    | call, qso_time, freq_hz,  |
  | -- pola stacji --|               | band, mode, rst_sent,     |
  | station_call     |               | rst_rcvd ...              |
  | my_grid          |               | -- pola stacji --         |
  | my_city          |               | te same kolumny co w      |
  | my_dxcc          |               | profilu, kazda NULL =     |
  | my_cq_zone       |               | "dziedzicz z profilu"     |
  | my_itu_zone      |               +---------------------------+
  | my_state         |
  | my_cnty          |
  | my_lat, my_lon   |
  | my_altitude      |
  | my_sota_ref      |
  | my_pota_ref      |
  | my_wwff_ref      |
  | my_iota          |
  | my_sig           |
  | my_sig_info      |
  | my_rig           |
  | my_antenna       |
  | tx_pwr           |
  +------------------+

  wartość efektywna = COALESCE(qso.x, qso_profile.x)   -> widok qso_effective
```

Nazwy kolumn pól stacji odpowiadają polom ADIF (`MY_GRIDSQUARE` → `my_grid` itd.), co upraszcza przyszły eksport. Jedna lista pól stacji, zdefiniowana w `core`, steruje schematem, widokiem `qso_effective`, propagacją i obiema ścieżkami usuwania, żeby dodanie pola w przyszłości wymagało zmiany w jednym miejscu (i migracji).

- **Edycja profilu** nie dotyka tabeli `qso`. Zmiana działa przez złączenie. Liczba QSO do ostrzeżenia to liczba QSO profilu z `x IS NULL`.
- **Przywracanie danych z profilu**: `UPDATE qso SET <pola stacji> = NULL WHERE profile_id = ?`.
- **Usuwanie z QSO** (ścieżka a): w jednej transakcji usuwamy QSO profilu, a potem profil.
- **Usuwanie z zachowaniem QSO** (ścieżka b): w jednej transakcji ustawiamy `x = COALESCE(x, profil.x)` dla każdego pola stacji, `profile_id = NULL`, a potem usuwamy profil.
- Klucz obcy `ON DELETE RESTRICT` wymusza wybór jednej z dwóch ścieżek, więc profilu nie da się usunąć „przypadkiem”.
- **Blokada** to kolumna `locked`, sprawdzana w `core`. W zmianie z PostgreSQL warto ją dodatkowo wymusić triggerem, żeby obowiązywała także projekt WWW.
- Widok `qso_effective` jest częścią kontraktu. Inne projekty powinny czytać QSO przez niego, a nie odtwarzać `COALESCE` samodzielnie.

Alternatywy:

- Osobna tabela nadpisań (QSO, pole, wartość): elastyczna, ale komplikuje zapytania i kontrakt.
- Kopiowanie wartości do QSO z flagą „dziedziczone” dla każdego pola: propagacja wymagałaby masowych `UPDATE`, a przy przyszłej synchronizacji wartości dziedziczone byłyby zapisane w QSO jak nadpisania.

### D6. Operator

Operator jest zapisywany w kolumnie `qso.operator` jako znak. Kolumna dopuszcza NULL (QSO bez operatora), co jest zgodne z ADIF: brak `OPERATOR` oznacza, że operatorem jest stacja `STATION_CALLSIGN`. Tabela `operator` przechowuje listę znanych operatorów logu i jest uzupełniana przy wpisaniu nowego znaku. Bieżący operator sesji to stan w pamięci aplikacji, a nie rekord w bazie.

Okno zmiany operatora to `egui::Modal`, w którym ignorujemy żądanie zamknięcia (Esc, kliknięcie obok). Nie ma przycisku anulowania. Zamyka je tylko jawny wybór. Pozycja „brak operatora” jest dodawana do listy tylko przy wyłączonej opcji multi-op.

Modal egui blokuje tylko jedno okno systemowe. Dopóki okno operatora jest otwarte, panele w pozostałych oknach systemowych są wyłączone i pokazują komunikat, a skrót Ctrl/Cmd+O naciśnięty w dowolnym oknie przenosi fokus do głównego. Na macOS polecenie „Zmień operatora…” z Cmd+O jest w natywnym menu, więc działa niezależnie od aktywnego okna.

Opcja multi-op to ustawienie lokalne tej kopii programu, przechowywane w lokalnym magazynie ustawień aplikacji (eframe), a nie w pliku logu. Dzięki temu każde stanowisko pracujące na wspólnym logu ustawia ją niezależnie.

### D7. Plik logu i ustawienia SQLite

Jeden log to jeden plik SQLite. Przy otwieraniu połączenia, przez opcje połączenia sqlx, ustawiamy `PRAGMA foreign_keys = ON`, bo SQLite domyślnie nie sprawdza kluczy obcych, oraz `PRAGMA journal_mode = WAL`. Backend logu jest zapisany w metadanych logu (tabela `log_meta`) i jest tylko do odczytu.

### D8. Wersjonowanie schematu i migracje

Tabela `schema_meta` przechowuje numer wersji schematu i jest częścią kontraktu z innymi projektami. Migracje to ponumerowane pliki SQL osadzone w programie, w osobnych katalogach dla każdego dialektu (`migrations/sqlite`, `migrations/postgres`) z jedną, wspólną numeracją logiczną. Obsługuje je mały, własny mechanizm w `core`. Przy otwarciu logu program:

- stosuje brakujące migracje w transakcji, jeśli wersja jest starsza,
- **odmawia pracy** z czytelnym komunikatem, jeśli wersja jest nowsza od znanej.

W tej zmianie powstaje wersja 1 schematu.

Alternatywa: wbudowane migracje sqlx. Odrzucone, bo prowadzą własną tabelę `_sqlx_migrations`, która nie powinna być częścią kontraktu z projektem WWW.

### D9. Testy i pakowanie

- Testy `core` przez `cargo test` na bazie SQLite w pamięci, po jednym zestawie testów na wymaganie ze specyfikacji.
- CI w macierzy Windows, macOS i Linux. Na Linuksie potrzebne są biblioteki systemowe winit i wgpu (xkbcommon, Wayland, X11).
- Pakowanie jako `.app` (macOS), `.msi` (Windows) i AppImage (Linux), na przykład przez `cargo-packager`. Na macOS paczka `.app` jest potrzebna także po to, żeby menu aplikacji miało nazwę programu, a nie tytuł okna.

## Risks / Trade-offs

- **[Niesprawdzone Windows, Linux X11 i Wayland]** Spike sprawdzono tylko na macOS. → Decyzja: najpierw powstaje wersja na macOS, a Windows i Linux sprawdzamy później w zmianie `add-platforms` (dawna grupa 11 tego planu), według kryteriów z zadania 9.8. Kod UI może do tego czasu zawierać założenia działające tylko na macOS, więc sprawdzanie w `add-platforms` może wymagać poprawek w UI.
- **[Pola tekstowe bez nazwy dla czytnika ekranu]** Sprawdzone na macOS (zadanie 1.2). Pola są w drzewie dostępności, a wcześniejszy brak wynikał z otwartego okna modalnego, które słusznie zasłania tło. Problemem jest co innego: egui nie wiąże pola tekstowego z etykietą obok, więc czytnik słyszy tylko „pole tekstowe”. → Obejście sprawdzone: `ui.add(TextEdit…).labelled_by(etykieta.id)`; po nim system odczytuje nazwy pól („Znak”, „RST nadany” itd.). W aplikacji każde pole MUSI mieć `labelled_by`; pilnuje tego zadanie 9.7. Nie blokuje wyboru stosu. NVDA na Windows (inny interfejs) sprawdzamy w zmianie `add-platforms`. Zadanie 9.7 ujawniło drugi problem: egui oznacza panele rolą `Pane`, którą AccessKit na macOS wystawia jako `AXUnknown`, więc VoiceOver czytał każdy panel jako „unknown”. → Każdy panel dostaje rolę grupy i nazwę (`views::name_panel`), a przyciski powtarzające się w liście (wybór aktywnego profilu) mają nazwę wskazującą element, np. „Aktywny Profil QSO: Domyślny”. Na Windows i Linuksie sprawdzić, czy ta sama poprawka wystarcza (`add-platforms`).
- **[Zmiany API egui przed wersją 1.0]** W samej wersji 0.38 zmieniono główną metodę aplikacji, panele i identyfikatory. → Wersje przypięte, aktualizacje planowane jako osobna praca. Kod UI odizolowany od rdzenia (D2).
- **[Wyciąganie do okna systemowego tylko z menu, własna modalność obejmująca wiele okien]** → Akceptujemy. Własny kod jest mały (około 60 linii w spike'u). Przeciąganie zakładki poza główne okno może dodać przyszła wersja `egui_dock`.
- **[Wyższe zużycie CPU przy interakcji niż w Qt]** Ma znaczenie przy pracy z baterii w terenie (SOTA, POTA). → Rysowanie tylko na zdarzenia, bez ciągłych animacji. Unikanie podwójnych klatek przy aktualizacjach z zewnątrz. Przy danych na żywo przerysowanie tylko okna, w którym zmieniła się wartość (viewporty „deferred”).
- **[Zapytania SQL sprawdzane dopiero w czasie działania]** → Testy repozytoriów na każdym dialekcie.
- **[NULL oznacza „dziedzicz”, więc nie da się nadpisać pola pustą wartością]** → Przyjmujemy, że nadpisanie zawsze ma wartość niepustą. Gdyby okazało się potrzebne jawne „brak wartości w tym QSO”, dodamy flagę dla danego pola.
- **[Rozjazd dialektów SQLite i PostgreSQL]** → Konwencje typów z D4, przenośny podzbiór SQL i testy repozytoriów, uruchamiane w kolejnej zmianie także na PostgreSQL.
- **[Schemat jako kontrakt z innymi projektami]** → Wersjonowanie od wersji 1, widok `qso_effective` jako zalecany sposób odczytu i dokumentacja schematu prowadzona razem z migracjami.

## Migration Plan

Nie dotyczy: to pierwsza wersja programu i schematu. Migracja nr 1 tworzy schemat od zera.

## Open Questions

- Licencja programu (open source czy zamknięta). Nie zmienia architektury. Licencja LGPL dotyczy już tylko hamliba, a znika, jeśli w przyszłości podłączymy go przez `rigctld` po TCP.
