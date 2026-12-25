//! Reguły ze specyfikacji: Profile QSO, zapis QSO, dziedziczenie i operator.
//!
//! [`Logbook`] łączy otwarty log z sesją tej kopii programu. UI wywołuje tylko te metody.

use std::collections::HashMap;
use std::io::Write;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

use uuid::Uuid;

use crate::adif::{Adif, Duplicate, DuplicateOf, Field, ImportSummary, Reject};
use crate::dxcc::CtyList;
use crate::qsl::{ImportReport, QslSource};
use crate::error::{Error, Invalid, Result, field};
use crate::log::{Log, LogInfo};
use crate::contest::ContestNames;
use crate::model::{CardEdit, CardSent, CardState, Confirmation, Confirmations, ContactedRefs, DxccFields, NewQso, Propagation, Qso, QsoEdit, ImportItem, QsoProfile, QsoRecord, QsoRow, SentChange, SentState, SentView, UploadEdit, UploadService, UploadStatus, new_id};
use crate::session::Session;
use crate::station_fields::{STATION_FIELDS, by_column};
use crate::store::{LogRepository, OperatorRepository, ProfileRepository, QsoRepository};
use crate::sync::{LogSnapshot, ProfileQuestion, ProfilesOutcome, SyncOutcome};
use crate::time::{is_utc, now_utc};
use crate::values::{StationValues, Value};

/// Profil importowanych QSO (enforce-qso-profile-fields).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportProfile {
    /// Profil dopasowany albo utworzony osobno dla każdego QSO po polach stacji.
    Auto,
    /// Jeden wskazany profil dla całego pliku.
    Profile(Uuid),
}

/// Potwierdzenie operacji, która zmienia powiązane QSO.
///
/// Wywołanie z [`Confirm::No`] kończy się [`Error::NeedsConfirmation`] z liczbą QSO,
/// których dotyczy zmiana. Po potwierdzeniu przez użytkownika ponawiamy je z
/// [`Confirm::Yes`] i tą samą liczbą. Jeśli liczba w międzyczasie się zmieniła,
/// rdzeń prosi o potwierdzenie ponownie.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Confirm {
    No,
    Yes { affected: u64 },
}

/// Ścieżka usuwania Profilu QSO (design.md, D5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeleteMode {
    /// Profil razem z powiązanymi QSO.
    WithQsos,
    /// Profil bez QSO: QSO dostają na stałe wartości efektywne i tracą powiązanie.
    KeepQsos,
}

fn check_confirm(affected: u64, confirm: Confirm) -> Result<()> {
    match confirm {
        _ if affected == 0 => Ok(()),
        Confirm::Yes { affected: a } if a == affected => Ok(()),
        _ => Err(Error::NeedsConfirmation { affected }),
    }
}

fn required(value: &str, field: &'static str, upper: bool) -> Result<String> {
    let v = value.trim();
    if v.is_empty() {
        return Err(Error::Validation { field, kind: Invalid::Required });
    }
    Ok(if upper { v.to_uppercase() } else { v.to_owned() })
}

fn optional(value: Option<&str>, upper: bool) -> Option<String> {
    value.map(str::trim).filter(|v| !v.is_empty()).map(|v| if upper { v.to_uppercase() } else { v.to_owned() })
}

/// Znak stacji do porównania, bez rozróżniania wielkości liter.
fn station_call(station: &StationValues) -> Option<String> {
    station.text("station_call").map(|c| c.trim().to_uppercase())
}

pub(crate) fn validate_profile(name: &str, station: &StationValues) -> Result<String> {
    let name = required(name, field::PROFILE_NAME, false)?;
    if station.text("station_call").is_none() {
        return Err(Error::Validation { field: "station_call", kind: Invalid::Required });
    }
    if !crate::vucc::list_allows(station.text("my_vucc_grids"), station.text("my_grid")) {
        return Err(Error::Validation { field: "my_vucc_grids", kind: Invalid::GridNotInList });
    }
    Ok(name)
}

/// Czy tekst (wielkimi literami) jest lokatorem Maidenhead: pary `A–R`, `0–9`, `A–X`, `0–9`.
pub fn is_maidenhead(grid: &str) -> bool {
    let b = grid.as_bytes();
    if !matches!(b.len(), 2 | 4 | 6 | 8) {
        return false;
    }
    b.chunks(2).enumerate().all(|(i, pair)| {
        let ok = |c: u8| match i {
            0 => (b'A'..=b'R').contains(&c),
            2 => (b'A'..=b'X').contains(&c),
            _ => c.is_ascii_digit(),
        };
        ok(pair[0]) && ok(pair[1])
    })
}

fn validate_grid(grid: Option<&str>) -> Result<Option<String>> {
    let grid = optional(grid, true);
    if grid.as_deref().is_some_and(|g| !is_maidenhead(g)) {
        return Err(Error::Validation { field: field::GRID, kind: Invalid::NotAGrid });
    }
    Ok(grid)
}

/// Referencje korespondenta wielkimi literami, w formatach z `refs` (design.md D4 zmiany
/// `add-dx-cluster`); niepoprawna wskazuje swoje pole.
fn validate_refs(r: &ContactedRefs) -> Result<ContactedRefs> {
    let check = |value: &Option<String>, field: &'static str, ok: fn(&str) -> bool| -> Result<Option<String>> {
        let v = value.as_deref().map(crate::refs::normalize).filter(|v| !v.is_empty());
        if v.as_deref().is_some_and(|v| !ok(v)) {
            return Err(Error::Validation { field, kind: Invalid::NotAReference });
        }
        Ok(v)
    };
    Ok(ContactedRefs {
        sota_ref: check(&r.sota_ref, field::SOTA_REF, crate::refs::is_sota)?,
        pota_ref: check(&r.pota_ref, field::POTA_REF, crate::refs::is_pota)?,
        wwff_ref: check(&r.wwff_ref, field::WWFF_REF, crate::refs::is_wwff)?,
        iota: check(&r.iota, field::IOTA, crate::refs::is_iota)?,
    })
}

/// QSO do porównania z rekordem importu ADIF: z logu albo przyjęte wcześniej z pliku.
struct KnownQso {
    time: i64,
    /// `false`, gdy rekord pliku miał `TIME_ON` bez sekund.
    has_seconds: bool,
    /// Numer rekordu pliku; `None` = QSO z logu.
    record: Option<usize>,
}

/// QSO, którego duplikatem jest rekord o podanym czasie: z równym czasem albo z tej samej
/// minuty, gdy co najmniej jeden z nich nie ma sekund. Pierwszeństwo ma równy czas, potem
/// najwcześniejsze (exact-adif-duplicates D2). `known` jest posortowane po czasie.
fn find_duplicate(known: &[KnownQso], time: i64, has_seconds: bool) -> Option<&KnownQso> {
    let minute = time - time.rem_euclid(60);
    let from = known.partition_point(|k| k.time < minute);
    let same_minute = known[from..].iter().take_while(|k| k.time < minute + 60);
    same_minute.clone().find(|k| k.time == time).or_else(|| same_minute.clone().find(|k| !(has_seconds && k.has_seconds)))
}

/// QSO do wysłania do serwisu i liczba pominiętych z innym znakiem stacji (add-online-services D8).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PendingUploads {
    pub qsos: Vec<Qso>,
    pub other_station: usize,
    /// QSO bez znaku stacji, pominięte przy wyborze bez znaku konta (add-clublog-upload D8).
    pub no_station: usize,
}

/// Wynik edycji Profilu QSO.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileEdited {
    /// Nazwa profilu po zmianie.
    pub name: String,
    /// QSO, które dziedziczą zmieniane pola stacji.
    pub affected: u64,
    /// QSO wysłane do Club Log oznaczone jako „zmienione po wysłaniu” po zmianie znaku stacji
    /// (add-clublog-upload D7).
    pub clublog_modified: u64,
}

