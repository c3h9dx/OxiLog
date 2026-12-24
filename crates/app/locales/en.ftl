# OxiLog: English interface texts (fallback language).
# Keys are in English; pl.ftl must have the same set of keys.

## Native and in-window menu

menu-log = Log
menu-new-log = New log…
menu-open-log = Open log…
menu-open-postgres = Open log from PostgreSQL…
menu-log-info = Log information
menu-close-log = Close log
menu-recalc-dxcc = Recalculate DXCC
menu-import-lotw = Import LoTW confirmations from ADIF…
menu-import-eqsl = Import eQSL confirmations from ADIF…
menu-import-adif = Import ADIF…
menu-export-adif = Export ADIF…
menu-send-spot = Send spot…
adif-import-title = ADIF import
adif-import-file = File: { $file }
adif-import-reading = Reading the file…
adif-import-records = Records in the file: { $count }
adif-import-profile = QSO Profile of the imported contacts
adif-import-hint = Station data from the file (e.g. STATION_CALLSIGN, MY_GRIDSQUARE, MY_POTA_REF) replaces the Profile values in these QSOs. Back up the log file before a large import.
adif-import-auto = Auto (profile from the station data in the file)
adif-import-auto-hint = Each QSO goes to the profile with the same 16 own-station values (call, CONTEST_ID, locator, boundary locators, QTH, DXCC, zones, state, county, SOTA/POTA/WWFF/IOTA references, other program or event with its reference) and, for a file from OxiLog, also the same name. A missing profile is created with the name from the file or, without one, named after the contest when the QSO has a CONTEST_ID. Every record must have STATION_CALLSIGN. Back up the log file before a large import.
adif-report-profiles-created = QSO Profiles created: { $count }
adif-report-overrides = QSOs with station data different from the profile (details in the Program log): { $count }
error-missing-station-call = Records without the STATION_CALLSIGN field: { $count }, the first is record { $first }. Auto import needs the station call in every record; choose a QSO Profile to import this file.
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
adif-report-duplicate-log = record { $number }: { $qso } – duplicate of the QSO in the log at { $time }
adif-report-duplicate-record = record { $number }: { $qso } – duplicate of record { $first }
adif-report-extra = Fields kept in QSOs as additional fields:
adif-report-no-extra = Additional fields: none
adif-reject-no-call = no callsign
adif-reject-no-time = missing or invalid date and time
adif-reject-no-band = no band and no frequency
adif-reject-unknown-band = unknown band
adif-reject-band-mismatch = band { $band } does not match the frequency { $freq } MHz
adif-reject-no-mode = no mode
adif-reject-no-station-call = no station call (STATION_CALLSIGN)
adif-reject-invalid = invalid field “{ $field }”
adif-export-title = ADIF export
adif-export-all = Whole log ({ $count } QSOs)
adif-export-visible = Visible in the Log window ({ $count } QSOs)
adif-export-start = Export…
adif-export-running = Exporting: { $done } of { $total } QSOs…
msg-adif-exported = Exported QSOs: { $count } to file { $path }.
msg-qsl-import-running = Importing confirmations…
msg-qsl-import-done = Import finished: confirmed QSOs: { $count }.
report-qsl-title = Confirmation import
report-qsl-records = Records in the file: { $count }
report-qsl-confirmed = Confirmed QSOs: { $count }
report-qsl-already = Already confirmed: { $count }
report-qsl-not-confirmations = Records without a confirmation (skipped): { $count }
report-qsl-details = QSOs with the other station's data changed: { $count }
report-qsl-unmatched = Records without a matching QSO: { $count }
qsl-problem-unmatched = record { $number }: { $qso } – no matching QSO in the log
problems-show = Show problem entries ({ $count })
problems-title = Problem entries
problems-copy = Copy
problems-save = Save .adi…
problems-copy-failed = Could not copy the problem entries: { $detail }
problems-save-failed = Cannot save the problem entries to file { $path }: { $detail }
msg-problems-copied = Copied problem entries: { $count }.
msg-problems-saved = Saved problem entries: { $count } to file { $path }.
report-qsl-more = … and { $count } more
error-not-adif = The file is not an ADIF file. The log was not changed.
error-sync-invalid-data = The data from the other log is invalid. The log was not changed. { $detail }
error-sync-profiles-differ = These QSO Profiles have different data in the other log: { $names }. No profile was saved.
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
menu-export-sota = Export SOTA CSV…
sota-export-title = SOTA CSV export
sota-export-note = The file includes QSOs with your summit, the other station's summit or both.
sota-export-save = Save .csv…
sota-exported = Saved SOTA QSOs: { $count } (skipped: { $skipped }) to { $path }.
sota-none = There are no QSOs with a SOTA reference in the selected range.
sota-multi-day = Summit { $summit } has QSOs on several UTC days ({ $dates }). The SOTA database will treat them as one activation: split the file by day before uploading.
sota-io = Could not save the SOTA file: { $error }
menu-change-operator = Change operator…
menu-settings = Settings
menu-help = Help
about-version = Version { $version }
about-license = GNU GPL version 3, with absolutely no warranty
about-open-failed = Cannot open { $url } in the browser: { $error }
menu-about = About OxiLog
window-help = Help
window-changelog = Changelog
document-empty = This document has no content yet.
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
map-space-weather-k = K { $value }
map-space-weather-a = A { $value }
map-space-weather-sfi = SFI { $value }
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
backend-postgres = PostgreSQL (database on a server)

