//! Odwzorowanie rekordu ADIF na QSO i z powrotem (add-adif-exchange, design.md D2).
//!
//! Tabela odwzorowania jest w jednym miejscu: [`to_qso`] przy imporcie i [`from_qso`]
//! przy eksporcie. Pola, których QSO nie ma, oraz wartości znanych pól, których nie da
//! się przyjąć (np. lokator `JO9`), są polami dodatkowymi: wracają w eksporcie bez zmian.

use std::collections::HashSet;

use super::{Field, parse, write_field};
use crate::band::{FileBand, adif_mode, band_for_freq, band_from_file, band_name, log_mode};
use crate::logbook::CONTINENTS;
use crate::model::{CardSent, CardState, CardVia, Confirmation, Confirmations, ContactedRefs, DxccFields, NewQso, Propagation, QslRcvd, Qso, SentState, UploadService, UploadStatus};
use crate::station_fields::{FieldType, STATION_FIELDS};
use crate::values::{StationValues, Value};

/// Pole programu z nazwą Profilu QSO (add-adif-profile-name D1). Jest tylko w plikach eksportu,
/// a nie w rekordach dla serwisów.
pub const PROFILE_NAME_FIELD: &str = "APP_OXILOG_PROFILE_NAME";

/// Rekord przyjęty do importu: QSO z czasem, operatorem, potwierdzeniami i polami dodatkowymi.
#[derive(Debug, Clone, PartialEq)]
pub struct ImportedQso {
    /// Czas UTC `YYYY-MM-DDTHH:MM:SSZ` z `QSO_DATE` i `TIME_ON`.
    pub qso_time: String,
    /// `TIME_ON` miał sekundy; bez nich `qso_time` ma sekundy `00` (exact-adif-duplicates D1).
    pub has_seconds: bool,
    pub operator: Option<String>,
    /// Nazwa Profilu QSO z [`PROFILE_NAME_FIELD`], bez spacji na brzegach.
    pub profile_name: Option<String>,
    /// Pola łączności; `overrides` to pola stacji z rekordu.
    pub qso: NewQso,
    pub qsl: Confirmations,
    /// Stany wysłania do LoTW, eQSL i Club Log.
    pub upload: UploadStatus,
    /// Własna karta QSL.
    pub card_sent: CardSent,
    /// Pola dodatkowe w kolejności z pliku.
    pub extra: Vec<Field>,
    /// Liczba pasm (`BAND`, `BAND_RX`) podanych bez jednostki i poprawionych.
    pub bands_corrected: u64,
}

/// Powód pominięcia rekordu przy imporcie.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reject {
    NoCall,
    /// Brak albo niepoprawna data (`QSO_DATE`) lub czas (`TIME_ON`).
    NoTime,
    NoBandOrFreq,
    /// `BAND` nie jest pasmem ADIF, a rekord nie ma poprawnej częstotliwości.
    UnknownBand,
    /// `BAND` i `FREQ` wskazują różne pasma; pasmo z pliku i częstotliwość w Hz.
    BandMismatch { band: String, freq_hz: i64 },
    NoMode,
    /// QSO nie przechodzi walidacji zapisu; identyfikator pola jak w [`crate::Error::Validation`].
    Invalid(&'static str),
}

/// Częstotliwość w MHz (`7.0125`) jako Hz, bez błędów zaokrągleń liczb zmiennoprzecinkowych.
/// Cyfry poniżej 1 Hz są pomijane.
fn parse_mhz(s: &str) -> Option<i64> {
    let s = s.trim().replace(',', ".");
    let (int, frac) = s.split_once('.').unwrap_or((&s, ""));
    if int.is_empty() && frac.is_empty() || !int.bytes().all(|c| c.is_ascii_digit()) || !frac.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let mhz: i64 = if int.is_empty() { 0 } else { int.parse().ok()? };
    let mut hz_part = frac.chars().take(6).collect::<String>();
    while hz_part.len() < 6 {
        hz_part.push('0');
    }
    let hz = mhz.checked_mul(1_000_000)?.checked_add(hz_part.parse::<i64>().ok()?)?;
    (hz > 0).then_some(hz)
}

/// Hz jako MHz z kropką, bez zbędnych zer (zawsze co najmniej jedna cyfra po kropce).
pub fn format_mhz(hz: i64) -> String {
    let frac = format!("{:06}", hz % 1_000_000);
    let frac = frac.trim_end_matches('0');
    format!("{}.{}", hz / 1_000_000, if frac.is_empty() { "0" } else { frac })
}

/// Pola dodatkowe zapisane w kolumnie `adif_extra`: fragment ADIF bez typów, pola rozdzielone spacją.
pub fn encode_fields(fields: &[Field]) -> Option<String> {
    if fields.is_empty() {
        return None;
    }
    let mut out = String::new();
    for (i, f) in fields.iter().enumerate() {
        if i > 0 {
            out.push(' ');
        }
        write_field(&mut out, f);
    }
    Some(out)
}

/// Pola dodatkowe z kolumny `adif_extra`.
pub fn decode_fields(s: &str) -> Vec<Field> {
    parse(s.as_bytes()).ok().and_then(|a| a.records.into_iter().next()).unwrap_or_default()
}

pub(crate) fn int_in(v: &str, lo: i64, hi: i64) -> Option<i64> {
    v.parse::<i64>().ok().filter(|n| (lo..=hi).contains(n))
}

/// Pole stacji z tekstu ADIF; `None`, gdy wartość ma zły typ.
fn station_value(ty: FieldType, v: &str) -> Option<Value> {
    match ty {
        FieldType::Text => Some(Value::Text(v.to_owned())),
        FieldType::Integer => v.parse::<i64>().ok().map(Value::Integer),
    }
}

