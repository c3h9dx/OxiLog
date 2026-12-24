//! Eksport zgłoszenia Cabrillo z wartości zapisanych w QSO.
use crate::contest::{Definition, Field};
use crate::{Qso, QsoProfile};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, Write};
use std::path::Path;
use uuid::Uuid;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Format {
    pub contest: String,
    /// Wersja w `START-OF-LOG`: `2.0` albo `3.0`.
    #[serde(default = "default_version")]
    pub version: String,
    /// Oznaczenia emisji innych niż CW i SSB: emisja ogólna ADIF na dwie litery, np. RTTY → RY.
    #[serde(default)]
    pub modes: BTreeMap<String, String>,
    pub serial_digits: usize,
    pub zone_digits: usize,
    pub exchange_width: usize,
    pub required: Vec<String>,
    #[serde(default)]
    pub soapbox_overlays: Vec<String>,
    pub categories: Vec<Category>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Category {
    pub name: String,
    pub headers: BTreeMap<String, Vec<String>>,
    #[serde(default)]
    pub bands: usize,
    #[serde(default)]
    pub tx_id: bool,
}

fn default_version() -> String {
    "3.0".into()
}

impl Format {
    /// Oznaczenie emisji w wierszu QSO z emisji ogólnej ADIF: wstęgi USB i LSB to fonia PH.
    fn mode(&self, mode: &str) -> Option<&str> {
        match crate::band::adif_mode(mode).0.as_str() {
            "CW" => Some("CW"),
            "SSB" => Some("PH"),
            general => self.modes.get(general).map(String::as_str),
        }
    }

    pub fn requires(&self, key: &str, entry: &Entry) -> bool {
        self.required.iter().any(|k| k == key)
            || (key == "OPERATORS" && entry.value("CATEGORY-OPERATOR") == "MULTI-OP")
            || (key == "SOAPBOX"
                && self
                    .soapbox_overlays
                    .iter()
                    .any(|v| v == entry.value("CATEGORY-OVERLAY")))
    }

    pub(crate) fn validate(&self) -> Result<(), String> {
        let mut names = BTreeSet::new();
        if self.contest.is_empty()
            || self.contest.len() > 32
            || !self
                .contest
                .bytes()
                .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'-')
            || self.exchange_width > 80
            || self.serial_digits > 20
            || self.zone_digits > 3
            || self.categories.is_empty()
            || self
                .required
                .iter()
                .any(|key| !CONTACT_FIELDS.contains(&key.as_str()))
        {
            return Err("cabrillo: niepoprawny format lub wymagany nagłówek".into());
        }
        if !matches!(self.version.as_str(), "2.0" | "3.0") {
            return Err("cabrillo: version to \"2.0\" albo \"3.0\"".into());
        }
        for (mode, mark) in &self.modes {
            // Podtryb, np. PSK63, nigdy by nie pasował, a CW i SSB mają stałe oznaczenia.
            if mode.is_empty()
                || matches!(mode.as_str(), "CW" | "SSB")
                || crate::band::adif_mode(mode) != (mode.clone(), None)
                || mark.len() != 2
                || !mark.bytes().all(|b| b.is_ascii_uppercase())
            {
                return Err(format!(
                    "cabrillo: modes podaje dwie wielkie litery dla emisji ogólnej ADIF innej niż CW i SSB, a nie {mode}: {mark}"
                ));
            }
        }
        for c in &self.categories {
            if !valid_line(&c.name)
                || !names.insert(&c.name)
                || c.bands > 6
                || c.headers.is_empty()
                || c.headers.iter().any(|(key, values)| {
                    !(key == "CATEGORY" || key.starts_with("CATEGORY-"))
                        || !key.bytes().all(|b| b.is_ascii_uppercase() || b == b'-')
                        || values.is_empty()
                        || values.iter().any(|v| !v.is_empty() && !valid_line(v))
                })
            {
                return Err("cabrillo: niepoprawna kategoria".into());
            }
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Default)]
pub struct Entry {
    pub category: String,
    pub bands: Vec<Option<String>>,
    pub values: BTreeMap<String, String>,
    pub transmitters: BTreeMap<Uuid, String>,
}

impl Entry {
    pub fn value(&self, key: &str) -> &str {
        self.values.get(key).map_or("", String::as_str).trim()
    }
    pub fn select(&mut self, category: &Category) {
        self.values.retain(|key, _| !key.starts_with("CATEGORY"));
        self.bands = vec![None; category.bands];
        self.category = category.name.clone();
        for (key, options) in &category.headers {
            if options.len() == 1 {
                self.values.insert(key.clone(), options[0].clone());
            }
        }
    }
}

pub const CONTACT_FIELDS: &[&str] = &[
    "LOCATION",
    "NAME",
    "EMAIL",
    "ADDRESS",
    "ADDRESS-CITY",
    "ADDRESS-STATE-PROVINCE",
    "ADDRESS-POSTALCODE",
    "ADDRESS-COUNTRY",
    "OPERATORS",
    "CLUB",
    "SOAPBOX",
];

fn valid_line(value: &str) -> bool {
    !value.is_empty() && value.bytes().all(|b| (32..=126).contains(&b))
}

fn exchange(
    fields: &[Field],
    rst: Option<&str>,
    serial: Option<i64>,
    text: Option<&str>,
    format: &Format,
    joined: bool,
    sent: bool,
) -> Result<(String, String), String> {
    let (rst_key, serial_key, text_key) = if sent {
        ("RST_SENT", "STX", "STX_STRING")
    } else {
        ("RST_RCVD", "SRX", "SRX_STRING")
    };
    if fields.iter().any(|f| matches!(f, Field::Serial)) && serial.is_none_or(|n| n <= 0) {
        return Err(serial_key.into());
    }
    let components: Vec<_> = fields
        .iter()
        .filter(|f| matches!(f, Field::Text { .. } | Field::Choice { .. }))
        .collect();
    let values = crate::contest::group::split_components(
        &components,
        if components.is_empty() {
            ""
        } else {
            text.unwrap_or("")
        },
    )
    .map_err(|_| text_key)?;
    let mut group = Vec::new();
    let mut report = String::new();
    for field in fields {
        match field {
            Field::Rst => {
                report = rst
                    .filter(|v| matches!(v.len(), 2 | 3) && v.bytes().all(|b| b.is_ascii_digit()))
                    .ok_or(rst_key)?
                    .into();
            }
            Field::Serial => {
                let serial = serial.filter(|v| *v > 0).ok_or(serial_key)?;
                group.push(format!("{serial:0width$}", width = format.serial_digits));
            }
            _ => {
                let token = values.get(field.name()).ok_or(text_key)?.as_str();
                if !valid_line(token) {
                    return Err(text_key.into());
                }
                let value = if format.zone_digits > 0
                    && matches!(
                        field,
                        Field::Text {
                            adif: Some(crate::contest::Adif::Cqz),
                            ..
                        }
                    ) {
                    format!(
                        "{:0width$}",
                        token.parse::<u8>().map_err(|_| text_key)?,
                        width = format.zone_digits
                    )
                } else {
                    token.to_owned()
                };
                group.push(value);
            }
        }
    }
    Ok((report, crate::contest::group::write(&group, joined)))
}

fn row(
    def: &Definition,
    format: &Format,
    q: &Qso,
    call: &str,
    category: &Category,
    entry: &Entry,
    cty: Option<&crate::dxcc::CtyList>,
) -> Result<String, String> {
    if q.station.text("station_call") != Some(call) {
        return Err("STATION_CALLSIGN".into());
    }
    if !q
        .station
        .text("contest_id")
        .is_some_and(|id| id.eq_ignore_ascii_case(&def.contest_id))
    {
        return Err("CONTEST_ID".into());
    }
    if !valid_line(&q.call) || q.call.contains(' ') {
        return Err("CALL".into());
    }
    let hz = q.freq_hz.filter(|v| *v > 0).ok_or("FREQ")?;
    let band = crate::band::band_for_freq(hz).ok_or("FREQ")?;
    if !def.bands.is_empty() && !def.bands.iter().any(|b| b.eq_ignore_ascii_case(band)) {
        return Err("FREQ".into());
    }
    let mode = format.mode(&q.mode).ok_or("MODE")?;
    if !def.allows_mode(&q.mode) {
        return Err("MODE".into());
    }
    let country = q
        .station
        .get("my_dxcc")
        .and_then(|v| v.to_string().parse().ok())
        .or_else(|| cty?.lookup(call).map(|info| info.dxcc));
    let other_country = q
        .dxcc
        .country()
        .or_else(|| cty?.lookup(&q.call).map(|info| info.dxcc));
    if def.needs_country() && country.is_none() {
        return Err("MY_DXCC".into());
    }
    if def.needs_country() && other_country.is_none() {
        return Err("DXCC".into());
    }
    let (rs, xs) = exchange(
        def.fields(country, true),
        q.rst_sent.as_deref(),
        q.stx,
        q.stx_string.as_deref(),
        format,
        def.joined,
        true,
    )?;
    let (rr, xr) = exchange(
        def.fields(other_country, false),
        q.rst_rcvd.as_deref(),
        q.srx,
        q.srx_string.as_deref(),
        format,
        def.joined,
        false,
    )?;
    if !crate::time::is_utc(&q.qso_time) {
        return Err("QSO_DATE/TIME_ON".into());
    }
    let date = q.qso_time.get(..10).ok_or("QSO_DATE")?;
    let time = q.qso_time.get(11..16).ok_or("TIME_ON")?.replace(':', "");
    let khz = (hz + 500) / 1000;
    let width = format.exchange_width;
    let mut line = format!(
        "QSO: {khz:>5} {mode} {date} {time} {call:<13} {rs:<3} {xs:<width$} {:<13} {rr:<3} {xr:<width$}",
        q.call
    );
    if category.tx_id {
        let tx = entry
            .transmitters
            .get(&q.id)
            .filter(|s| matches!(s.as_str(), "0" | "1"))
            .ok_or("TX-ID")?;
        line.push(' ');
        line.push_str(tx);
    }
    Ok(line.trim_end().into())
}

pub fn render(
    def: &Definition,
    profile: &QsoProfile,
    entry: &Entry,
    qsos: &[Qso],
    cty: Option<&crate::dxcc::CtyList>,
) -> Result<String, String> {
    let fmt = def.cabrillo.as_ref().ok_or("CONTEST")?;
    let cat = fmt
        .categories
        .iter()
        .find(|c| c.name == entry.category)
        .ok_or("CATEGORY")?;
    let call = profile
        .station
        .text("station_call")
        .filter(|c| valid_line(c) && !c.contains(' '))
        .ok_or("STATION_CALLSIGN")?;
    let mut lines = vec![
        format!("START-OF-LOG: {}", fmt.version),
        format!("CONTEST: {}", fmt.contest),
        format!("CALLSIGN: {call}"),
    ];
    let bands: Vec<_> = entry.bands.iter().filter_map(Option::as_deref).collect();
    if cat.bands > 0
        && (bands.len() != cat.bands
            || bands.iter().collect::<BTreeSet<_>>().len() != cat.bands
            || bands.iter().any(|b| !def.bands.iter().any(|v| v == b)))
    {
        return Err("BANDS".into());
    }
    for (key, choices) in &cat.headers {
        let value = entry.value(key);
        if !choices.iter().any(|v| v == value) {
            return Err(key.clone());
        }
        if value.is_empty() {
            continue;
        }
        if key == "CATEGORY" && cat.bands > 0 {
            lines.push(format!("{key}: {value} {}", bands.join(" ")))
        } else {
            lines.push(format!("{key}: {value}"))
        }
    }
    if cat.bands == 1 {
        lines.push(format!("CATEGORY-BAND: {}", bands[0]))
    }
    for &key in CONTACT_FIELDS {
        let value = entry.value(key);
        let required = fmt.requires(key, entry);
        if value.is_empty() && !required {
            continue;
        }
        let valid = match key {
            "EMAIL" => {
                value.split_once('@').is_some_and(|(local, domain)| {
                    !local.is_empty() && !domain.is_empty() && !domain.contains('@')
                }) && !value.contains(' ')
            }
            "NAME" | "SOAPBOX" => value.len() <= 75,
            "ADDRESS" => value.len() <= 45,
            _ => true,
        };
        if !valid || !valid_line(value) {
            return Err(key.into());
        }
        if key == "OPERATORS" {
            let mut line = "OPERATORS:".to_owned();
            let calls = value
                .split(|c: char| c == ',' || c.is_whitespace())
                .filter(|s| !s.is_empty());
            for op in calls {
                if op.len() > 64
                    || !op
                        .trim_start_matches('@')
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b == b'/')
                {
                    return Err(key.into());
                }
                if line.len() + 1 + op.len() > 75 {
                    lines.push(line);
                    line = "OPERATORS:".to_owned();
                }
                line.push(' ');
                line.push_str(op);
            }
            if line == "OPERATORS:" {
                return Err(key.into());
            }
            lines.push(line);
        } else {
            lines.push(format!("{key}: {value}"));
        }
    }
    let mut rows: Vec<_> = qsos
        .iter()
        .filter(|q| q.profile_id == Some(profile.id))
        .collect();
    if rows.is_empty() {
        return Err("QSO".into());
    }
    rows.sort_by_key(|q| (&q.qso_time, q.id));
    for q in rows {
        lines.push(
            row(def, fmt, q, call, cat, entry, cty)
                .map_err(|field| format!("{} {} — {field}", q.call, q.qso_time))?,
        );
    }
    lines.push("END-OF-LOG:".into());
    Ok(lines.join("\r\n") + "\r\n")
}

pub fn save(path: &Path, content: &str) -> io::Result<()> {
    let mut file = tempfile::NamedTempFile::new_in(path.parent().unwrap_or(Path::new(".")))?;
    file.write_all(content.as_bytes())?;
    file.as_file().sync_all()?;
    file.persist(path)?;
    Ok(())
}