/// Wynik edycji QSO (add-online-services D6).
#[derive(Debug, Clone, PartialEq)]
pub struct QsoEdited {
    pub qso: Qso,
    /// Edycja zmieniła pole łączności QSO wysłanego do Club Log i program ustawił stan
    /// „zmienione po wysłaniu” (`M`).
    pub clublog_modified: bool,
}

/// Czy edycja zmienia pola łączności (znak, czas, częstotliwość, pasmo, emisja, raporty,
/// lokator, referencje, wymiana); potwierdzenia, stany wysłania, własna karta, DXCC, hrabstwo, propagacja
/// i satelita się nie liczą.
fn contact_changed(before: &QsoEdit, after: &QsoEdit) -> bool {
    (&before.call, &before.qso_time, before.freq_hz, &before.band, &before.mode, &before.rst_sent, &before.rst_rcvd)
        != (&after.call, &after.qso_time, after.freq_hz, &after.band, &after.mode, &after.rst_sent, &after.rst_rcvd)
        || (&before.grid, &before.refs) != (&after.grid, &after.refs)
        || (&before.stx_string, &before.srx_string, before.stx, before.srx, &before.state)
            != (&after.stx_string, &after.srx_string, after.stx, after.srx, &after.state)
}

/// Wynik przeliczenia DXCC.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DxccRecalc {
    /// QSO, w których uzupełniono kraj.
    pub filled: u64,
    /// QSO, którym nie udało się przypisać kraju (np. `/MM`).
    pub unassigned: u64,
}

pub(crate) const CONTINENTS: [&str; 7] = ["AF", "AN", "AS", "EU", "NA", "OC", "SA"];

/// Kraj DXCC i strefy w dozwolonych zakresach (DXCC 0–999, CQ 1–40, ITU 1–90).
fn validate_dxcc(d: &DxccFields) -> Result<DxccFields> {
    let range = |ok: bool, field: &'static str| if ok { Ok(()) } else { Err(Error::Validation { field, kind: Invalid::OutOfRange }) };
    range(d.dxcc.is_none_or(|v| (0..=999).contains(&v)), field::DXCC)?;
    range(d.cqz.is_none_or(|v| (1..=40).contains(&v)), field::CQZ)?;
    range(d.ituz.is_none_or(|v| (1..=90).contains(&v)), field::ITUZ)?;
    let cont = optional(d.cont.as_deref(), true);
    range(cont.as_deref().is_none_or(|c| CONTINENTS.contains(&c)), field::CONT)?;
    Ok(DxccFields { dxcc: d.dxcc, cont, cqz: d.cqz, ituz: d.ituz })
}

/// Potwierdzenie otrzymane bez daty dostaje dzisiejszą datę UTC; nieotrzymane nie ma daty.
fn validate_qsl(q: &Confirmations) -> Result<Confirmations> {
    let one = |c: &Confirmation, field: &'static str| -> Result<Confirmation> {
        if !c.received() {
            return Ok(Confirmation { rcvd: c.rcvd, date: None });
        }
        let date = match optional(c.date.as_deref(), false) {
            None => crate::time::today_adif(),
            Some(d) if crate::time::is_adif_date(&d) => d,
            Some(_) => return Err(Error::Validation { field, kind: Invalid::NotADate }),
        };
        Ok(Confirmation { rcvd: c.rcvd, date: Some(date) })
    };
    Ok(Confirmations {
        lotw: one(&q.lotw, field::LOTW_QSLRDATE)?,
        eqsl: one(&q.eqsl, field::EQSL_QSLRDATE)?,
        card: one(&q.card, field::QSLRDATE)?,
    })
}

/// Zmiany stanów wysłania z Edycji QSO: „wysłane” bez daty dostaje dzisiejszą datę UTC,
/// pozostałe stany nie mają daty (add-online-services D5).
fn validate_upload(u: &UploadEdit) -> Result<UploadEdit> {
    let mut out = UploadEdit::default();
    for service in UploadService::ALL {
        let Some(change) = u.get(service) else { continue };
        let field = match service {
            UploadService::Lotw => field::LOTW_QSLSDATE,
            UploadService::Eqsl => field::EQSL_QSLSDATE,
            UploadService::ClubLog => field::CLUBLOG_QSO_UPLOAD_DATE,
        };
        let date = match (change.view, optional(change.date.as_deref(), false)) {
            (SentView::Sent, None) => Some(crate::time::today_adif()),
            (SentView::Sent, Some(d)) if crate::time::is_adif_date(&d) => Some(d),
            (SentView::Sent, Some(_)) => return Err(Error::Validation { field, kind: Invalid::NotADate }),
            _ => None,
        };
        out.set(service, Some(SentChange { view: change.view, date }));
    }
    Ok(out)
}

/// Zmiany własnej karty z Edycji QSO: „wysłana” bez daty dostaje dzisiejszą datę UTC, pozostałe
/// stany nie mają daty (add-qsl-card-sending D3).
fn validate_card(c: &CardEdit) -> Result<CardEdit> {
    let state = match &c.state {
        None => None,
        Some((CardState::Sent, date)) => {
            let date = optional(date.as_deref(), false).unwrap_or_else(crate::time::today_adif);
            if !crate::time::is_adif_date(&date) {
                return Err(Error::Validation { field: field::QSLSDATE, kind: Invalid::NotADate });
            }
            Some((CardState::Sent, Some(date)))
        }
        Some((state, _)) => Some((*state, None)),
    };
    Ok(CardEdit { state, via: c.via, manager: c.manager.as_ref().map(|m| optional(m.as_deref(), false)) })
}

pub(crate) fn validate_qso(q: NewQso) -> Result<NewQso> {
    let call = required(&q.call, field::CALL, true)?;
    let band = optional(q.band.as_deref(), true);
    if q.freq_hz.is_some_and(|f| f <= 0) {
        return Err(Error::Validation { field: field::FREQ, kind: Invalid::NotPositive });
    }
    if q.freq_hz.is_none() && band.is_none() {
        return Err(Error::Validation { field: field::BAND_OR_FREQ, kind: Invalid::Required });
    }
    // Program nie poprawia wpisanego pasma; częstotliwość poza pasmami jest dozwolona
    // (constrain-adif-columns D5).
    if let Some(band) = &band {
        let known = crate::band::band_name(band).ok_or(Error::Validation { field: field::BAND, kind: Invalid::UnknownBand })?;
        if q.freq_hz.and_then(crate::band::band_for_freq).is_some_and(|b| b != known) {
            return Err(Error::Validation { field: field::FREQ, kind: Invalid::OutsideTxBand });
        }
    }
    let mode = required(&q.mode, field::MODE, true)?;
    for (field, serial) in [(field::STX, q.stx), (field::SRX, q.srx)] {
        if serial.is_some_and(|number| number < 0) {
            return Err(Error::Validation { field, kind: Invalid::Negative });
        }
    }
    let grid = validate_grid(q.grid.as_deref())?;
    let prop = validate_prop(&q.prop, grid.as_deref())?;
    Ok(NewQso {
        call,
        freq_hz: q.freq_hz,
        band,
        mode,
        rst_sent: optional(q.rst_sent.as_deref(), true),
        rst_rcvd: optional(q.rst_rcvd.as_deref(), true),
        stx_string: q.stx_string,
        srx_string: q.srx_string,
        stx: q.stx,
        srx: q.srx,
        state: q.state,
        cnty: optional(q.cnty.as_deref(), false),
        grid,
        name: optional(q.name.as_deref(), false),
        qth: optional(q.qth.as_deref(), false),
        tx_pwr: validate_power(q.tx_pwr)?,
        comment: optional(q.comment.as_deref().map(|c| c.replace(['\r', '\n'], " ")).as_deref(), false),
        solar: validate_solar(q.solar)?,
        prop,
        refs: validate_refs(&q.refs)?,
        dxcc: validate_dxcc(&q.dxcc)?,
        overrides: q.overrides,
    })
}