## Settings

settings-title = Settings
settings-local-note = Settings of this copy of the program (not stored in the log).
settings-multi-op = Multi-op: require choosing an operator
settings-station = Station
settings-internet = Internet
settings-internet-connect = Connect to the internet
settings-internet-note = Data downloads (K index and SFI, DXCC entity lists) and connections to online services. Data downloads send no callsign, locator or other log data.

settings-tab-profiles = QSO Profiles
settings-tab-general = General
settings-tab-radio = CAT
settings-rig-note = The program connects to a running rigctld and reads the rig frequency and mode. It does not start rigctld itself.
settings-rig-host = rigctld address
settings-rig-port = Port
settings-rig-port-invalid = The port must be a number from 1 to 65535.
settings-rig-poll = Read every [ms]
settings-rig-poll-invalid = The read interval must be a number from { $min } to { $max } ms.
settings-rig-poll-clamped = Outside { $min }–{ $max } ms: on confirming (Enter, another tab or closing Settings) it becomes { $value } ms.
settings-rig-connection = Control method
settings-rig-off = None
settings-rig-via-rigctld = Through rigctld
settings-rig-direct = Direct (Hamlib library)
settings-rig-direct-note = The program opens the radio itself with { $version }; rigctld is not needed.
settings-rig-direct-busy-note = A radio opened by OxiLog is not available to other programs (e.g. WSJT-X). Use rigctld to work with digital mode programs.
settings-rig-no-cache = Disable the rigctld cache
settings-rig-no-cache-note = After connecting, the program sends \set_cache 0 to rigctld, so every read asks the radio. The setting affects all programs connected to this rigctld and lasts until it is restarted.
settings-rig-model = Radio model
settings-rig-model-search-hint = e.g. 7300 or Icom
settings-rig-model-nothing = No matching models.
settings-rig-model-choose = Choose the radio model.
settings-rig-device = Port or address
settings-rig-device-note = Serial port of the radio or address of a network radio as host:port (e.g. 192.168.1.10:50001).
settings-rig-ports-refresh = Refresh ports
settings-rig-speed = Port speed
settings-rig-speed-default = Model default
hamlib-missing = Direct connection unavailable: Hamlib library not found.
hamlib-too-old = Direct connection unavailable: Hamlib { $version } is too old, { $min } or newer is required.
hamlib-symbol = Direct connection unavailable: the Hamlib library has no function { $name }.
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
log-info-server = Server:
log-info-database = Database:
log-info-user = User:
log-info-created = Created:
log-info-id = Identifier:

## QSO Profiles

profiles-new = New profile
profiles-active-radio = Active QSO Profile: { $name }
profiles-active-hint = Active QSO Profile
profiles-locked = Profile locked
profiles-create-first = Create the first QSO Profile to log QSOs.
profiles-choose-active = Choose the active QSO Profile.
profile-editor-locked = 🔒 Profile locked: fields are read-only.
profile-lock = Lock
profile-unlock = Unlock
profile-restore = Restore profile data in QSOs…
profile-delete = Delete profile…
profile-discard = Discard unsaved changes to profile “{ $name }”?
profile-discard-new = Discard unsaved changes to the new profile?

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
button-yes = Yes
button-no = No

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
entry-spot = Spot
entry-freq-rx = RX freq. [kHz]
entry-vucc-grids = Boundary locators
entry-propagation = Propagation and reception
entry-station = Station data for this QSO
entry-station-hint = Station data comes from the active QSO Profile and is read-only. Power belongs to the QSO and is cleared after saving.

## QSO table

col-khz = kHz
col-rst-sent = RST s.
col-rst-rcvd = RST r.
col-operator = Operator
col-sota = SOTA
col-pota = POTA
col-grid = Grid
col-name = Name
col-qth = QTH
col-profile = QSO Profile
col-sort-hint =
    Click to sort; click again to reverse the order.
    Drag an edge to resize; double-click it to restore the default width.
    Right-click to choose columns.
