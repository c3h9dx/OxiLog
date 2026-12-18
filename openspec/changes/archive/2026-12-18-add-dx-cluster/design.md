# Design

## Context

- Okna robocze to wartości `WindowKind` z funkcją rysującą; nowe okno działa w obu trybach bez dodatkowego kodu (wzór z `add-map`).
- Tabela QSO w oknie Log (`listview.rs`) rysuje tylko widoczne wiersze i sortuje w pamięci; ten sam wzór wystarczy dla 1000 spotów.
- `add-rig-control` daje stan radia, `band_for_freq` i polecenie `Tune`; `add-space-weather` daje wzór usługi w tle (zadanie tokio, komunikaty do aplikacji przez kanał wybudzeń).
- Schemat SQLite ma migracje numerowane (`0001_init.sql`, `0002_grid.sql`); kolumny QSO są nazwane jak pola ADIF.
- Specyfikacje: `specs/dx-cluster`, `specs/qso-logging`, `specs/qso-entry`, `specs/workspace-windows`.

## Goals / Non-Goals

**Goals:**
- Parser spotów i rozpoznawanie referencji w rdzeniu, bez UI i sieci, z testami na prawdziwych liniach z różnych serwerów (DXSpider, AR-Cluster, CC Cluster, cluster SOTA).
- Spoty jako wspólne źródło dla okna Cluster i (w `add-band-map`) Band Mapy: jedna lista w stanie aplikacji.
- Interfejs przerysowuje się przy nowym spocie, a nie stale; wygaszanie starych spotów raz na minutę.

**Non-Goals:**
- RBN, skimmery, filtry po stronie serwera konfigurowane z formularza.
- Formularz wysyłania spotów (wystarcza polecenie `dx` w polu poleceń).
- Kolumny referencji w oknie Log.

## Decisions

### D1. Klient telnet: zadanie tokio, linie tekstu, prosta obsługa logowania

- Połączenie TCP, odczyt linii (`\r\n` albo `\n`), sekwencje sterujące telnet (bajty IAC) są usuwane, tekst dekodowany jako UTF-8 ze stratną zamianą (stare serwery wysyłają Latin-1).
- Logowanie: znak jest wysyłany, gdy ostatnia odebrana linia (albo niezakończony fragment) kończy się na `login:`, `call:` albo `callsign:` (bez względu na wielkość liter), a gdy przez 3 s nic takiego nie przyszło, wysyłany jest i tak.
- Ponowne łączenie: 5, 10, 20, 40, 60 s (stale 60 s), tylko gdy rozłączenie nie wyszło od użytkownika.
- Utrata sieci: gniazdo ma TCP keepalive (pierwsza sonda po 20 s ciszy, potem co 5 s, 4 sondy; `socket2`). Bez tego odłączenie sieci nie daje błędu odczytu i połączenie wisi jako „połączone” (wykryte przy sprawdzeniu ręcznym). System zamyka martwe połączenie najpóźniej około 40 s po ostatnich danych, odczyt kończy się błędem i działa zwykłe ponowne łączenie. Gdy sieć wróci przed wykryciem, połączenie działa dalej bez ponownego logowania.
  - Alternatywa: rozłączanie po kilku minutach bez danych. Odrzucona, bo spokojny serwer (np. SOTA w nocy) bywa cichy dłużej, a ponowne logowanie bez potrzeby zaśmieca konsolę.
- Kilka serwerów naraz: jedno zadanie (jedna subskrypcja iced) na każdy połączony serwer, kluczem jest stały numer serwera z ustawień i cel połączenia (adres, port, znak). Zmiana celu to nowe zadanie, rozłączenie to usunięcie subskrypcji. Zdarzenia niosą numer serwera; stan połączenia i kanał poleceń są osobne dla każdego serwera. Spoty ze wszystkich serwerów idą na jedną listę, a duplikat (ten sam znak DX, zgłaszający, czas i częstotliwość do 1 kHz) jest pomijany, więc spot powtórzony przez dwa węzły sieci jest na liście raz.
- Linie pasujące do spotu idą do listy spotów, wszystkie linie do bufora konsoli (ostatnie 500 linii) widocznego w oknie.

### D2. Parser spotów w rdzeniu

