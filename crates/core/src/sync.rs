//! Uzgadnianie dwóch logów (add-log-sync-import): terenowego (slave) z głównym (master).
//!
//! Reguły są czystymi funkcjami na migawkach logów, bez bazy i sieci. Zapis w jednej
//! transakcji robi [`crate::store::SqliteStore`].

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use uuid::Uuid;

use crate::adif::{Field, export_record, format_mhz};
use crate::error::{Error, Result};
use crate::logbook::{validate_profile, validate_qso};
use crate::model::{CardState, ContactedRefs, NewQso, Propagation, Qso, QsoProfile, QsoRecord, SolarIndices, UploadService, new_id};
use crate::station_fields::STATION_FIELDS;
use crate::time::{is_adif_date, is_utc, parse_utc};
use crate::values::{StationValues, Value};

/// Podwójnie zalogowane QSO: ten sam znak, pasmo i emisja w odległości najwyżej 5 minut. Dwa
/// komputery tej samej stacji mogą niezależnie zapisać tę samą łączność.
const DUPLICATE_WINDOW_SECS: i64 = 300;

/// Profile i QSO logu odczytane w jednej chwili (design D1). QSO mają surowe nadpisania
/// pól stacji, a nie wartości efektywne.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LogSnapshot {
    pub profiles: Vec<QsoProfile>,
    /// Od najstarszego.
    pub qsos: Vec<QsoRecord>,
}

/// Różnica jednego pola; `None` = puste.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldDiff {
    /// Nazwa pola ADIF albo `PROFILE_NAME`, `PROFILE` i `PROFILE.<pole>` dla Profilu QSO.
    pub field: String,
    pub master: Option<String>,
    pub slave: Option<String>,
}

/// Profil o tym samym identyfikatorze i innych danych na masterze i slave.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileDiff {
    pub id: Uuid,
    /// Nazwa na masterze.
    pub name: String,
    pub differences: Vec<FieldDiff>,
}

/// Czego dotyczy pytanie o profil.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuestionKind {
    /// Profil o tym samym identyfikatorze ma inne dane: import utworzy jego kopię.
    Copy,
    /// Docelowy log ma już taki sam profil o innym identyfikatorze.
    Duplicate,
}

/// Pytanie, na które użytkownik musi się zgodzić przed zapisem (design D5). Zawiera dane
/// profili, więc ich zmiana po pytaniu daje inne pytanie.
#[derive(Debug, Clone, PartialEq)]
pub struct ProfileQuestion {
    pub kind: QuestionKind,
    pub master: QsoProfile,
    pub slave: QsoProfile,
}

impl ProfileQuestion {
    /// Różnice profili (puste dla [`QuestionKind::Duplicate`]).
    pub fn differences(&self) -> Vec<FieldDiff> {
        profile_differences(&self.master, &self.slave)
    }
}

/// QSO ze slave pominięte, bo master ma już tę łączność pod innym identyfikatorem.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DoubleLogged {
    pub slave_id: Uuid,
    pub master_id: Uuid,
    pub call: String,
    /// Czas QSO na slave.
    pub qso_time: String,
    pub master_time: String,
    pub band: Option<String>,
    pub mode: String,
    /// QSO ze slave jako rekord eksportu ADIF.
    pub record: Vec<Field>,
}

/// QSO obecne na masterze z innymi danymi niż na slave.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mismatch {
    /// Identyfikator QSO, ten sam w obu logach.
    pub id: Uuid,
    /// Znak i czas QSO na masterze.
    pub call: String,
    pub qso_time: String,
    pub differences: Vec<FieldDiff>,
    /// QSO ze slave jako rekord eksportu ADIF.
    pub record: Vec<Field>,
}

/// Raport importu ze slave.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SyncReport {
    pub new: u64,
    pub already_imported: u64,
    pub double_logged: Vec<DoubleLogged>,
    pub mismatched: Vec<Mismatch>,
    pub profiles_created: u64,
}

/// Wynik polecenia importu.
#[derive(Debug, Clone, PartialEq)]
pub enum SyncOutcome {
    Done(SyncReport),
    /// Niczego nie zapisano; ponów polecenie z tą samą listą po zgodzie użytkownika.
    NeedsApproval(Vec<ProfileQuestion>),
}