col-band-rx = RX band
col-khz-rx = RX kHz
col-prop = Prop.
col-sfi = SFI
col-k = K
col-a = A
col-vucc-grids = Boundary grids
col-state = State
col-cnty = County
col-dxcc = DXCC
col-cont = Cont.
col-cq-zone = CQ
col-itu-zone = ITU
col-wwff = WWFF
col-iota = IOTA
col-lotw-rcvd = LoTW rcvd
col-eqsl-rcvd = eQSL rcvd
col-card-rcvd = QSL card
col-lotw-sent = LoTW sent
col-eqsl-sent = eQSL sent
col-clublog-sent = Club Log sent
col-received = received
# Full names in the column menu
col-rst-sent-full = Sent RST
col-rst-rcvd-full = Received RST
col-state-full = Their state
col-dxcc-full = Their DXCC
col-cont-full = Their continent
col-cq-zone-full = Their CQ zone
col-itu-zone-full = Their ITU zone
col-lotw-rcvd-full = LoTW received
col-eqsl-rcvd-full = eQSL received
col-card-rcvd-full = QSL card received
col-group-qso = QSO
col-group-contact = Contacted station
col-group-confirmations = Confirmations and uploads
col-group-station = Operator and QSO Profile
col-group-exchange = Contest exchange
col-reset = Restore defaults
filter-search = Search
filter-search-hint = part of a call
filter-all = all
filter-no-profile = — no profile —
filter-date-from = From
filter-date-to = to
filter-date-hint = YYYY-MM-DD
filter-clear = Clear filters
filter-subject-remove = Remove the award filter
filter-of-total = of { $total }
edit-loading = Loading…
edit-save = Save changes
edit-cancel = Cancel
edit-delete = Delete QSO
edit-delete-confirm = Delete the QSO with { $call }?
edit-station-hint = Station data comes from the QSO Profile and is read-only; it can be changed in a QSO without a profile. Power belongs to the QSO.
edit-dxcc-hint = DXCC entity of the other station, set when saving; a manual correction is not changed by recalculation. 0 means a station outside any DXCC entity, e.g. /MM.
edit-dxcc-not-on-list = not on the entity list
edit-dxcc-outside = outside any DXCC entity
edit-qsl-hint = Received confirmations; an empty date means today.
edit-qsl-rcvd = received
edit-qsl-date-hint = YYYY-MM-DD
edit-card-hint = QSL card sent to the other station; for “sent”, an empty date means today.
card-not-sent = not sent
card-requested = card requested
card-queued = queued for printing
card-sent = sent
card-ignored = do not send
card-via-bureau = bureau
card-via-direct = direct
card-via-electronic = electronic
field-qslsdate = QSL card sending
field-qsl_sent_via = Card sent via
field-qsl_via = QSL manager
edit-upload-hint = Upload to online services; for “uploaded”, an empty date means today.
sent-pending = to upload
sent-sent = uploaded
sent-excluded = do not upload
sent-modified = changed after upload
field-lotw_qslsdate = LoTW upload
field-eqsl_qslsdate = eQSL upload
field-clublog_qso_upload_date = Club Log upload
msg-qso-edited = Saved changes to the QSO with { $call }.
msg-qso-deleted = Deleted QSO.
panel-filters = Filters

## Station field rows

field-overridden-hint = Value overridden in this QSO
field-protected-hint = This field comes from the QSO Profile; change it in the profile.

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
field-name = Their name
field-qth = Their QTH
field-comment = Comment
field-prop_mode = Propagation
field-sat_name = Satellite
field-band_rx = Receive band
field-freq_rx = Receive frequency
field-vucc_grids = Their boundary locators
field-sfi = SFI (solar flux)
field-k_index = K index
field-a_index = A index
field-sota_ref = Their SOTA
field-pota_ref = Their POTA
field-wwff_ref = Their WWFF
field-iota = Their IOTA
field-cnty = Their county
field-dxcc = DXCC entity (number)
field-cont = Continent
field-cqz = CQ zone
field-ituz = ITU zone
field-lotw_qslrdate = LoTW
field-eqsl_qslrdate = eQSL
field-qslrdate = QSL card
field-qso_time = UTC time
field-station_call = Station call
field-my_grid = Locator
field-my_vucc_grids = Boundary locators
field-my_city = QTH
field-my_dxcc = DXCC
field-my_cq_zone = CQ zone
field-my_itu_zone = ITU zone
field-my_state = State / province
field-my_cnty = County
field-my_sota_ref = SOTA reference
field-my_pota_ref = POTA reference
field-my_wwff_ref = WWFF reference
field-my_iota = IOTA reference
field-my_sig = Other program or event
field-my_sig_info = Program or event reference
field-tx_pwr = Power [W]
field-contest_id = Contest ID
# Station fields in the QSO table: full name in the column menu, shorter in the header
field-table-station_call = Station call
field-table-contest_id = Contest ID
field-table-my_grid = My locator
field-table-my_vucc_grids = My boundary locators
field-table-my_city = My QTH
field-table-my_dxcc = My DXCC
field-table-my_cq_zone = My CQ zone
field-table-my_itu_zone = My ITU zone
field-table-my_state = My state / province
field-table-my_cnty = My county
field-table-my_sota_ref = My SOTA
field-table-my_pota_ref = My POTA
field-table-my_wwff_ref = My WWFF
field-table-my_iota = My IOTA
field-table-my_sig = My other program
field-table-my_sig_info = My other program reference
field-header-station_call = Station call
field-header-contest_id = Contest
field-header-my_grid = My grid
field-header-my_vucc_grids = My boundary grids
field-header-my_city = My QTH
field-header-my_dxcc = My DXCC
field-header-my_cq_zone = My CQ
field-header-my_itu_zone = My ITU
field-header-my_state = My state
field-header-my_cnty = My county
field-header-my_sota_ref = My SOTA
field-header-my_pota_ref = My POTA
field-header-my_wwff_ref = My WWFF
field-header-my_iota = My IOTA
field-header-my_sig = My program
field-header-my_sig_info = My program ref.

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
error-negative = Field “{ $field }”: enter a non-negative number.
error-protected-by-profile = Field “{ $field }” comes from the QSO Profile and cannot be changed in a single QSO.
error-not-a-grid = Field “{ $field }”: enter a Maidenhead locator of 2, 4, 6 or 8 characters, e.g. JO90AB.
error-not-a-reference = Field “{ $field }”: invalid reference format, e.g. { $example }.
error-not-a-grid-list = Field “{ $field }”: enter two squares sharing an edge or four sharing a corner, separated by commas, e.g. JO90,JO91.
error-grid-not-in-list = Field “{ $field }”: the list does not contain the locator of this station.
error-outside-band = Field “{ $field }”: the value is in a different band than the given receive band.
error-outside-tx-band = Field “{ $field }”: the value is in a different band than the given band.
error-unknown-band = Field “{ $field }”: unknown band; enter the band with its unit, e.g. 20M or 70CM.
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
error-connection-lost = No connection to the log database: { $detail }
error-save-unknown = The connection to the database was lost while saving. The QSO may have been saved: check the log before saving it again.
error-login-rejected = The server rejected the user or the password: { $detail }
error-no-database = There is no such database on the server: { $detail }
error-tls = Could not establish an encrypted connection: { $detail }
error-no-permission = The account has no permission for this operation in the database: { $detail }
error-database-busy = Another copy of the program is running a longer operation in the database. Nothing was saved; try again in a moment.
error-log-in-database = This database already contains a log. Open it instead of creating a new one.
error-empty-database = This database is empty. Create a new log in it.
error-foreign-database = This database contains tables of another program. Use a separate, empty database.
error-db = Database error: { $detail }

