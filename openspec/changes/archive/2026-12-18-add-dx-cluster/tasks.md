# Tasks

## 1. Referencje korespondenta (qso-logging, qso-entry)

- [x] 1.1 Migracja `0003_contacted_refs.sql` (`sota_ref`, `pota_ref`, `wwff_ref`, `iota`), pola w `NewQso`, `QsoEdit` i pełnym rekordzie QSO, sprawdzanie formatów i zamiana na wielkie litery (D4). Weryfikacja: testy rdzenia: zapis i odczyt referencji, „ok/kr-001” → OK/KR-001, odrzucenie „OKKR001” z nazwą pola, poprawne i błędne przykłady dla POTA (także lista po przecinku), WWFF i IOTA; test migracji starego logu (QSO bez referencji otwierają się bez zmian).
- [x] 1.2 Pola referencji w New QSO (układ Standard) i w Edycji QSO; czyszczenie po zapisie QSO; tłumaczenia pl i en. Weryfikacja: test stanu `Entry::clear_contact`; ręcznie scenariusze „Łączność z aktywatorem SOTA”, „Niepoprawna referencja”, „Dopisanie referencji SOTA”, „Referencja nie przechodzi na kolejne QSO”.

## 2. Spoty w rdzeniu (D2, D3)

- [x] 2.1 Parser linii `DX de` i linii `sh/dx` (DXSpider), zgłaszający bez przyrostków, czas z obsługą przejścia przez północ, rozpoznanie SOTA, klucz duplikatu. Weryfikacja: testy na liniach z DXSpider, AR-Cluster, CC Cluster i clustera SOTA (zapisanych w repozytorium jako przykłady), w tym scenariusze „Nowy spot” i „Spot aktywacji SOTA”; linie powitania i ogłoszeń nie są spotami.
- [x] 2.2 Emisja z komentarza i z uproszczonego planu pasm IARU Regionu 1. Weryfikacja: testy: „FT8 -12dB” → FT8, 14 205 kHz → SSB, 14 025 kHz → CW, 14 074 kHz bez słowa emisji → brak, „USB” → SSB.

## 3. Klient i okno Cluster (dx-cluster, workspace-windows)

- [x] 3.1 Klient telnet jako zadanie tokio: usuwanie IAC, logowanie po zachęcie albo po 3 s, ponowne łączenie (5–60 s) tylko po rozłączeniu nie z woli użytkownika, bufor konsoli 500 linii, polecenia z pola (D1). Weryfikacja: testy z udawanym serwerem TCP: logowanie po „login:”, logowanie po 3 s bez zachęty, spot trafia do listy, zamknięcie przez serwer → ponowne połączenie, rozłączenie przez użytkownika → brak ponownego łączenia, odmowa połączenia bez znaku.
- [x] 3.2 Karta Cluster w Ustawieniach (`Settings.cluster`): edytowalna lista serwerów ze stałym numerem (dodawanie, zmiana, usuwanie), „łącz przy starcie” dla każdego serwera; domyślna lista z serwerem SOTA i jednym ogólnym, z adresami sprawdzonymi połączeniem testowym (za zgodą użytkownika, bo wysyła znak logowania). Weryfikacja: test odczytu starego `settings.ron` bez pola `cluster`; test nadawania numerów serwerom; ręcznie scenariusze „Dodanie serwera”, „Zmiana serwera”, „Łączenie przy starcie”.
- [x] 3.3 Okno `WindowKind::Cluster` w menu Okno (także natywnym menu macOS): połączenia z kilkoma serwerami naraz, stan i połącz/rozłącz każdego serwera, tabela spotów od najnowszych z limitem 60 min i 1000 spotów, filtr pasm zapamiętany lokalnie, konsola z polem poleceń; tłumaczenia pl i en. Weryfikacja: test wygaszania i limitu listy; ręcznie scenariusze „Otwarcie okna Cluster”, „Dwa serwery naraz”, „Rozłączenie jednego serwera”, „Nowe okno robocze jako ramka” (oba tryby okien), „Tylko bieżące pasmo”, „Ostatnie spoty”.
- [x] 3.4 Spot do New QSO dwuklikiem albo Enterem, przestrojenie połączonego radia (D5). Weryfikacja: test stanu (pola po wybraniu spotu, polecenie `Tune` tylko przy połączonym radiu); ręcznie z `rigctld -m 1`: scenariusze „Dwuklik w spot SOTA” i „Dwuklik bez radia”.
- [x] 3.5 Sprawdzenie na paczce `HLog.app` z prawdziwym serwerem (za zgodą użytkownika): połączenie, logowanie, spoty przez 10 minut, scenariusz „Zerwane połączenie” (odłączenie sieci), bezczynność procesora bez nowych spotów. README: karta Cluster, znak logowania. Weryfikacja: wyniki w opisie przeglądu; `cargo test --workspace` i `cargo clippy --workspace --all-targets -- -D warnings` bez błędów.

## Workflow follow-up

- Oznaczanie nowych krajów i stref w spotach powstanie w `add-dxcc`.
- Band Map w `add-band-map` korzysta z tej samej listy spotów.