/// Moc w watach: liczba nieujemna.
fn validate_power(power: Option<f64>) -> Result<Option<f64>> {
    match power {
        Some(p) if !p.is_finite() || p < 0.0 => Err(Error::Validation { field: field::TX_PWR, kind: Invalid::OutOfRange }),
        p => Ok(p),
    }
}

/// Propagacja, odbiór i lokatory graniczne w zapisie kolumn (add-vucc-award D3), zgodne ze
/// sobą i z lokatorem korespondenta `grid` (add-qso-propagation-entry D2).
fn validate_prop(p: &Propagation, grid: Option<&str>) -> Result<Propagation> {
    let check = |value: &Option<String>, field: &'static str, kind: Invalid, ok: fn(&str) -> Option<String>| -> Result<Option<String>> {
        let Some(v) = optional(value.as_deref(), false) else { return Ok(None) };
        ok(&v).map(Some).ok_or(Error::Validation { field, kind })
    };
    if p.freq_rx.is_some_and(|f| f <= 0) {
        return Err(Error::Validation { field: field::FREQ_RX, kind: Invalid::NotPositive });
    }
    let out = Propagation {
        prop_mode: check(&p.prop_mode, field::PROP_MODE, Invalid::OutOfRange, |v| crate::band::prop_mode(v).map(str::to_owned))?,
        sat_name: optional(p.sat_name.as_deref(), false),
        band_rx: check(&p.band_rx, field::BAND_RX, Invalid::OutOfRange, |v| crate::band::band_edges(v).map(|_| v.to_uppercase()))?,
        freq_rx: p.freq_rx,
        vucc_grids: check(&p.vucc_grids, field::VUCC_GRIDS, Invalid::NotAGridList, crate::vucc::parse_grid_list)?,
    };
    // Częstotliwość poza wszystkimi pasmami jest dozwolona, tak jak przy imporcie.
    if let (Some(band), Some(freq_band)) = (&out.band_rx, out.freq_rx.and_then(crate::band::band_for_freq))
        && band != freq_band
    {
        return Err(Error::Validation { field: field::FREQ_RX, kind: Invalid::OutsideBand });
    }
    if !crate::vucc::list_allows(out.vucc_grids.as_deref(), grid) {
        return Err(Error::Validation { field: field::VUCC_GRIDS, kind: Invalid::GridNotInList });
    }
    Ok(out)
}

fn validate_solar(s: crate::model::SolarIndices) -> Result<crate::model::SolarIndices> {
    match s.out_of_range() {
        Some(field) => Err(Error::Validation { field, kind: Invalid::OutOfRange }),
        None => Ok(s),
    }
}

/// O ile sekund czas nowego QSO może wyprzedzać zegar komputera, który może się spóźniać.
const FUTURE_TOLERANCE: i64 = 5 * 60;

/// Czas nowego QSO: podany przez operatora albo bieżący (add-manual-qso-time D2).
fn new_qso_time(time: Option<String>) -> Result<String> {
    let now = now_utc();
    let Some(time) = time else { return Ok(now) };
    let invalid = |kind| Error::Validation { field: field::QSO_TIME, kind };
    let at = crate::time::parse_utc(&time).ok_or(invalid(Invalid::NotAUtcTime))?;
    if crate::time::parse_utc(&now).is_some_and(|now| at > now + FUTURE_TOLERANCE) {
        return Err(invalid(Invalid::InFuture));
    }
    Ok(time)
}

fn validate_edit(e: QsoEdit) -> Result<QsoEdit> {
    let qso_time = e.qso_time.trim().to_uppercase();
    if qso_time.is_empty() {
        return Err(Error::Validation { field: field::QSO_TIME, kind: Invalid::Required });
    }
    if !is_utc(&qso_time) {
        return Err(Error::Validation { field: field::QSO_TIME, kind: Invalid::NotAUtcTime });
    }
    let q = validate_qso(NewQso {
        call: e.call,
        freq_hz: e.freq_hz,
        band: e.band,
        mode: e.mode,
        rst_sent: e.rst_sent,
        rst_rcvd: e.rst_rcvd,
        stx_string: e.stx_string,
        srx_string: e.srx_string,
        stx: e.stx,
        srx: e.srx,
        state: e.state,
        cnty: e.cnty,
        grid: e.grid,
        name: e.name,
        qth: e.qth,
        comment: e.comment,
        tx_pwr: e.tx_pwr,
        solar: e.solar,
        prop: Propagation { prop_mode: e.prop_mode, sat_name: e.sat_name, band_rx: e.band_rx, freq_rx: e.freq_rx, vucc_grids: e.vucc_grids },
        refs: e.refs,
        dxcc: e.dxcc,
        overrides: StationValues::new(),
    })?;
    let qsl = validate_qsl(&e.qsl)?;
    let upload = validate_upload(&e.upload)?;
    let card_sent = validate_card(&e.card_sent)?;
    Ok(QsoEdit {
        profile_id: e.profile_id,
        call: q.call,
        qso_time,
        freq_hz: q.freq_hz,
        band: q.band,
        mode: q.mode,
        rst_sent: q.rst_sent,
        rst_rcvd: q.rst_rcvd,
        stx_string: q.stx_string,
        srx_string: q.srx_string,
        stx: q.stx,
        srx: q.srx,
        state: q.state,
        cnty: q.cnty,
        grid: q.grid,
        name: q.name,
        qth: q.qth,
        comment: q.comment,
        tx_pwr: q.tx_pwr,
        solar: q.solar,
        prop_mode: q.prop.prop_mode,
        sat_name: q.prop.sat_name,
        band_rx: q.prop.band_rx,
        freq_rx: q.prop.freq_rx,
        vucc_grids: q.prop.vucc_grids,
        refs: q.refs,
        dxcc: q.dxcc,
        qsl,
        upload,
        card_sent,
    })
}

/// Otwarty log z sesją tej kopii programu.
#[derive(Debug)]
pub struct Logbook {
    log: Log,
    session: Session,
}

impl Logbook {
    /// Rozpoczyna sesję na logu. `multi_op` to ustawienie tej kopii programu.
    pub fn new(log: Log, multi_op: bool) -> Self {
        Self { log, session: Session::start(multi_op) }
    }

    /// Zdarzenia z tła otwartego logu.
    pub(crate) fn store(&self) -> &crate::store::Store {
        self.log.store()
    }

    /// Po cudzej zmianie: identyfikator aktywnego profilu, którego już nie ma i który przestaje
    /// być aktywny.
    pub(crate) async fn drop_missing_profile(&mut self) -> Result<Option<Uuid>> {
        let Some(id) = self.session.active_profile() else { return Ok(None) };
        if self.log.store().get_profile(id).await?.is_some() {
            return Ok(None);
        }
        self.session.set_active_profile(None);
        Ok(Some(id))
    }

    pub fn info(&self) -> &LogInfo {
        self.log.info()
    }

    pub fn session(&self) -> &Session {
        &self.session
    }

    /// Zapis gotowych rekordów importu w jednej transakcji, z rozstrzyganiem profili Auto.
    pub async fn import_items(&self, items: Vec<ImportItem>, progress: Option<&AtomicU64>) -> Result<crate::model::ImportWrite> {
        self.log.store().insert_import(&items, &Default::default(), progress).await
    }

    /// Zamyka log.
    pub async fn close(self) {
        self.log.close().await;
    }

