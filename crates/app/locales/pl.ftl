# OxiLog: polskie teksty interfejsu.
# Klucze po angielsku; ten sam zestaw kluczy co w en.ftl.

## Menu natywne i menu w oknie

menu-log = Log
menu-new-log = Nowy log…
menu-open-log = Otwórz log…
menu-open-postgres = Otwórz log z PostgreSQL…
menu-log-info = Informacje o logu
menu-close-log = Zamknij log
menu-recalc-dxcc = Przelicz DXCC
menu-import-lotw = Importuj potwierdzenia LoTW z ADIF…
menu-import-eqsl = Importuj potwierdzenia eQSL z ADIF…
menu-import-adif = Importuj ADIF…
menu-export-adif = Eksportuj ADIF…
menu-send-spot = Wyślij spot…
adif-import-title = Import ADIF
adif-import-file = Plik: { $file }
adif-import-reading = Odczyt pliku…
adif-import-records = Rekordy w pliku: { $count }
adif-import-profile = Profil QSO zaimportowanych łączności
adif-import-hint = Dane stacji z pliku (np. STATION_CALLSIGN, MY_GRIDSQUARE, MY_POTA_REF) zastąpią w tych QSO wartości z Profilu. Przed dużym importem zrób kopię pliku logu.
adif-import-auto = Auto (profil według danych stacji z pliku)
adif-import-auto-hint = Każde QSO trafia do profilu o tych samych 16 danych własnej stacji (znak, CONTEST_ID, lokator, lokatory graniczne, QTH, DXCC, strefy, województwo, powiat, referencje SOTA/POTA/WWFF/IOTA, inny program lub wydarzenie z referencją), a w pliku z OxiLog także o tej samej nazwie. Brakujący profil zostanie utworzony, z nazwą z pliku, a bez niej z nazwą zawodów, gdy QSO ma CONTEST_ID. Każdy rekord musi mieć STATION_CALLSIGN. Przed dużym importem zrób kopię pliku logu.
adif-report-profiles-created = Utworzone Profile QSO: { $count }
adif-report-overrides = QSO z danymi stacji różnymi od profilu (szczegóły w Dzienniku): { $count }
error-missing-station-call = Rekordy bez pola STATION_CALLSIGN: { $count }, pierwszy to rekord { $first }. Import Auto wymaga znaku stacji w każdym rekordzie; wybierz Profil QSO, aby zaimportować ten plik.
adif-import-start = Importuj
adif-import-running = Import: { $done } z { $total } QSO…
adif-not-adif = Plik nie jest plikiem ADIF.
adif-import-failed = Import nie powiódł się, log nie został zmieniony: { $error }
msg-adif-imported = Import ADIF zakończony: zaimportowane QSO: { $count }.
adif-report-records = Rekordy w pliku: { $count }
adif-report-imported = Zaimportowane QSO: { $count }
adif-report-duplicates = Duplikaty (pominięte): { $count }
adif-report-rejected = Rekordy odrzucone: { $count }
adif-report-rejected-line = rekord { $number }: { $reason }
adif-report-duplicate-log = rekord { $number }: { $qso } – duplikat QSO z logu z { $time }
adif-report-duplicate-record = rekord { $number }: { $qso } – duplikat rekordu { $first }
adif-report-extra = Pola zachowane w QSO jako dodatkowe:
adif-report-no-extra = Pola dodatkowe: brak
adif-reject-no-call = brak znaku
adif-reject-no-time = brak albo niepoprawna data i czas
adif-reject-no-band = brak pasma i częstotliwości
adif-reject-unknown-band = nieznane pasmo
adif-reject-band-mismatch = pasmo { $band } nie zgadza się z częstotliwością { $freq } MHz
adif-reject-no-mode = brak emisji
adif-reject-no-station-call = brak znaku stacji (STATION_CALLSIGN)
adif-reject-invalid = niepoprawne pole „{ $field }”
adif-export-title = Eksport ADIF
adif-export-all = Cały log ({ $count } QSO)
adif-export-visible = Widoczne w oknie Log ({ $count } QSO)
adif-export-start = Eksportuj…
adif-export-running = Eksport: { $done } z { $total } QSO…
msg-adif-exported = Wyeksportowano QSO: { $count } do pliku { $path }.
msg-qsl-import-running = Import potwierdzeń…
msg-qsl-import-done = Import zakończony: potwierdzone QSO: { $count }.
report-qsl-title = Import potwierdzeń
report-qsl-records = Rekordy w pliku: { $count }
report-qsl-confirmed = Potwierdzone QSO: { $count }
report-qsl-already = Już wcześniej potwierdzone: { $count }
report-qsl-not-confirmations = Rekordy bez potwierdzenia (pominięte): { $count }
report-qsl-details = QSO ze zmienionymi danymi korespondenta: { $count }
report-qsl-unmatched = Rekordy bez pasującego QSO: { $count }
qsl-problem-unmatched = rekord { $number }: { $qso } – brak pasującego QSO w logu
problems-show = Pokaż problematyczne ({ $count })
problems-title = Problematyczne wpisy
problems-copy = Kopiuj
problems-save = Zapisz .adi…
problems-copy-failed = Nie udało się skopiować problematycznych wpisów: { $detail }
problems-save-failed = Nie można zapisać problematycznych wpisów do pliku { $path }: { $detail }
msg-problems-copied = Skopiowano problematyczne wpisy: { $count }.
msg-problems-saved = Zapisano problematyczne wpisy: { $count } do pliku { $path }.
report-qsl-more = … i { $count } więcej
error-not-adif = Plik nie jest plikiem ADIF. Log nie został zmieniony.
error-sync-invalid-data = Dane z drugiego logu są niepoprawne. Log nie został zmieniony. { $detail }
error-sync-profiles-differ = Profile QSO mają w drugim logu inne dane: { $names }. Żaden profil nie został zapisany.
error-read-file = Nie można odczytać pliku { $path }: { $detail }
dxcc-unavailable = Lista krajów DXCC jest niedostępna (brak pobranej kopii). Sprawdź połączenie z internetem i ustawienie „Łącz się z internetem”.
msg-dxcc-recalc-running = Przeliczanie DXCC…
msg-dxcc-recalc-done = Przeliczenie DXCC zakończone.
report-dxcc-title = Przeliczenie DXCC
report-dxcc-filled = Uzupełnione QSO: { $count }
report-dxcc-unassigned = QSO bez kraju (np. /MM, /AM): { $count }
report-close = Zamknij
menu-operator = Operator
menu-awards = Dyplomy
menu-export-sota = Eksportuj SOTA CSV…
sota-export-title = Eksport SOTA CSV
sota-export-note = Plik obejmie QSO z własnym szczytem, szczytem korespondenta albo oboma.
sota-export-save = Zapisz .csv…
sota-exported = Zapisano QSO SOTA: { $count } (pominięte: { $skipped }) do pliku { $path }.
sota-none = W wybranym zakresie nie ma QSO z referencją SOTA.
sota-multi-day = Szczyt { $summit } ma QSO w kilku dniach UTC ({ $dates }). Baza SOTA potraktuje je jako jedną aktywację: przed wysłaniem podziel plik na dni.
sota-io = Nie udało się zapisać pliku SOTA: { $error }
menu-change-operator = Zmień operatora…
menu-settings = Ustawienia
menu-help = Pomoc
about-version = Wersja { $version }
about-license = Licencja GNU GPL w wersji 3, bez żadnej gwarancji
about-open-failed = Nie można otworzyć { $url } w przeglądarce: { $error }
menu-about = O programie OxiLog
window-help = Pomoc
window-changelog = Lista zmian
document-empty = Ten dokument nie ma jeszcze treści.
menu-hide = Ukryj OxiLog
menu-hide-others = Ukryj pozostałe
menu-show-all = Pokaż wszystkie
menu-quit = Zakończ OxiLog
menu-window = Okno
menu-separate-windows = Osobne okna
menu-settings-mac = Ustawienia…

## Tytuły okien

