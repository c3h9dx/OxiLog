# OxiLog: English interface texts (fallback language).
# Keys are in English; pl.ftl must have the same set of keys.

## Native and in-window menu

menu-log = Log
menu-new-log = New log…
menu-open-log = Open log…
menu-log-info = Log information
menu-close-log = Close log
menu-recalc-dxcc = Recalculate DXCC
menu-import-qsl = Import confirmations…
menu-import-adif = Import ADIF…
menu-export-adif = Export ADIF…
adif-import-title = ADIF import
adif-import-file = File: { $file }
adif-import-reading = Reading the file…
adif-import-records = Records in the file: { $count }
adif-import-profile = QSO Profile of the imported contacts
adif-import-hint = Station data from the file (e.g. STATION_CALLSIGN, MY_GRIDSQUARE, TX_PWR) replaces the Profile values in these QSOs. Back up the log file before a large import.
adif-import-start = Import
adif-import-running = Importing: { $done } of { $total } QSOs…
adif-not-adif = The file is not an ADIF file.
adif-import-failed = The import failed, the log was not changed: { $error }
msg-adif-imported = ADIF import finished: imported QSOs: { $count }.
adif-report-records = Records in the file: { $count }
adif-report-imported = Imported QSOs: { $count }
adif-report-duplicates = Duplicates (skipped): { $count }
adif-report-rejected = Rejected records: { $count }
adif-report-rejected-line = record { $number }: { $reason }
adif-report-extra = Fields kept in QSOs as additional fields:
adif-report-no-extra = Additional fields: none
adif-reject-no-call = no callsign
adif-reject-no-time = missing or invalid date and time
adif-reject-no-band = no band and no frequency
adif-reject-no-mode = no mode
adif-reject-invalid = invalid field “{ $field }”
adif-export-title = ADIF export
adif-export-all = Whole log ({ $count } QSOs)
adif-export-visible = Visible in the Log window ({ $count } QSOs)
adif-export-start = Export…
adif-export-running = Exporting: { $done } of { $total } QSOs…
msg-adif-exported = Exported QSOs: { $count } to file { $path }.
import-qsl-title = Import confirmations
import-qsl-hint = Choose the kind of ADIF file downloaded from the service. The import changes only confirmations of that kind and adds no QSOs.
import-qsl-lotw = LoTW…
import-qsl-eqsl = eQSL…
msg-qsl-import-running = Importing confirmations…
msg-qsl-import-done = Import finished: confirmed QSOs: { $count }.
report-qsl-title = Confirmation import
report-qsl-records = Records in the file: { $count }
report-qsl-confirmed = Confirmed QSOs: { $count }
report-qsl-already = Already confirmed: { $count }
report-qsl-not-confirmations = Records without a confirmation (skipped): { $count }
report-qsl-unmatched = Records without a matching QSO: { $count }
report-qsl-more = … and { $count } more
error-not-adif = The file is not an ADIF file. The log was not changed.
error-read-file = Cannot read file { $path }: { $detail }
dxcc-unavailable = The DXCC entity list is not available (no downloaded copy). Check the internet connection and the “Connect to the internet” setting.
msg-dxcc-recalc-running = Recalculating DXCC…
msg-dxcc-recalc-done = DXCC recalculation finished.
report-dxcc-title = DXCC recalculation
report-dxcc-filled = QSOs filled in: { $count }
report-dxcc-unassigned = QSOs without an entity (e.g. /MM, /AM): { $count }
report-close = Close
menu-operator = Operator
menu-awards = Awards
menu-change-operator = Change operator…
menu-settings = Settings
menu-help = Help
about-version = Version { $version }
about-open-failed = Cannot open { $url } in the browser: { $error }
menu-about = About OxiLog
menu-hide = Hide OxiLog
menu-hide-others = Hide Others
menu-show-all = Show All
menu-quit = Quit OxiLog
menu-window = Window
menu-separate-windows = Separate windows
menu-settings-mac = Settings…

## Window titles