    // ---- Uzgadnianie logów (add-log-sync-import) --------------------------

    /// Profile i QSO logu odczytane w jednej chwili.
    pub async fn snapshot(&self) -> Result<LogSnapshot> {
        self.log.store().snapshot().await
    }

    /// Importuje migawkę logu slave do tego logu (master), w całości albo wcale. Gdy potrzebna
    /// jest zgoda inna niż `approved`, niczego nie zapisuje i zwraca pytania (design D5).
    pub async fn sync_import(&self, slave: &LogSnapshot, approved: &[ProfileQuestion]) -> Result<SyncOutcome> {
        self.log.store().sync_import(slave, approved).await
    }

    /// Przyjmuje profile z mastera w tym logu (slave), wszystkie albo żadnego (design D7).
    pub async fn receive_profiles(&self, sent: &[QsoProfile], approved: &[ProfileQuestion]) -> Result<ProfilesOutcome> {
        self.log.store().receive_profiles(sent, approved).await
    }

    // ---- Profile QSO ----------------------------------------------------

    pub async fn create_profile(&self, name: &str, station: StationValues) -> Result<QsoProfile> {
        let name = validate_profile(name, &station)?;
        let p = QsoProfile { id: new_id(), name, locked: false, station };
        self.log.store().insert_profile(&p).await?;
        Ok(p)
    }

    pub async fn profiles(&self) -> Result<Vec<QsoProfile>> {
        self.log.store().list_profiles().await
    }

    pub async fn profile(&self, id: Uuid) -> Result<QsoProfile> {
        self.log.store().get_profile(id).await?.ok_or(Error::ProfileNotFound)
    }

    /// Zmienia nazwę i pola stacji profilu. Gdy zmiana dotyczy QSO, które dziedziczą
    /// zmieniane pola, wymaga potwierdzenia. Zwraca liczbę tych QSO i liczbę QSO oznaczonych
    /// dla Club Log jako „zmienione po wysłaniu” po zmianie znaku stacji (add-clublog-upload D7).
    pub async fn edit_profile(&self, id: Uuid, name: &str, station: StationValues, confirm: Confirm) -> Result<ProfileEdited> {
        let current = self.profile(id).await?;
        if current.locked {
            return Err(Error::ProfileLocked);
        }
        let name = validate_profile(name, &station)?;
        let changed = current.station.changed_columns(&station);
        let affected = self.log.store().count_qsos_inheriting(id, &changed).await?;
        check_confirm(affected, confirm)?;
        let call_changed = station_call(&current.station) != station_call(&station);
        let updated = QsoProfile { id, name, locked: false, station };
        let Some(clublog_modified) = self.log.store().update_profile(&updated, call_changed).await? else {
            // Profil zablokowano albo usunięto w międzyczasie (np. w innej kopii programu).
            return Err(self.profile(id).await.map_or(Error::ProfileNotFound, |_| Error::ProfileLocked));
        };
        Ok(ProfileEdited { name: updated.name, affected, clublog_modified })
    }

    /// Usuwa nadpisania pól stacji we wszystkich QSO profilu, po potwierdzeniu.
    /// Zwraca liczbę zmienionych QSO.
    pub async fn restore_profile_data(&self, id: Uuid, confirm: Confirm) -> Result<u64> {
        if self.profile(id).await?.locked {
            return Err(Error::ProfileLocked);
        }
        let affected = self.log.store().count_qsos_with_overrides(id).await?;
        check_confirm(affected, confirm)?;
        self.log.store().clear_overrides(id).await
    }

    /// Zakłada albo zdejmuje blokadę profilu.
    pub async fn set_profile_locked(&self, id: Uuid, locked: bool) -> Result<()> {
        if self.log.store().set_profile_locked(id, locked).await? { Ok(()) } else { Err(Error::ProfileNotFound) }
    }

    /// Liczba QSO powiązanych z profilem (do ostrzeżeń w UI).
    pub async fn profile_qso_count(&self, id: Uuid) -> Result<u64> {
        self.log.store().count_profile_qsos(id).await
    }

    /// Usuwa profil wybraną ścieżką. Usunięcie razem z QSO wymaga potwierdzenia
    /// liczby usuwanych QSO. Usunięty aktywny profil przestaje być aktywny.
    /// Zwraca liczbę usuniętych albo zachowanych QSO.
    pub async fn delete_profile(&mut self, id: Uuid, mode: DeleteMode, confirm: Confirm) -> Result<u64> {
        if self.profile(id).await?.locked {
            return Err(Error::ProfileLocked);
        }
        let store = self.log.store();
        let n = match mode {
            DeleteMode::WithQsos => {
                check_confirm(store.count_profile_qsos(id).await?, confirm)?;
                store.delete_profile_with_qsos(id).await?
            }
            DeleteMode::KeepQsos => store.delete_profile_keep_qsos(id).await?,
        };
        if self.session.active_profile() == Some(id) {
            self.session.set_active_profile(None);
        }
        Ok(n)
    }

    /// Ustawia aktywny Profil QSO. Nie zmienia operatora sesji.
    pub fn clear_active_profile(&mut self) {
        self.session.set_active_profile(None);
    }

    pub async fn set_active_profile(&mut self, id: Uuid) -> Result<()> {
        self.profile(id).await?;
        self.session.set_active_profile(Some(id));
        Ok(())
    }

    // ---- QSO --------------------------------------------------------------

    /// Zapisuje QSO z czasem UTC chwili zapisu, aktywnym Profilem QSO i operatorem sesji.
    pub async fn save_qso(&self, qso: NewQso) -> Result<Qso> {
        self.save_qso_at(qso, None).await
    }

    /// Jak [`Self::save_qso`], z czasem podanym przez operatora; `None` to chwila zapisu
    /// (add-manual-qso-time D1).
    pub async fn save_qso_at(&self, qso: NewQso, time: Option<String>) -> Result<Qso> {
        if self.session.operator_pending() {
            return Err(Error::OperatorNotChosen);
        }
        let profile_id = self.session.active_profile().ok_or(Error::NoActiveProfile)?;
        let qso_time = new_qso_time(time)?;
        let qso = validate_qso(qso)?;
        // Dane własnej stacji pochodzą z profilu (enforce-qso-profile-fields): ręczne
        // nadpisanie pola stacji jest odrzucane także z pominięciem formularza.
        if let Some(field) = STATION_FIELDS.iter().find(|f| qso.overrides.get(f.column).is_some()) {
            return Err(Error::Validation { field: field.column, kind: Invalid::ProtectedByProfile });
        }
        let record = QsoRecord {
            id: new_id(),
            profile_id: Some(profile_id),
            qso_time,
            operator: self.session.operator().map(str::to_owned),
            qso,
            qsl: Confirmations::default(),
            upload: UploadStatus::default(),
            card_sent: CardSent::default(),
            adif_extra: None,
        };
        self.log.store().insert_qso(&record).await?;
        self.qso(record.id).await
    }

    /// Zapis gotowego QSO z `LoggedADIF` WSJT-X (add-wsjt-x-udp D5, D6): dokładnie jeden
    /// rekord ADIF, czas z `QSO_DATE` i `TIME_ON`, Profil QSO z chwili odbioru komunikatu
    /// (`None`: bez profilu), operator z rekordu albo sesji. Pola stacji z rekordu są
    /// wartościami QSO. Kraj DXCC bez pola `DXCC` w rekordzie pochodzi z listy krajów `cty`.
    /// Przy profilu wszystkie pola stacji dziedziczą jego wartości (także puste), a jawnie
    /// otrzymane różne wartości wraca w `kept_profile` (enforce-qso-profile-fields).
    /// `Ok(None)`: to samo QSO jest już w logu.
    pub async fn save_logged_adif(&self, adif: &str, profile: Option<Uuid>, cty: Option<&CtyList>) -> Result<Option<crate::model::LoggedAdifSaved>> {
        self.save_logged_adif_with(adif, profile, cty, crate::model::SolarIndices::default()).await
    }