window-new-qso = New QSO
window-log = Log
window-last-qso = Last QSO
window-map = Mapa
map-name = Mapa świata
map-path = { $azimuth }° · { $distance } km
map-space-weather-k = K { $value }
map-space-weather-a = A { $value }
map-space-weather-sfi = SFI { $value }
window-edit-qso = Edycja QSO
last-qso-empty = Wpisz znak w New QSO, żeby zobaczyć wcześniejsze łączności z tą stacją.

## Nazwy paneli dla czytnika ekranu

panel-menu = Menu
panel-status = Pasek stanu
panel-start = Otwieranie logu
panel-entry = Wpis QSO
panel-qso-list = Lista QSO
panel-workspace = Obszar roboczy

## Pasek stanu

status-backend = Backend: { $backend }
status-profile = Profil QSO: { $profile }
status-operator = Operator: { $operator }
status-multi-op = multi-op
status-station = Stanowisko: { $station }
status-qso-count = QSO: { $count }
status-rig = Radio: { $freq } kHz
status-rig-none = Radio: brak połączenia
value-none = — brak —

## Backendy logu

backend-sqlite = SQLite (log samodzielny)
backend-postgres = PostgreSQL (baza na serwerze)

## Ustawienia

settings-title = Ustawienia
settings-local-note = Ustawienia tej kopii programu (nie są zapisywane w logu).
settings-multi-op = Multi-op: wymagaj wyboru operatora
settings-station = Stanowisko
settings-internet = Internet
settings-internet-connect = Łącz się z internetem
settings-internet-note = Pobieranie danych (indeks K i SFI, listy krajów DXCC) i połączenia z serwisami. Pobieranie danych nie wysyła znaku, lokatora ani innych danych z logu.

settings-tab-profiles = Profile QSO
settings-tab-general = Ogólne
settings-tab-radio = CAT
settings-rig-note = Program łączy się z uruchomionym rigctld i odczytuje częstotliwość i emisję radia. Sam nie uruchamia rigctld.
settings-rig-host = Adres rigctld
settings-rig-port = Port
settings-rig-port-invalid = Port musi być liczbą od 1 do 65535.
settings-rig-poll = Odczyt co [ms]
settings-rig-poll-invalid = Odstęp odczytu musi być liczbą od { $min } do { $max } ms.
settings-rig-poll-clamped = Poza zakresem { $min }–{ $max } ms: po zatwierdzeniu (Enter, inna karta albo zamknięcie Ustawień) będzie { $value } ms.
settings-rig-connection = Sposób sterowania
settings-rig-off = Brak
settings-rig-via-rigctld = Przez rigctld
settings-rig-direct = Bezpośrednio (biblioteka Hamlib)
settings-rig-direct-note = Program sam otwiera radio przez bibliotekę { $version }; rigctld nie jest potrzebny.
settings-rig-direct-busy-note = Radio otwarte przez OxiLog nie jest dostępne dla innych programów (np. WSJT-X). Do pracy z programami cyfrowymi użyj rigctld.
settings-rig-no-cache = Wyłącz pamięć podręczną rigctld
settings-rig-no-cache-note = Po połączeniu program wysyła do rigctld \set_cache 0, więc każdy odczyt pyta radio. Ustawienie dotyczy wszystkich programów podłączonych do tego rigctld i trwa do jego ponownego uruchomienia.
settings-rig-model = Model radia
settings-rig-model-search-hint = np. 7300 albo Icom
settings-rig-model-nothing = Brak pasujących modeli.
settings-rig-model-choose = Wybierz model radia.
settings-rig-device = Port albo adres
settings-rig-device-note = Port szeregowy radia albo adres radia sieciowego w postaci host:port (np. 192.168.1.10:50001).
settings-rig-ports-refresh = Odśwież porty
settings-rig-speed = Prędkość portu
settings-rig-speed-default = Domyślna modelu
hamlib-missing = Połączenie bezpośrednie niedostępne: brak biblioteki Hamlib.
hamlib-too-old = Połączenie bezpośrednie niedostępne: Hamlib { $version } jest za stara, potrzebna { $min } lub nowsza.
hamlib-symbol = Połączenie bezpośrednie niedostępne: biblioteka Hamlib nie ma funkcji { $name }.
settings-profiles-need-log = Profile QSO wymagają otwartego logu. Najpierw otwórz albo utwórz log.
settings-station-name = Nazwa stanowiska
settings-station-name-hint = np. RUN1
settings-station-name-note = Pokazywana w pasku stanu. Zapisywana tylko w tej kopii programu, nie w logu.
settings-station-name-too-long = Nazwa stanowiska może mieć najwyżej { $max } znaków. Nie została zapisana.
settings-language = Język
settings-window-mode = Tryb okien
settings-mode-single = Jedno okno (ramki obok siebie w oknie głównym)
frames-empty = Wszystkie ramki są zamknięte. Otwórz je z menu Okno.
settings-save-failed = Nie udało się zapisać ustawień: { $error }
settings-mode-multi = Osobne okna

## Ekran startowy i pliki logu

start-new-log = Nowy log
start-choose-backend = Wybierz backend logu. Backendu nie można później zmienić.
start-create-log = Utwórz log…
start-existing-log = Istniejący log
start-last-missing = Nie znaleziono ostatnio używanego logu: { $path }. Wybierz albo utwórz log.
start-no-log-yet = Ta kopia programu nie pracowała jeszcze z żadnym logiem. Utwórz nowy albo otwórz istniejący.
start-open-failed = Nie udało się otworzyć logu: { $error }
start-open-last = Otwórz ostatni: { $path }
file-filter = Log OxiLog (SQLite)

## Informacje o logu

log-info-title = Informacje o logu
log-info-backend = Backend:
log-info-file = Plik:
log-info-server = Serwer:
log-info-database = Baza:
log-info-user = Użytkownik:
log-info-created = Utworzony:
log-info-id = Identyfikator:

## Profile QSO

profiles-new = Nowy profil
profiles-active-radio = Aktywny Profil QSO: { $name }
profiles-active-hint = Aktywny Profil QSO
profiles-locked = Profil zablokowany
profiles-create-first = Utwórz pierwszy Profil QSO, żeby zapisywać QSO.
profiles-choose-active = Wybierz aktywny Profil QSO.
profile-editor-locked = 🔒 Profil zablokowany: pola są tylko do odczytu.
profile-lock = Zablokuj
profile-unlock = Zdejmij blokadę
profile-restore = Przywróć dane z profilu w QSO…
profile-delete = Usuń profil…
profile-discard = Odrzucić niezapisane zmiany profilu „{ $name }”?
profile-discard-new = Odrzucić niezapisane zmiany nowego profilu?

## Usuwanie profilu i potwierdzenia

delete-title = Usuń Profil QSO „{ $name }”
delete-linked = { $count ->
    [one] Z profilem jest powiązane { $count } QSO.
    [few] Z profilem są powiązane { $count } QSO.
   *[many] Z profilem jest powiązanych { $count } QSO.
}
delete-with-qsos = Usuń profil razem z jego QSO…
delete-keep-qsos = Usuń profil, zachowaj QSO z jego danymi stacji
confirm-title = Potwierdź zmianę
confirm-edit-profile = Zmiana Profilu QSO „{ $name }” zmieni dane stacji w { $count } powiązanych QSO, które dziedziczą zmieniane pola. QSO z nadpisanymi wartościami pozostaną bez zmian.
confirm-restore = Nadpisania pól stacji zostaną usunięte w { $count } QSO profilu „{ $name }”. Te QSO znów przejmą dane z profilu.
confirm-delete-with-qsos = Profil QSO „{ $name }” zostanie usunięty razem z { $count } QSO. Tej operacji nie można cofnąć.

## Wspólne przyciski

button-save = Zapisz
button-cancel = Anuluj
button-confirm = Potwierdź
button-yes = Tak
button-no = Nie

## Wpis QSO