window-new-qso = New QSO
window-log = Log
window-last-qso = Last QSO
window-map = Map
map-name = World map
map-path = { $azimuth }° · { $distance } km
map-space-weather = K { $kp } · SFI { $sfi }
map-space-weather-stale = K { $kp } · SFI { $sfi } · stale
window-edit-qso = Edit QSO
last-qso-empty = Type a call in New QSO to see earlier QSOs with that station.

## Panel names for screen readers

panel-menu = Menu
panel-status = Status bar
panel-start = Open a log
panel-entry = QSO entry
panel-qso-list = QSO list
panel-workspace = Workspace

## Status bar

status-backend = Backend: { $backend }
status-profile = QSO Profile: { $profile }
status-operator = Operator: { $operator }
status-multi-op = multi-op
status-station = Station: { $station }
status-qso-count = QSO: { $count }
status-rig = Rig: { $freq } kHz
status-rig-none = Rig: not connected
value-none = — none —

## Log backends

backend-sqlite = SQLite (standalone log)
backend-postgres = PostgreSQL (distributed log)

## Settings

settings-title = Settings
settings-local-note = Settings of this copy of the program (not stored in the log).
settings-multi-op = Multi-op: require choosing an operator
settings-internet = Internet
settings-internet-connect = Connect to the internet
settings-internet-note = Data downloads (K index and SFI, DXCC entity lists) and connections to online services. Data downloads send no callsign, locator or other log data.

settings-tab-profiles = QSO Profiles
settings-tab-station = Station
settings-tab-general = General
settings-tab-radio = Radio
settings-rig-enabled = Rig control (Hamlib rigctld)
settings-rig-note = The program connects to a running rigctld and reads the rig frequency and mode. It does not start rigctld itself.
settings-rig-host = rigctld address
settings-rig-port = Port
settings-rig-port-invalid = The port must be a number from 1 to 65535.
settings-rig-poll = Read every [ms]
settings-rig-poll-invalid = The read interval must be a number from { $min } to { $max } ms.
settings-profiles-need-log = QSO Profiles require an open log. Open or create a log first.
settings-station-name = Station name
settings-station-name-hint = e.g. RUN1
settings-station-name-note = Shown in the status bar. Stored only in this copy of the program, not in the log.
settings-station-name-too-long = The station name can have at most { $max } characters. It was not saved.
settings-language = Language
settings-window-mode = Window mode
settings-mode-single = Single window (frames side by side in the main window)
frames-empty = All frames are closed. Open them from the Window menu.
settings-save-failed = Could not save the settings: { $error }
settings-mode-multi = Separate windows

## Start screen and log files

start-new-log = New log
start-choose-backend = Choose the log backend. It cannot be changed later.
start-backend-later = Available in a future version of the program.
start-create-log = Create log…
start-existing-log = Existing log
start-last-missing = The last used log was not found: { $path }. Choose or create a log.
start-no-log-yet = This copy of the program has not used any log yet. Create a new one or open an existing one.
start-open-failed = Could not open the log: { $error }
start-open-last = Open last: { $path }
file-filter = OxiLog log (SQLite)

## Log information

log-info-title = Log information
log-info-backend = Backend:
log-info-file = File:
log-info-created = Created:
log-info-id = Identifier:

## QSO Profiles

profiles-new = New QSO Profile…
profiles-active-radio = Active QSO Profile: { $name }
profiles-active-hint = Active QSO Profile
profiles-locked = Profile locked
profiles-create-first = Create the first QSO Profile to log QSOs.
profiles-choose-active = Choose the active QSO Profile.
profile-editor-title = QSO Profile
profile-editor-new-title = New QSO Profile
profile-editor-locked = 🔒 Profile locked: fields are read-only.
profile-lock = Lock
profile-unlock = Unlock
profile-restore = Restore profile data in QSOs…
profile-delete = Delete profile…

## Deleting a profile and confirmations