/// Rekord ADIF jako QSO do importu (tabela w design.md D2).
pub fn to_qso(record: &[Field]) -> Result<ImportedQso, Reject> {
    let mut extra = Vec::new();
    let mut seen: HashSet<&str> = HashSet::new();
    let mut q = NewQso::default();
    let mut overrides = StationValues::new();
    let (mut call, mut date, mut time, mut band, mut mode, mut submode, mut operator) = (None, None, None, None, None, None, None);
    let mut profile_name: Option<String> = None;
    let mut freq: Option<i64> = None;
    let mut bands_corrected = 0;
    // Częstotliwość potrzebna do sprawdzenia pasma, zanim dojdzie do niej pętla.
    let mhz = |name: &str| record.iter().find(|f| f.name == name && !f.value.trim().is_empty()).and_then(|f| parse_mhz(&f.value));
    // Sprzeczne pary sprawdzamy po całym rekordzie: kolejność pól jest dowolna (add-vucc-award D3).
    let mut freq_rx: Option<(i64, &Field)> = None;
    let mut vucc_grids: Option<(String, &Field)> = None;
    let mut qsl = Confirmations::default();
    let mut upload = UploadStatus::default();
    let mut card_sent = CardSent::default();
    // Czeka do końca rekordu: bez `QSL_SENT` = Y jest polem dodatkowym (add-qsl-card-sending D3).
    let mut card_date: Option<&Field> = None;
    // Daty potwierdzeń czekają do końca rekordu: bez `*_QSL_RCVD` = Y są polami dodatkowymi.
    let mut qsl_dates: [Option<&Field>; 3] = [None, None, None];
    for f in record {
        let v = f.value.trim();
        // Kraj korespondenta niesie `DXCC`; `COUNTRY` pomijamy, także powtórzone, zamiast
        // zachowywać je w polach dodatkowych (remove-qso-country D4).
        if v.is_empty() || f.name == "COUNTRY" {
            continue;
        }
        // Powtórzona nazwa profilu nie zostaje polem dodatkowym: w eksporcie byłaby nieaktualna
        // (add-adif-profile-name D3).
        if f.name == PROFILE_NAME_FIELD {
            profile_name.get_or_insert_with(|| v.to_owned());
            continue;
        }
        if !seen.insert(f.name.as_str()) {
            // Powtórzone pole: pierwsze wystąpienie jest wartością, kolejne zachowujemy.
            extra.push(f.clone());
            continue;
        }
        let up = || v.to_uppercase();
        let mut keep = |ok: bool| {
            if !ok {
                extra.push(f.clone());
            }
        };
        match f.name.as_str() {
            "CALL" => call = Some(up()),
            "QSO_DATE" => date = Some(v),
            "TIME_ON" => time = Some(v),
            "FREQ" => match parse_mhz(v) {
                Some(hz) => freq = Some(hz),
                None => keep(false),
            },
            // Nieznane pasmo zastępuje pasmo z `FREQ` (constrain-adif-columns D2).
            "BAND" => {
                let found = band_from_file(v, mhz("FREQ"));
                keep(found != FileBand::Unknown);
                band = Some((up(), found));
            }
            "MODE" => mode = Some(up()),
            "SUBMODE" => submode = Some(up()),
            "RST_SENT" => q.rst_sent = Some(up()),
            "RST_RCVD" => q.rst_rcvd = Some(up()),
            "STX_STRING" => q.stx_string = Some(v.to_owned()),
            "SRX_STRING" => q.srx_string = Some(v.to_owned()),
            "STATE" => q.state = Some(v.to_owned()),
            "CNTY" => q.cnty = Some(v.to_owned()),
            // Imię i QTH korespondenta: kolumny QSO (add-callbook-lookup D1).
            "NAME" => q.name = Some(v.to_owned()),
            "QTH" => q.qth = Some(v.to_owned()),
            // Komentarz do QSO: kolumna (add-sota-csv-export).
            "COMMENT" => q.comment = Some(v.to_owned()),
            // Moc należy do QSO, nie do profilu; wartość inna niż liczba nieujemna zostaje dodatkowa.
            "TX_PWR" => {
                q.tx_pwr = v.parse::<f64>().ok().filter(|p| p.is_finite() && *p >= 0.0);
                keep(q.tx_pwr.is_some());
            }
            // Pogoda kosmiczna w chwili QSO; wartość spoza zakresu ADIF zostaje dodatkowa.
            "SFI" => {
                q.solar.sfi = int_in(v, 0, 300);
                keep(q.solar.sfi.is_some());
            }
            "K_INDEX" => {
                q.solar.k_index = int_in(v, 0, 9);
                keep(q.solar.k_index.is_some());
            }
            "A_INDEX" => {
                q.solar.a_index = int_in(v, 0, 400);
                keep(q.solar.a_index.is_some());
            }
            "STX" => {
                q.stx = int_in(v, 0, i64::MAX);
                keep(q.stx.is_some());
            }
            "SRX" => {
                q.srx = int_in(v, 0, i64::MAX);
                keep(q.srx.is_some());
            }
            "GRIDSQUARE" => {
                let g = up();
                let ok = crate::logbook::is_maidenhead(&g);
                q.grid = ok.then_some(g);
                keep(ok);
            }
            // Propagacja, odbiór i lokatory graniczne (add-vucc-award D3).
            "PROP_MODE" => {
                q.prop.prop_mode = crate::band::prop_mode(v).map(str::to_owned);
                keep(q.prop.prop_mode.is_some());
            }
            "SAT_NAME" => q.prop.sat_name = Some(v.to_owned()),
            "BAND_RX" => {
                // Sprzeczność i nieznane pasmo odbioru nie odrzucają rekordu.
                let name = match band_from_file(v, mhz("FREQ_RX")) {
                    FileBand::Known(name) => Some(name),
                    FileBand::Corrected(name) => {
                        bands_corrected += 1;
                        Some(name)
                    }
                    FileBand::Mismatch | FileBand::Unknown => band_name(v),
                };
                q.prop.band_rx = name.map(str::to_owned);
                keep(q.prop.band_rx.is_some());
            }
            "FREQ_RX" => match parse_mhz(v) {
                Some(hz) => freq_rx = Some((hz, f)),
                None => keep(false),
            },
            "VUCC_GRIDS" => match crate::vucc::parse_grid_list(v) {
                Some(list) => vucc_grids = Some((list, f)),
                None => keep(false),
            },
            "SOTA_REF" | "POTA_REF" | "WWFF_REF" | "IOTA" => {
                let r = crate::refs::normalize(v);
                let (slot, ok): (&mut Option<String>, fn(&str) -> bool) = match f.name.as_str() {
                    "SOTA_REF" => (&mut q.refs.sota_ref, crate::refs::is_sota),
                    "POTA_REF" => (&mut q.refs.pota_ref, crate::refs::is_pota),
                    "WWFF_REF" => (&mut q.refs.wwff_ref, crate::refs::is_wwff),
                    _ => (&mut q.refs.iota, crate::refs::is_iota),
                };
                let valid = ok(&r);
                *slot = valid.then_some(r);
                keep(valid);
            }
            "OPERATOR" => operator = Some(up()),
            "DXCC" => {
                q.dxcc.dxcc = int_in(v, 0, 999).map(|n| n as u16);
                keep(q.dxcc.dxcc.is_some());
            }
            "CONT" => {
                let c = up();
                let ok = CONTINENTS.contains(&c.as_str());
                q.dxcc.cont = ok.then_some(c);
                keep(ok);
            }
            "CQZ" => {
                q.dxcc.cqz = int_in(v, 1, 40).map(|n| n as u8);
                keep(q.dxcc.cqz.is_some());
            }
            "ITUZ" => {
                q.dxcc.ituz = int_in(v, 1, 90).map(|n| n as u8);
                keep(q.dxcc.ituz.is_some());
            }
            "LOTW_QSL_RCVD" | "EQSL_QSL_RCVD" | "QSL_RCVD" => {
                // V (zaliczone do dyplomu) ADIF dopuszcza tylko w imporcie i znaczy ono Y
                // (constrain-adif-columns D3).
                let state = single_char(v).and_then(|c| if c == 'V' { Some(QslRcvd::Yes) } else { QslRcvd::from_code(c) });
                let c = match f.name.as_str() {
                    "LOTW_QSL_RCVD" => &mut qsl.lotw,
                    "EQSL_QSL_RCVD" => &mut qsl.eqsl,
                    _ => &mut qsl.card,
                };
                c.rcvd = state.unwrap_or_default();
                keep(state.is_some());
            }
            // Stany wysłania (add-online-services D7): litera spoza pola zostaje polem dodatkowym.
            "LOTW_QSL_SENT" | "EQSL_QSL_SENT" | "CLUBLOG_QSO_UPLOAD_STATUS" => {
                let service = sent_service(&f.name);
                let code = single_char(v).filter(|c| service.codes().contains(c));
                upload.get_mut(service).code = service.code_from_adif(code);
                keep(code.is_some());
            }
            "LOTW_QSLSDATE" | "EQSL_QSLSDATE" | "CLUBLOG_QSO_UPLOAD_DATE" => {
                let ok = crate::time::is_adif_date(v);
                upload.get_mut(sent_service(&f.name)).date = ok.then(|| v.to_owned());
                keep(ok);
            }
            // Własna karta QSL (add-qsl-card-sending D3, D4).
            "QSL_SENT" => {
                let state = single_char(v).and_then(CardState::from_code);
                card_sent.state = state.unwrap_or_default();
                keep(state.is_some());
            }
            "QSL_SENT_VIA" => {
                card_sent.via = single_char(v).and_then(CardVia::from_code);
                keep(card_sent.via.is_some());
            }
            "QSL_VIA" => card_sent.manager = Some(v.to_owned()),
            "QSLSDATE" => card_date = Some(f),
            "LOTW_QSLRDATE" => qsl_dates[0] = Some(f),
            "EQSL_QSLRDATE" => qsl_dates[1] = Some(f),
            "QSLRDATE" => qsl_dates[2] = Some(f),
            name => match STATION_FIELDS.iter().find(|s| s.adif == name) {
                Some(s) => {
                    let ok = station_value(s.ty, v).is_some_and(|val| overrides.set(s.column, val).is_ok());
                    keep(ok);
                }
                None => keep(false),
            },
        }
    }
    for (c, d) in [&mut qsl.lotw, &mut qsl.eqsl, &mut qsl.card].into_iter().zip(qsl_dates) {
        let Some(d) = d else { continue };
        let v = d.value.trim();
        if c.received() && crate::time::is_adif_date(v) {
            c.date = Some(v.to_owned());
        } else {
            extra.push(d.clone());
        }
    }

    if let Some(d) = card_date {
        let v = d.value.trim();
        if card_sent.state == CardState::Sent && crate::time::is_adif_date(v) {
            card_sent.date = Some(v.to_owned());
        } else {
            extra.push(d.clone());
        }
    }

    // Pasmo odbioru wygrywa ze sprzeczną częstotliwością, a lokator z listą.
    if let Some((hz, f)) = freq_rx {
        if q.prop.band_rx.is_some() && band_for_freq(hz).is_some_and(|b| Some(b) != q.prop.band_rx.as_deref()) {
            extra.push(f.clone());
        } else {
            q.prop.freq_rx = Some(hz);
        }
    }
    if let Some((list, f)) = vucc_grids {
        if crate::vucc::list_allows(Some(&list), q.grid.as_deref()) {
            q.prop.vucc_grids = Some(list);
        } else {
            extra.push(f.clone());
        }
    }
    // Własna lista graniczna bez własnego lokatora z rekordu (add-qso-propagation-entry D2).
    if !crate::vucc::list_allows(overrides.text("my_vucc_grids"), overrides.text("my_grid")) {
        overrides.remove("my_vucc_grids");
        extra.extend(record.iter().find(|f| f.name == "MY_VUCC_GRIDS" && !f.value.trim().is_empty()).cloned());
    }

    q.call = call.ok_or(Reject::NoCall)?;
    let (qso_time, has_seconds) = match (date, time) {
        (Some(d), Some(t)) if crate::time::is_adif_date(d) && matches!(t.len(), 4 | 6) && t.bytes().all(|c| c.is_ascii_digit()) => {
            let s = if t.len() == 4 { "00" } else { &t[4..6] };
            let utc = format!("{}-{}-{}T{}:{}:{s}Z", &d[..4], &d[4..6], &d[6..], &t[..2], &t[2..4]);
            if !crate::time::is_utc(&utc) {
                return Err(Reject::NoTime);
            }
            (utc, t.len() == 6)
        }
        _ => return Err(Reject::NoTime),
    };
    q.band = match (band, freq) {
        (None, None) => return Err(Reject::NoBandOrFreq),
        (Some((_, FileBand::Unknown)), None) => return Err(Reject::UnknownBand),
        (Some((band, FileBand::Mismatch)), hz) => return Err(Reject::BandMismatch { band, freq_hz: hz.unwrap_or_default() }),
        (Some((_, FileBand::Known(name))), _) => Some(name),
        (Some((_, FileBand::Corrected(name))), _) => {
            bands_corrected += 1;
            Some(name)
        }
        (None | Some((_, FileBand::Unknown)), Some(hz)) => band_for_freq(hz),
    }
    .map(str::to_owned);
    q.freq_hz = freq;
    q.mode = log_mode(mode.as_deref(), submode.as_deref()).ok_or(Reject::NoMode)?;
    q.overrides = overrides;
    Ok(ImportedQso { qso_time, has_seconds, operator, profile_name, qso: q, qsl, upload, card_sent, extra, bands_corrected })
}