## Plural test message (Log window counter)

qso-count = { $count ->
    [one] { $count } QSO
   *[other] { $count } QSOs
}

## DX Cluster (add-dx-cluster)
window-cluster = Cluster
settings-tab-cluster = Cluster
settings-tab-bands = Bands and modes
settings-modes-note = The checked modes are on the mode list in New QSO in contests whose definition does not list any modes. Unchecking a mode does not change saved QSOs.
qrg-note = Band limits in kHz. The program uses them to set the mode of spots without a mode name in the comment and hides spots outside the band in the Cluster and on the Band Map. Two equal neighbouring values mean there is no such segment. Saving, importing and exporting QSOs does not change.
qrg-band = Band
qrg-start = Start
qrg-cw-end = End of CW, start of digital
qrg-digital-end = End of digital, start of phone
qrg-end = End
qrg-reset = Restore defaults
qrg-error-number = { $band }: enter a number of kHz, e.g. 7040.
qrg-error-band = { $band }: the value must be between { $from } and { $to } kHz.
qrg-error-order = { $band }: a value cannot be lower than the previous one, and the end of the band must be higher than its start.
cluster-status-connecting = connecting…
cluster-status-connected = connected
cluster-status-disconnected = connection lost, retrying
cluster-filter-all = All bands
cluster-filter-current = Current band
cluster-filter-selected = Selected bands
cluster-console = Console
cluster-send = Send
cluster-empty = No spots.
cluster-col-age = Age
cluster-age-now = Now
cluster-age-min = { $count } min
cluster-col-dx = DX
cluster-col-spotter = Spotter
cluster-col-comment = Comment
cluster-col-server = Server
cluster-clear-spots = Clear all spots
cluster-spot-target = Spots from New QSO go to this server. To choose another one, right-click its name.
cluster-format-text = Spot format: plain text
cluster-format-cc11 = Spot format: CC11
cluster-format-json = Spot format: JSON
cluster-format-unknown = Spot format: not known yet
cluster-spot-here = Send spots here
spot-hint-mode-from-freq = { $mode } (from frequency)
spot-hint-mode-recent = { $mode } (from recent spots)
spot-hint-mode-reported = { $mode } (given by the source)
spot-hint-origin = Reported by: { $value }
spot-hint-human = human
spot-hint-skimmer = skimmer
spot-hint-beacon = beacon
spot-hint-report = Report: { $value }
spot-hint-confidence = Call confidence: { $value }
spot-hint-conf-weak = little support
spot-hint-conf-some = some support
spot-hint-conf-good = confirmed
spot-hint-conf-strong = strongly confirmed
spot-hint-conf-corrected = corrected by the server
spot-hint-conf-rejected = server correction rejected
spot-hint-path = Propagation: { $value }
spot-hint-path-high = good
spot-hint-path-medium = fair
spot-hint-path-low = weak
spot-hint-path-unlikely = unlikely
spot-hint-path-closed = closed
spot-hint-events = Programmes: { $value }
spot-hint-observed = Measured frequency: { $freq } kHz
spot-hint-club-world = Club Log: no. { $rank } on the most wanted list
spot-hint-club-band = Club Log: no. { $rank } on the most wanted list for this band and mode
spot-hint-node = Node: { $node }
spot-hint-country-new = New country
spot-hint-country-unconfirmed = Country not confirmed
spot-hint-band-new = New band for this country
spot-hint-band-unconfirmed = Country not confirmed on this band
spot-hint-mode-new = New mode for this country on this band
spot-hint-mode-unconfirmed = Mode not confirmed for this country on this band
spot-hint-sota-new = New SOTA summit
spot-hint-sota-unconfirmed = SOTA summit not confirmed
spot-hint-points = Gives points
spot-hint-multiplier = New multiplier
spot-hint-dupe = Duplicate
spot-title = Spot
spot-target = Server: { $server }, spotter: { $spotter }
spot-send = Send (Enter)
spot-no-server = No server for spots: in the Cluster window connect a server without the “Do not send spots” option.
spot-wrong-call = Call: enter a valid station call.
spot-wrong-freq = Frequency: enter a number of kHz in an amateur band, e.g. 14062.0.
spot-wrong-comment = Comment: only unaccented letters, digits, spaces and ASCII punctuation.
spot-sent = Spot of { $call } on { $freq } kHz sent to { $server }.
spot-failed = Could not pass the spot of { $call } on { $freq } kHz to { $server }.
cluster-no-server = Add a server on the Cluster tab in Settings.
cluster-no-login = { $server }: no login call. Enter the server login call on the Cluster tab in Settings or choose an active QSO Profile.
settings-cluster-on-start = Connect to this server when the program starts
settings-cluster-no-spots = Do not send spots
settings-cluster-no-spots-note = Tick this for a receive-only server, e.g. SOTA, which does not accept spots.
settings-cluster-note = The server gets the login call or, when it is empty, the station call of the active QSO Profile.
settings-cluster-format = Spot format
settings-cluster-format-note = The program turns it on after every login; a change applies from the next connection. JSON has the most data but works only on GoCluster servers.
settings-cluster-commands = Commands after login
settings-cluster-commands-note = The program sends them after every connection, including reconnections. \n separates commands. Empty field: the program sends only the format command.
settings-cluster-add = Add server
settings-cluster-remove = Remove server
settings-cluster-empty = The server list is empty. Add a server to receive spots.
settings-cluster-name = Name
settings-cluster-host = Address
settings-cluster-login = Login call
settings-cluster-login-hint = profile call
settings-cluster-new = New server