/// Wynik przyjęcia profili na slave.
#[derive(Debug, Clone, PartialEq)]
pub enum ProfilesOutcome {
    Done { created: u64, already_present: u64 },
    /// Niczego nie zapisano; ponów polecenie z tą samą listą po zgodzie użytkownika.
    NeedsApproval(Vec<ProfileQuestion>),
}

/// Plan importu: co zapisać, o co zapytać i raport po zapisie.
#[derive(Debug, Clone, PartialEq)]
pub struct SyncPlan {
    /// Według identyfikatora profilu slave.
    pub questions: Vec<ProfileQuestion>,
    /// Profile do utworzenia, z kopiami pod nowymi identyfikatorami.
    pub profiles: Vec<QsoProfile>,
    /// Nowe QSO, już powiązane z profilami mastera.
    pub qsos: Vec<QsoRecord>,
    pub report: SyncReport,
}

/// Plan przyjęcia profili na slave.
#[derive(Debug, Clone, PartialEq)]
pub struct ProfilesPlan {
    pub questions: Vec<ProfileQuestion>,
    /// Profile do utworzenia, zablokowane.
    pub profiles: Vec<QsoProfile>,
    pub already_present: u64,
}

/// Odpowiednik profilu slave na masterze.
enum Target<'a> {
    Same(Uuid),
    /// Identyfikatora nie ma na masterze.
    Missing,
    /// Identyfikator jest z innymi danymi i nie ma takiego samego profilu.
    NeedsCopy(&'a QsoProfile),
}

// ---- Porównanie -----------------------------------------------------------

fn same_value(a: Option<&Value>, b: Option<&Value>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(a), Some(b)) => a.same_as(b),
        _ => false,
    }
}

fn station_differences(master: &StationValues, slave: &StationValues) -> Vec<FieldDiff> {
    STATION_FIELDS
        .iter()
        .filter(|f| !same_value(master.get(f.column), slave.get(f.column)))
        .map(|f| FieldDiff {
            field: f.adif.to_owned(),
            master: master.get(f.column).map(Value::to_string),
            slave: slave.get(f.column).map(Value::to_string),
        })
        .collect()
}

/// Różnice nazwy i pól stacji; blokada się nie liczy.
pub fn profile_differences(master: &QsoProfile, slave: &QsoProfile) -> Vec<FieldDiff> {
    let mut out = Vec::new();
    if master.name != slave.name {
        out.push(FieldDiff { field: "PROFILE_NAME".into(), master: Some(master.name.clone()), slave: Some(slave.name.clone()) });
    }
    out.extend(station_differences(&master.station, &slave.station));
    out
}

fn same_profile(a: &QsoProfile, b: &QsoProfile) -> bool {
    a.name == b.name && a.station.same_as(&b.station)
}

/// Taki sam profil o innym identyfikatorze; przy kilku najmniejszy identyfikator.
fn twin<'a>(profiles: &'a [QsoProfile], p: &QsoProfile) -> Option<&'a QsoProfile> {
    profiles.iter().filter(|m| m.id != p.id && same_profile(m, p)).min_by_key(|m| m.id)
}

