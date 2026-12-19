# Design

## Context

- Okno New QSO ma dziś jeden widok (`ui.rs`) nad stanem `state::Entry`; Enter zapisuje, Esc czyści, Tab przechodzi między polami (`qso-entry`).
- Klient `rigctld` (`add-rig-control`) ma kolejkę poleceń i stan połączenia; Hamlib udostępnia wysyłanie tekstu Morse'a (`b <tekst>`), przerwanie (`\stop_morse`) i szybkość klucza (`L KEYSPD <wpm>`), o ile radio i jego sterownik to obsługują.
- Grupy emisji (`mode_group`) są w rdzeniu od `add-dxcc`.
- Specyfikacje: `specs/qso-entry`, `specs/qso-logging`, `specs/rig-control`.

## Goals / Non-Goals

**Goals:**
- Logika ESM i makr jako czyste funkcje w rdzeniu, testowalne bez UI i radia.
- Jeden stan `Entry` dla obu układów, więc przełączenie niczego nie gubi.
- Sprawdzanie duplikatu przy każdym znaku wpisywanym w polu bez opóźnień przy logu 100 000 QSO.

**Non-Goals:**
- Numeracja, definicje zawodów, punktacja, mnożniki (zmiana „Zawody”).
- WinKeyer, kluczowanie przez port szeregowy, komunikaty głosowe i cyfrowe.
- Podpowiedzi znaków (Check/Partial, Super Check Partial).

## Decisions

### D1. Wspólny stan, dwa widoki

Po wdrożeniu `add-contests` ten przełącznik otwiera wybór zawodów. Układ i pola wymiany wynikają z aktywnego trybu pracy i definicji zawodów.

`Entry` dostaje pola `rcvd_exch`, a stan aplikacji `contest: ContestState { mode: Run|SnP, sent_exch, wpm }`. Widok Contest rysuje podzbiór pól plus wiersz z częstotliwością, pasmem, emisją, trybem i nadawaną wymianą. Pola wspólne (znak, RST, częstotliwość, pasmo, emisja) są te same w obu widokach; pola tylko w Standard (lokator, referencje, dane stacji) zostają w stanie i nie znikają po przełączeniu.

- Układ zapamiętany w `Settings.entry_layout` (lokalnie); skrót przełączania układu Ctrl+L (Cmd+L na macOS). Tryb Run/S&P przełącza Ctrl+R na wszystkich systemach: Alt odpada, bo na macOS daje znaki diakrytyczne (np. polskie litery), a Ctrl+R nie jest zajęty w polach tekstowych iced.

### D2. ESM jako automat w rdzeniu

`esm(mode, call_empty, exch_empty) -> EsmStep { send: Vec<FKey>, then: Focus|Log }` według tabeli z wymagania „Enter Sends Message”. Aplikacja wykonuje kroki: rozwija makra (`expand(template, ctx)`), wysyła, przenosi fokus albo zapisuje QSO (z tymi samymi regułami zapisu co w Standard). Komunikat i zapis są niezależne: brak radia nie blokuje zapisu.

### D3. Makra

Proste zastępowanie `{NAZWA}` (wielkie litery). `{MYCALL}` ze znaku stacji aktywnego Profilu QSO (z nadpisaniem w New QSO, jeśli jest), `{CALL}`, `{RST}`, `{EXCH}`. Nieznane `{...}` zostaje w tekście. Domyślne zestawy:
- Run: F1 `CQ {MYCALL} TEST`, F2 `{RST} {EXCH}`, F3 `TU {MYCALL}`, F4 `{MYCALL}`, F5 `{CALL}`, F6 `?`, F7 `AGN`, F8 `NR?`;
- S&P: F1 `{MYCALL}`, F2 `{RST} {EXCH}`, F3 `TU`, F4 `{MYCALL}`, F5 `{CALL}`, F6 `?`, F7 `AGN`, F8 `NR?`.
Przechowywane w `Settings.messages` (lokalnie), edytowane na karcie Komunikaty.

### D4. CW przez `rigctld`

- Wysyłanie: `b <tekst>` z kolejki poleceń klienta radia; tekst wielkimi literami, komunikat ze znakiem spoza obsługiwanego alfabetu Morse’a odrzucany z informacją dla operatora. ESM wykonuje zapis niezależnie od wyniku nadawania.
- Przerwanie: `\stop_morse`; Esc najpierw sprawdza, czy program nadaje (ostatnie `b` w ciągu czasu nadawania szacowanego z długości tekstu i WPM), a jeśli tak, przerywa zamiast czyścić pola.
- Szybkość: `L KEYSPD <wpm>` przy połączeniu i po każdej zmianie.
- Gdy radio odpowie `RPRT` z błędem (sterownik nie obsługuje Morse'a), okno New QSO pokazuje „radio nie obsługuje nadawania CW przez CAT”.

### D5. Duplikaty i wymiana w bazie

- Migracja `0005_exchange.sql`: `stx_string`, `srx_string`; indeks `(call, band, profile_id)`.
- Sprawdzanie duplikatu: zapytanie rdzenia po indeksie z filtrem grupy emisji w aplikacji; wywoływane po każdej zmianie znaku, pasma, emisji albo profilu, z odrzuceniem nieaktualnych odpowiedzi. Pomiar dla 100 000 QSO w zadaniu (oczekiwane < 5 ms).

## Risks / Trade-offs

- [Nie każde radio obsługuje nadawanie Morse'a przez CAT w Hamlib] → Czytelny komunikat; WinKeyer jako osobna zmiana, gdy będzie potrzebny.
- [Szacowanie „czy nadaje” z długości tekstu jest przybliżone] → Szacunek ma zapas 20%; Esc w tym oknie czasu przerywa nadawanie (zbędne `\stop_morse` przy ciszy niczego nie psuje), a po nim czyści pola jak dotąd.
- [Skróty mogą kolidować z polami tekstowymi i menu] → Skróty z D1 sprawdzone ręcznie na macOS; Windows i Linux w add-platforms.

## Open Questions

Brak.