    /// Jak [`Logbook::save_logged_adif`], z pogodą kosmiczną `solar` dla pól, których rekord nie
    /// podaje (add-qso-space-weather): wartość z rekordu ma pierwszeństwo.
    pub async fn save_logged_adif_with(
        &self,
        adif: &str,
        profile: Option<Uuid>,
        cty: Option<&CtyList>,
        solar: crate::model::SolarIndices,
    ) -> Result<Option<crate::model::LoggedAdifSaved>> {
        let parsed = crate::adif::parse(adif.as_bytes()).map_err(|_| Error::NotAdif)?;
        let [rec] = parsed.records.as_slice() else { return Err(Error::NotAdif) };
        let q = crate::adif::to_qso(rec).map_err(|r| {
            let (field, kind) = match r {
                Reject::NoCall => (field::CALL, Invalid::Required),
                Reject::NoTime => (field::QSO_TIME, Invalid::NotAUtcTime),
                Reject::NoBandOrFreq => (field::BAND_OR_FREQ, Invalid::Required),
                Reject::UnknownBand => (field::BAND, Invalid::UnknownBand),
                Reject::BandMismatch { .. } => (field::FREQ, Invalid::OutsideTxBand),
                Reject::NoMode => (field::MODE, Invalid::Required),
                Reject::Invalid(f) => (f, Invalid::Required),
            };
            Error::Validation { field, kind }
        })?;
        let mut qso = validate_qso(q.qso)?;
        qso.solar = crate::model::SolarIndices {
            sfi: qso.solar.sfi.or(solar.sfi),
            k_index: qso.solar.k_index.or(solar.k_index),
            a_index: qso.solar.a_index.or(solar.a_index),
        };
        if qso.dxcc.dxcc.is_none()
            && let Some(info) = cty.and_then(|c| c.lookup(&qso.call))
        {
            qso.dxcc = DxccFields::from_info(&info);
        }
        let mut kept_profile = Vec::new();
        if let Some(p) = profile {
            // QSO dziedziczy wszystkie pola stacji, a różnica od profilu trafia do ostrzeżenia
            // (wsjtx-inherit-profile-fields, trim-station-fields).
            let profile = self.profile(p).await?;
            qso.overrides.retain_different(&profile.station);
            for f in STATION_FIELDS {
                if let Some(received) = qso.overrides.get(f.column) {
                    kept_profile.push(crate::model::StationDiff { column: f.column, profile: profile.station.get(f.column).cloned(), received: received.clone() });
                }
            }
            qso.overrides = StationValues::new();
        }
        let record = QsoRecord {
            id: new_id(),
            profile_id: profile,
            qso_time: q.qso_time,
            operator: q.operator.or_else(|| self.session.operator().map(str::to_owned)),
            qso,
            qsl: q.qsl,
            // Nowe QSO z WSJT-X ma wszystkie stany „do wysłania” (qsl-confirmations).
            upload: UploadStatus::default(),
            // Karta też jest „niewysłana”; droga i manager z rekordu zostają.
            card_sent: CardSent { state: CardState::No, date: None, ..q.card_sent },
            adif_extra: crate::adif::encode_fields(&q.extra),
        };
        if !self.log.store().insert_qso_if_new(&record).await? {
            return Ok(None);
        }
        Ok(Some(crate::model::LoggedAdifSaved { qso: self.qso(record.id).await?, kept_profile }))
    }

    /// Uzupełnia kraj DXCC w QSO, które go nie mają (add-dxcc D3), paczkami po 1000 QSO
    /// w osobnych transakcjach. QSO z zapisanym krajem (także poprawionym ręcznie) nie są
    /// zmieniane.
    pub async fn recalc_dxcc(&self, list: &CtyList) -> Result<DxccRecalc> {
        let todo = self.log.store().qsos_without_dxcc().await?;
        let mut out = DxccRecalc::default();
        for chunk in todo.chunks(1000) {
            let batch: Vec<(Uuid, DxccFields)> = chunk
                .iter()
                .filter_map(|(id, call)| list.lookup(call).map(|i| (*id, DxccFields::from_info(&i))))
                .collect();
            out.unassigned += (chunk.len() - batch.len()) as u64;
            out.filled += self.log.store().fill_dxcc(&batch).await?;
        }
        Ok(out)
    }

    /// Import potwierdzeń LoTW albo eQSL z pliku ADIF (add-dxcc D5). Plik bez rekordów ADIF
    /// jest odrzucany bez zmian w logu; zmienia się tylko potwierdzenie danego rodzaju, a z LoTW
    /// także dane korespondenta (add-lotw-qso-details), z kontynentem nowego DXCC z listy `cty`.
    pub async fn import_confirmations(&self, source: QslSource, data: &[u8], cty: Option<&crate::dxcc::CtyList>) -> Result<ImportReport> {
        let adif = crate::adif::parse(data).map_err(|_| Error::NotAdif)?;
        let rows = self.log.store().qso_match_rows(source).await?;
        let plan = crate::qsl::plan(source, &adif, &rows, &crate::time::today_adif(), cty);
        self.log.store().set_confirmations(source, &plan.confirmations, &plan.details, None).await?;
        Ok(plan.report)
    }

    /// Potwierdzenia pobrane z serwisu `service` (add-online-services D8): te same zasady
    /// i raport co import z pliku, a w tej samej transakcji data pobrania `at` (`YYYYMMDD`).
    /// Odpowiedź, która nie jest ADIF, nie zmienia logu ani daty pobrania; sam nagłówek
    /// (`<EOH>` bez rekordów) to poprawna odpowiedź „brak nowych potwierdzeń”.
    pub async fn import_downloaded_confirmations(
        &self,
        source: QslSource,
        service: &str,
        data: &[u8],
        at: &str,
        cty: Option<&crate::dxcc::CtyList>,
    ) -> Result<ImportReport> {
        let header_only = String::from_utf8_lossy(data).to_ascii_uppercase().contains("<EOH>");
        let adif = match crate::adif::parse(data) {
            Ok(adif) => adif,
            Err(_) if header_only => Adif::default(),
            Err(_) => return Err(Error::NotAdif),
        };
        let rows = self.log.store().qso_match_rows(source).await?;
        let plan = crate::qsl::plan(source, &adif, &rows, at, cty);
        self.log.store().set_confirmations(source, &plan.confirmations, &plan.details, Some((service, at))).await?;
        Ok(plan.report)
    }

    /// Data ostatniego udanego pobrania potwierdzeń z serwisu (`YYYYMMDD`).
    pub async fn last_download(&self, service: &str) -> Result<Option<String>> {
        self.log.store().last_download(service).await
    }

    /// QSO do wysłania do serwisu (add-online-services D8): stan „do wysłania” (dla Club Log
    /// także `M`) i efektywny znak stacji równy znakowi konta bez rozróżniania wielkości liter.
    /// Pozostałe QSO do wysłania liczy jako pominięte z powodu innego znaku stacji. Bez znaku
    /// konta (`None`, Club Log) zwraca QSO wszystkich znaków stacji i liczy QSO bez znaku.
    pub async fn pending_uploads(&self, service: UploadService, station_call: Option<&str>) -> Result<PendingUploads> {
        let pending = self.log.store().pending_uploads(service).await?;
        let call = |q: &Qso| q.station.text("station_call").map(|c| c.trim().to_uppercase()).filter(|c| !c.is_empty());
        Ok(match station_call {
            Some(account) => {
                let account = account.trim().to_uppercase();
                let (qsos, other): (Vec<Qso>, Vec<Qso>) = pending.into_iter().partition(|q| call(q).is_some_and(|c| c == account));
                PendingUploads { qsos, other_station: other.len(), no_station: 0 }
            }
            // Bez znaku konta (Club Log): wszystkie QSO ze znakiem stacji, każde do logu swojego znaku.
            None => {
                let (qsos, none): (Vec<Qso>, Vec<Qso>) = pending.into_iter().partition(|q| call(q).is_some());
                PendingUploads { qsos, other_station: 0, no_station: none.len() }
            }
        })
    }