delete-title = Delete QSO Profile “{ $name }”
delete-linked = { $count ->
    [one] { $count } QSO is linked to the profile.
   *[other] { $count } QSOs are linked to the profile.
}
delete-with-qsos = Delete the profile together with its QSOs…
delete-keep-qsos = Delete the profile, keep QSOs with their station data
confirm-title = Confirm change
confirm-edit-profile = Changing QSO Profile “{ $name }” will change station data in { $count } linked QSOs that inherit the changed fields. QSOs with overridden values stay unchanged.
confirm-restore = Station field overrides will be removed in { $count } QSOs of profile “{ $name }”. These QSOs will take data from the profile again.
confirm-delete-with-qsos = QSO Profile “{ $name }” will be deleted together with { $count } QSOs. This cannot be undone.

## Common buttons

button-save = Save
button-cancel = Cancel
button-confirm = Confirm

## QSO entry

entry-profile = QSO Profile
entry-no-profile = — none —
entry-no-profile-hint = No active QSO Profile: choose one from the list or in Settings.
entry-choose-profile = QSO Profiles in Settings…
entry-freq = Freq. [kHz]
entry-azimuth = Az { $azimuth }°
entry-rst-sent = RST sent
entry-rst-rcvd = RST rcvd
entry-save = Save (Enter)
entry-station = Station data for this QSO
entry-station-hint = An empty field inherits the value from the active QSO Profile (grey text). A typed value overrides it in this QSO only.

## QSO table

col-time-utc = UTC time
col-khz = kHz
col-rst-sent = RST s.
col-rst-rcvd = RST r.
col-operator = Operator
col-sota = SOTA
col-pota = POTA
col-grid = Grid
col-my-grid = My grid
col-profile = QSO Profile
col-sort-hint = Click to sort; click again to reverse the order.
filter-search = Search
filter-search-hint = part of a call
filter-all = all
filter-no-profile = — no profile —
filter-date-from = From
filter-date-to = to
filter-date-hint = YYYY-MM-DD
filter-clear = Clear filters
filter-of-total = of { $total }
edit-loading = Loading…
edit-save = Save changes
edit-cancel = Cancel
edit-delete = Delete QSO
edit-delete-confirm = Delete the QSO with { $call }?
edit-station-hint = Station data: an empty field inherits the QSO Profile value (grey text); ↺ removes the override.
edit-dxcc-hint = DXCC entity of the other station, set when saving; a manual correction is not changed by recalculation.
edit-qsl-hint = Received confirmations; an empty date means today.
edit-qsl-rcvd = received
edit-qsl-date-hint = YYYY-MM-DD
edit-upload-hint = Upload to online services; for “uploaded”, an empty date means today.
sent-pending = to upload
sent-sent = uploaded
sent-excluded = do not upload
sent-modified = changed after upload
field-lotw_qslsdate = LoTW upload
field-eqsl_qslsdate = eQSL upload
field-clublog_qso_upload_date = Club Log upload
msg-clublog-modified = QSO with { $call } at { $time } UTC was changed after upload to Club Log
msg-qso-edited = Saved changes to the QSO with { $call }.
msg-qso-deleted = Deleted QSO.
panel-filters = Filters

## Station field rows

field-overridden-hint = Value overridden in this QSO
field-inherited-hint = Value inherited from the QSO Profile
field-undo = Undo override (inherit from the profile)

## Operator

operator-title = Choose operator
operator-current = Current: { $operator }
operator-none = No operator
operator-new-call = New call:
operator-hint = e.g. SP9XYZ
operator-choose = Choose
operator-multi-op-required = Multi-op: an operator is required.

## Messages

msg-log-opened = Opened log { $path }
msg-log-closed = Log closed.
msg-profile-saved = QSO Profile saved (changed QSOs: { $count }).
msg-profile-restored = Restored profile data in { $count } QSOs.
msg-profile-deleted-with-qsos = Deleted the profile and { $count } QSOs.
msg-profile-deleted-keep-qsos = Deleted the profile; kept { $count } QSOs.

## Field names (core field ids and station field columns)