entry-freq = Częst. [kHz]
entry-profile = Profil QSO
entry-no-profile = — brak —
entry-no-profile-hint = Brak aktywnego Profilu QSO: wybierz go z listy albo w Ustawieniach.
entry-choose-profile = Profile QSO w Ustawieniach…
entry-azimuth = Az { $azimuth }°
entry-rst-sent = RST nad.
entry-rst-rcvd = RST odb.
entry-save = Zapisz (Enter)
entry-spot = Spot
entry-freq-rx = Częst. odbioru [kHz]
entry-vucc-grids = Lokatory graniczne
entry-propagation = Propagacja i odbiór
entry-station = Dane stacji w tym QSO
entry-station-hint = Dane stacji pochodzą z aktywnego Profilu QSO i są tylko do odczytu. Moc należy do QSO i po zapisie jest czyszczona.

## Tabela i podgląd QSO

col-khz = kHz
col-rst-sent = RST n.
col-rst-rcvd = RST o.
col-operator = Operator
col-sota = SOTA
col-pota = POTA
col-grid = Lokator
col-name = Imię
col-qth = QTH
col-profile = Profil QSO
col-sort-hint =
    Kliknij, żeby sortować; ponowne kliknięcie odwraca kierunek.
    Przeciągnij krawędź, żeby zmienić szerokość; dwuklik przywraca domyślną.
    Prawy przycisk myszy: wybór kolumn.
col-band-rx = Pasmo odb.
col-khz-rx = kHz odb.
col-prop = Prop.
col-sfi = SFI
col-k = K
col-a = A
col-vucc-grids = Lok. graniczne
col-state = Stan
col-cnty = Hrabstwo
col-dxcc = DXCC
col-cont = Kont.
col-cq-zone = CQ
col-itu-zone = ITU
col-wwff = WWFF
col-iota = IOTA
col-lotw-rcvd = LoTW otrz.
col-eqsl-rcvd = eQSL otrz.
col-card-rcvd = Karta QSL
col-lotw-sent = LoTW wysł.
col-eqsl-sent = eQSL wysł.
col-clublog-sent = Club Log wysł.
col-received = otrzymane
# Pełne nazwy w menu kolumn
col-rst-sent-full = RST nadany
col-rst-rcvd-full = RST odebrany
col-state-full = Stan korespondenta
col-dxcc-full = DXCC korespondenta
col-cont-full = Kontynent korespondenta
col-cq-zone-full = Strefa CQ korespondenta
col-itu-zone-full = Strefa ITU korespondenta
col-lotw-rcvd-full = LoTW otrzymane
col-eqsl-rcvd-full = eQSL otrzymane
col-card-rcvd-full = Karta QSL otrzymana
col-group-qso = Łączność
col-group-contact = Korespondent
col-group-confirmations = Potwierdzenia i wysyłka
col-group-station = Operator i Profil QSO
col-group-exchange = Wymiana w zawodach
col-reset = Przywróć domyślne
filter-search = Szukaj
filter-search-hint = fragment znaku
filter-all = wszystkie
filter-no-profile = — bez profilu —
filter-date-from = Od
filter-date-to = do
filter-date-hint = RRRR-MM-DD
filter-clear = Wyczyść filtry
filter-subject-remove = Usuń filtr podmiotu
filter-of-total = z { $total }
edit-loading = Wczytywanie…
edit-save = Zapisz zmiany
edit-cancel = Anuluj
edit-delete = Usuń QSO
edit-delete-confirm = Czy usunąć łączność z { $call }?
edit-station-hint = Dane stacji pochodzą z Profilu QSO i są tylko do odczytu; w QSO bez profilu można je zmienić. Moc należy do QSO.
edit-dxcc-hint = Kraj DXCC korespondenta ustalony przy zapisie; poprawka ręczna nie jest zmieniana przez przeliczenie. 0 oznacza stację poza podmiotem DXCC, np. /MM.
edit-dxcc-not-on-list = nie ma na liście krajów
edit-dxcc-outside = poza podmiotem DXCC
edit-qsl-hint = Otrzymane potwierdzenia; pusta data oznacza dzisiejszą.
edit-qsl-rcvd = otrzymane
edit-qsl-date-hint = RRRR-MM-DD
edit-card-hint = Karta QSL wysyłana do korespondenta; przy stanie „wysłana” pusta data oznacza dzisiejszą.
card-not-sent = niewysłana
card-requested = poproszono o kartę
card-queued = w kolejce do druku
card-sent = wysłana
card-ignored = nie wysyłać
card-via-bureau = biuro
card-via-direct = direct
card-via-electronic = elektronicznie
field-qslsdate = Wysłanie karty QSL
field-qsl_sent_via = Droga wysłania karty
field-qsl_via = Manager QSL
edit-upload-hint = Wysłanie do serwisów; przy stanie „wysłane” pusta data oznacza dzisiejszą.
sent-pending = do wysłania
sent-sent = wysłane
sent-excluded = nie wysyłać
sent-modified = zmienione po wysłaniu
field-lotw_qslsdate = Wysłanie do LoTW
field-eqsl_qslsdate = Wysłanie do eQSL
field-clublog_qso_upload_date = Wysłanie do Club Log
msg-qso-edited = Zapisano zmiany QSO z { $call }.
msg-qso-deleted = Usunięto QSO.
panel-filters = Filtry

## Wiersze pól stacji

field-overridden-hint = Wartość nadpisana w tym QSO
field-protected-hint = Pole pochodzi z Profilu QSO; zmienia się je w profilu.

## Operator

operator-title = Wybierz operatora
operator-current = Obecnie: { $operator }
operator-none = Brak operatora
operator-new-call = Nowy znak:
operator-hint = np. SP9XYZ
operator-choose = Wybierz
operator-multi-op-required = Multi-op: operator jest wymagany.

## Komunikaty

msg-log-opened = Otwarto log { $path }
msg-log-closed = Zamknięto log.
msg-profile-saved = Zapisano Profil QSO (zmienione QSO: { $count }).
msg-profile-restored = Przywrócono dane z profilu w { $count } QSO.
msg-profile-deleted-with-qsos = Usunięto profil i { $count } QSO.
msg-profile-deleted-keep-qsos = Usunięto profil; zachowano { $count } QSO.

## Nazwy pól (identyfikatory pól rdzenia i kolumny pól stacji)

field-profile_name = Nazwa
field-call = Znak
field-freq_hz = Częstotliwość
field-band_or_freq = Pasmo lub częstotliwość
field-band = Pasmo
field-mode = Emisja
field-grid = Lokator korespondenta
field-name = Imię korespondenta
field-qth = QTH korespondenta
field-comment = Komentarz
field-prop_mode = Propagacja
field-sat_name = Satelita
field-band_rx = Pasmo odbioru
field-freq_rx = Częstotliwość odbioru
field-vucc_grids = Lokatory graniczne korespondenta
field-sfi = SFI (strumień słoneczny)
field-k_index = Indeks K
field-a_index = Indeks A
field-sota_ref = SOTA korespondenta
field-pota_ref = POTA korespondenta
field-wwff_ref = WWFF korespondenta
field-iota = IOTA korespondenta
field-cnty = Hrabstwo korespondenta
field-dxcc = Kraj DXCC (numer)
field-cont = Kontynent
field-cqz = Strefa CQ
field-ituz = Strefa ITU
field-lotw_qslrdate = LoTW
field-eqsl_qslrdate = eQSL
field-qslrdate = Karta QSL
field-qso_time = Czas UTC
field-station_call = Znak stacji
field-my_grid = Lokator
field-my_vucc_grids = Lokatory graniczne
field-my_city = QTH
field-my_dxcc = DXCC
field-my_cq_zone = Strefa CQ
field-my_itu_zone = Strefa ITU
field-my_state = Województwo
field-my_cnty = Powiat
field-my_sota_ref = Referencja SOTA
field-my_pota_ref = Referencja POTA
field-my_wwff_ref = Referencja WWFF
field-my_iota = Referencja IOTA
field-my_sig = Inny program lub wydarzenie
field-my_sig_info = Referencja programu lub wydarzenia
field-tx_pwr = Moc [W]
field-contest_id = Identyfikator zawodów
# Pola stacji w tabeli QSO: pełna nazwa w menu kolumn i krótsza w nagłówku
field-table-station_call = Znak stacji
field-table-contest_id = Identyfikator zawodów
field-table-my_grid = Lokator stacji
field-table-my_vucc_grids = Lokatory graniczne stacji
field-table-my_city = QTH stacji
field-table-my_dxcc = DXCC stacji
field-table-my_cq_zone = Strefa CQ stacji
field-table-my_itu_zone = Strefa ITU stacji
field-table-my_state = Województwo stacji
field-table-my_cnty = Powiat stacji
field-table-my_sota_ref = SOTA stacji
field-table-my_pota_ref = POTA stacji
field-table-my_wwff_ref = WWFF stacji
field-table-my_iota = IOTA stacji
field-table-my_sig = Inny program stacji
field-table-my_sig_info = Referencja innego programu
field-header-station_call = Znak stacji
field-header-contest_id = Zawody
field-header-my_grid = Lok. stacji
field-header-my_vucc_grids = Lok. gran. stacji
field-header-my_city = QTH stacji
field-header-my_dxcc = DXCC stacji
field-header-my_cq_zone = CQ stacji
field-header-my_itu_zone = ITU stacji
field-header-my_state = Województwo
field-header-my_cnty = Powiat
field-header-my_sota_ref = SOTA stacji
field-header-my_pota_ref = POTA stacji
field-header-my_wwff_ref = WWFF stacji
field-header-my_iota = IOTA stacji
field-header-my_sig = Inny program
field-header-my_sig_info = Ref. programu