    /// Stan „wysłane” z datą `YYYYMMDD` w podanych QSO, w jednej transakcji (D8).
    pub async fn mark_uploaded(&self, service: UploadService, ids: &[Uuid], date: &str) -> Result<u64> {
        if !crate::time::is_adif_date(date) {
            return Err(Error::Validation { field: service.columns().1, kind: Invalid::NotADate });
        }
        self.log.store().mark_uploaded(service, ids, date).await
    }

    /// QSO z kartą „w kolejce do druku”, z efektywnymi danymi stacji (add-qsl-label-printing D1).
    pub async fn queued_cards(&self) -> Result<Vec<Qso>> {
        self.log.store().queued_cards().await
    }

    /// Oznacza karty jako wysłane z datą `YYYYMMDD`: tylko te, które nadal są w kolejce,
    /// w jednej transakcji (add-qsl-label-printing D6). Zwraca ich liczbę.
    pub async fn mark_cards_sent(&self, ids: &[Uuid], date: &str) -> Result<u64> {
        if !crate::time::is_adif_date(date) {
            return Err(Error::Validation { field: "qslsdate", kind: Invalid::NotADate });
        }
        self.log.store().mark_cards_sent(ids, date).await
    }

    /// Import próśb o karty przez biuro z pliku Club Log OQRS (add-clublog-oqrs-bureau): zmienia
    /// tylko stan i drogę własnej karty w QSO znaku stacji z nagłówka pliku.
    pub async fn import_card_requests(&self, data: &[u8]) -> Result<crate::qsl::CardRequestReport> {
        let station = crate::qsl::request_station(data)?;
        // Nagłówek jest już rozpoznany, więc błąd oznacza plik bez rekordów.
        let adif = crate::adif::parse(data).unwrap_or_default();
        let rows = self.log.store().card_rows(&station).await?;
        let (changes, mut report) = crate::qsl::plan_card_requests(&station, &adif, &rows);
        let changed = self.log.store().queue_cards(&changes).await?;
        // Karty zmienione przez kogoś między odczytem a zapisem zostały bez zmian.
        for c in changes.iter().filter(|c| !changed.contains(&c.id)) {
            *(if c.queue { &mut report.queued } else { &mut report.route_filled }) -= 1;
            report.unchanged += 1;
        }
        Ok(report)
    }

    /// Oznacza karty zamówione przez operatora u korespondentów (add-clublog-oqrs D4): zamówienia
    /// to rekordy ADIF ze znakiem stacji. Zmienia tylko karty nieotrzymane.
    pub async fn apply_card_orders(&self, orders: &[Vec<crate::adif::Field>]) -> Result<crate::qsl::CardOrderReport> {
        let mut rows = std::collections::HashMap::new();
        for station in orders.iter().map(|o| crate::qsl::order_station(o)).collect::<std::collections::BTreeSet<_>>() {
            let cards = self.log.store().card_rows(&station).await?;
            rows.insert(station, cards);
        }
        let (ids, mut report) = crate::qsl::plan_card_orders(orders, &rows);
        let changed = self.log.store().order_cards(&ids).await?;
        // Karty zmienione przez kogoś między odczytem a zapisem zostały bez zmian.
        report.unchanged += ids.len() - changed.len();
        report.marked = changed.len();
        Ok(report)
    }

    /// Wstawia gotowe QSO w jednej transakcji: wszystkie albo żadne (add-adif-exchange D4).
    /// Każde QSO przechodzi walidację jak przy zapisie; czas, operator, Profil QSO
    /// i nadpisania pochodzą z rekordu, a nie z sesji.
    pub async fn import_qsos(&self, records: Vec<QsoRecord>, progress: Option<&AtomicU64>) -> Result<u64> {
        let records = records
            .into_iter()
            .map(|mut r| {
                if !is_utc(&r.qso_time) {
                    return Err(Error::Validation { field: field::QSO_TIME, kind: Invalid::NotAUtcTime });
                }
                r.qso = validate_qso(r.qso)?;
                Ok(r)
            })
            .collect::<Result<Vec<_>>>()?;
        self.log.store().insert_qsos(&records, progress).await
    }

    /// Import rekordów pliku ADIF (add-adif-exchange D2, D4; enforce-qso-profile-fields):
    /// odwzorowanie pól, pominięcie rekordów niekompletnych i duplikatów, zapis w jednej
    /// transakcji. Auto dopasowuje albo tworzy profil każdego QSO po 16 polach stacji i nazwie z pliku
    /// i odrzuca cały plik z rekordem bez STATION_CALLSIGN. Przy wskazanym profilu różne,
    /// podane dane stacji zostają nadpisaniami w QSO, a różnice trafiają do `warnings`.
    /// `progress` dostaje liczbę zapisanych dotąd QSO.
    pub async fn import_adif(&self, adif: &Adif, target: ImportProfile, progress: Option<&AtomicU64>) -> Result<ImportSummary> {
        self.import_adif_named(adif, target, &ContestNames::new(), progress).await
    }

