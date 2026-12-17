# Propozycja: rdzeń logu (QSO, Profile QSO, operator, SQLite)

## Why

Krótkofalowcy potrzebują jednego, uniwersalnego programu do logowania łączności na desktop (Windows, macOS, Linux), który na co dzień jest wygodny, w zawodach szybki jak N1MM, a przy aktywacjach SOTA/POTA/IOTA obsługuje zarówno aktywatora, jak i łowcę. Wszystkie te zastosowania opierają się na wspólnym fundamencie: logu QSO, Profilach QSO opisujących konfigurację i lokalizację stacji oraz operatorze, który robi łączność. Ten fundament trzeba zbudować najpierw, bo zależą od niego zawody, log rozproszony i programy dyplomowe.

## What Changes

- Tworzenie i otwieranie logu z backendem SQLite (log samodzielny). Backend wybiera się przy tworzeniu logu i nie można go potem zmienić.
- Identyfikatory rekordów (QSO, Profil QSO) są globalnie unikalne, żeby w przyszłości dało się przenosić QSO między logami i synchronizować je z bazą centralną.
- **Profil QSO** opisuje konfigurację i lokalizację stacji: znak stacji, lokator, QTH, DXCC, strefy CQ/ITU, województwo, powiat, współrzędne, wysokość, referencje programów dyplomowych (SOTA, POTA, WWFF, IOTA, inny program), sprzęt, antenę i moc domyślną. Profil QSO nie zawiera operatora. Użytkownik wskazuje aktywny Profil QSO, na którym pracuje.
- QSO dziedziczy dane z Profilu QSO. Każde pole można nadpisać w pojedynczym QSO. Edycja Profilu QSO, po ostrzeżeniu, zmienia wszystkie powiązane QSO, które tego pola nie nadpisały.
- Jedna akcja przywraca dane z Profilu QSO we wszystkich powiązanych QSO (usuwa nadpisania).
- Blokada Profilu QSO chroni go przed edycją i można ją zawsze zdjąć.
- Usuwanie Profilu QSO odbywa się na jeden z dwóch sposobów: (a) razem z powiązanymi QSO albo (b) z przepisaniem wartości efektywnych do QSO i odpięciem ich od profilu.
- **Operator** jest cechą sesji stanowiska, a nie Profilu QSO. Zmienia się go skrótem Ctrl/Cmd+O w oknie, którego nie można anulować. Każde QSO zapisuje operatora sesji z chwili zapisu; operator może być pusty.
- **Opcja multi-op** w ustawieniach tej kopii programu: włączona wymusza wybór operatora na początku sesji, wyłączona sprawia, że sesja zaczyna się bez operatora.

## Capabilities

### New Capabilities

- `log-storage`: tworzenie i otwieranie logu, wybór backendu przy tworzeniu (w tej zmianie SQLite), trwałość tego wyboru, globalnie unikalne identyfikatory rekordów.
- `qso-profiles`: Profil QSO, jego pola i cykl życia: tworzenie, edycja z propagacją, blokada, usuwanie (dwie ścieżki), przywracanie danych z profilu, wybór aktywnego Profilu QSO.
- `qso-logging`: zapis QSO, dziedziczenie pól z Profilu QSO, nadpisywanie pól w pojedynczym QSO, wartość efektywna pola.
- `operator-session`: operator jako cecha sesji stanowiska, opcja multi-op, wymuszona zmiana operatora (Ctrl/Cmd+O) i zapis operatora w QSO.

### Modified Capabilities

Brak. To pierwsza zmiana w projekcie.

## Impact

- Nowa aplikacja desktopowa: na razie nie istnieje żaden kod. Stos technologiczny: Rust + egui/eframe (opis i uzasadnienie w `design.md`, D1).
- Schemat bazy SQLite staje się kontraktem dla przyszłych zmian. Musi dać się odwzorować w PostgreSQL bez zmiany struktury logicznej, żeby działał eksport między logami i synchronizacja.

### Słowniczek