## Błędy

error-integer = Pole „{ $field }”: wpisz liczbę całkowitą.
error-number = Pole „{ $field }”: wpisz liczbę.
error-freq = Częstotliwość: wpisz liczbę kHz, np. 14025.
error-schema-too-new = Log ma nowszą wersję schematu ({ $found }) niż obsługiwana przez program ({ $known }). Zaktualizuj program, żeby pracować na tym logu.
error-not-a-log = Plik nie jest logiem tego programu.
error-log-exists = Plik { $path } już istnieje. Wybierz inną nazwę nowego logu.
error-log-not-found = Nie znaleziono pliku logu { $path }.
error-required = Pole „{ $field }”: pole jest wymagane.
error-not-positive = Pole „{ $field }”: musi być większe od zera.
error-negative = Pole „{ $field }”: wpisz liczbę nieujemną.
error-protected-by-profile = Pole „{ $field }” pochodzi z Profilu QSO i nie można go zmienić w pojedynczym QSO.
error-not-a-grid = Pole „{ $field }”: wpisz lokator Maidenhead o długości 2, 4, 6 albo 8 znaków, np. JO90AB.
error-not-a-reference = Pole „{ $field }”: niepoprawny format referencji, np. { $example }.
error-not-a-grid-list = Pole „{ $field }”: wpisz dwa pola o wspólnej krawędzi albo cztery o wspólnym narożniku, po przecinku, np. JO90,JO91.
error-grid-not-in-list = Pole „{ $field }”: lista nie zawiera lokatora tej stacji.
error-outside-band = Pole „{ $field }”: wartość leży w innym paśmie niż podane pasmo odbioru.
error-outside-tx-band = Pole „{ $field }”: wartość leży w innym paśmie niż podane pasmo.
error-unknown-band = Pole „{ $field }”: nieznane pasmo; wpisz pasmo z jednostką, np. 20M albo 70CM.
error-not-a-utc-time = Pole „{ $field }”: wpisz czas UTC w formacie RRRR-MM-DDTGG:MM:SSZ.
error-out-of-range = Pole „{ $field }”: wartość spoza dozwolonego zakresu.
error-not-a-date = Pole „{ $field }”: wpisz datę w formacie RRRR-MM-DD.
error-unknown-field = Nieznane pole stacji: { $field }
error-wrong-type = Niepoprawny typ wartości pola „{ $field }”.
error-profile-not-found = Nie znaleziono Profilu QSO.
error-qso-not-found = Nie znaleziono QSO.
error-profile-locked = Profil QSO jest zablokowany. Zdejmij blokadę, żeby go zmienić albo usunąć.
error-needs-confirmation = Zmiana dotyczy { $count } QSO i wymaga potwierdzenia.
error-no-active-profile = Wybierz aktywny Profil QSO przed zapisem QSO.
error-operator-not-chosen = Wybierz operatora przed zapisem QSO.
error-operator-required = Przy włączonej opcji multi-op operator jest wymagany.
error-no-log-open = Żaden log nie jest otwarty.
error-corrupt = Uszkodzone dane w logu: { $detail }
error-io = Błąd pliku: { $detail }
error-connection-lost = Brak połączenia z bazą logu: { $detail }
error-save-unknown = Połączenie z bazą zostało utracone w trakcie zapisu. QSO mogło zostać zapisane: sprawdź log, zanim zapiszesz je ponownie.
error-login-rejected = Serwer odrzucił użytkownika albo hasło: { $detail }
error-no-database = Na serwerze nie ma takiej bazy: { $detail }
error-tls = Nie udało się nawiązać szyfrowanego połączenia: { $detail }
error-no-permission = Konto nie ma uprawnień do tego działania w bazie: { $detail }
error-database-busy = Inna kopia programu wykonuje dłuższe działanie w bazie. Nic nie zostało zapisane; spróbuj za chwilę.
error-log-in-database = Ta baza zawiera już log. Otwórz go zamiast tworzyć nowy.
error-empty-database = Ta baza jest pusta. Utwórz w niej nowy log.
error-foreign-database = Ta baza zawiera tabele innego programu. Użyj osobnej, pustej bazy.
error-db = Błąd bazy danych: { $detail }

## Liczba łączności (licznik okna Log)

qso-count = { $count ->
    [one] { $count } łączność
   *[other] { $count } łączności
}

