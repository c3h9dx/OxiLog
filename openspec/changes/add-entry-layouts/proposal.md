# Proposal

## Why

W zawodach liczy się szybkość: operator chce jednej linii pól i pracy jak w N1MM, czyli Enter, który sam wysyła właściwy komunikat i zapisuje QSO (ESM), klawiszy F z komunikatami CW i od razu widocznego duplikatu. Na co dzień wygodniejszy jest obecny, bogatszy układ Standard. Okno New QSO dostaje więc dwa układy z przełącznikiem. Numeracja i definicje zawodów zostają w późniejszej zmianie „Zawody”; tu powstaje wygląd i klawiatura.

## What Changes

- **Dwa układy New QSO**: Standard (dzisiejszy) i Contest; przełączanie z menu i skrótem, wybór zapamiętany lokalnie. Niezapisane pola łączności przechodzą między układami.
- **Układ Contest w stylu N1MM**: jedna linia pól (znak, RST nadany, RST odebrany, odebrana wymiana), częstotliwość, pasmo i emisja w wierszu pod spodem; domyślne raporty 599/59; Spacja przechodzi między polami.
- **Tryby Run i S&P** z przełącznikiem i osobnymi zestawami komunikatów.
- **Klawisze F1–F8 z komunikatami** z makrami (`{MYCALL}`, `{CALL}`, `{RST}`, `{EXCH}`), edytowane na nowej karcie Komunikaty w Ustawieniach.
- **Enter Sends Message (ESM)**: Enter wysyła komunikat zależny od trybu i wypełnienia pól, a w ostatnim kroku zapisuje QSO.
- **Nadawanie CW przez radio** (Hamlib `rigctld`, polecenie wysyłania tekstu Morse'a), z przerwaniem klawiszem Esc i zmianą szybkości PgUp/PgDn.
- **Duplikaty**: znak zrobiony już na tym paśmie w tej grupie emisji z tym samym Profilem QSO jest oznaczony jako duplikat od razu przy wpisywaniu.
- **Wymiana w QSO**: nadana i odebrana wymiana zapisywane w QSO (pola ADIF `STX_STRING`, `SRX_STRING`).
- Poza zakresem: numeracja QSO i definicje zawodów (zmiana „Zawody”), komunikaty głosowe i cyfrowe, kluczowanie przez WinKeyer i port szeregowy, SO2R, okno Check/Partial (podpowiedzi znaków), mnożniki i punktacja.

## Capabilities

### New Capabilities

Brak.

### Modified Capabilities

- `qso-entry`: nowe wymagania: wybór układu, układ Contest, Spacja, Run/S&P, klawisze F i karta Komunikaty, ESM, duplikaty.
- `qso-logging`: nowe wymaganie: nadana i odebrana wymiana w QSO.
- `rig-control`: nowe wymagania: nadawanie CW przez radio, przerwanie nadawania, szybkość CW.

## Impact

- **Baza (log)**: migracja dodająca do `qso` kolumny `stx_string` i `srx_string`; indeks do szybkiego sprawdzania duplikatów (`call`, `band`, `profile_id`).
- **Rdzeń** (`crates/core`): rozwijanie makr, automat stanów ESM (czysta funkcja: tryb, pola → komunikat i akcja), zapytanie o duplikat.
- **Kod aplikacji** (`crates/app`): drugi widok okna New QSO, obsługa klawiszy (F1–F8, Spacja, PgUp/PgDn, Esc, Enter), karta Komunikaty, wysyłanie CW przez klienta `rigctld`, tłumaczenia pl i en.
- **Zależność od zmian**: wymaga `add-rig-control` (klient `rigctld`) i `add-dxcc` (grupy emisji do duplikatów).