/// Porównywane pola łączności: nazwa ADIF i wartość. Rozkład bez `..`: nowe pole QSO
/// wymaga decyzji, czy jest porównywane (design, Risks).
fn contact_fields(r: &QsoRecord) -> Vec<(&'static str, Option<String>)> {
    // Potwierdzenia, stany wysłania, własną kartę z managerem i DXCC zmienia zwykła praca na masterze (design D4).
    let QsoRecord { id: _, profile_id: _, qso_time, operator, qso, qsl: _, upload: _, card_sent: _, adif_extra: _ } = r;
    let NewQso {
        call,
        freq_hz,
        band,
        mode,
        rst_sent,
        rst_rcvd,
        stx_string,
        srx_string,
        stx,
        srx,
        state,
        cnty,
        grid,
        name,
        qth,
        comment,
        tx_pwr,
        solar,
        prop,
        refs,
        dxcc: _,
        overrides: _,
    } = qso;
    let SolarIndices { sfi, k_index, a_index } = solar;
    let Propagation { prop_mode, sat_name, band_rx, freq_rx, vucc_grids } = prop;
    let ContactedRefs { sota_ref, pota_ref, wwff_ref, iota } = refs;
    let int = |v: &Option<i64>| v.map(|v| v.to_string());
    vec![
        ("CALL", Some(call.clone())),
        ("TIME_ON", Some(qso_time.clone())),
        ("FREQ", freq_hz.map(format_mhz)),
        ("BAND", band.clone()),
        ("MODE", Some(mode.clone())),
        ("RST_SENT", rst_sent.clone()),
        ("RST_RCVD", rst_rcvd.clone()),
        ("STX_STRING", stx_string.clone()),
        ("SRX_STRING", srx_string.clone()),
        ("STX", int(stx)),
        ("SRX", int(srx)),
        ("STATE", state.clone()),
        ("CNTY", cnty.clone()),
        ("GRIDSQUARE", grid.clone()),
        ("NAME", name.clone()),
        ("QTH", qth.clone()),
        ("COMMENT", comment.clone()),
        ("TX_PWR", tx_pwr.map(|p| p.to_string())),
        ("SFI", int(sfi)),
        ("K_INDEX", int(k_index)),
        ("A_INDEX", int(a_index)),
        ("PROP_MODE", prop_mode.clone()),
        ("SAT_NAME", sat_name.clone()),
        ("BAND_RX", band_rx.clone()),
        ("FREQ_RX", freq_rx.map(format_mhz)),
        ("VUCC_GRIDS", vucc_grids.clone()),
        ("SOTA_REF", sota_ref.clone()),
        ("POTA_REF", pota_ref.clone()),
        ("WWFF_REF", wwff_ref.clone()),
        ("IOTA", iota.clone()),
        ("OPERATOR", operator.clone()),
    ]
}

/// Pola dodatkowe bez niepoprawnych stanów wysłania i potwierdzeń (design D4). Powtórzone
/// pole ma wartości połączone w kolejności z QSO.
fn extra_fields(r: &QsoRecord) -> BTreeMap<String, String> {
    const QSL: [&str; 10] = [
        "LOTW_QSL_RCVD", "LOTW_QSLRDATE", "EQSL_QSL_RCVD", "EQSL_QSLRDATE", "QSL_RCVD", "QSLRDATE",
        "QSL_SENT", "QSLSDATE", "QSL_SENT_VIA", "QSL_VIA",
    ];
    let status = |name: &str| {
        QSL.contains(&name) || UploadService::ALL.iter().any(|s| s.adif_fields().0 == name || s.adif_fields().1 == name)
    };
    let mut out = BTreeMap::<String, String>::new();
    for f in r.adif_extra.as_deref().map(crate::adif::decode_fields).unwrap_or_default() {
        if status(&f.name) {
            continue;
        }
        out.entry(f.name).and_modify(|v| *v = format!("{v}, {}", f.value)).or_insert(f.value);
    }
    out
}

fn effective_station(r: &QsoRecord, profile: Option<&QsoProfile>) -> StationValues {
    let mut out = profile.map(|p| p.station.clone()).unwrap_or_default();
    for f in STATION_FIELDS {
        if let Some(v) = r.qso.overrides.get(f.column) {
            out.insert_raw(f.column, v.clone());
        }
    }
    out
}