## Band Map (add-band-map)
window-band-map = Band Map
window-dxcc = DXCC

## DX-pedition (add-dxpedition-window)
window-dxpeditions = DX-pedition
dxpedition-col-entity = Entity
dxpedition-col-call = Callsign
dxpedition-col-dates = Dates
dxpedition-no-data = No DXpedition data yet. The program will download it from the internet.
dxpedition-no-data-offline = No DXpedition data, because internet connections are turned off (Settings, General tab).
dxpedition-empty = No DXpeditions in the next { $days } days.

## DXCC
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
bandmap-mode-all = All modes
bandmap-mode-cw = CW
bandmap-mode-digi = DIGI
bandmap-mode-phone = PHONE
bandmap-clear-old = Clear older than 15 min ({ $band })
bandmap-clear-all = Clear all bands

menu-entry-layout = Switch Standard / Contest mode
menu-new-contest = New contest…

entry-duplicate = Duplicate

entry-exchange-received = Received exchange

entry-exchange-sent = Sent exchange

settings-tab-messages = Messages
settings-tab-services = Services
settings-service-enabled = Enabled
settings-service-login = Login
settings-service-password = Password
settings-qrz-subscription = Full data (grid, QTH) needs an XML subscription at QRZ.com. Without it QRZ.com returns only some fields.
settings-eqsl-nickname = QTH Nickname
settings-eqsl-note = The login is the eQSL account callsign; only QSOs with this station callsign are sent. Enter the QTH Nickname if the callsign has several eQSL accounts.
settings-clublog-token = API token
settings-clublog-token-note = Create the token in Club Log: Settings → API → Create token. The account password is not needed. With a test-mode token Club Log only checks QSOs and stores nothing, and OxiLog keeps them as to be uploaded.
settings-clublog-calls-note = Each QSO goes to the Club Log log of its station callsign (from the QSO or the QSO Profile). Every callsign, SP9ABC/P too, must be added to the Club Log account (Settings → Callsigns); Club Log rejects QSOs with a callsign outside the account, and OxiLog keeps them as to be uploaded.
settings-clublog-no-token = No API token. Club Log commands are unavailable.
settings-clublog-changes-note = Changing the call, time or band of a QSO already uploaded to Club Log creates a new QSO there; the old version stays.

cw-message-label = Label