/// Serwis pola stanu albo daty wysłania.
fn sent_service(name: &str) -> UploadService {
    UploadService::ALL.into_iter().find(|s| [s.adif_fields().0, s.adif_fields().1].contains(&name)).expect("pole stanu wysłania")
}

/// Jedna litera wielka (wartość pola wyliczeniowego ADIF).
fn single_char(v: &str) -> Option<char> {
    let mut chars = v.chars();
    let c = chars.next()?.to_ascii_uppercase();
    chars.next().is_none().then_some(c)
}

fn push_sent(out: &mut Vec<Field>, service: UploadService, s: &SentState) {
    let (status, date) = service.adif_fields();
    push(out, status, s.code.map(String::from));
    push(out, date, s.date.clone());
}

fn push(out: &mut Vec<Field>, name: &str, value: Option<String>) {
    if let Some(v) = value.filter(|v| !v.is_empty()) {
        out.push(Field { name: name.to_owned(), value: v });
    }
}

fn push_qsl(out: &mut Vec<Field>, rcvd: &str, date: &str, c: &Confirmation) {
    // Nieotrzymane (N) to brak pola.
    if c.rcvd != QslRcvd::No {
        push(out, rcvd, Some(c.rcvd.code().to_string()));
    }
    if c.received() {
        push(out, date, c.date.clone());
    }
}