field-profile_name = Name
field-call = Call
field-freq_hz = Frequency
field-band_or_freq = Band or frequency
field-band = Band
field-mode = Mode
field-grid = Their locator
field-sota_ref = Their SOTA
field-pota_ref = Their POTA
field-wwff_ref = Their WWFF
field-iota = Their IOTA
field-dxcc = DXCC entity (number)
field-country = Entity name
field-cont = Continent
field-cqz = CQ zone
field-ituz = ITU zone
field-lotw_qslrdate = LoTW
field-eqsl_qslrdate = eQSL
field-qslrdate = QSL card
field-qso_time = UTC time
field-station_call = Station call
field-my_grid = Locator
field-my_city = QTH
field-my_dxcc = DXCC
field-my_cq_zone = CQ zone
field-my_itu_zone = ITU zone
field-my_state = State / province
field-my_cnty = County
field-my_lat = Latitude
field-my_lon = Longitude
field-my_altitude = Altitude [m]
field-my_sota_ref = SOTA reference
field-my_pota_ref = POTA reference
field-my_wwff_ref = WWFF reference
field-my_iota = IOTA reference
field-my_sig = Other award program
field-my_sig_info = Other program reference
field-my_rig = Rig
field-my_antenna = Antenna
field-tx_pwr = Power [W]
field-contest_id = Contest ID

## Errors

error-integer = Field “{ $field }”: enter a whole number.
error-number = Field “{ $field }”: enter a number.
error-freq = Frequency: enter a number of kHz, e.g. 14025.
error-schema-too-new = The log has a newer schema version ({ $found }) than this program supports ({ $known }). Update the program to work with this log.
error-not-a-log = The file is not a log of this program.
error-log-exists = File { $path } already exists. Choose another name for the new log.
error-log-not-found = Log file { $path } not found.
error-required = Field “{ $field }”: the field is required.
error-not-positive = Field “{ $field }”: must be greater than zero.
error-no-profile-to-inherit = Field “{ $field }”: the QSO is not linked to a QSO Profile.
error-not-a-grid = Field “{ $field }”: enter a Maidenhead locator of 2, 4, 6 or 8 characters, e.g. JO90AB.
error-not-a-reference = Field “{ $field }”: invalid reference format, e.g. { $example }.
error-not-a-utc-time = Field “{ $field }”: enter a UTC time in the format YYYY-MM-DDTHH:MM:SSZ.
error-out-of-range = Field “{ $field }”: value out of the allowed range.
error-not-a-date = Field “{ $field }”: enter a date in the format YYYY-MM-DD.
error-unknown-field = Unknown station field: { $field }
error-wrong-type = Wrong value type for field “{ $field }”.
error-profile-not-found = QSO Profile not found.
error-qso-not-found = QSO not found.
error-profile-locked = The QSO Profile is locked. Unlock it to change or delete it.
error-needs-confirmation = The change affects { $count } QSOs and needs confirmation.
error-no-active-profile = Choose the active QSO Profile before logging a QSO.
error-operator-not-chosen = Choose an operator before logging a QSO.
error-operator-required = An operator is required when multi-op is on.
error-no-log-open = No log is open.
error-corrupt = Corrupt data in the log: { $detail }
error-io = File error: { $detail }
error-db = Database error: { $detail }

## Plural test message (Log window counter)

qso-count = { $count ->
    [one] { $count } QSO
   *[other] { $count } QSOs
}

## DX Cluster (add-dx-cluster)
window-cluster = Cluster
settings-tab-cluster = Cluster
cluster-status-off = disconnected
cluster-status-connecting = connecting…
cluster-status-connected = connected
cluster-status-disconnected = connection lost, retrying
cluster-filter-all = All bands
cluster-filter-current = Current band
cluster-filter-selected = Selected bands
cluster-console = Console
cluster-send = Send
cluster-empty = No spots.
cluster-col-time = UTC
cluster-col-dx = DX
cluster-col-spotter = Spotter
cluster-col-comment = Comment
cluster-col-server = Server
cluster-no-server = Add a server on the Cluster tab in Settings.
cluster-no-login = { $server }: no login call. Enter the server login call on the Cluster tab in Settings or choose an active QSO Profile.
settings-cluster-on-start = Connect to this server when the program starts
settings-cluster-note = The server gets the login call or, when it is empty, the station call of the active QSO Profile.
settings-cluster-add = Add server
settings-cluster-remove = Remove server
settings-cluster-name = Name
settings-cluster-host = Address
settings-cluster-login = Login call
settings-cluster-login-hint = profile call
settings-cluster-new = New server