cw-message-text = Message text

cw-requires-mode = Messages require CW mode

cw-no-radio = Radio is disconnected

cw-invalid-text = The CW message is empty or contains an unsupported character

cw-radio-unsupported = The radio rejected the CW command

contest-select-title = Contest
contest-new-title = New contest
contest-no-definitions = Copy contest definitions to: { $path }
contest-new-profile = New profile
contest-start = Start
contest-cancel = Cancel
contest-loading = Loading contest data…
contest-ineligible = The band, mode or contacted country is outside the contest rules.
contest-missing-cty = The DXCC list is unavailable. The default exchange is in use.
contest-invalid-field = Check exchange field: { $field }
contest-multiplier = New multiplier: { $value }
contest-group-sent = Sent Exch
contest-group-rcvd = Exchange
contest-group-missing = { $group }: “{ $field }” is missing
contest-group-invalid = { $group }: “{ $field }” is invalid
contest-group-extra = { $group }: more values than the contest expects
contest-group-ambiguous = { $group }: the entry cannot be split into values unambiguously; correct it
contest-run = Run
contest-sp = S&P
contest-serial = QSO number
contest-region = Province / state
contest-power = Power
contest-itu-hq = ITU zone / HQ
contest-commune = Commune (PGA)
contest-department = Department
contest-uba-section = UBA section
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
contest-mult-prefix = Prefix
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
error-log-changed = The log the data was meant for has been closed or changed in the meantime.

# Log console (add-app-log)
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
service-rate-limited = the service request limit was reached; try again in { $seconds } s
service-rate-limited-later = the service request limit was reached; try again later
service-upload-done = { $service }: uploaded { $sent }, already present { $present }, rejected { $rejected }, skipped (other station call) { $skipped }
service-download-done = { $service }: downloaded { $records } records, confirmed QSOs: { $confirmed }
service-lookup-found = { $service }: callsign found
service-lookup-missing = { $service }: callsign not found
service-failed = { $service }: action failed: { $reason }
service-nothing-to-upload = { $service }: no QSOs to upload (skipped with another station call: { $skipped })
service-no-result = the service returned no result for this QSO
service-log-closed = the log was closed before the confirmations were saved
menu-service-upload = Upload pending to { $service }
menu-service-download = Download confirmations from { $service }
report-upload-title = Upload report: { $service }
report-upload-sent = Uploaded: { $count }
report-upload-present = Already in the service: { $count }
report-upload-rejected = Rejected: { $count }
report-upload-skipped = Skipped (other station call): { $count }
report-upload-no-station = Skipped (no station callsign): { $count }
report-upload-not-sent = Not uploaded (upload interrupted): { $count }
report-upload-unmatched = No station location for the station data of these QSOs (add one in TQSL or correct the station profile):
report-upload-unmatched-item = {"  "}{ $combination }: { $count } QSO(s)
report-download-title = Confirmations from { $service }
window-app-log = Program log
app-log-level = Show from level
app-log-empty = No entries.

## Awards window (add-awards)
window-awards = Awards
window-award-contacts = Award contacts
awards-no-log = No log open.
awards-no-cty = The DXCC country list is not loaded.
awards-my-call = My call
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
awards-vucc-counts = Worked grid squares: { $worked }
awards-vucc-preliminary = Preliminary result: contacts from all your own locations are counted together.
awards-vucc-incomplete = QSOs to complete (their locator or your own is missing): { $count }
awards-vucc-col-category = Category
awards-vucc-col-goal = Award
awards-vucc-col-next = Next endorsement
awards-vucc-squares = Grid squares: { $category }
awards-vucc-empty = No grid squares worked in { $category }.
awards-vucc-failed = Could not read the VUCC data: { $error }

## ADIF propagation modes (add-vucc-award)
prop-AS = Aircraft Scatter
prop-AUE = Aurora-E
prop-AUR = Aurora
prop-BS = Back scatter
prop-ECH = EchoLink
prop-EME = Earth-Moon-Earth
prop-ES = Sporadic E
prop-F2 = F2 Reflection
prop-FAI = Field Aligned Irregularities
prop-GWAVE = Ground Wave
prop-INTERNET = Internet-assisted
prop-ION = Ionoscatter
prop-IRL = IRLP
prop-LOS = Line of Sight
prop-MS = Meteor scatter
prop-RPT = Terrestrial or atmospheric repeater or transponder
prop-RS = Rain scatter
prop-SAT = Satellite
prop-TEP = Trans-equatorial
prop-TR = Tropospheric ducting
continent-AF = Africa
continent-AS = Asia
continent-EU = Europe
continent-NA = North America
continent-OC = Oceania
continent-SA = South America