/// Pola ADIF zapisanego QSO z wartościami efektywnymi pól stacji (bez pól dodatkowych).
pub fn from_qso(q: &Qso) -> Vec<Field> {
    let mut out = Vec::new();
    push(&mut out, "CALL", Some(q.call.clone()));
    push(&mut out, "QSO_DATE", q.qso_time.get(..10).map(|d| d.replace('-', "")));
    push(&mut out, "TIME_ON", q.qso_time.get(11..19).map(|t| t.replace(':', "")));
    push(&mut out, "BAND", q.band.as_ref().map(|b| b.to_lowercase()));
    push(&mut out, "FREQ", q.freq_hz.map(format_mhz));
    let Propagation { prop_mode, sat_name, band_rx, freq_rx, vucc_grids } = &q.prop;
    push(&mut out, "BAND_RX", band_rx.as_ref().map(|b| b.to_lowercase()));
    push(&mut out, "FREQ_RX", freq_rx.map(format_mhz));
    push(&mut out, "PROP_MODE", prop_mode.clone());
    push(&mut out, "SAT_NAME", sat_name.clone());
    let (mode, submode) = adif_mode(&q.mode);
    push(&mut out, "MODE", Some(mode));
    push(&mut out, "SUBMODE", submode);
    push(&mut out, "RST_SENT", q.rst_sent.clone());
    push(&mut out, "RST_RCVD", q.rst_rcvd.clone());
    push(&mut out, "STX", q.stx.map(|n| n.to_string()));
    push(&mut out, "SRX", q.srx.map(|n| n.to_string()));
    push(&mut out, "STX_STRING", q.stx_string.clone());
    push(&mut out, "SRX_STRING", q.srx_string.clone());
    push(&mut out, "STATE", q.state.clone());
    push(&mut out, "CNTY", q.cnty.clone());
    push(&mut out, "GRIDSQUARE", q.grid.clone());
    push(&mut out, "VUCC_GRIDS", vucc_grids.clone());
    push(&mut out, "NAME", q.name.clone());
    push(&mut out, "QTH", q.qth.clone());
    push(&mut out, "COMMENT", q.comment.clone());
    push(&mut out, "TX_PWR", q.tx_pwr.map(|p| p.to_string()));
    for (_, name, value, _) in q.solar.fields() {
        push(&mut out, name, value.map(|v| v.to_string()));
    }
    let ContactedRefs { sota_ref, pota_ref, wwff_ref, iota } = &q.refs;
    push(&mut out, "SOTA_REF", sota_ref.clone());
    push(&mut out, "POTA_REF", pota_ref.clone());
    push(&mut out, "WWFF_REF", wwff_ref.clone());
    push(&mut out, "IOTA", iota.clone());
    let DxccFields { dxcc, cont, cqz, ituz } = &q.dxcc;
    push(&mut out, "DXCC", dxcc.map(|n| n.to_string()));
    push(&mut out, "CONT", cont.clone());
    push(&mut out, "CQZ", cqz.map(|n| n.to_string()));
    push(&mut out, "ITUZ", ituz.map(|n| n.to_string()));
    push_qsl(&mut out, "LOTW_QSL_RCVD", "LOTW_QSLRDATE", &q.qsl.lotw);
    push_qsl(&mut out, "EQSL_QSL_RCVD", "EQSL_QSLRDATE", &q.qsl.eqsl);
    push_qsl(&mut out, "QSL_RCVD", "QSLRDATE", &q.qsl.card);
    for service in UploadService::ALL {
        push_sent(&mut out, service, q.upload.get(service));
    }
    // „Niewysłana” to brak pola: każde QSO miałoby zbędne `N` (add-qsl-card-sending D4).
    let CardSent { state, date, via, manager } = &q.card_sent;
    push(&mut out, "QSL_SENT", (*state != CardState::No).then(|| state.code().to_string()));
    push(&mut out, "QSLSDATE", date.clone());
    push(&mut out, "QSL_SENT_VIA", via.map(|v| v.code().to_string()));
    push(&mut out, "QSL_VIA", manager.clone());
    push(&mut out, "OPERATOR", q.operator.clone());
    for s in STATION_FIELDS {
        push(&mut out, s.adif, q.station.get(s.column).map(Value::to_string));
    }
    out
}