## DX Cluster (add-dx-cluster)
window-cluster = Cluster
settings-tab-cluster = Cluster
settings-tab-bands = Pasma i emisje
settings-modes-note = Zaznaczone emisje są na liście emisji w New QSO w zawodach, których definicja nie podaje emisji. Odznaczenie emisji nie zmienia zapisanych QSO.
qrg-note = Granice pasm w kHz. Program ustala z nich emisję spotów bez nazwy emisji w komentarzu i ukrywa spoty spoza pasma w Clusterze i na Band Mapie. Dwie równe sąsiednie wartości oznaczają brak segmentu. Zapis QSO, import i eksport się nie zmieniają.
qrg-band = Pasmo
qrg-start = Początek
qrg-cw-end = Koniec CW, początek cyfrowych
qrg-digital-end = Koniec cyfrowych, początek fonii
qrg-end = Koniec
qrg-reset = Przywróć domyślne
qrg-error-number = { $band }: wpisz liczbę kHz, np. 7040.
qrg-error-band = { $band }: wartość musi być w zakresie { $from }–{ $to } kHz.
qrg-error-order = { $band }: wartość nie może być mniejsza od poprzedniej, a koniec pasma musi być większy od początku.
cluster-status-connecting = łączenie…
cluster-status-connected = połączony
cluster-status-disconnected = brak połączenia, ponawiam
cluster-filter-all = Wszystkie pasma
cluster-filter-current = Bieżące pasmo
cluster-filter-selected = Wybrane pasma
cluster-console = Konsola
cluster-send = Wyślij
cluster-empty = Brak spotów.
cluster-col-age = Wiek
cluster-age-now = Teraz
cluster-age-min = { $count } min
cluster-col-dx = DX
cluster-col-spotter = Zgłaszający
cluster-col-comment = Komentarz
cluster-col-server = Serwer
cluster-clear-spots = Wyczyść wszystkie spoty
cluster-spot-target = Spoty z New QSO trafią do tego serwera. Inny serwer wskazuje się prawym przyciskiem myszy na jego nazwie.
cluster-format-text = Format spotów: zwykły tekst
cluster-format-cc11 = Format spotów: CC11
cluster-format-json = Format spotów: JSON
cluster-format-unknown = Format spotów: jeszcze nieznany
cluster-spot-here = Wysyłaj spoty tutaj
spot-hint-mode-from-freq = { $mode } (z częstotliwości)
spot-hint-mode-recent = { $mode } (z niedawnych spotów)
spot-hint-mode-reported = { $mode } (podana przez źródło)
spot-hint-origin = Zgłoszenie: { $value }
spot-hint-human = człowiek
spot-hint-skimmer = automat
spot-hint-beacon = radiolatarnia
spot-hint-report = Raport: { $value }
spot-hint-confidence = Pewność znaku: { $value }
spot-hint-conf-weak = słabo potwierdzony
spot-hint-conf-some = częściowo potwierdzony
spot-hint-conf-good = potwierdzony
spot-hint-conf-strong = dobrze potwierdzony
spot-hint-conf-corrected = poprawiony przez serwer
spot-hint-conf-rejected = poprawka serwera odrzucona
spot-hint-path = Propagacja: { $value }
spot-hint-path-high = dobra
spot-hint-path-medium = średnia
spot-hint-path-low = słaba
spot-hint-path-unlikely = mało prawdopodobna
spot-hint-path-closed = zamknięta
spot-hint-events = Programy: { $value }
spot-hint-observed = Częstotliwość zmierzona: { $freq } kHz
spot-hint-club-world = Club Log: { $rank }. miejsce na liście poszukiwanych
spot-hint-club-band = Club Log: { $rank }. miejsce na liście poszukiwanych na tym paśmie i w tej emisji
spot-hint-node = Węzeł: { $node }
spot-hint-country-new = Nowy kraj
spot-hint-country-unconfirmed = Kraj bez potwierdzenia
spot-hint-band-new = Nowe pasmo dla tego kraju
spot-hint-band-unconfirmed = Kraj na tym paśmie bez potwierdzenia
spot-hint-mode-new = Nowa emisja dla tego kraju na tym paśmie
spot-hint-mode-unconfirmed = Emisja dla tego kraju na tym paśmie bez potwierdzenia
spot-hint-sota-new = Nowy szczyt SOTA
spot-hint-sota-unconfirmed = Szczyt SOTA bez potwierdzenia
spot-hint-points = Da punkty
spot-hint-multiplier = Nowy mnożnik
spot-hint-dupe = Duplikat
spot-title = Spot
spot-target = Serwer: { $server }, zgłaszający: { $spotter }
spot-send = Wyślij (Enter)
spot-no-server = Brak serwera do spotów: połącz w oknie Cluster serwer bez opcji „Nie wysyłaj spotów”.
spot-wrong-call = Znak: wpisz poprawny znak stacji.
spot-wrong-freq = Częstotliwość: wpisz liczbę kHz w paśmie krótkofalarskim, np. 14062,0.
spot-wrong-comment = Komentarz: tylko litery bez polskich znaków, cyfry, odstępy i znaki interpunkcyjne ASCII.
spot-sent = Wysłano spot { $call } na { $freq } kHz do serwera { $server }.
spot-failed = Nie udało się przekazać spotu { $call } na { $freq } kHz do serwera { $server }.
cluster-no-server = Dodaj serwer na karcie Cluster w Ustawieniach.
cluster-no-login = { $server }: brak znaku do logowania. Podaj znak logowania serwera na karcie Cluster w Ustawieniach albo wybierz aktywny Profil QSO.
settings-cluster-on-start = Łącz z tym serwerem przy starcie programu
settings-cluster-no-spots = Nie wysyłaj spotów
settings-cluster-no-spots-note = Zaznacz przy serwerze tylko do odbioru, np. SOTA, który nie przyjmuje spotów.
settings-cluster-note = Serwer dostaje znak logowania, a gdy pole jest puste, znak stacji aktywnego Profilu QSO.
settings-cluster-format = Format spotów
settings-cluster-format-note = Program włącza go po każdym zalogowaniu; zmiana działa od następnego połączenia. JSON ma najwięcej danych, ale działa tylko na serwerach GoCluster.
settings-cluster-commands = Polecenia po zalogowaniu
settings-cluster-commands-note = Program wysyła je po każdym połączeniu, także ponownym. \n rozdziela kolejne polecenia. Puste pole: program wysyła tylko polecenie formatu.
settings-cluster-add = Dodaj serwer
settings-cluster-remove = Usuń serwer
settings-cluster-empty = Lista serwerów jest pusta. Dodaj serwer, żeby odbierać spoty.
settings-cluster-name = Nazwa
settings-cluster-host = Adres
settings-cluster-login = Znak logowania
settings-cluster-login-hint = znak profilu
settings-cluster-new = Nowy serwer

## Band Map (add-band-map)
window-band-map = Band Map
window-dxcc = DXCC

## DX-pedition (add-dxpedition-window)
window-dxpeditions = DX-pedition
dxpedition-col-entity = Podmiot
dxpedition-col-call = Znak
dxpedition-col-dates = Daty
dxpedition-no-data = Brak danych o ekspedycjach. Program pobierze je z internetu.
dxpedition-no-data-offline = Brak danych o ekspedycjach, bo łączenie z internetem jest wyłączone (Ustawienia, karta Ogólne).
dxpedition-empty = Brak ekspedycji w najbliższych { $days } dniach.

## DXCC
dxcc-enter-call = Wpisz znak w New QSO.
dxcc-source = Lista krajów: { $source }
dxcc-source-missing = Lista krajów: { $source } – niedostępna w tym trybie (brak poprawnej kopii)
dxcc-no-entity = { $call }: znak bez kraju DXCC (np. /MM, /AM albo nieznany prefiks).
dxcc-details = Prefiks { $prefix } · { $cont } · CQ { $cqz } · ITU { $ituz }
dxcc-match-exact = Country Files: pełny znak { $key }
dxcc-match-exact-part = Country Files: pełny znak { $key } z części znaku łamanego
dxcc-match-prefix = Country Files: prefiks { $key }
dxcc-match-prefix-part = Country Files: prefiks { $key } z części { $part } znaku łamanego
dxcc-match-prefix-part-same = Country Files: prefiks { $key } z części znaku łamanego
dxcc-match-by-prefix = ; sam prefiks { $prefix } wskazuje: { $name }
dxcc-loading = Wczytywanie stanu DXCC…
dxcc-new-entity = Nowy kraj
dxcc-new-band = Nowy kraj na paśmie
dxcc-new-mode = Nowy kraj w emisji
dxcc-new-zone = Nowa strefa CQ
dxcc-group-cw = CW
dxcc-group-phone = Fonia
dxcc-group-digital = Cyfrowe
dxcc-legend = · brak QSO   ○ zrobione   ◉ potwierdzone (LoTW albo karta)
dxcc-ref-new = { $reference }: nowa referencja
dxcc-ref-worked = { $reference }: zrobiona, bez potwierdzenia
dxcc-ref-confirmed = { $reference }: potwierdzona
dxcc-count-eqsl = Licz eQSL jako potwierdzenie
bandmap-no-freq = Częstotliwość nieznana: połącz radio albo wpisz częstotliwość w New QSO.
bandmap-no-band = Częstotliwość poza pasmami krótkofalarskimi.
bandmap-mode-all = Wszystkie emisje
bandmap-mode-cw = CW
bandmap-mode-digi = DIGI
bandmap-mode-phone = PHONE
bandmap-clear-old = Wyczyść starsze niż 15 min ({ $band })
bandmap-clear-all = Wyczyść wszystkie pasma

menu-entry-layout = Przełącz tryb Standard / Contest
menu-new-contest = Nowe zawody…

entry-duplicate = Duplikat

entry-exchange-received = Wymiana odebrana

entry-exchange-sent = Wymiana nadana