/// Rekord ADIF QSO, taki sam jak w eksporcie jego logu (add-import-problems-window D3). Rozkład
/// bez `..`: nowe pole QSO musi trafić do rekordu.
fn adif_record(r: &QsoRecord, profile: Option<&QsoProfile>) -> Vec<Field> {
    let station = effective_station(r, profile);
    let QsoRecord { id, profile_id, qso_time, operator, qso, qsl, upload, card_sent, adif_extra } = r.clone();
    let NewQso {
        call,
        freq_hz,
        band,
        mode,
        rst_sent,
        rst_rcvd,
        stx_string,
        srx_string,
        stx,
        srx,
        state,
        cnty,
        grid,
        name,
        qth,
        comment,
        tx_pwr,
        solar,
        prop,
        refs,
        dxcc,
        overrides: _,
    } = qso;
    let q = Qso {
        id,
        profile_id,
        call,
        qso_time,
        freq_hz,
        band,
        mode,
        rst_sent,
        rst_rcvd,
        stx_string,
        srx_string,
        stx,
        srx,
        state,
        cnty,
        grid,
        name,
        qth,
        comment,
        tx_pwr,
        solar,
        prop,
        refs,
        dxcc,
        qsl,
        upload,
        card_sent,
        operator,
        station,
        overridden: BTreeSet::new(),
    };
    export_record(&q, profile.map(|p| p.name.as_str()), adif_extra.as_deref())
}

/// Różnice danych QSO bez samego powiązania z profilem: pola łączności, pola dodatkowe
/// i wartości efektywne pól stacji.
fn qso_differences(master: &QsoRecord, master_profile: Option<&QsoProfile>, slave: &QsoRecord, slave_profile: Option<&QsoProfile>) -> Vec<FieldDiff> {
    let mut out: Vec<FieldDiff> = contact_fields(master)
        .into_iter()
        .zip(contact_fields(slave))
        .filter(|((_, m), (_, s))| m != s)
        .map(|((field, master), (_, slave))| FieldDiff { field: field.to_owned(), master, slave })
        .collect();
    let (m, s) = (extra_fields(master), extra_fields(slave));
    for name in m.keys().chain(s.keys()).collect::<BTreeSet<_>>() {
        if m.get(name) != s.get(name) {
            out.push(FieldDiff { field: name.clone(), master: m.get(name).cloned(), slave: s.get(name).cloned() });
        }
    }
    out.extend(station_differences(&effective_station(master, master_profile), &effective_station(slave, slave_profile)));
    out
}

/// Różnica powiązania z profilem, gdy nie widać jej w polach stacji (design D3).
fn link_differences(master: Option<&QsoProfile>, slave: Option<&QsoProfile>) -> Vec<FieldDiff> {
    if let (Some(m), Some(s)) = (master, slave)
        && m.id == s.id
    {
        // Ten sam profil z innymi danymi, które to QSO nadpisuje.
        return profile_differences(m, s).into_iter().map(|d| FieldDiff { field: format!("PROFILE.{}", d.field), ..d }).collect();
    }
    let same_name = matches!((master, slave), (Some(m), Some(s)) if m.name == s.name);
    let label = |p: &QsoProfile| if same_name { format!("{} [{}]", p.name, p.id) } else { p.name.clone() };
    vec![FieldDiff { field: "PROFILE".into(), master: master.map(label), slave: slave.map(label) }]
}

/// Czy użytkownik zgodził się na dokładnie te pytania.
pub(crate) fn is_approved(questions: &[ProfileQuestion], approved: &[ProfileQuestion]) -> bool {
    let same = |a: &QsoProfile, b: &QsoProfile| a.id == b.id && same_profile(a, b);
    questions.is_empty()
        || questions.len() == approved.len()
            && questions.iter().zip(approved).all(|(q, a)| q.kind == a.kind && same(&q.master, &a.master) && same(&q.slave, &a.slave))
}

// ---- Sprawdzenie danych ---------------------------------------------------

fn invalid(what: impl std::fmt::Display) -> Error {
    Error::SyncInvalidData(what.to_string())
}

fn check_profiles(profiles: &[QsoProfile]) -> Result<()> {
    let mut ids = HashSet::new();
    for p in profiles {
        if !ids.insert(p.id) {
            return Err(invalid(format_args!("profile {} appears twice", p.id)));
        }
        match validate_profile(&p.name, &p.station) {
            Ok(name) if name == p.name => {}
            Ok(_) => return Err(invalid(format_args!("profile {} has a name that is not normalized", p.id))),
            Err(e) => return Err(invalid(format_args!("profile \"{}\": {e}", p.name))),
        }
    }
    Ok(())
}