/// Rekord eksportu: pola z kolumn, a po nich pola dodatkowe bez tych, które eksport już
/// zapisał z kolumn (D3). `profile_name` to nazwa Profilu QSO tej łączności.
pub fn export_record(q: &Qso, profile_name: Option<&str>, adif_extra: Option<&str>) -> Vec<Field> {
    let mut out = from_qso(q);
    push(&mut out, PROFILE_NAME_FIELD, profile_name.map(str::to_owned));
    if let Some(extra) = adif_extra {
        let written: HashSet<String> = out.iter().map(|f| f.name.clone()).collect();
        out.extend(decode_fields(extra).into_iter().filter(|f| !written.contains(&f.name)));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn rec(pairs: &[(&str, &str)]) -> Vec<Field> {
        pairs.iter().map(|(n, v)| Field { name: (*n).into(), value: (*v).into() }).collect()
    }

    fn base(extra: &[(&str, &str)]) -> Vec<Field> {
        let mut r = rec(&[("CALL", "dl1abc"), ("QSO_DATE", "20240501"), ("TIME_ON", "1830")]);
        r.extend(rec(extra));
        r
    }

    fn qso_from(i: &ImportedQso) -> Qso {
        Qso {
            id: uuid::Uuid::nil(),
            profile_id: None,
            call: i.qso.call.clone(),
            qso_time: i.qso_time.clone(),
            freq_hz: i.qso.freq_hz,
            band: i.qso.band.clone(),
            mode: i.qso.mode.clone(),
            rst_sent: i.qso.rst_sent.clone(),
            rst_rcvd: i.qso.rst_rcvd.clone(),
            stx_string: i.qso.stx_string.clone(),
            srx_string: i.qso.srx_string.clone(),
            stx: i.qso.stx,
            srx: i.qso.srx,
            state: i.qso.state.clone(),
            cnty: i.qso.cnty.clone(),
            grid: i.qso.grid.clone(),
            name: i.qso.name.clone(),
            qth: i.qso.qth.clone(),
            comment: i.qso.comment.clone(),
            tx_pwr: i.qso.tx_pwr,
            solar: i.qso.solar,
            prop: i.qso.prop.clone(),
            refs: i.qso.refs.clone(),
            dxcc: i.qso.dxcc.clone(),
            qsl: i.qsl.clone(),
            upload: i.upload.clone(),
            card_sent: i.card_sent.clone(),
            operator: i.operator.clone(),
            station: i.qso.overrides.clone(),
            overridden: BTreeSet::new(),
        }
    }

    fn field<'a>(fields: &'a [Field], name: &str) -> Option<&'a str> {
        super::super::get(fields, name)
    }

    #[test]
    fn podstawowe_pola_i_czas() {
        let q = to_qso(&base(&[("BAND", "20m"), ("MODE", "cw"), ("RST_SENT", "599"), ("OPERATOR", "sp9abc")])).unwrap();
        assert_eq!(q.qso.call, "DL1ABC");
        assert_eq!(q.qso_time, "2024-05-01T18:30:00Z");
        assert_eq!(q.qso.band.as_deref(), Some("20M"));
        assert_eq!(q.qso.mode, "CW");
        assert_eq!(q.qso.rst_sent.as_deref(), Some("599"));
        assert_eq!(q.operator.as_deref(), Some("SP9ABC"));
        assert!(q.extra.is_empty());
        let mut r = base(&[("BAND", "20m"), ("MODE", "CW")]);
        r[2].value = "183015".into();
        assert_eq!(to_qso(&r).unwrap().qso_time, "2024-05-01T18:30:15Z");
        r[2].value = "1890".into();
        assert_eq!(to_qso(&r).unwrap_err(), Reject::NoTime);
        r[2].value = "18".into();
        assert_eq!(to_qso(&r).unwrap_err(), Reject::NoTime);
    }

    /// exact-adif-duplicates 1.1: `183000` to dokładny czas, `1830` nie.
    #[test]
    fn sekundy_w_time_on() {
        for (time, utc, has_seconds) in
            [("1830", "2024-05-01T18:30:00Z", false), ("183000", "2024-05-01T18:30:00Z", true), ("183042", "2024-05-01T18:30:42Z", true)]
        {
            let q = to_qso(&rec(&[("CALL", "DL1ABC"), ("QSO_DATE", "20240501"), ("TIME_ON", time), ("BAND", "20m"), ("MODE", "CW")])).unwrap();
            assert_eq!((q.qso_time.as_str(), q.has_seconds), (utc, has_seconds), "{time}");
        }
    }

    #[test]
    fn emisja_z_submode() {
        let q = to_qso(&base(&[("BAND", "20m"), ("MODE", "MFSK"), ("SUBMODE", "FT4")])).unwrap();
        assert_eq!(q.qso.mode, "FT4");
        let q = to_qso(&base(&[("BAND", "20m"), ("MODE", "SSB"), ("SUBMODE", "USB")])).unwrap();
        assert_eq!(q.qso.mode, "USB");
        let q = to_qso(&base(&[("BAND", "40m"), ("MODE", "LSB")])).unwrap();
        assert_eq!(q.qso.mode, "LSB");
        let q = to_qso(&base(&[("BAND", "40m"), ("MODE", "SSB")])).unwrap();
        assert_eq!(q.qso.mode, "SSB");
    }

    #[test]
    fn pasmo_z_czestotliwosci() {
        let q = to_qso(&base(&[("FREQ", "7.0125"), ("MODE", "CW")])).unwrap();
        assert_eq!(q.qso.freq_hz, Some(7_012_500));
        assert_eq!(q.qso.band.as_deref(), Some("40M"));
        let q = to_qso(&base(&[("FREQ", "1296.2"), ("MODE", "CW")])).unwrap();
        assert_eq!((q.qso.freq_hz, q.qso.band.as_deref()), (Some(1_296_200_000), Some("23CM")));
        // Częstotliwość poza znanymi pasmami: bez pasma, ale z częstotliwością.
        let q = to_qso(&base(&[("FREQ", "27.2"), ("MODE", "CW")])).unwrap();
        assert_eq!((q.qso.freq_hz, q.qso.band), (Some(27_200_000), None));
    }

    /// constrain-adif-columns: „Nieznane pasmo”, „Pasmo bez jednostki” i „Pasmo sprzeczne
    /// z częstotliwością”, bez względu na kolejność pól.
    #[test]
    fn pasmo_z_rekordu() {
        let read = |fields: &[(&str, &str)]| {
            let reversed: Vec<_> = fields.iter().rev().copied().collect();
            let [a, b] = [fields, &reversed].map(|f| to_qso(&base(&[&[("MODE", "CW")], f].concat())));
            assert_eq!(a, b, "{fields:?}");
            a
        };
        for (band, freq, expected, hz, extra, corrected) in [
            ("XYZ", Some("14.074"), Some("20M"), Some(14_074_000), true, 0),
            ("XYZ", Some("27.205"), None, Some(27_205_000), true, 0),
            ("20", Some("14.074"), Some("20M"), Some(14_074_000), false, 1),
            ("6", Some("5760"), Some("6CM"), Some(5_760_000_000), false, 1),
            ("20", None, Some("20M"), None, false, 1),
            ("20m", Some("14.351"), Some("20M"), Some(14_351_000), false, 0),
        ] {
            let mut fields = vec![("BAND", band)];
            fields.extend(freq.map(|f| ("FREQ", f)));
            let q = read(&fields).unwrap();
            assert_eq!((q.qso.band.as_deref(), q.qso.freq_hz, q.bands_corrected), (expected, hz, corrected), "{fields:?}");
            assert_eq!(q.extra, if extra { rec(&[("BAND", band)]) } else { vec![] }, "{fields:?}");
        }
        assert_eq!(read(&[("BAND", "11m")]).unwrap_err(), Reject::UnknownBand);
        assert_eq!(read(&[("BAND", "11m"), ("FREQ", "abc")]).unwrap_err(), Reject::UnknownBand);
        assert_eq!(read(&[("BAND", "70")]).unwrap_err(), Reject::UnknownBand);
        for band in ["20M", "20"] {
            assert_eq!(read(&[("BAND", band), ("FREQ", "7.074")]).unwrap_err(), Reject::BandMismatch { band: band.into(), freq_hz: 7_074_000 });
        }
        let q = read(&[("BAND", "2m"), ("BAND_RX", "70"), ("FREQ_RX", "435.640")]).unwrap();
        assert_eq!((q.qso.prop.band_rx.as_deref(), q.qso.prop.freq_rx, q.bands_corrected), (Some("70CM"), Some(435_640_000), 1));
        assert!(q.extra.is_empty());
        let q = read(&[("BAND", "2m"), ("BAND_RX", "70"), ("FREQ_RX", "145.950")]).unwrap();
        assert_eq!((q.qso.prop.band_rx, q.qso.prop.freq_rx, q.extra), (None, Some(145_950_000), rec(&[("BAND_RX", "70")])));
    }

    /// constrain-adif-columns: „Zero z pliku”; ujemne zostaje dodatkowe.
    #[test]
    fn numer_zero() {
        let q = to_qso(&base(&[("BAND", "20m"), ("MODE", "CW"), ("STX", "0"), ("SRX", "0")])).unwrap();
        assert_eq!((q.qso.stx, q.qso.srx, q.extra.len()), (Some(0), Some(0), 0));
        let f = from_qso(&qso_from(&q));
        assert_eq!((field(&f, "STX"), field(&f, "SRX")), (Some("0"), Some("0")));
        let q = to_qso(&base(&[("BAND", "20m"), ("MODE", "CW"), ("STX", "-1")])).unwrap();
        assert_eq!((q.qso.stx, q.extra), (None, rec(&[("STX", "-1")])));
    }

    #[test]
    fn pasmo_zgodne_z_czestotliwoscia() {
        // Zgodne zostają oba.
        let q = to_qso(&base(&[("BAND", "40M"), ("FREQ", "7.030"), ("MODE", "CW")])).unwrap();
        assert_eq!((q.qso.band.as_deref(), q.qso.freq_hz), (Some("40M"), Some(7_030_000)));
        assert!(q.extra.is_empty());
    }

    #[test]
    fn rekordy_odrzucane() {
        assert_eq!(to_qso(&base(&[("BAND", "20m")])).unwrap_err(), Reject::NoMode);
        assert_eq!(to_qso(&base(&[("MODE", "CW")])).unwrap_err(), Reject::NoBandOrFreq);
        assert_eq!(to_qso(&base(&[("MODE", "CW"), ("FREQ", "abc")])).unwrap_err(), Reject::NoBandOrFreq);
        assert_eq!(to_qso(&rec(&[("QSO_DATE", "20240501"), ("TIME_ON", "1830"), ("BAND", "20m"), ("MODE", "CW")])).unwrap_err(), Reject::NoCall);
        assert_eq!(to_qso(&rec(&[("CALL", "X"), ("TIME_ON", "1830"), ("BAND", "20m"), ("MODE", "CW")])).unwrap_err(), Reject::NoTime);
        assert_eq!(to_qso(&rec(&[("CALL", "X"), ("QSO_DATE", "20240231"), ("TIME_ON", "1830"), ("BAND", "20m"), ("MODE", "CW")])).unwrap_err(), Reject::NoTime);
    }

    #[test]
    fn niepoprawny_lokator_z_pliku() {
        let q = to_qso(&base(&[("BAND", "20m"), ("MODE", "CW"), ("GRIDSQUARE", "JO9"), ("SOTA_REF", "zle"), ("CQZ", "55")])).unwrap();
        assert_eq!(q.qso.grid, None);
        assert_eq!(q.qso.refs.sota_ref, None);
        assert_eq!(q.qso.dxcc.cqz, None);
        assert_eq!(q.extra, rec(&[("GRIDSQUARE", "JO9"), ("SOTA_REF", "zle"), ("CQZ", "55")]));
        let q = to_qso(&base(&[("BAND", "20m"), ("MODE", "CW"), ("GRIDSQUARE", "jo90ab")])).unwrap();
        assert_eq!(q.qso.grid.as_deref(), Some("JO90AB"));
    }

    #[test]
    fn pola_stacji_i_dodatkowe() {
        let q = to_qso(&base(&[
            ("BAND", "20m"),
            ("MODE", "CW"),
            ("MY_GRIDSQUARE", "jo90"),
            ("TX_PWR", "100"),
            ("MY_DXCC", "abc"),
            ("MY_LAT", "N050 03.900"),
            ("NAME", "Hans"),
            ("NAME", "Drugi"),
            ("QSL_RCVD", "N"),
            ("QSLRDATE", "20240601"),
            ("LOTW_QSL_RCVD", "Y"),
            ("LOTW_QSLRDATE", "20240602"),
            ("COMMENT", ""),
        ]))
        .unwrap();
        assert_eq!(q.qso.overrides.text("my_grid"), Some("JO90"));
        assert_eq!(q.qso.tx_pwr, Some(100.0));
        assert_eq!(q.qso.overrides.get("my_dxcc"), None);
        assert_eq!(q.qsl.lotw, Confirmation { rcvd: crate::model::QslRcvd::Yes, date: Some("20240602".into()) });
        assert_eq!(q.qsl.card, Confirmation::default());
        assert_eq!(
            q.extra,
            rec(&[("MY_DXCC", "abc"), ("MY_LAT", "N050 03.900"), ("NAME", "Drugi"), ("QSLRDATE", "20240601")])
        );
        assert_eq!(q.qso.name.as_deref(), Some("Hans"), "pierwsze NAME jest polem QSO, powtórzone zostaje dodatkowe");
    }

    #[test]
    fn ft4_i_ssb_w_eksporcie() {
        let q = to_qso(&base(&[("BAND", "20m"), ("MODE", "MFSK"), ("SUBMODE", "FT4")])).unwrap();
        let f = from_qso(&qso_from(&q));
        assert_eq!((field(&f, "MODE"), field(&f, "SUBMODE")), (Some("MFSK"), Some("FT4")));
        let q = to_qso(&base(&[("BAND", "40m"), ("MODE", "SSB")])).unwrap();
        let f = from_qso(&qso_from(&q));
        assert_eq!((field(&f, "MODE"), field(&f, "SUBMODE")), (Some("SSB"), None), "ogólne SSB bez SUBMODE");
        let q = to_qso(&base(&[("FREQ", "7.1"), ("MODE", "SSB"), ("SUBMODE", "USB")])).unwrap();
        let f = from_qso(&qso_from(&q));
        assert_eq!((field(&f, "MODE"), field(&f, "SUBMODE"), field(&f, "FREQ")), (Some("SSB"), Some("USB"), Some("7.1")));
        let q = to_qso(&base(&[("FREQ", "14.2"), ("MODE", "LSB")])).unwrap();
        let f = from_qso(&qso_from(&q));
        assert_eq!((field(&f, "MODE"), field(&f, "SUBMODE")), (Some("SSB"), Some("LSB")));
        let q = to_qso(&base(&[("BAND", "20m"), ("MODE", "FT8")])).unwrap();
        let f = from_qso(&qso_from(&q));
        assert_eq!((field(&f, "MODE"), field(&f, "SUBMODE")), (Some("FT8"), None));
    }

    #[test]
    fn eksport_i_ponowny_import_daja_to_samo_qso() {
        let r = base(&[
            ("FREQ", "14.025"),
            ("MODE", "CW"),
            ("RST_SENT", "599"),
            ("RST_RCVD", "579"),
            ("GRIDSQUARE", "JO62"),
            ("POTA_REF", "DE-0001"),
            ("DXCC", "230"),
            ("CONT", "EU"),
            ("STX", "12"),
            ("SRX_STRING", "15"),
            ("OPERATOR", "SP9ABC"),
            ("STATION_CALLSIGN", "SP9XYZ"),
            ("MY_SIG", "WCA"),
            ("MY_SIG_INFO", "SP-00123"),
            ("TX_PWR", "5.5"),
            ("EQSL_QSL_RCVD", "Y"),
            ("EQSL_QSLRDATE", "20240601"),
        ]);
        let q = to_qso(&r).unwrap();
        let f = from_qso(&qso_from(&q));
        assert_eq!((field(&f, "MY_SIG"), field(&f, "MY_SIG_INFO")), (Some("WCA"), Some("SP-00123")));
        assert_eq!(field(&f, "TX_PWR"), Some("5.5"));
        assert_eq!(field(&f, "QSO_DATE"), Some("20240501"));
        assert_eq!(field(&f, "TIME_ON"), Some("183000"));
        assert_eq!(field(&f, "BAND"), Some("20m"));
        let again = to_qso(&f).unwrap();
        // Eksport zapisuje TIME_ON zawsze z sekundami.
        assert_eq!(again, ImportedQso { has_seconds: true, ..q });
    }

    /// remove-qso-country: `COUNTRY` nie trafia do QSO, pól dodatkowych ani eksportu i nie
    /// ustala DXCC; numer spoza listy krajów (81) przechodzi do eksportu.
    #[test]
    fn country_pomijane() {
        let r = |fields: &[(&str, &str)]| {
            let q = to_qso(&base(&[&[("BAND", "20m"), ("MODE", "CW")], fields].concat())).unwrap();
            assert!(q.extra.is_empty(), "{:?}", q.extra);
            let f = export_record(&qso_from(&q), None, encode_fields(&q.extra).as_deref());
            assert_eq!(field(&f, "COUNTRY"), None);
            (q.qso.dxcc.dxcc, field(&f, "DXCC").map(str::to_owned))
        };
        assert_eq!(r(&[("DXCC", "230"), ("COUNTRY", "GERMANY")]), (Some(230), Some("230".into())));
        assert_eq!(r(&[("COUNTRY", "GERMANY"), ("COUNTRY", "DL")]), (None, None));
        assert_eq!(r(&[("DXCC", "81"), ("COUNTRY", "GERMANY")]), (Some(81), Some("81".into())));
    }

    /// add-adif-profile-name 1.2: pierwsza niepusta nazwa bez spacji na brzegach; żadne wystąpienie
    /// nie zostaje polem dodatkowym.
    #[test]
    fn nazwa_profilu_z_pliku() {
        for (names, expected) in [
            (&[][..], None),
            (&["  SP DX 2025 "], Some("SP DX 2025")),
            (&["", "  "], None),
            (&["", "Dom", "Wakacje"], Some("Dom")),
        ] {
            let mut r = base(&[("BAND", "20m"), ("MODE", "CW")]);
            r.extend(names.iter().map(|n| Field { name: PROFILE_NAME_FIELD.into(), value: (*n).into() }));
            let q = to_qso(&r).unwrap();
            assert_eq!(q.profile_name.as_deref(), expected, "{names:?}");
            assert!(q.extra.is_empty(), "{:?}", q.extra);
        }
    }

    #[test]
    fn pola_dodatkowe_w_eksporcie_bez_powtorzen() {
        let q = to_qso(&base(&[("BAND", "20m"), ("MODE", "CW"), ("GRIDSQUARE", "JO9"), ("NOTES", "tnx")])).unwrap();
        let extra = encode_fields(&q.extra).unwrap();
        assert_eq!(extra, "<GRIDSQUARE:3>JO9 <NOTES:3>tnx");
        assert_eq!(decode_fields(&extra), q.extra);
        let mut qso = qso_from(&q);
        let f = export_record(&qso, None, Some(&extra));
        assert_eq!(field(&f, "GRIDSQUARE"), Some("JO9"));
        assert_eq!(field(&f, "NOTES"), Some("tnx"));
        // Lokator poprawiony później w Edycji QSO zastępuje niepoprawny z pliku.
        qso.grid = Some("JO62".into());
        let f = export_record(&qso, None, Some(&extra));
        assert_eq!(f.iter().filter(|x| x.name == "GRIDSQUARE").count(), 1);
        assert_eq!(field(&f, "GRIDSQUARE"), Some("JO62"));
        assert_eq!(encode_fields(&[]), None);
    }

    /// add-vucc-award, delta `adif-exchange`: sześć pól propagacji, odbioru i lokatorów granicznych.
    #[test]
    fn propagacja_i_lokatory_graniczne() {
        let fields = [
            ("BAND", "2m"),
            ("BAND_RX", "70cm"),
            ("FREQ_RX", "435.65"),
            ("MODE", "SSB"),
            ("PROP_MODE", "sat"),
            ("SAT_NAME", " RS-44 "),
            ("GRIDSQUARE", "jo90ab"),
            ("VUCC_GRIDS", "jo90,jo91"),
            ("MY_VUCC_GRIDS", "KN09,KN19"),
        ];
        let q = to_qso(&base(&fields)).unwrap();
        assert!(q.extra.is_empty(), "{:?}", q.extra);
        let expected = Propagation {
            prop_mode: Some("SAT".into()),
            sat_name: Some("RS-44".into()),
            band_rx: Some("70CM".into()),
            freq_rx: Some(435_650_000),
            vucc_grids: Some("JO90,JO91".into()),
        };
        assert_eq!(q.qso.prop, expected);
        assert_eq!(q.qso.overrides.text("my_vucc_grids"), Some("KN09,KN19"));
        let f = export_record(&qso_from(&q), None, None);
        for (name, value) in [
            ("PROP_MODE", "SAT"),
            ("SAT_NAME", "RS-44"),
            ("BAND_RX", "70cm"),
            ("FREQ_RX", "435.65"),
            ("VUCC_GRIDS", "JO90,JO91"),
            ("MY_VUCC_GRIDS", "KN09,KN19"),
        ] {
            assert_eq!(field(&f, name), Some(value), "{name}");
            assert_eq!(f.iter().filter(|f| f.name == name).count(), 1, "{name} raz w rekordzie");
        }
        // Eksport zapisuje TIME_ON zawsze z sekundami.
        assert_eq!(to_qso(&f).unwrap(), ImportedQso { has_seconds: true, ..q });
        // Puste pola nie trafiają do eksportu.
        let f = export_record(&qso_from(&to_qso(&base(&[("BAND", "2m"), ("MODE", "CW")])).unwrap()), None, None);
        assert!(["PROP_MODE", "SAT_NAME", "BAND_RX", "FREQ_RX", "VUCC_GRIDS", "MY_VUCC_GRIDS"].iter().all(|n| field(&f, n).is_none()));
    }

    #[test]
    fn niepoprawna_propagacja_i_listy() {
        let bad = [("PROP_MODE", "XYZ"), ("BAND_RX", "11m"), ("FREQ_RX", "abc"), ("VUCC_GRIDS", "JO90,JO92"), ("MY_VUCC_GRIDS", "JO90")];
        let q = to_qso(&base(&[&[("BAND", "2m"), ("MODE", "CW")], &bad[..]].concat())).unwrap();
        assert_eq!(q.qso.prop, Propagation::default());
        assert!(q.qso.overrides.is_empty());
        assert_eq!(q.extra, rec(&bad));
    }

    /// „Sprzeczne pola w rekordzie ADIF”, bez względu na kolejność pól.
    #[test]
    fn sprzeczne_pola_odbioru_i_lokatorow() {
        let check = |fields: &[(&str, &str)]| {
            let q = to_qso(&base(&[&[("BAND", "2m"), ("MODE", "CW")], fields].concat())).unwrap();
            (q.qso.prop, q.qso.grid, q.extra)
        };
        for pair in [[("BAND_RX", "70cm"), ("FREQ_RX", "145.950")], [("FREQ_RX", "145.950"), ("BAND_RX", "70cm")]] {
            let (p, _, extra) = check(&pair);
            assert_eq!((p.band_rx.as_deref(), p.freq_rx), (Some("70CM"), None));
            assert_eq!(extra, rec(&[("FREQ_RX", "145.950")]));
        }
        for pair in [[("GRIDSQUARE", "JO80"), ("VUCC_GRIDS", "JO90,JO91")], [("VUCC_GRIDS", "JO90,JO91"), ("GRIDSQUARE", "JO80")]] {
            let (p, grid, extra) = check(&pair);
            assert_eq!((grid.as_deref(), p.vucc_grids), (Some("JO80"), None));
            assert_eq!(extra, rec(&[("VUCC_GRIDS", "JO90,JO91")]));
        }
        for pair in [[("MY_GRIDSQUARE", "JO90"), ("MY_VUCC_GRIDS", "KN09,KN19")], [("MY_VUCC_GRIDS", "KN09,KN19"), ("MY_GRIDSQUARE", "JO90")]] {
            let q = to_qso(&base(&[&[("BAND", "2m"), ("MODE", "CW")], &pair[..]].concat())).unwrap();
            assert_eq!((q.qso.overrides.text("my_grid"), q.qso.overrides.text("my_vucc_grids")), (Some("JO90"), None));
            assert_eq!(q.extra, rec(&[("MY_VUCC_GRIDS", "KN09,KN19")]));
        }
        assert_eq!(check(&[("FREQ_RX", "145.950")]).0.freq_rx, Some(145_950_000), "sama częstotliwość odbioru zostaje");
    }

    /// add-sota-csv-export: `COMMENT` to kolumna QSO, a nie pole dodatkowe.
    #[test]
    fn komentarz_w_kolumnie() {
        let q = to_qso(&base(&[("BAND", "20m"), ("MODE", "CW"), ("COMMENT", "PSE QSL direct")])).unwrap();
        assert_eq!(q.qso.comment.as_deref(), Some("PSE QSL direct"));
        assert!(q.extra.iter().all(|f| f.name != "COMMENT"), "{:?}", q.extra);
        let f = export_record(&qso_from(&q), None, None);
        assert_eq!(f.iter().filter(|x| x.name == "COMMENT").count(), 1);
        assert_eq!(field(&f, "COMMENT"), Some("PSE QSL direct"));
    }

    #[test]
    fn czestotliwosc() {
        assert_eq!(parse_mhz("7.0125"), Some(7_012_500));
        assert_eq!(parse_mhz("14"), Some(14_000_000));
        assert_eq!(parse_mhz("0.1357"), Some(135_700));
        assert_eq!(parse_mhz("14,074"), Some(14_074_000));
        assert_eq!(parse_mhz("0"), None);
        assert_eq!(parse_mhz("-7"), None);
        assert_eq!(format_mhz(7_012_500), "7.0125");
        assert_eq!(format_mhz(14_000_000), "14.0");
        assert_eq!(format_mhz(135_700), "0.1357");
    }
}