## Band Map (add-band-map)
window-band-map = Band Map
window-dxcc = DXCC
dxcc-enter-call = Enter a callsign in New QSO.
dxcc-source = Entity list: { $source }
dxcc-source-missing = Entity list: { $source } – not available in this mode (no valid copy)
dxcc-no-entity = { $call }: callsign without a DXCC entity (e.g. /MM, /AM or an unknown prefix).
dxcc-details = Prefix { $prefix } · { $cont } · CQ { $cqz } · ITU { $ituz }
dxcc-match-exact = Country Files: full call { $key }
dxcc-match-exact-part = Country Files: full call { $key } from a part of the portable call
dxcc-match-prefix = Country Files: prefix { $key }
dxcc-match-prefix-part = Country Files: prefix { $key } from part { $part } of the portable call
dxcc-match-prefix-part-same = Country Files: prefix { $key } from a part of the portable call
dxcc-match-by-prefix = ; prefix { $prefix } alone points to: { $name }
dxcc-loading = Loading DXCC status…
dxcc-new-entity = New entity
dxcc-new-band = New band for entity
dxcc-new-mode = New mode for entity
dxcc-new-zone = New CQ zone
dxcc-group-cw = CW
dxcc-group-phone = Phone
dxcc-group-digital = Digital
dxcc-legend = · no QSO   ○ worked   ◉ confirmed (LoTW or card)
dxcc-ref-new = { $reference }: new reference
dxcc-ref-worked = { $reference }: worked, not confirmed
dxcc-ref-confirmed = { $reference }: confirmed
dxcc-count-eqsl = Count eQSL as confirmation
bandmap-no-freq = Frequency unknown: connect the radio or enter a frequency in New QSO.
bandmap-no-band = Frequency outside the amateur bands.

menu-entry-layout = Switch Standard / Contest mode

entry-duplicate = Duplicate

entry-exchange-received = Received exchange

entry-exchange-sent = Sent exchange

settings-tab-messages = Messages

cw-message-label = Label

cw-message-text = Message text

cw-requires-mode = Messages require CW mode

cw-no-radio = Radio is disconnected

cw-invalid-text = The CW message is empty or contains an unsupported character

cw-radio-unsupported = The radio rejected the CW command

contest-select-title = Contest
contest-no-definitions = Copy contest definitions to: { $path }
contest-new-profile = New profile
contest-start = Start
contest-cancel = Cancel
contest-loading = Loading contest data…
contest-ineligible = The band, mode or contacted country is outside the contest rules.
contest-missing-cty = The DXCC list is unavailable. The default exchange is in use.
contest-invalid-field = Check exchange field: { $field }
contest-multiplier = New multiplier: { $value }
contest-serial = QSO number
contest-region = Province / state
contest-power = Power
contest-itu-hq = ITU zone / HQ
contest-zone = CQ zone
contest-stx = Sent serial
contest-srx = Received serial

window-contest = Contest
contest-window-inactive = No active contest. Switch to Contest mode to see the score.
contest-window-profile = Profile: { $profile }
contest-stat-qsos = QSOs
contest-stat-dupes = Dupes
contest-stat-points = Points
contest-stat-mults = Multipliers
contest-stat-score = Score
contest-score-na = —
contest-score-unavailable = The contest definition has no scoring rules, so points and score are not available.
contest-score-incomplete = Incomplete score: missing data to score { $count } QSOs.
contest-rejected = Skipped QSOs that do not meet the contest rules: { $count }
contest-score-estimate = Estimate from the local log, not checked by the organizer.
contest-band = Band
contest-whole = Whole contest
contest-mult-list = Multiplier list ({ $count })
contest-mult-country = Country
contest-mult-cont = Continent
contest-mult-itu = ITU zone
menu-theme = Appearance
menu-theme-system = System
menu-theme-light = Light
menu-theme-dark = Dark