settings-tab-messages = Komunikaty
settings-tab-services = Serwisy
settings-service-enabled = Włączony
settings-service-login = Login
settings-service-password = Hasło
settings-qrz-subscription = Pełne dane (lokator, QTH) wymagają subskrypcji XML w QRZ.com. Bez niej QRZ.com podaje tylko część pól.
settings-eqsl-nickname = QTH Nickname
settings-eqsl-note = Login to znak konta eQSL; program wysyła tylko QSO z tym znakiem stacji. QTH Nickname podaj, gdy znak ma w eQSL kilka kont.
settings-clublog-token = Token API
settings-clublog-token-note = Token tworzysz w Club Log: Settings → API → Create token. Hasło konta nie jest potrzebne. Z tokenem testowym Club Log tylko sprawdza QSO i nic nie zapisuje, a OxiLog zostawia je jako „do wysłania”.
settings-clublog-calls-note = Każde QSO trafia do logu Club Log o swoim znaku stacji (z QSO albo z Profilu QSO). Każdy znak, także SP9ABC/P, musi być dodany do konta Club Log (Settings → Callsigns); QSO ze znakiem spoza konta Club Log odrzuci, a OxiLog zostawi je jako „do wysłania”.
settings-clublog-no-token = Brak tokenu API. Polecenia Club Log są niedostępne.
settings-clublog-changes-note = Poprawka znaku, czasu albo pasma w QSO już wysłanym do Club Log da tam nowe QSO, a stara wersja zostanie.

cw-message-label = Etykieta

cw-message-text = Treść komunikatu

cw-requires-mode = Nadawanie komunikatów wymaga emisji CW

cw-no-radio = Brak połączenia z radiem

cw-invalid-text = Komunikat CW jest pusty albo zawiera niedozwolony znak

cw-radio-unsupported = Radio odrzuciło polecenie CW

contest-select-title = Zawody
contest-new-title = Nowe zawody
contest-no-definitions = Skopiuj definicje zawodów do: { $path }
contest-new-profile = Nowy profil
contest-start = Rozpocznij
contest-cancel = Anuluj
contest-loading = Wczytywanie danych zawodów…
contest-ineligible = Pasmo, emisja lub kraj korespondenta nie spełnia reguł zawodów.
contest-missing-cty = Brak listy krajów DXCC. Program używa domyślnego wariantu wymiany.
contest-invalid-field = Sprawdź pole wymiany: { $field }
contest-multiplier = Nowy mnożnik: { $value }
contest-group-sent = Grupa nad.
contest-group-rcvd = Grupa odb.
contest-group-missing = { $group }: brak składnika „{ $field }”
contest-group-invalid = { $group }: niepoprawny składnik „{ $field }”
contest-group-extra = { $group }: więcej wartości, niż przewidują zawody
contest-group-ambiguous = { $group }: nie da się jednoznacznie podzielić wpisu na składniki; popraw wpis
contest-run = Run
contest-sp = S&P
contest-serial = Numer QSO
contest-region = Województwo / stan
contest-power = Moc
contest-itu-hq = Strefa ITU / HQ
contest-commune = Gmina (PGA)
contest-department = Departament
contest-uba-section = Sekcja UBA
contest-zone = Strefa CQ
contest-stx = Numer nadany
contest-srx = Numer odebrany

window-contest = Contest
contest-window-inactive = Brak aktywnych zawodów. Włącz tryb Contest, aby zobaczyć wynik.
contest-window-profile = Profil: { $profile }
contest-stat-qsos = QSO
contest-stat-dupes = Duplikaty
contest-stat-points = Punkty
contest-stat-mults = Mnożniki
contest-stat-score = Wynik
contest-score-na = —
contest-score-unavailable = Definicja zawodów nie zawiera reguł punktacji, więc punkty i wynik są niedostępne.
contest-score-incomplete = Wynik niepełny: brak danych do oceny { $count } QSO.
contest-rejected = Pominięte QSO niespełniające reguł zawodów: { $count }
contest-score-estimate = Szacunek z lokalnego logu, bez sprawdzenia przez organizatora.
contest-band = Pasmo
contest-whole = Całe zawody
contest-mult-list = Lista mnożników ({ $count })
contest-mult-country = Kraj
contest-mult-cont = Kontynent
contest-mult-itu = Strefa ITU
contest-mult-prefix = Prefiks
menu-theme = Wygląd
menu-theme-system = Systemowy
menu-theme-light = Jasny
menu-theme-dark = Ciemny

# WSJT-X (add-wsjt-x-udp)
settings-wsjtx-note = OxiLog odbiera komunikaty UDP z WSJT-X uruchomionego na tym komputerze: dekody trafiają do Clustera, a zalogowane QSO do otwartego logu.
settings-wsjtx-enabled = Odbieraj komunikaty WSJT-X
settings-wsjtx-port = Port UDP
settings-wsjtx-listening = Nasłuch na 127.0.0.1:{ $port }.
settings-wsjtx-starting = Uruchamianie nasłuchu…
settings-wsjtx-failed = Nie można nasłuchiwać na porcie { $port }: { $error }. Zmień port albo zamknij program, który go zajmuje.
wsjtx-no-log = WSJT-X przysłał zalogowane QSO, ale żaden log nie jest otwarty. QSO nie zostało zapisane.
wsjtx-save-failed = Nie zapisano QSO z WSJT-X: { $error }
msg-wsjtx-saved = Zapisano QSO z { $call } przesłane przez WSJT-X.
msg-wsjtx-duplicate = To QSO z WSJT-X jest już w logu.
error-log-changed = Log, do którego miały trafić dane, został w międzyczasie zamknięty albo zmieniony.

# Dziennik (add-app-log)
secret-reenter = Zapisanego hasła nie da się odszyfrować. Wpisz hasło ponownie.
service-offline = Łączenie z internetem jest wyłączone (Ustawienia → Ogólne)
service-disabled = serwis jest wyłączony w Ustawieniach
service-busy = trwa inne działanie tego serwisu
service-auth-rejected = serwis odrzucił dane logowania; popraw je w Ustawieniach
service-no-credentials = brak loginu albo hasła w Ustawieniach
service-network = błąd połączenia: { $error }
service-timeout = serwis nie odpowiedział w wyznaczonym czasie
service-server = błąd serwera (HTTP { $code })
service-tls = nie udało się nawiązać połączenia szyfrowanego: { $error }
service-protocol = nieczytelna odpowiedź serwisu: { $error }
service-rate-limited = przekroczony limit zapytań serwisu; spróbuj ponownie za { $seconds } s
service-rate-limited-later = przekroczony limit zapytań serwisu; spróbuj ponownie później
service-upload-done = { $service }: wysłano { $sent }, już obecne { $present }, odrzucone { $rejected }, pominięte (inny znak stacji) { $skipped }
service-download-done = { $service }: pobrano { $records } rekordów, potwierdzone QSO: { $confirmed }
service-lookup-found = { $service }: znaleziono znak
service-lookup-missing = { $service }: nie znaleziono znaku
service-failed = { $service }: działanie nieudane: { $reason }
service-nothing-to-upload = { $service }: brak QSO do wysłania (pominięte z innym znakiem stacji: { $skipped })
service-no-result = serwis nie podał wyniku dla tego QSO
service-log-closed = log zamknięty przed zapisem potwierdzeń
menu-service-upload = Wyślij oczekujące do { $service }
menu-service-download = Pobierz potwierdzenia z { $service }
report-upload-title = Raport wysyłki do { $service }
report-upload-sent = Wysłane: { $count }
report-upload-present = Już obecne w serwisie: { $count }
report-upload-rejected = Odrzucone: { $count }
report-upload-skipped = Pominięte (inny znak stacji): { $count }
report-upload-no-station = Pominięte (brak znaku stacji): { $count }
report-upload-not-sent = Niewysłane (wysyłka przerwana): { $count }
report-upload-unmatched = Brak lokalizacji stacji dla danych stacji z QSO (dodaj je w TQSL albo popraw profil stacji):
report-upload-unmatched-item = {"  "}{ $combination }: { $count } QSO
report-download-title = Potwierdzenia z { $service }
window-app-log = Dziennik
app-log-level = Pokaż od poziomu
app-log-empty = Brak wpisów.