menu-contest = Contest
cab-export = Export Cabrillo…
cab-profile = Entry QSO profile
cab-category = Entry category
cab-choose-band = Select…
cab-bands = Declared bands ({ $count })
cab-unsupported = Select a contest profile with a Cabrillo definition.
cab-count = QSOs in this profile: { $count }
cab-save = Save .log…
cab-invalid = Check the submission field: { $field }
cab-success = Saved Cabrillo for { $contest } ({ $count } QSOs).
cab-io = Could not save Cabrillo: { $error }
cab-overlay-note = In SOAPBOX, enter your first licence date for ROOKIE or your birth year for YOUTH.
cab-empty = This profile has no QSOs to export.

# LoTW (add-lotw-sync)
settings-lotw-login-note = The LoTW website login and password are used to download confirmations. The certificate and station locations are prepared in TQSL; OxiLog signs QSOs with the installed TQSL.
settings-lotw-tqsl-dir = TQSL folder
settings-lotw-tqsl-dir-auto = usual install locations
settings-lotw-tqsl-dir-pick = Choose…
settings-lotw-tqsl-dir-clear = Usual locations
settings-lotw-checking = Checking TQSL…
settings-lotw-tqsl-found = TQSL { $version }: { $path }
settings-lotw-locations = Station locations in TQSL
settings-lotw-locations-note = OxiLog picks a location for each QSO from the station data in the log: callsign, grid, DXCC, CQ and ITU zones, IOTA, state and county. A field set in the location must have the same value in the QSO.
settings-lotw-col-name = Name
settings-lotw-col-state = State, county
settings-lotw-col-certificate = Certificate
settings-lotw-certificate-valid = valid
settings-lotw-certificate-none = none
settings-lotw-certificate-none-hint = no valid certificate with a key
settings-lotw-data-error = Cannot read the TQSL files: { $error }
settings-lotw-key-password = Private key password
settings-lotw-key-password-note = Only if the certificate key in TQSL is protected with a password.
lotw-no-tqsl = Uploading to LoTW needs the TQSL program (ARRL TrustedQSL) installed. Install it or choose its folder. Uploading to LoTW is unavailable.
lotw-tqsl-not-in-dir = There is no TQSL in the chosen folder. Uploading to LoTW is unavailable.
lotw-tqsl-unusable = TQSL cannot be used: { $error }. If the TQSL installation was changed, restart OxiLog. Uploading to LoTW is unavailable.
lotw-no-locations = TQSL has no station locations. Create a station location in TQSL. Uploading to LoTW is unavailable.
lotw-no-certificate = No station location in TQSL has a valid certificate with a key. The certificate is prepared in TQSL. Uploading to LoTW is unavailable.
lotw-reject-bad-date = unreadable QSO date
lotw-reject-date = QSO date outside the QSO period of the location's certificate ({ $ranges })
lotw-reject-ambiguous = several TQSL station locations match: { $names }; keep one in TQSL or fill in the field that tells them apart
lotw-reject-no-certificate = station location “{ $name }” has no valid certificate with a key
lotw-file-rejected = LoTW rejected the file: { $message }
lotw-reject-tqsl = TQSL did not sign the QSO: { $reason }
lotw-reject-tqsl-unknown = TQSL did not sign the QSO and gave no reason
lotw-reject-sat-no-name = SAT propagation without a satellite name; fill it in under Edit QSO
lotw-reject-sat-no-mode = satellite name without SAT propagation; set the propagation or clear the name under Edit QSO
service-key-password = the certificate private key password is missing or wrong
service-signing = TQSL signing error: { $error }

# Synchronizacja logów (add-log-sync-network)
sync-error-connection = No connection to the other computer ({ $error }). Check that the log is still shared there and that the port has not changed.
sync-error-version = The other program uses a different data format. Install the same version of OxiLog on both computers ({ $ours } here, { $theirs } on the other computer).
sync-version-unknown = unknown
sync-error-closed = This log is no longer shared.
sync-error-rejected = The other program rejected the data: { $error }
menu-sync = Sync
menu-share-log = Share Log
menu-network-logs = Logs on the Network…
status-sharing = Log shared on the network
status-sharing-hint = Show the address
sync-share-title = Log sharing
sync-share-log = Log: { $log }
sync-share-starting = Starting…
sync-share-address = Address to enter on the other computer if the log does not appear there by itself:
sync-share-no-address = This computer is not connected to any network.
sync-share-no-discovery = Network discovery is not working. Enter the address on the other computer manually.
sync-share-warning = Anyone on this network can download this log without a password.
sync-share-stop = Stop Sharing
sync-share-failed = Could not share the log: { $error }
sync-logs-title = Logs on the Network
sync-list-searching = Looking for shared logs…
sync-list-empty = On the other computer choose Sync → Share Log. Both computers must be on the same network. If the log does not appear, enter its address, or check the firewall and the system permission to access the local network.
sync-list-no-discovery = Network discovery is not working. Enter the address manually.
sync-list-version = different program version ({ $ours } here, { $theirs } there)
sync-address = Address
sync-address-invalid = Enter an IP address or computer name and a port, for example 192.168.1.20:51234.
sync-own-log = This is the log shared by this program.
sync-connect = Connect
sync-download = Download Log
sync-send-profiles = Send Profiles…
sync-connecting = Connecting…
sync-downloading = Downloading the log…
sync-importing = Saving to the log…
sync-sending = Sending profiles…
sync-send-choose = QSO Profiles to send:
sync-send-hint = Sent profiles are locked on the other computer so that nobody changes them there by mistake.
sync-send = Send
sync-back = Back
sync-approval-import = Downloading the log will create additional QSO Profiles in this log. Nothing is saved unless you agree.
sync-approval-send = Sending will create additional QSO Profiles on the other computer. Nothing is saved unless you agree.
sync-approve = Create and Continue
sync-question-copy = “{ $name }” has different data on the other computer. A copy will be created and the new QSOs will go to it:
sync-question-duplicate = “{ $name }”: an identical profile already exists, but it is a separate one. A second profile with the same data will be created.
sync-difference = { $field }: { $master } in this log, { $slave } on the other computer
sync-differ = No profile was sent because the other computer has profiles with different data:
sync-differ-profile = “{ $name }”
sync-differ-hint = Correct the profile on the other computer or create a new log there.
sync-sent-created = Profiles created: { $count }
sync-sent-present = Profiles already there: { $count }
sync-report-title = Log download
sync-report-new = New QSOs: { $count }
sync-report-already = Downloaded before: { $count }
sync-report-profiles = Profiles created: { $count }
sync-report-double = Logged on both computers, skipped: { $count }
sync-report-double-item = logged on both computers: { $call } { $band } { $mode } { $time }, in this log { $master }
sync-report-mismatched-item = QSO { $call } { $time } has different data in this log: { $differences }
sync-report-mismatched = Downloaded before, now with different data, not changed in this log: { $count }

