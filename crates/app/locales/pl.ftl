# HLog: polskie teksty interfejsu.
# Klucze po angielsku; ten sam zestaw kluczy co w en.ftl.

## Menu natywne i menu w oknie

menu-log = Log
menu-new-log = Nowy log…
menu-open-log = Otwórz log…
menu-log-info = Informacje o logu
menu-close-log = Zamknij log
menu-operator = Operator
menu-change-operator = Zmień operatora…
menu-settings = Ustawienia
menu-about = O programie HLog
menu-hide = Ukryj HLog
menu-hide-others = Ukryj pozostałe
menu-show-all = Pokaż wszystkie
menu-quit = Zakończ HLog
menu-window = Okno
menu-separate-windows = Osobne okna
menu-settings-mac = Ustawienia…

## Tytuły okien

window-new-qso = New QSO
window-log = Log
window-last-qso = Last QSO
window-map = Mapa
map-name = Mapa świata
map-me = Moja stacja ({ $profile }): { $position }
map-me-unknown = Pozycja stacji nieznana: ustaw lokator albo współrzędne w aktywnym Profilu QSO.
map-dx = Korespondent: { $grid } ({ $position })
map-dx-none = Wpisz lokator korespondenta w New QSO, żeby zobaczyć go na mapie.
map-path = Azymut { $azimuth }°, odległość { $distance } km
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
value-none = — brak —

## Backendy logu

backend-sqlite = SQLite (log samodzielny)
backend-postgres = PostgreSQL (log rozproszony)

## Ustawienia

settings-title = Ustawienia
settings-local-note = Ustawienia tej kopii programu (nie są zapisywane w logu).
settings-multi-op = Multi-op: wymagaj wyboru operatora

settings-tab-profiles = Profile QSO
settings-tab-station = Stanowisko
settings-tab-general = Ogólne
settings-profiles-need-log = Profile QSO wymagają otwartego logu. Najpierw otwórz albo utwórz log.
settings-station-name = Nazwa stanowiska
settings-station-name-hint = np. RUN1
settings-station-name-note = Pokazywana w pasku stanu. Zapisywana tylko w tej kopii programu, nie w logu.
settings-station-name-too-long = Nazwa stanowiska może mieć najwyżej { $max } znaków. Nie została zapisana.
settings-language = Język
settings-window-mode = Tryb okien
settings-mode-single = Jedno okno (podokna wewnątrz okna głównego)
settings-mode-multi = Osobne okna
settings-mode-multi-a11y = W trybie osobnych okien czytnik ekranu (VoiceOver) widzi tylko okno główne New QSO. Z czytnikiem ekranu używaj trybu jednego okna.

## Ekran startowy i pliki logu

start-new-log = Nowy log
start-choose-backend = Wybierz backend logu. Backendu nie można później zmienić.
start-backend-later = Dostępny w kolejnej wersji programu.
start-create-log = Utwórz log…
start-existing-log = Istniejący log
start-last-missing = Nie znaleziono ostatnio używanego logu: { $path }. Wybierz albo utwórz log.
start-no-log-yet = Ta kopia programu nie pracowała jeszcze z żadnym logiem. Utwórz nowy albo otwórz istniejący.
start-open-failed = Nie udało się otworzyć logu: { $error }
start-open-last = Otwórz ostatni: { $path }
file-filter = Log HLog (SQLite)

## Informacje o logu

log-info-title = Informacje o logu
log-info-backend = Backend:
log-info-file = Plik:
log-info-created = Utworzony:
log-info-id = Identyfikator:

## Profile QSO

profiles-new = Nowy Profil QSO…
profiles-active-radio = Aktywny Profil QSO: { $name }
profiles-active-hint = Aktywny Profil QSO
profiles-locked = Profil zablokowany
profiles-create-first = Utwórz pierwszy Profil QSO, żeby zapisywać QSO.
profiles-choose-active = Wybierz aktywny Profil QSO.
profile-editor-title = Profil QSO
profile-editor-new-title = Nowy Profil QSO
profile-editor-locked = 🔒 Profil zablokowany: pola są tylko do odczytu.
profile-lock = Zablokuj
profile-unlock = Zdejmij blokadę
profile-restore = Przywróć dane z profilu w QSO…
profile-delete = Usuń profil…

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

## Wpis QSO

entry-freq = Częst. [kHz]
entry-profile = Profil QSO
entry-no-profile = — brak —
entry-no-profile-hint = Brak aktywnego Profilu QSO: wybierz go z listy albo w Ustawieniach.
entry-choose-profile = Profile QSO w Ustawieniach…
entry-rst-sent = RST nad.
entry-rst-rcvd = RST odb.
entry-save = Zapisz (Enter)
entry-station = Dane stacji w tym QSO
entry-station-hint = Puste pole dziedziczy wartość z aktywnego Profilu QSO (szary tekst). Wpisana wartość nadpisuje ją tylko w tym QSO.

## Tabela i podgląd QSO

col-time-utc = Czas UTC
col-khz = kHz
col-rst-sent = RST n.
col-rst-rcvd = RST o.
col-operator = Operator
col-sota = SOTA
col-pota = POTA
col-grid = Lokator
col-my-grid = Lok. stacji
col-profile = Profil QSO
col-sort-hint = Kliknij, żeby sortować; ponowne kliknięcie odwraca kierunek.
filter-search = Szukaj
filter-search-hint = fragment znaku
filter-all = wszystkie
filter-no-profile = — bez profilu —
filter-date-from = Od
filter-date-to = do
filter-date-hint = RRRR-MM-DD
filter-clear = Wyczyść filtry
filter-of-total = z { $total }
edit-loading = Wczytywanie…
edit-save = Zapisz zmiany
edit-cancel = Anuluj
edit-station-hint = Dane stacji: puste pole dziedziczy wartość z Profilu QSO (szary tekst); ↺ cofa nadpisanie.
msg-qso-edited = Zapisano zmiany QSO z { $call }.
panel-filters = Filtry

## Wiersze pól stacji

field-overridden-hint = Wartość nadpisana w tym QSO
field-inherited-hint = Wartość dziedziczona z Profilu QSO
field-undo = Cofnij nadpisanie (dziedzicz z profilu)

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
field-qso_time = Czas UTC
field-station_call = Znak stacji
field-my_grid = Lokator
field-my_city = QTH
field-my_dxcc = DXCC
field-my_cq_zone = Strefa CQ
field-my_itu_zone = Strefa ITU
field-my_state = Województwo
field-my_cnty = Powiat
field-my_lat = Szerokość geograficzna
field-my_lon = Długość geograficzna
field-my_altitude = Wysokość n.p.m. [m]
field-my_sota_ref = Referencja SOTA
field-my_pota_ref = Referencja POTA
field-my_wwff_ref = Referencja WWFF
field-my_iota = Referencja IOTA
field-my_sig = Inny program dyplomowy
field-my_sig_info = Referencja innego programu
field-my_rig = Sprzęt
field-my_antenna = Antena
field-tx_pwr = Moc [W]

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
error-no-profile-to-inherit = Pole „{ $field }”: QSO nie jest powiązane z Profilem QSO.
error-not-a-grid = Pole „{ $field }”: wpisz lokator Maidenhead o długości 2, 4, 6 albo 8 znaków, np. JO90AB.
error-not-a-utc-time = Pole „{ $field }”: wpisz czas UTC w formacie RRRR-MM-DDTGG:MM:SSZ.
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
error-db = Błąd bazy danych: { $detail }

## Liczba łączności (licznik okna Log)

qso-count = { $count ->
    [one] { $count } łączność
   *[other] { $count } łączności
}