/// Dane inne niż po walidacji są odrzucane, a nie poprawiane (design D2).
fn check_snapshot(s: &LogSnapshot) -> Result<()> {
    check_profiles(&s.profiles)?;
    let profiles: HashSet<Uuid> = s.profiles.iter().map(|p| p.id).collect();
    let mut ids = HashSet::new();
    for r in &s.qsos {
        let bad = |what: &dyn std::fmt::Display| invalid(format_args!("QSO {} {}: {what}", r.qso.call, r.qso_time));
        if !ids.insert(r.id) {
            return Err(bad(&format_args!("id {} appears twice", r.id)));
        }
        if let Some(p) = r.profile_id.filter(|p| !profiles.contains(p)) {
            return Err(bad(&format_args!("unknown profile {p}")));
        }
        if !is_utc(&r.qso_time) {
            return Err(bad(&"invalid time"));
        }
        match validate_qso(r.qso.clone()) {
            Ok(q) if q == r.qso => {}
            Ok(_) => return Err(bad(&"values are not normalized")),
            Err(e) => return Err(bad(&e)),
        }
        let received = [&r.qsl.lotw, &r.qsl.eqsl, &r.qsl.card].into_iter().map(|c| &c.date);
        let sent = UploadService::ALL.into_iter().map(|s| &r.upload.get(s).date);
        if received.chain(sent).flatten().any(|d| !is_adif_date(d)) {
            return Err(bad(&"invalid QSL or upload date"));
        }
        if UploadService::ALL.into_iter().any(|s| r.upload.get(s).code.is_some_and(|c| !s.codes().contains(&c))) {
            return Err(bad(&"invalid upload status"));
        }
        let card = &r.card_sent;
        if card.date.as_ref().is_some_and(|d| card.state != CardState::Sent || !is_adif_date(d)) {
            return Err(bad(&"invalid QSL card sent date"));
        }
        if card.manager.as_ref().is_some_and(|m| m.is_empty() || m.trim() != m) {
            return Err(bad(&"QSL manager is not normalized"));
        }
    }
    Ok(())
}

// ---- Plany ----------------------------------------------------------------

type ContactKey = (String, Option<String>, String);

/// Klucz podwójnie zalogowanego QSO, jak przy imporcie ADIF: znak, pasmo (z częstotliwości,
/// gdy brak pasma) i emisja.
fn contact_key(q: &NewQso) -> ContactKey {
    let band = q.band.as_ref().map(|b| b.to_uppercase()).or_else(|| q.freq_hz.and_then(crate::band::band_for_freq).map(str::to_owned));
    (q.call.to_uppercase(), band, q.mode.to_uppercase())
}