## Okno Dyplomy (add-awards)
window-awards = Dyplomy
window-award-contacts = Łączności dyplomu
awards-no-log = Brak otwartego logu.
awards-no-cty = Lista krajów DXCC nie jest wczytana.
awards-my-call = Mój znak
awards-mix = Mix
awards-hide-unworked = Ukryj nierobione
awards-search = Szukaj
awards-dxcc-counts = Zrobione { $worked }, potwierdzone { $confirmed } z { $total }
awards-sota-counts = Szczyty { $refs }, asocjacje { $groups }, regiony { $regions }
awards-pota-counts = Parki { $refs }, programy { $groups }
awards-wwff-counts = Obszary { $refs }, programy { $groups }
awards-iota-counts = Wyspy { $refs }, kontynenty { $groups }
awards-ref-empty = Brak łączności z referencjami { $award }.
awards-col-prefix = Prefiks
awards-col-country = Kraj
awards-col-cont = Kont.
awards-col-total = Razem
awards-col-ref = Referencja
awards-col-qsos = QSO
awards-col-first = Pierwsza
awards-legend-cw = CW
awards-legend-data = Data
awards-legend-phone = Phone
awards-legend-confirmed = potwierdzone
awards-legend-worked = zrobione
awards-legend-none = brak
awards-col-zone = Strefa
awards-col-code = Kod
awards-col-continent = Kontynent
awards-col-state = Stan
awards-was-no-state = QSO z USA bez stanu: { $count }
awards-conf-lotw-card = Potwierdzenia: LoTW, karta
awards-conf-lotw-card-eqsl = Potwierdzenia: LoTW, karta, eQSL
awards-conf-not-required = Potwierdzenia: LoTW, karta (dyplom nie wymaga QSL)
awards-vucc-counts = Zrobione lokatory: { $worked }
awards-vucc-preliminary = Wynik wstępny: liczone są razem łączności ze wszystkich własnych QTH.
awards-vucc-incomplete = QSO do uzupełnienia (brak lokatora korespondenta albo własnego): { $count }
awards-vucc-col-category = Kategoria
awards-vucc-col-goal = Próg
awards-vucc-col-next = Następne wyróżnienie
awards-vucc-squares = Lokatory: { $category }
awards-vucc-empty = Brak zrobionych lokatorów w kategorii { $category }.
awards-vucc-failed = Nie udało się odczytać danych VUCC: { $error }

## Propagacja ADIF (add-vucc-award)
prop-AS = odbicie od samolotów
prop-AUE = zorza E
prop-AUR = zorza
prop-BS = rozproszenie wsteczne
prop-ECH = EchoLink
prop-EME = odbicie od Księżyca
prop-ES = sporadyczna warstwa E
prop-F2 = odbicie od warstwy F2
prop-FAI = nieregularności wzdłuż pola magnetycznego
prop-GWAVE = fala przyziemna
prop-INTERNET = przez internet
prop-ION = rozproszenie jonosferyczne
prop-IRL = IRLP
prop-LOS = bezpośrednia widoczność
prop-MS = odbicie od śladów meteorów
prop-RPT = przemiennik albo transponder naziemny lub atmosferyczny
prop-RS = rozproszenie na deszczu
prop-SAT = satelita
prop-TEP = transrównikowa
prop-TR = dukt troposferyczny
continent-AF = Afryka
continent-AS = Azja
continent-EU = Europa
continent-NA = Ameryka Północna
continent-OC = Oceania
continent-SA = Ameryka Południowa

menu-contest = Contest
cab-export = Eksportuj Cabrillo…
cab-profile = Profil QSO zgłoszenia
cab-category = Kategoria zgłoszenia
cab-choose-band = Wybierz…
cab-bands = Deklarowane pasma ({ $count })
cab-unsupported = Wybierz profil zawodów z definicją Cabrillo.
cab-count = Liczba QSO w profilu: { $count }
cab-save = Zapisz .log…
cab-invalid = Sprawdź pole zgłoszenia: { $field }
cab-success = Zapisano Cabrillo dla { $contest } ({ $count } QSO).
cab-io = Nie udało się zapisać Cabrillo: { $error }
cab-overlay-note = W SOAPBOX podaj datę pierwszej licencji dla ROOKIE lub rok urodzenia dla YOUTH.
cab-empty = Ten profil nie zawiera QSO do eksportu.

# LoTW (add-lotw-sync)
settings-lotw-login-note = Login i hasło do strony LoTW służą do pobierania potwierdzeń. Certyfikat i lokalizacje stacji przygotowuje się w programie TQSL; OxiLog podpisuje QSO zainstalowanym TQSL.
settings-lotw-tqsl-dir = Katalog TQSL
settings-lotw-tqsl-dir-auto = typowe miejsca instalacji
settings-lotw-tqsl-dir-pick = Wybierz…
settings-lotw-tqsl-dir-clear = Typowe miejsca
settings-lotw-checking = Sprawdzanie TQSL…
settings-lotw-tqsl-found = TQSL { $version }: { $path }
settings-lotw-locations = Lokalizacje stacji w TQSL
settings-lotw-locations-note = OxiLog dobiera lokalizację do każdego QSO według danych stacji z logu: znaku, lokatora, DXCC, stref CQ i ITU, IOTA oraz stanu i powiatu. Pole ustawione w lokalizacji musi mieć tę samą wartość w QSO.
settings-lotw-col-name = Nazwa
settings-lotw-col-state = Stan, powiat
settings-lotw-col-certificate = Certyfikat
settings-lotw-certificate-valid = ważny
settings-lotw-certificate-none = brak
settings-lotw-certificate-none-hint = bez ważnego certyfikatu z kluczem
settings-lotw-data-error = Nie udało się odczytać plików TQSL: { $error }
settings-lotw-key-password = Hasło klucza prywatnego
settings-lotw-key-password-note = Tylko gdy klucz certyfikatu w TQSL jest chroniony hasłem.
lotw-no-tqsl = Do wysyłki do LoTW potrzebny jest zainstalowany program TQSL (ARRL TrustedQSL). Zainstaluj go albo wskaż jego katalog. Wysyłka do LoTW jest niedostępna.
lotw-tqsl-not-in-dir = We wskazanym katalogu nie ma TQSL. Wysyłka do LoTW jest niedostępna.
lotw-tqsl-unusable = Nie da się użyć TQSL: { $error }. Jeśli zmieniono instalację TQSL, uruchom OxiLog ponownie. Wysyłka do LoTW jest niedostępna.
lotw-no-locations = TQSL nie ma lokalizacji stacji. Utwórz lokalizację stacji w TQSL. Wysyłka do LoTW jest niedostępna.
lotw-no-certificate = Żadna lokalizacja stacji w TQSL nie ma ważnego certyfikatu z kluczem. Certyfikat przygotowuje się w TQSL. Wysyłka do LoTW jest niedostępna.
lotw-reject-bad-date = nieczytelna data QSO
lotw-reject-date = data QSO poza okresem QSO certyfikatu lokalizacji ({ $ranges })
lotw-reject-ambiguous = pasuje kilka lokalizacji stacji TQSL: { $names }; zostaw w TQSL jedną albo uzupełnij w niej pole, którym się różnią
lotw-reject-no-certificate = lokalizacja stacji „{ $name }” nie ma ważnego certyfikatu z kluczem
lotw-file-rejected = LoTW odrzucił plik: { $message }
lotw-reject-tqsl = TQSL nie podpisał QSO: { $reason }
lotw-reject-tqsl-unknown = TQSL nie podpisał QSO i nie podał przyczyny
lotw-reject-sat-no-name = propagacja SAT bez nazwy satelity; uzupełnij ją w Edycji QSO
lotw-reject-sat-no-mode = nazwa satelity bez propagacji SAT; ustaw propagację albo usuń nazwę w Edycji QSO
service-key-password = brak albo błędne hasło klucza prywatnego certyfikatu
service-signing = błąd podpisu w TQSL: { $error }

