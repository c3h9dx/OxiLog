# HLog: English interface texts (fallback language).
# Keys are in English; pl.ftl must have the same set of keys.

## Native and in-window menu

menu-log = Log
menu-new-log = New log…
menu-open-log = Open log…
menu-log-info = Log information
menu-close-log = Close log
menu-operator = Operator
menu-change-operator = Change operator…
menu-settings = Settings
menu-about = About HLog
menu-hide = Hide HLog
menu-hide-others = Hide Others
menu-show-all = Show All
menu-quit = Quit HLog
menu-window = Window
menu-separate-windows = Separate windows
menu-settings-mac = Settings…

## Window titles

window-new-qso = New QSO
window-log = Log
window-last-qso = Last QSO
window-map = Map
map-name = World map
map-me = My station ({ $profile }): { $position }
map-me-unknown = Station position unknown: set the locator or coordinates in the active QSO Profile.
map-dx = Other station: { $grid } ({ $position })
map-dx-none = Type the other station's locator in New QSO to see it on the map.
map-path = Azimuth { $azimuth }°, distance { $distance } km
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
value-none = — none —

## Log backends

backend-sqlite = SQLite (standalone log)
backend-postgres = PostgreSQL (distributed log)

## Settings

settings-title = Settings
settings-local-note = Settings of this copy of the program (not stored in the log).
settings-multi-op = Multi-op: require choosing an operator

settings-tab-profiles = QSO Profiles
settings-tab-station = Station
settings-tab-general = General
settings-profiles-need-log = QSO Profiles require an open log. Open or create a log first.
settings-station-name = Station name
settings-station-name-hint = e.g. RUN1
settings-station-name-note = Shown in the status bar. Stored only in this copy of the program, not in the log.
settings-station-name-too-long = The station name can have at most { $max } characters. It was not saved.
settings-language = Language
settings-window-mode = Window mode
settings-mode-single = Single window (subwindows inside the main window)
settings-mode-multi = Separate windows
settings-mode-multi-a11y = In separate-windows mode the screen reader (VoiceOver) sees only the main New QSO window. Use single-window mode with a screen reader.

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
file-filter = HLog log (SQLite)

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
edit-station-hint = Station data: an empty field inherits the QSO Profile value (grey text); ↺ removes the override.
msg-qso-edited = Saved changes to the QSO with { $call }.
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
error-not-a-utc-time = Field “{ $field }”: enter a UTC time in the format YYYY-MM-DDTHH:MM:SSZ.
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
error-db = Database error: { $detail }

## Plural test message (Log window counter)

qso-count = { $count ->
    [one] { $count } QSO
   *[other] { $count } QSOs
}