# WSJT-X (add-wsjt-x-udp)
settings-wsjtx-note = OxiLog receives UDP messages from WSJT-X running on this computer: decodes go to the Cluster and logged QSOs go to the open log.
settings-wsjtx-enabled = Receive WSJT-X messages
settings-wsjtx-port = UDP port
settings-wsjtx-listening = Listening on 127.0.0.1:{ $port }.
settings-wsjtx-starting = Starting to listen…
settings-wsjtx-failed = Cannot listen on port { $port }: { $error }. Change the port or close the program that uses it.
wsjtx-no-log = WSJT-X sent a logged QSO, but no log is open. The QSO was not saved.
wsjtx-save-failed = The QSO from WSJT-X was not saved: { $error }
msg-wsjtx-saved = Saved the QSO with { $call } sent by WSJT-X.
msg-wsjtx-duplicate = This QSO from WSJT-X is already in the log.
error-log-changed = The log the QSO was meant for has been closed or changed in the meantime.

# Log console (add-app-log)
log-unknown-arg = Unknown command-line argument { $arg } was ignored.
log-start = OxiLog { $version } started; data directory: { $dir }; { $mode } mode
log-exit = Closing OxiLog
log-graphics = Graphics: { $backend }, adapter: { $adapter }
log-icon-failed = Cannot load the program icon: { $error }
log-cluster-connecting = Connecting to cluster { $server }
log-cluster-connected = Connected to cluster { $server }
log-cluster-lost = Lost connection to cluster { $server }; retrying
log-cluster-failed = Cannot connect to cluster { $server }; retrying
log-cluster-disconnected = Disconnected from cluster { $server }
log-rig-enabled = Radio control enabled (rigctld { $address })
log-rig-disabled = Radio control disabled
log-rig-connected = Connected to the radio (rigctld { $address })
log-rig-lost = Lost connection to the radio (rigctld { $address }); retrying
log-rig-failed = Cannot connect to the radio (rigctld { $address }); retrying
log-wsjtx-listening = Listening for WSJT-X on UDP port { $port }
log-wsjtx-failed = Cannot open UDP port { $port } for WSJT-X: { $error }
log-wsjtx-disabled = WSJT-X integration disabled
log-mode-contest = Contest mode: { $contest }, profile "{ $profile }"
log-mode-standard = Standard mode
log-contest-restore-failed = Could not restore the contest session; Standard mode
log-profile = Active QSO Profile: "{ $profile }"
log-profile-none = No active QSO Profile
log-operator = Session operator: { $operator }
log-operator-none = Session operator: no operator
secret-key-created = Created the key of this installation for encrypting passwords: { $path }
secret-unavailable = { $service }: the saved password cannot be decrypted (no installation key or a key from another installation). Enter the password again
secret-protection-note = The password is encrypted in the settings file with the key of this installation. This protects against reading the settings file alone, not against someone who also has the key file (e.g. a copy of the whole data folder).
secret-reenter = The saved password cannot be decrypted. Enter the password again.
service-offline = Internet connections are disabled (Settings → General)
service-disabled = the service is disabled in Settings
service-busy = another action of this service is in progress
service-auth-rejected = the service rejected the login details; correct them in Settings
service-no-credentials = login or password missing in Settings
service-network = connection error: { $error }
service-timeout = the service did not respond in time
service-server = server error (HTTP { $code })
service-tls = could not establish an encrypted connection: { $error }
service-protocol = unreadable response from the service: { $error }
service-upload-start = { $service }: uploading { $count } QSOs
service-download-start = { $service }: downloading confirmations
service-lookup-start = { $service }: looking up { $call }
service-upload-done = { $service }: uploaded { $sent }, already present { $present }, rejected { $rejected }, skipped (other station call) { $skipped }
service-download-done = { $service }: downloaded { $records } records, confirmed QSOs: { $confirmed }
service-lookup-found = { $service }: callsign found
service-lookup-missing = { $service }: callsign not found
service-failed = { $service }: action failed: { $reason }
service-nothing-to-upload = { $service }: no QSOs to upload (skipped with another station call: { $skipped })
service-no-result = the service returned no result for this QSO
service-log-closed = the log was closed before the confirmations were saved
service-upload-rejected = { $service }: rejected QSO with { $call } at { $time } UTC: { $reason }
menu-services = Services
menu-services-none = No services enabled
menu-service-upload = Upload pending to { $service }
menu-service-download = Download confirmations from { $service }
report-upload-title = Upload report: { $service }
report-upload-sent = Uploaded: { $count }
report-upload-present = Already in the service: { $count }
report-upload-rejected = Rejected: { $count }
report-upload-skipped = Skipped (other station call): { $count }
report-download-title = Confirmations from { $service }
online-internet-on = Internet connections enabled
online-internet-off = Internet connections disabled: no data downloads and no connections to online services
online-internet-off-start = Internet connections are disabled: only local copies of data are used
online-name-cty = CTY
online-name-big-cty = Big CTY
online-name-space-weather = space weather (K, SFI)
online-fetching = Downloading: { $name }
online-updated = Updated { $name }: { $details }
online-updated-saved = Updated { $name }: { $details }; copy saved
online-save-failed = Could not save the { $name } copy: { $error }
online-failed = Downloading { $name } failed: { $error }. Next attempt: { $next }
online-cache-loaded = Loaded the { $name } copy from { $date }
online-cache-missing = No local copy of { $name }
online-cache-unreadable = The local copy of { $name } is unreadable
online-cty-details = { $entities } entities
online-big-cty-details = release { $release }, { $entities } entities
online-space-weather-details = K { $kp } ({ $kp_time }), SFI { $sfi } ({ $sfi_time })
log-dxcc-source = DXCC source: { $from } → { $to } ({ $mode } mode)
log-dxcc-source-missing = DXCC source: { $from } → { $to } ({ $mode } mode); the { $to } list is not available
window-app-log = Program log
app-log-level = Show from level
app-log-empty = No entries.
wsjtx-override-warning = QSO with { $call } { $time }, profile "{ $profile }": { $fields }
wsjtx-override-field = { $field }={ $value } (profile: { $profile })
wsjtx-override-none = none