# Synchronizacja logów (add-log-sync-network)
sync-error-connection = Brak połączenia z drugim komputerem ({ $error }). Sprawdź, czy log jest tam nadal udostępniony i czy port się nie zmienił.
sync-error-version = Dane drugiego programu mają inną budowę. Zainstaluj na obu komputerach tę samą wersję OxiLog (tutaj { $ours }, na drugim komputerze { $theirs }).
sync-version-unknown = nieznana
sync-error-closed = Ten log nie jest już udostępniony.
sync-error-rejected = Drugi program odrzucił dane: { $error }
menu-sync = Synchronizacja
menu-share-log = Udostępnij log
menu-network-logs = Logi w sieci…
status-sharing = Log udostępniony w sieci
status-sharing-hint = Pokaż adres
sync-share-title = Udostępnianie logu
sync-share-log = Log: { $log }
sync-share-starting = Uruchamianie…
sync-share-address = Adres do wpisania na drugim komputerze, jeśli log nie pojawi się tam sam:
sync-share-no-address = Ten komputer nie jest połączony z żadną siecią.
sync-share-no-discovery = Wykrywanie w sieci nie działa. Na drugim komputerze wpisz adres ręcznie.
sync-share-warning = Każdy w tej sieci może pobrać ten log bez hasła.
sync-share-stop = Zakończ udostępnianie
sync-share-failed = Nie udało się udostępnić logu: { $error }
sync-logs-title = Logi w sieci
sync-list-searching = Szukam udostępnionych logów…
sync-list-empty = Na drugim komputerze wybierz Synchronizacja → Udostępnij log. Oba komputery muszą być w tej samej sieci. Jeśli log się nie pojawi, wpisz jego adres albo sprawdź zaporę i zgodę systemu na dostęp do sieci lokalnej.
sync-list-no-discovery = Wykrywanie w sieci nie działa. Wpisz adres ręcznie.
sync-list-version = inna wersja programu (tutaj { $ours }, tam { $theirs })
sync-address = Adres
sync-address-invalid = Podaj adres IP albo nazwę komputera i port, np. 192.168.1.20:51234.
sync-own-log = To log udostępniony przez ten program.
sync-connect = Połącz
sync-download = Pobierz log
sync-send-profiles = Wyślij profile…
sync-connecting = Łączenie…
sync-downloading = Pobieranie logu…
sync-importing = Zapisywanie w logu…
sync-sending = Wysyłanie profili…
sync-send-choose = Profile QSO do wysłania:
sync-send-hint = Wysłane profile są na drugim komputerze zablokowane, żeby nikt ich tam nie zmienił przez pomyłkę.
sync-send = Wyślij
sync-back = Wróć
sync-approval-import = Pobranie logu utworzy w tym logu dodatkowe Profile QSO. Bez zgody nic nie zostanie zapisane.
sync-approval-send = Wysłanie utworzy na drugim komputerze dodatkowe Profile QSO. Bez zgody nic nie zostanie zapisane.
sync-approve = Utwórz i kontynuuj
sync-question-copy = „{ $name }” ma na drugim komputerze inne dane. Powstanie kopia, a nowe QSO trafią do niej:
sync-question-duplicate = „{ $name }”: taki sam profil już istnieje, ale jest osobnym profilem. Powstanie drugi o tych samych danych.
sync-difference = { $field }: w tym logu { $master }, na drugim komputerze { $slave }
sync-differ = Nie wysłano żadnego profilu, bo na drugim komputerze są profile o innych danych:
sync-differ-profile = „{ $name }”
sync-differ-hint = Popraw profil na drugim komputerze albo załóż tam nowy log.
sync-sent-created = Utworzone profile: { $count }
sync-sent-present = Profile, które już tam były: { $count }
sync-report-title = Pobranie logu
sync-report-new = Nowe QSO: { $count }
sync-report-already = Pobrane wcześniej: { $count }
sync-report-profiles = Utworzone profile: { $count }
sync-report-double = Zalogowane na obu komputerach, pominięte: { $count }
sync-report-double-item = zalogowane na obu komputerach: { $call } { $band } { $mode } { $time }, w tym logu { $master }
sync-report-mismatched-item = QSO { $call } { $time } ma w tym logu inne dane: { $differences }
sync-report-mismatched = Pobrane wcześniej, teraz z innymi danymi, bez zmian w tym logu: { $count }

menu-qsl = QSL
menu-print-cards = Drukuj karty…
window-qsl-print = Drukuj karty QSL
qsl-print-via = Droga
qsl-print-via-all = wszystkie
qsl-print-col-call = Znak
qsl-print-col-qsos = QSO
qsl-print-col-manager = Manager
qsl-print-col-station = Stacja
qsl-print-empty = Kolejka jest pusta. Kartę dodaje się w Edycji QSO, wybierając stan karty „w kolejce do druku”.
qsl-print-none = W kolejce nie ma kart z tą drogą.
qsl-print-counts = Wybrane QSO: { $qsos }, naklejki: { $labels }, strony: { $pages }
qsl-print-qr = Kod QR
qsl-print-no-code = Naklejki bez kodu QR, bo się nie mieści: { $labels }
qsl-print-label-of = Naklejka { $number } z { $count }
qsl-print-previous = Poprzednia
qsl-print-next = Następna
qsl-print-format = Arkusz
qsl-print-format-custom = Własny (A4)
qsl-print-width = Szerokość (mm)
qsl-print-height = Wysokość (mm)
qsl-print-cols = Kolumny
qsl-print-rows = Wiersze
qsl-print-left = Lewy margines (mm)
qsl-print-top = Górny margines (mm)
qsl-print-step-x = Krok w poziomie (mm)
qsl-print-step-y = Krok w pionie (mm)
qsl-print-offset-x = Przesuń w prawo (mm)
qsl-print-offset-y = Przesuń w dół (mm)
qsl-print-start = Kliknij pierwszą wolną naklejkę na arkuszu.
qsl-print-print = Drukuj…
qsl-print-test = Strona próbna
qsl-print-reminder = W podglądzie PDF wybierz papier A4 i skalę 100% (rzeczywisty rozmiar).
qsl-print-ask = Czy oznaczyć wydrukowane karty jako wysłane? QSO: { $count }
qsl-print-mark = Oznacz jako wysłane
qsl-print-keep = Zostaw w kolejce
qsl-print-failed = Drukowanie nie powiodło się: { $error }
qsl-print-mark-failed = Nie udało się oznaczyć kart: { $error }
qsl-print-bad-number = Wpisz liczbę w polu „{ $field }”.
qsl-print-bad-offset = Przesunięcie musi mieć od -20 do 20 mm.
qsl-print-too-small = Naklejka musi mieć co najmniej 40 × 20 mm.
qsl-print-too-wide = Naklejki nie mieszczą się na szerokość strony A4.
qsl-print-too-high = Naklejki nie mieszczą się na wysokość strony A4.
qsl-print-overlap = Naklejki nachodzą na siebie: krok jest mniejszy niż rozmiar naklejki.

## Połączenie z logiem PostgreSQL

pg-create-title = Nowy log w PostgreSQL
pg-open-title = Log w PostgreSQL
pg-create-hint = Log powstanie w pustej bazie. Bazę i konto zakłada administrator serwera.
pg-open-hint = Podaj bazę, w której jest log.
pg-host = Serwer
pg-port = Port
pg-database = Baza
pg-user = Użytkownik
pg-password = Hasło
pg-tls = Szyfrowanie
pg-tls-verify = Szyfrowane, sprawdzony certyfikat serwera
pg-tls-encrypt = Szyfrowane, bez sprawdzenia certyfikatu
pg-tls-off = Nieszyfrowane (hasło i log można podsłuchać)
pg-check = Sprawdź połączenie
pg-create = Utwórz log
pg-open = Otwórz log
pg-busy = Łączenie z serwerem…
pg-connecting = Łączenie z { $log }…
pg-missing-host = Podaj adres serwera.
pg-bad-port = Port to liczba od 1 do 65535.
pg-missing-database = Podaj nazwę bazy.
pg-missing-user = Podaj użytkownika.
pg-state-empty = Połączenie działa. Baza jest pusta: można w niej utworzyć log.
pg-state-log = Połączenie działa. Baza zawiera log OxiLog: można go otworzyć.
pg-password-unreadable = Nie można odczytać zapisanego hasła do logu { $log }. Otwórz log z PostgreSQL i wpisz hasło ponownie.