/// Plan importu migawki slave do mastera (design D2). Niczego nie zapisuje.
pub fn plan(master: &LogSnapshot, slave: &LogSnapshot) -> Result<SyncPlan> {
    check_snapshot(slave)?;
    let master_profiles: HashMap<Uuid, &QsoProfile> = master.profiles.iter().map(|p| (p.id, p)).collect();
    let slave_profiles: BTreeMap<Uuid, &QsoProfile> = slave.profiles.iter().map(|p| (p.id, p)).collect();
    let targets: HashMap<Uuid, Target> = slave
        .profiles
        .iter()
        .map(|p| {
            let target = match master_profiles.get(&p.id) {
                None => Target::Missing,
                Some(m) if same_profile(m, p) => Target::Same(m.id),
                Some(m) => twin(&master.profiles, p).map_or(Target::NeedsCopy(m), |t| Target::Same(t.id)),
            };
            (p.id, target)
        })
        .collect();

    let master_qsos: HashMap<Uuid, &QsoRecord> = master.qsos.iter().map(|r| (r.id, r)).collect();
    let slave_ids: HashSet<Uuid> = slave.qsos.iter().map(|r| r.id).collect();
    // QSO mastera, które są też na slave, mają tam swoją parę i nie wykluczają innych QSO.
    let mut contacts: HashMap<ContactKey, Vec<(i64, &QsoRecord)>> = HashMap::new();
    for r in master.qsos.iter().filter(|r| !slave_ids.contains(&r.id)) {
        if let Some(t) = parse_utc(&r.qso_time) {
            contacts.entry(contact_key(&r.qso)).or_default().push((t, r));
        }
    }

    let mut report = SyncReport::default();
    let mut qsos = Vec::new();
    for r in &slave.qsos {
        let slave_profile = r.profile_id.and_then(|id| slave_profiles.get(&id).copied());
        if let Some(m) = master_qsos.get(&r.id) {
            let master_profile = m.profile_id.and_then(|id| master_profiles.get(&id).copied());
            let linked = match r.profile_id.map(|id| &targets[&id]) {
                None => m.profile_id.is_none(),
                Some(Target::Same(id)) => m.profile_id == Some(*id),
                Some(Target::Missing | Target::NeedsCopy(_)) => false,
            };
            let mut differences = qso_differences(m, master_profile, r, slave_profile);
            if !linked {
                let station_differs = differences.iter().any(|d| STATION_FIELDS.iter().any(|f| f.adif == d.field));
                let renamed = master_profile.map(|p| &p.name) != slave_profile.map(|p| &p.name);
                if !station_differs || renamed {
                    differences.extend(link_differences(master_profile, slave_profile));
                }
            }
            if differences.is_empty() {
                report.already_imported += 1;
            } else {
                let record = adif_record(r, slave_profile);
                report.mismatched.push(Mismatch { id: r.id, call: m.qso.call.clone(), qso_time: m.qso_time.clone(), differences, record });
            }
            continue;
        }
        let time = parse_utc(&r.qso_time).ok_or_else(|| invalid("invalid time"))?;
        let nearest = contacts.get(&contact_key(&r.qso)).and_then(|c| c.iter().min_by_key(|(t, m)| ((t - time).abs(), m.id)));
        if let Some((_, m)) = nearest.filter(|(t, _)| (t - time).abs() <= DUPLICATE_WINDOW_SECS) {
            report.double_logged.push(DoubleLogged {
                slave_id: r.id,
                master_id: m.id,
                call: r.qso.call.clone(),
                qso_time: r.qso_time.clone(),
                master_time: m.qso_time.clone(),
                band: contact_key(&r.qso).1,
                mode: r.qso.mode.clone(),
                record: adif_record(r, slave_profile),
            });
            continue;
        }
        qsos.push(r.clone());
    }

    // Pytania i nowe profile tylko dla profili nowych QSO: profil poprawiony po imporcie
    // nie tworzy pustej kopii.
    let used: BTreeSet<Uuid> = qsos.iter().filter_map(|r| r.profile_id).collect();
    let mut questions = Vec::new();
    let mut profiles = Vec::new();
    let mut ids = HashMap::new();
    for id in used {
        let p = slave_profiles[&id];
        let target = match &targets[&id] {
            Target::Same(target) => *target,
            Target::Missing => {
                if let Some(m) = twin(&master.profiles, p) {
                    questions.push(ProfileQuestion { kind: QuestionKind::Duplicate, master: m.clone(), slave: p.clone() });
                }
                profiles.push(p.clone());
                id
            }
            Target::NeedsCopy(m) => {
                questions.push(ProfileQuestion { kind: QuestionKind::Copy, master: (*m).clone(), slave: p.clone() });
                let copy = QsoProfile { id: new_id(), ..p.clone() };
                let copy_id = copy.id;
                profiles.push(copy);
                copy_id
            }
        };
        ids.insert(id, target);
    }
    for r in &mut qsos {
        r.profile_id = r.profile_id.map(|id| ids[&id]);
    }
    report.new = qsos.len() as u64;
    report.profiles_created = profiles.len() as u64;
    Ok(SyncPlan { questions, profiles, qsos, report })
}