## Awards window (add-awards)
window-awards = Awards
awards-no-log = No log open.
awards-no-cty = The DXCC country list is not loaded.
awards-mix = Mix
awards-hide-unworked = Hide unworked
awards-search = Search
awards-dxcc-counts = Worked { $worked }, confirmed { $confirmed } of { $total }
awards-sota-counts = Summits { $refs }, associations { $groups }, regions { $regions }
awards-pota-counts = Parks { $refs }, programs { $groups }
awards-wwff-counts = Areas { $refs }, programs { $groups }
awards-iota-counts = Islands { $refs }, continents { $groups }
awards-ref-empty = No contacts with { $award } references.
awards-col-prefix = Prefix
awards-col-country = Country
awards-col-cont = Cont.
awards-col-total = Total
awards-col-ref = Reference
awards-col-qsos = QSOs
awards-col-first = First
awards-legend-cw = CW
awards-legend-data = Data
awards-legend-phone = Phone
awards-legend-confirmed = confirmed
awards-legend-worked = worked
awards-legend-none = none
awards-col-zone = Zone
awards-col-code = Code
awards-col-continent = Continent
awards-col-state = State
awards-was-no-state = USA QSOs without state: { $count }
awards-conf-lotw-card = Confirmations: LoTW, card
awards-conf-lotw-card-eqsl = Confirmations: LoTW, card, eQSL
awards-conf-not-required = Confirmations: LoTW, card (award does not require QSL)
continent-AF = Africa
continent-AS = Asia
continent-EU = Europe
continent-NA = North America
continent-OC = Oceania
continent-SA = South America