Format `DX de <zgłaszający>: <kHz> <znak> <komentarz> <HHMM>Z [<lokator>]`. Parser:
- zgłaszający bez końcowego `:` i przyrostków `-#`, `-@`;
- częstotliwość w kHz z jedną cyfrą po przecinku dziesiętnym (kropka), zamieniana na Hz;
- komentarz: tekst między znakiem a czasem, bez spacji na brzegach;
- czas: godzina i minuta UTC dzisiejszej daty (jeśli wypada w przyszłości o więcej niż 5 min, to wczorajszej);
- rozpoznawane są też linie `sh/dx` w formacie DXSpider (`14025.0 DL1ABC 18-Dec-2026 1234Z komentarz <SP9XYZ>`).

Duplikaty: spot jest pomijany, gdy na liście jest już spot z tym samym znakiem DX, zgłaszającym, częstotliwością (do 1 kHz) i czasem.

### D3. Emisja i części pasma

Komentarz jest przeszukiwany po słowach: CW, SSB, USB, LSB, FT8, FT4, RTTY, PSK31, JT65, FM, AM (USB/LSB → SSB). Gdy brak, rdzeń używa uproszczonego planu pasm IARU Regionu 1: część telegraficzna → CW, część fonii → SSB, części cyfrowe i mieszane → brak emisji. Tabela w rdzeniu z testami; Region 1, bo program jest dziś używany w Europie (inne regiony to osobna zmiana, jeśli będą potrzebne).

### D4. Referencje korespondenta: kolumny ADIF i formaty

Migracja `0003_contacted_refs.sql`: `sota_ref`, `pota_ref`, `wwff_ref`, `iota` (TEXT, NULL). Formaty sprawdzane w rdzeniu:
- SOTA: `^[A-Z0-9]{1,4}/[A-Z]{2}-[0-9]{3}$`;
- POTA: `^[A-Z0-9]{1,4}-[0-9]{4,5}$` (kilka referencji po przecinku, jak w ADIF);
- WWFF: `^[A-Z0-9]{1,4}FF-[0-9]{4}$`;
- IOTA: `^(AF|AN|AS|EU|NA|OC|SA)-[0-9]{3}$`.

Rozpoznawanie SOTA w komentarzu spotu używa tego samego wzorca, szukanego jako osobne słowo.

### D5. Okno, spot do New QSO, ustawienia

- `WindowKind::Cluster`: pasek z stanem połączenia, przyciskiem połącz/rozłącz i filtrem pasm; tabela spotów; zwijany podgląd konsoli z polem poleceń.
- Dwuklik albo Enter: aplikacja czyści pola łączności (`clear_contact`), wpisuje znak, częstotliwość, pasmo i emisję oraz `sota_ref`; potem `Tune` do radia, gdy połączone. Fokus przechodzi do New QSO, kursor jest w polu znaku (jak po zapisie QSO), żeby operator mógł od razu poprawić znak albo przejść Tabem dalej.
- `Settings.cluster: ClusterSettings { servers: Vec<ClusterServer>, band_filter }`, `ClusterServer { id, name, host, port, login, connect_on_start }`. `id` to stały numer serwera (nie indeks), więc usunięcie serwera z listy nie myli połączeń pozostałych; serwerom bez numeru (stary zapis) program nadaje numery przy wczytaniu. Domyślna lista: serwer SOTA (`cluster.sota.org.uk:7300`) i ogólny węzeł DXSpider (`gb7djk.dxcluster.net:7300`), sprawdzone 2026-12-18 połączeniem bez logowania.
- Okno: na pasku każdy serwer z polem wyboru „połączony” i stanem; pole poleceń z wyborem serwera, do którego idzie polecenie; konsola wspólna, linie z nazwą serwera w nawiasach.
- Karta Cluster: lista serwerów, wybór serwera do edycji, pola nazwa, adres, port, znak logowania, „łącz przy starcie”, przyciski dodaj i usuń. Zmiana adresu, portu albo znaku połączonego serwera łączy go od nowa.
- Wygaszanie spotów starszych niż 60 min: przy nowym spocie oraz raz na minutę, tylko gdy lista nie jest pusta.

## Risks / Trade-offs

- [Serwery różnią się formatem linii i powitaniem] → Testy parsera na liniach z kilku typów serwerów; nierozpoznana linia trafia tylko do konsoli.
- [Znak logowania wysyłany na serwer wybrany przez użytkownika] → Wymaga tego protokół; serwer wybiera użytkownik; README to opisuje.
- [Spoty FT8 z serwerów zalewają listę] → Filtr pasm i limit 1000 spotów; filtr emisji można dodać później.
- [Plan pasm Regionu 1 daje złą emisję dla spotów z innych regionów] → Emisja z komentarza ma pierwszeństwo; operator może ją poprawić w New QSO.

## Open Questions

Brak.