    /// Jak [`Logbook::import_adif`], z nazwami zawodów dla profili tworzonych w trybie Auto
    /// (name-import-profiles-by-contest D1).
    pub async fn import_adif_named(
        &self,
        adif: &Adif,
        target: ImportProfile,
        contests: &ContestNames,
        progress: Option<&AtomicU64>,
    ) -> Result<ImportSummary> {
        let chosen = match target {
            ImportProfile::Profile(id) => Some(self.profile(id).await?),
            ImportProfile::Auto => None,
        };
        if chosen.is_none() {
            // Przed walidacją i deduplikacją: także rekordy pomijane później blokują plik.
            let missing = |rec: &[Field]| crate::adif::get(rec, "STATION_CALLSIGN").is_none_or(|v| v.trim().is_empty());
            let records: Vec<usize> = adif.records.iter().enumerate().filter(|(_, rec)| missing(rec)).map(|(i, _)| i + 1).collect();
            if !records.is_empty() {
                return Err(Error::MissingStationCall { records });
            }
        }
        let mut index: HashMap<(String, Option<String>, String), Vec<KnownQso>> = HashMap::new();
        for (call, band, mode, time) in self.log.store().dup_keys().await? {
            if let Some(t) = crate::time::parse_utc(&time) {
                index.entry((call, band, mode)).or_default().push(KnownQso { time: t, has_seconds: true, record: None });
            }
        }
        for known in index.values_mut() {
            known.sort_unstable_by_key(|k| k.time);
        }
        let mut out = ImportSummary { records: adif.records.len(), auto: chosen.is_none(), ..Default::default() };
        let mut records = Vec::new();
        for (i, rec) in adif.records.iter().enumerate() {
            let q = match crate::adif::to_qso(rec) {
                Ok(q) => q,
                Err(reason) => {
                    out.rejected.push((i + 1, reason));
                    continue;
                }
            };
            let mut qso = match validate_qso(q.qso) {
                Ok(v) => v,
                Err(Error::Validation { field, .. }) => {
                    out.rejected.push((i + 1, Reject::Invalid(field)));
                    continue;
                }
                Err(e) => return Err(e),
            };
            let time = crate::time::parse_utc(&q.qso_time).ok_or(Error::Validation { field: field::QSO_TIME, kind: Invalid::NotAUtcTime })?;
            let known = index.entry((qso.call.clone(), qso.band.clone(), qso.mode.clone())).or_default();
            if let Some(first) = find_duplicate(known, time, q.has_seconds) {
                let of = match first.record {
                    Some(record) => DuplicateOf::Record(record),
                    None => DuplicateOf::Log { qso_time: crate::time::format_utc(first.time) },
                };
                out.duplicates.push(Duplicate {
                    record: i + 1,
                    call: qso.call,
                    band: qso.band,
                    mode: qso.mode,
                    qso_time: q.qso_time,
                    has_seconds: q.has_seconds,
                    of,
                });
                continue;
            }
            let at = known.partition_point(|k| k.time < time);
            known.insert(at, KnownQso { time, has_seconds: q.has_seconds, record: Some(i + 1) });
            out.bands_corrected += q.bands_corrected;
            for f in &q.extra {
                *out.extra_fields.entry(f.name.clone()).or_default() += 1;
            }
            if let Some(p) = &chosen {
                qso.overrides.retain_different(&p.station);
                for f in STATION_FIELDS {
                    if let Some(v) = qso.overrides.get(f.column) {
                        let profile_value = p.station.get(f.column).map_or_else(|| "none".to_owned(), Value::to_string);
                        out.warnings.push(format!("ADIF import: record {}, profile {}, {}: profile {profile_value}, imported {v}", i + 1, p.name, f.adif));
                    }
                }
            }
            records.push(ImportItem { auto: chosen.is_none(), profile_name: q.profile_name, record: QsoRecord {
                id: new_id(),
                profile_id: chosen.as_ref().map(|p| p.id),
                qso_time: q.qso_time,
                operator: q.operator,
                qso,
                qsl: q.qsl,
                upload: q.upload,
                card_sent: q.card_sent,
                adif_extra: crate::adif::encode_fields(&q.extra),
            } });
        }
        let written = self.log.store().insert_import(&records, contests, progress).await?;
        out.imported = written.imported;
        out.profiles_created = written.profiles_created;
        Ok(out)
    }

    /// Pola dodatkowe ADIF zapisanego QSO, w kolejności z pliku.
    pub async fn adif_extra(&self, id: Uuid) -> Result<Vec<Field>> {
        Ok(self.log.store().adif_extra(id).await?.as_deref().map(crate::adif::decode_fields).unwrap_or_default())
    }

    /// Eksport do ADIF (add-adif-exchange D3, D6): całego logu (`ids` = `None`) albo podanych
    /// QSO, od najstarszego. `progress` dostaje liczbę zapisanych dotąd QSO. Zwraca liczbę QSO.
    pub async fn export_adif(&self, ids: Option<&[Uuid]>, out: &mut impl Write, progress: Option<&AtomicU64>) -> Result<u64> {
        // Nazwy profili czytane raz, przed QSO (add-adif-profile-name D2).
        let names: HashMap<Uuid, String> = self.profiles().await?.into_iter().map(|p| (p.id, p.name)).collect();
        let mut buf = String::new();
        crate::adif::write_header(&mut buf, &crate::adif::header_fields(&now_utc()));
        out.write_all(buf.as_bytes())?;
        let mut n = 0;
        self.log
            .store()
            .export_rows(ids, &mut |q, extra| {
                buf.clear();
                let profile = q.profile_id.and_then(|id| names.get(&id)).map(String::as_str);
                crate::adif::write_record(&mut buf, &crate::adif::export_record(&q, profile, extra.as_deref()));
                out.write_all(buf.as_bytes())?;
                n += 1;
                if let Some(p) = progress {
                    p.store(n, Ordering::Relaxed);
                }
                Ok(())
            })
            .await?;
        out.flush()?;
        Ok(n)
    }

    /// Eksport do pliku; plik przerwanego eksportu jest usuwany.
    pub async fn export_adif_file(&self, ids: Option<&[Uuid]>, path: &Path, progress: Option<&AtomicU64>) -> Result<u64> {
        let mut out = std::io::BufWriter::new(std::fs::File::create(path)?);
        let r = self.export_adif(ids, &mut out, progress).await;
        drop(out);
        if r.is_err() {
            let _ = std::fs::remove_file(path);
        }
        r
    }

    /// Eksport QSO SOTA do pliku CSV V2 (add-sota-csv-export D1): QSO z własnym szczytem,
    /// szczytem korespondenta albo oboma, w kolejności czasu. Plik bez żadnego wiersza albo po
    /// błędzie zapisu jest usuwany.
    pub async fn export_sota_file(&self, ids: Option<&[Uuid]>, path: &Path) -> Result<crate::sota::SotaExport> {
        let mut rows = Vec::new();
        self.log
            .store()
            .export_rows(ids, &mut |q, _| {
                if crate::sota::is_sota(&q) {
                    rows.push(q);
                }
                Ok(())
            })
            .await?;
        rows.sort_by(|a, b| (a.qso_time.as_str(), a.id).cmp(&(b.qso_time.as_str(), b.id)));
        let (file, report) = crate::sota::build(&rows);
        if report.written == 0 {
            let _ = std::fs::remove_file(path);
            return Ok(report);
        }
        if let Err(e) = std::fs::write(path, file) {
            let _ = std::fs::remove_file(path);
            return Err(e.into());
        }
        Ok(report)
    }

    /// Zestawienie „zrobione/potwierdzone” całego logu (add-dxcc D4).
    pub async fn worked_summary(&self) -> Result<Vec<crate::model::WorkedRow>> {
        self.log.store().worked_summary().await
    }

    /// Dane wszystkich QSO do VUCC (add-vucc-award D7).
    pub async fn vucc_rows(&self) -> Result<Vec<crate::vucc::VuccRow>> {
        self.log.store().vucc_rows().await
    }

    pub async fn qso(&self, id: Uuid) -> Result<Qso> {
        self.log.store().get_qso(id).await?.ok_or(Error::QsoNotFound)
    }

    /// Wszystkie QSO logu, od najstarszego.
    pub async fn profile_qsos(&self, profile: Uuid) -> Result<Vec<Qso>> {
        self.log.store().profile_qsos(profile).await
    }

    pub async fn qsos(&self) -> Result<Vec<Qso>> {
        self.log.store().list_qsos().await
    }

    /// Zmienia pola łączności zapisanego QSO, z walidacją jak przy zapisie.
    /// Operator zostaje bez zmian. Wskazany w edycji inny Profil QSO zastępuje obecny razem
    /// z danymi stacji; moc QSO zostaje (add-qso-edit-profile-picker).
    pub async fn edit_qso(&self, id: Uuid, edit: QsoEdit) -> Result<Qso> {
        Ok(self.edit_qso_checked(id, edit).await?.qso)
    }