| Termin | Znaczenie |
|--------|-----------|
| Backend / baza | SQLite (log samodzielny) albo PostgreSQL (log rozproszony) |
| Profil | zestaw ustawień programu (kolory, skróty, układ), np. „Zawody”, „Codzienny” |
| Profil QSO | konfiguracja i lokalizacja stacji: znak, lokator, referencje dyplomowe, sprzęt, moc...; w przyszłości także zawody |
| Operator | osoba robiąca QSO, ustawiana w sesji stanowiska; może być pusty |
| Multi-op | opcja w ustawieniach kopii programu wymuszająca wybór operatora na początku sesji |
| Emisja | CW, SSB, FT8... (pole `MODE` w ADIF) |
| Kopia master / slave | kopia programu z uprawnieniami do zarządzania Profilami QSO albo tylko do logowania QSO |

### Poza zakresem (kolejne zmiany)

Ustalenia z eksploracji, zapisane tutaj jako kontekst dla następnych zmian:

1. **Zawody**: Profil QSO otrzymuje rodzaj zawodów i sposób numeracji (wspólna albo osobna dla każdego nadajnika). Program ma skróty i szybkość N1MM. Numer QSO jest rezerwowany przed nadaniem.
2. **Log rozproszony (PostgreSQL)**: kilka kopii programu łączy się z jedną bazą przez LAN albo VPN. Lokalny SQLite służy jako bufor i cache, więc program działa offline przezroczyście i synchronizuje się po odzyskaniu połączenia. W zawodach zakładamy połączenie z bazą; bez niego traci się tylko wspólną numerację. Numery są przydzielane atomowo w PostgreSQL, a powiadomienia idą przez LISTEN/NOTIFY (UDP jako opcja). Uprawnienia realizują role PostgreSQL (kopia master zarządza Profilami QSO, kopia slave tylko loguje QSO). Role mają nazwy zależne od logu. Profil QSO utworzony offline trafia na serwer razem z QSO. Jeśli Profil QSO znany z serwera został tam usunięty, program odtwarza go z lokalnej kopii i wyświetla komunikat. Synchronizacja odrzucona z braku uprawnień czeka na ponowienie z innymi danymi logowania.
3. **Programy dyplomowe**: pełne wsparcie SOTA, POTA i IOTA dla aktywatora i łowcy.
4. **Środowisko pracy** (zmiana `add-workspace`): dwa tryby okien przełączane z menu: podokna pływające wewnątrz okna głównego (MDI) albo osobne okna systemowe; bez dokowania paneli. Okno Ustawień z kartami, zawsze osobne okno systemowe. Tłumaczenia interfejsu, start z ostatnio używanym logiem, okna New QSO (układ Standard), Log i Last QSO. Układ okien jest przechowywany lokalnie, osobno dla każdego trybu. Profile ustawień (zawody, codzienny, własne) z kolorami i skrótami oraz ich synchronizacja przez bazę pozostają kwestią otwartą.
5. **Wymiana danych**: eksport ADIF niezależny od wewnętrznej bazy (wartości efektywne w polach `STATION_CALLSIGN`, `OPERATOR`, `MY_GRIDSQUARE`, `MY_SOTA_REF`, `MY_POTA_REF`, `MY_SIG`/`MY_SIG_INFO`) oraz przenoszenie QSO między logami.
6. **Podpowiedzi danych stacji**: wyliczanie DXCC i stref CQ/ITU ze znaku i lokatora.
7. **Mapa** (zmiana `add-map`, po `add-workspace`): schematyczna mapa w projekcji prostokątnej (wyłącznie), z konturami kontynentów i granicami państw (dane wbudowane), moją pozycją z aktywnego Profilu QSO, pozycją korespondenta z lokatora wpisanego w New QSO, terminatorem oraz indeksem K i SFI pobieranymi z sieci.
8. **Kolejne okna i usługi** (kolejność do ustalenia): sterowanie radiem (CAT), obecność stanowisk (nazwa stanowiska przechowywana lokalnie; operator, stanowisko i częstotliwość wysyłane jako JSON po UDP, broadcast w sieci lokalnej, ewentualnie multicast lub lista adresów), dane DXCC z potwierdzeniami QSL i okno DXCC, DX Cluster (TCP, identyfikatory SOTA, oznaczanie nowych krajów i stref), Band Map (stanowiska teamu po lewej, spoty po prawej), układ contest New QSO w stylu N1MM (w zmianie Zawody).
9. **Później**: aplikacja mobilna. Wersja WWW to osobny projekt korzystający ze wspólnej bazy; serwera pośredniczącego (API) nie planujemy.