/// Plan przyjęcia profili z mastera (`sent`) na slave, który ma profile `present` (design D7).
/// Niezgodny profil daje [`Error::SyncProfilesDiffer`].
pub fn plan_profiles(present: &[QsoProfile], sent: &[QsoProfile]) -> Result<ProfilesPlan> {
    check_profiles(sent)?;
    let mut out = ProfilesPlan { questions: Vec::new(), profiles: Vec::new(), already_present: 0 };
    let mut differ = Vec::new();
    for p in sent {
        match present.iter().find(|s| s.id == p.id) {
            Some(s) if same_profile(p, s) => out.already_present += 1,
            Some(s) => differ.push(ProfileDiff { id: p.id, name: p.name.clone(), differences: profile_differences(p, s) }),
            None => {
                if let Some(s) = twin(present, p) {
                    out.questions.push(ProfileQuestion { kind: QuestionKind::Duplicate, master: p.clone(), slave: s.clone() });
                }
                out.profiles.push(QsoProfile { locked: true, ..p.clone() });
            }
        }
    }
    if !differ.is_empty() {
        return Err(Error::SyncProfilesDiffer(differ));
    }
    out.questions.sort_by_key(|q| q.master.id);
    Ok(out)
}

// ---- Dziennik -------------------------------------------------------------

/// Poziom wpisu Dziennika.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JournalLevel {
    Debug,
    Info,
    Warn,
    Error,
}

/// Wpis Dziennika po angielsku; zapisuje go program (design D8).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JournalEntry {
    pub level: JournalLevel,
    pub text: String,
}

fn entry(level: JournalLevel, text: impl std::fmt::Display) -> JournalEntry {
    JournalEntry { level, text: format!("Log sync: {text}") }
}

fn describe(differences: &[FieldDiff]) -> String {
    let value = |v: &Option<String>| v.clone().unwrap_or_else(|| "none".into());
    differences.iter().map(|d| format!("{} master {}, slave {}", d.field, value(&d.master), value(&d.slave))).collect::<Vec<_>>().join("; ")
}

fn waiting(what: &str, questions: &[ProfileQuestion]) -> JournalEntry {
    let count = |kind| questions.iter().filter(|q| q.kind == kind).count();
    entry(
        JournalLevel::Debug,
        format_args!("{what} waiting for approval: copies={}, duplicates={}", count(QuestionKind::Copy), count(QuestionKind::Duplicate)),
    )
}

impl SyncOutcome {
    /// Wpisy Dziennika: WARN dla każdego niezgodnego QSO i podsumowanie INFO albo DEBUG
    /// przy czekaniu na zgodę.
    pub fn journal(&self) -> Vec<JournalEntry> {
        let r = match self {
            SyncOutcome::NeedsApproval(q) => return vec![waiting("import", q)],
            SyncOutcome::Done(r) => r,
        };
        let mut out: Vec<JournalEntry> = r
            .mismatched
            .iter()
            .map(|m| {
                let time = m.qso_time.get(..16).unwrap_or(&m.qso_time).replace('T', " ");
                entry(JournalLevel::Warn, format_args!("{} {time} UTC differs: {}", m.call, describe(&m.differences)))
            })
            .collect();
        out.push(entry(
            JournalLevel::Info,
            format_args!(
                "import completed: new={}, already_imported={}, double_logged={}, mismatched={}, profiles_created={}",
                r.new,
                r.already_imported,
                r.double_logged.len(),
                r.mismatched.len(),
                r.profiles_created
            ),
        ));
        out
    }
}

impl ProfilesOutcome {
    /// Wpis Dziennika slave po przyjęciu profili albo przy czekaniu na zgodę.
    pub fn journal(&self) -> Vec<JournalEntry> {
        vec![match self {
            ProfilesOutcome::NeedsApproval(q) => waiting("profiles", q),
            ProfilesOutcome::Done { created, already_present } => {
                entry(JournalLevel::Info, format_args!("profiles received: created={created}, already_present={already_present}"))
            }
        }]
    }
}

/// Wpis ERROR po nieudanym imporcie.
pub fn import_failed(e: &Error) -> JournalEntry {
    entry(JournalLevel::Error, format_args!("import failed: {e}"))
}

/// Wpis ERROR po odrzuconej wysyłce profili.
pub fn profiles_failed(e: &Error) -> JournalEntry {
    let reason = match e {
        Error::SyncProfilesDiffer(profiles) => {
            profiles.iter().map(|p| format!("\"{}\" differs: {}", p.name, describe(&p.differences))).collect::<Vec<_>>().join("; ")
        }
        e => e.to_string(),
    };
    entry(JournalLevel::Error, format_args!("profiles rejected: {reason}"))
}

#[cfg(test)]
mod tests;