menu-qsl = QSL
menu-print-cards = Print Cards…
window-qsl-print = Print QSL Cards
qsl-print-via = Via
qsl-print-via-all = all
qsl-print-col-call = Callsign
qsl-print-col-qsos = QSOs
qsl-print-col-manager = Manager
qsl-print-col-station = Station
qsl-print-empty = The queue is empty. To add a card, set its state to “queued for printing” in Edit QSO.
qsl-print-none = The queue has no cards sent this way.
qsl-print-counts = Selected QSOs: { $qsos }, labels: { $labels }, pages: { $pages }
qsl-print-qr = QR code
qsl-print-no-code = Labels without a QR code because it does not fit: { $labels }
qsl-print-label-of = Label { $number } of { $count }
qsl-print-previous = Previous
qsl-print-next = Next
qsl-print-format = Sheet
qsl-print-format-custom = Custom (A4)
qsl-print-width = Width (mm)
qsl-print-height = Height (mm)
qsl-print-cols = Columns
qsl-print-rows = Rows
qsl-print-left = Left margin (mm)
qsl-print-top = Top margin (mm)
qsl-print-step-x = Horizontal step (mm)
qsl-print-step-y = Vertical step (mm)
qsl-print-offset-x = Shift right (mm)
qsl-print-offset-y = Shift down (mm)
qsl-print-start = Click the first free label on the sheet.
qsl-print-print = Print…
qsl-print-test = Test Page
qsl-print-reminder = In the PDF viewer, choose A4 paper and 100% scale (actual size).
qsl-print-ask = Mark the printed cards as sent? QSOs: { $count }
qsl-print-mark = Mark as Sent
qsl-print-keep = Keep in Queue
qsl-print-failed = Printing failed: { $error }
qsl-print-mark-failed = Could not mark the cards: { $error }
qsl-print-bad-number = Enter a number in “{ $field }”.
qsl-print-bad-offset = The shift must be from -20 to 20 mm.
qsl-print-too-small = A label must be at least 40 × 20 mm.
qsl-print-too-wide = The labels do not fit the width of an A4 page.
qsl-print-too-high = The labels do not fit the height of an A4 page.
qsl-print-overlap = The labels overlap: the step is smaller than the label.

## Połączenie z logiem PostgreSQL

pg-create-title = New log in PostgreSQL
pg-open-title = Log in PostgreSQL
pg-create-hint = The log will be created in an empty database. The server administrator creates the database and the account.
pg-open-hint = Enter the database that contains the log.
pg-host = Server
pg-port = Port
pg-database = Database
pg-user = User
pg-password = Password
pg-tls = Encryption
pg-tls-verify = Encrypted, server certificate verified
pg-tls-encrypt = Encrypted, certificate not verified
pg-tls-off = Not encrypted (the password and the log can be intercepted)
pg-check = Check connection
pg-create = Create log
pg-open = Open log
pg-busy = Connecting to the server…
pg-connecting = Connecting to { $log }…
pg-missing-host = Enter the server address.
pg-bad-port = The port is a number from 1 to 65535.
pg-missing-database = Enter the database name.
pg-missing-user = Enter the user.
pg-state-empty = The connection works. The database is empty: you can create a log in it.
pg-state-log = The connection works. The database contains an OxiLog log: you can open it.
pg-password-unreadable = The saved password for the log { $log } cannot be read. Open the log from PostgreSQL and enter the password again.