    /// Edycja QSO ze stanami wysłania (add-online-services D5–D7): zmienia tylko stany
    /// przekazane w edycji, a pole łączności zmienione w QSO wysłanym do Club Log (`Y`)
    /// daje stan `M`, gdy użytkownik nie ustawił stanu Club Log sam. Ustawiony stan, a także
    /// zmieniona propagacja, satelita, dane odbioru i lokatory graniczne (add-vucc-award D9), usuwa z pól dodatkowych
    /// niepoprawną wartość tego samego pola ADIF. Tak samo działa zmiana własnej karty QSL, która
    /// nie wpływa na stan Club Log (add-qsl-card-sending D3, D4).
    pub async fn edit_qso_checked(&self, id: Uuid, edit: QsoEdit) -> Result<QsoEdited> {
        let mut edit = validate_edit(edit)?;
        let before = self.log.store().get_qso(id).await?.ok_or(Error::QsoNotFound)?;
        edit.profile_id = edit.profile_id.filter(|p| before.profile_id != Some(*p));
        let call_changed = match edit.profile_id {
            Some(p) => station_call(&before.station) != station_call(&self.profile(p).await?.station),
            None => false,
        };
        // Nowy czas: nowa pogoda kosmiczna; bez zmiany czasu zostaje dotychczasowa.
        edit.solar = match (crate::time::parse_utc(&before.qso_time), crate::time::parse_utc(&edit.qso_time)) {
            (Some(old), Some(new)) if old != new => before.solar.after_time_change(edit.solar, new - old),
            _ => before.solar,
        };
        let mut upload = before.upload.clone();
        let mut drop_fields = Vec::new();
        for service in UploadService::ALL {
            let Some(change) = edit.upload.get(service) else { continue };
            *upload.get_mut(service) = SentState { code: service.code_for(change.view), date: change.date.clone() };
            let (status, date) = service.adif_fields();
            drop_fields.push(status);
            if change.date.is_some() {
                drop_fields.push(date);
            }
        }
        let mut card_sent = before.card_sent.clone();
        if let Some((state, date)) = edit.card_sent.state.clone() {
            (card_sent.state, card_sent.date) = (state, date);
            drop_fields.extend(["QSL_SENT", "QSLSDATE"]);
        }
        if let Some(via) = edit.card_sent.via {
            card_sent.via = via;
            drop_fields.push("QSL_SENT_VIA");
        }
        if let Some(manager) = edit.card_sent.manager.clone() {
            card_sent.manager = manager;
            drop_fields.push("QSL_VIA");
        }
        for (changed, name) in [
            (edit.prop_mode != before.prop.prop_mode, "PROP_MODE"),
            (edit.sat_name != before.prop.sat_name, "SAT_NAME"),
            (edit.band_rx != before.prop.band_rx, "BAND_RX"),
            (edit.freq_rx != before.prop.freq_rx, "FREQ_RX"),
            (edit.vucc_grids != before.prop.vucc_grids, "VUCC_GRIDS"),
            (edit.tx_pwr != before.tx_pwr, "TX_PWR"),
            (edit.solar.sfi != before.solar.sfi, "SFI"),
            (edit.solar.k_index != before.solar.k_index, "K_INDEX"),
            (edit.solar.a_index != before.solar.a_index, "A_INDEX"),
        ] {
            if changed {
                drop_fields.push(name);
            }
        }
        let clublog_modified = edit.upload.clublog.is_none()
            && before.upload.clublog.code == Some('Y')
            && (call_changed || contact_changed(&before.to_edit(), &edit));
        if clublog_modified {
            upload.clublog.code = Some('M');
        }
        let extra = if drop_fields.is_empty() {
            None
        } else {
            let old = self.log.store().adif_extra(id).await?;
            let fields = old.as_deref().map(crate::adif::decode_fields).unwrap_or_default();
            let kept: Vec<Field> = fields.into_iter().filter(|f| !drop_fields.contains(&f.name.as_str())).collect();
            let new = crate::adif::encode_fields(&kept);
            (new != old).then_some(new)
        };
        if !self.log.store().update_qso(id, &edit, &upload, &card_sent, extra).await? {
            return Err(Error::QsoNotFound);
        }
        Ok(QsoEdited { qso: self.qso(id).await?, clublog_modified })
    }

    pub async fn delete_qso(&self, id: Uuid) -> Result<()> {
        if self.log.store().delete_qso(id).await? { Ok(()) } else { Err(Error::QsoNotFound) }
    }

    pub async fn contest_qsos(&self, profile: Uuid) -> Result<Vec<crate::contest::ContestQso>> {
        self.log.store().contest_qsos(profile).await
    }

    /// Duplikat w bieżącym profilu na podanym paśmie i w grupie emisji.
    pub async fn is_duplicate(&self, call: &str, band: &str, mode: &str) -> Result<bool> {
        let (Some(profile), Some(group)) = (self.session.active_profile(), crate::band::mode_group(mode)) else {
            return Ok(false);
        };
        let call = call.trim().to_uppercase();
        let band = band.trim().to_uppercase();
        if call.is_empty() || band.is_empty() {
            return Ok(false);
        }
        let modes = self.log.store().qso_modes_for(&call, &band, profile).await?;
        Ok(modes.iter().any(|mode| crate::band::mode_group(mode) == Some(group)))
    }

    /// Lekkie wiersze wszystkich QSO do list, od najstarszego.
    pub async fn qso_rows(&self) -> Result<Vec<QsoRow>> {
        self.log.store().list_qso_rows().await
    }

    /// Lekki wiersz jednego QSO (do dopisania albo podmiany na liście).
    pub async fn qso_row(&self, id: Uuid) -> Result<QsoRow> {
        self.log.store().get_qso_row(id).await?.ok_or(Error::QsoNotFound)
    }

    /// Nadpisuje pole stacji w jednym QSO. Pusta wartość tekstowa usuwa wartość pola.
    /// W QSO powiązanym z profilem pól stacji nie można zmienić ani cofnąć ich wyjątku.
    pub async fn set_qso_override(&self, id: Uuid, column: &str, value: impl Into<Value>) -> Result<Qso> {
        let mut v = StationValues::new();
        v.set(column, value)?;
        let field = by_column(column).ok_or_else(|| Error::UnknownField(column.to_owned()))?;
        self.check_no_profile(id, field).await?;
        match v.get(field.column).cloned() {
            Some(value) => self.write_override(id, field.column, Some(value)).await,
            None => self.clear_qso_override(id, column).await,
        }
    }

    /// Usuwa wartość pola stacji w QSO bez profilu.
    pub async fn clear_qso_override(&self, id: Uuid, column: &str) -> Result<Qso> {
        let field = by_column(column).ok_or_else(|| Error::UnknownField(column.to_owned()))?;
        self.check_no_profile(id, field).await?;
        self.write_override(id, field.column, None).await
    }

    async fn check_no_profile(&self, id: Uuid, field: &'static crate::station_fields::StationField) -> Result<()> {
        if self.qso(id).await?.profile_id.is_some() {
            return Err(Error::Validation { field: field.column, kind: Invalid::ProtectedByProfile });
        }
        Ok(())
    }

    async fn write_override(&self, id: Uuid, column: &'static str, value: Option<Value>) -> Result<Qso> {
        if !self.log.store().set_qso_override(id, column, value).await? {
            return Err(Error::QsoNotFound);
        }
        self.qso(id).await
    }

    // ---- Operator -----------------------------------------------------------

    /// Otwarcie okna zmiany operatora (Ctrl/Cmd+O).
    pub fn request_operator_change(&mut self) {
        self.session.request_operator_change();
    }

    /// Jawny wybór operatora w oknie zmiany operatora. `None` to „brak operatora”,
    /// dozwolony tylko bez multi-op. Nowy znak trafia na listę znanych operatorów.
    pub async fn choose_operator(&mut self, call: Option<&str>) -> Result<()> {
        let call = match call {
            Some(c) => Some(required(c, "Operator", true)?),
            None if self.session.allows_no_operator() => None,
            None => return Err(Error::OperatorRequired),
        };
        if let Some(c) = &call {
            self.log.store().add_operator(c).await?;
        }
        self.session.set_operator(call);
        Ok(())
    }

    /// Znani operatorzy logu.
    pub async fn known_operators(&self) -> Result<Vec<String>> {
        self.log.store().list_operators().await
    }

    /// Zmiana opcji multi-op tej kopii programu w trakcie sesji.
    pub fn set_multi_op(&mut self, on: bool) {
        self.session.set_multi_op(on);
    }
}
