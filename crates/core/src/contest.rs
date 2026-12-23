//! Definicje zawodów w plikach RON i walidacja wymiany.
use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::Path;

use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Definition {
    #[serde(default)]
    pub cabrillo: Option<crate::cabrillo::Format>,
    pub name: String,
    pub contest_id: String,
    /// Dozwolone emisje; pusta lista oznacza wszystkie (improve-contest-entry-mode D4).
    #[serde(default)]
    pub modes: Vec<String>,
    #[serde(default)]
    pub bands: Vec<String>,
    #[serde(default)]
    pub opponents: Vec<Opponent>,
    pub dupe: Dupe,
    pub exchange: Vec<Exchange>,
    /// Grupa kontrolna bez RST pisana łącznie, np. `001EL09`. Dotyczy tylko zapisu na wyjściu:
    /// pola własnej grupy, CW i Cabrillo (add-pga-contests D1).
    #[serde(default)]
    pub joined: bool,
    pub multipliers: Vec<Multiplier>,
    /// Reguły punktów za QSO; pusta lista oznacza punktację niedostępną.
    #[serde(default)]
    pub scoring: Vec<PointRule>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Dupe {
    Once,
    PerBand,
    PerBandMode,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub enum When {
    #[default]
    Any,
    Dxcc(Vec<u16>),
    NotDxcc(Vec<u16>),
}

impl When {
    pub fn matches(&self, country: Option<u16>) -> bool {
        match self {
            Self::Any => true,
            Self::Dxcc(ids) => country.is_some_and(|id| ids.contains(&id)),
            Self::NotDxcc(ids) => country.is_some_and(|id| !ids.contains(&id)),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct Opponent {
    pub station: When,
    pub other: When,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Exchange {
    pub when: When,
    pub sent: Vec<Field>,
    pub rcvd: Vec<Field>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Adif {
    Cqz,
    Ituz,
    State,
    /// Lokator korespondenta (`GRIDSQUARE`).
    Grid,
    /// Powiat korespondenta (`CNTY`); w zawodach PGA cały kod gminy.
    Cnty,
}

#[derive(Debug, Clone, Deserialize)]
pub enum Check {
    Range(i64, i64),
    OneOf(Vec<String>),
    Power,
    /// Lokator Maidenhead z 4, 6 albo 8 znakami.
    Grid,
    /// Wzór znak po znaku: `A` to litera A–Z, `9` to cyfra, np. `AA99`.
    Pattern(String),
}

/// Lokator w wymianie. Dwa znaki to niepełny wpis i nie liczą się w VUCC
/// (add-contest-grid-exchange D2).
fn is_exchange_grid(value: &str) -> bool {
    value.len() >= 4 && crate::logbook::is_maidenhead(value)
}

impl Check {
    pub fn normalize(&self, value: &str) -> Option<String> {
        let value = value.trim().to_ascii_uppercase();
        match self {
            Self::Range(min, max) => value
                .parse::<i64>()
                .ok()
                .filter(|number| (min..=max).contains(&number))
                .map(|number| number.to_string()),
            Self::OneOf(values) => values
                .iter()
                .any(|item| item.eq_ignore_ascii_case(&value))
                .then_some(value),
            Self::Power => {
                let digits = value.strip_suffix('W').unwrap_or(&value);
                let number = match digits {
                    "K" | "1K" => Some(1000),
                    _ => digits.parse::<i64>().ok(),
                };
                number
                    .filter(|&number| number > 0)
                    .map(|number| number.to_string())
            }
            Self::Grid => is_exchange_grid(&value).then_some(value),
            Self::Pattern(pattern) => (value.len() == pattern.len()
                && pattern.bytes().zip(value.bytes()).all(|(kind, byte)| match kind {
                    b'A' => byte.is_ascii_uppercase(),
                    _ => byte.is_ascii_digit(),
                }))
            .then_some(value),
        }
    }

    /// Reguła daje się sprawdzić: wzór jest niepusty i ma tylko znaki `A` i `9`.
    fn is_usable(&self) -> bool {
        match self {
            Self::Pattern(pattern) => {
                !pattern.is_empty() && pattern.bytes().all(|b| matches!(b, b'A' | b'9'))
            }
            _ => true,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct Alternative {
    pub kind: String,
    pub check: Check,
    #[serde(default)]
    pub adif: Option<Adif>,
}

#[derive(Debug, Clone, Deserialize)]
pub enum Field {
    Rst,
    Serial,
    Text {
        name: String,
        #[serde(default)]
        adif: Option<Adif>,
        #[serde(default)]
        from_profile: Option<String>,
        #[serde(default)]
        check: Option<Check>,
    },
    Choice {
        name: String,
        #[serde(default)]
        from_profile: Option<String>,
        alternatives: Vec<Alternative>,
    },
}

impl Field {
    pub fn name(&self) -> &str {
        match self {
            Self::Rst => "rst",
            Self::Serial => "serial",
            Self::Text { name, .. } | Self::Choice { name, .. } => name,
        }
    }

    pub fn from_profile(&self) -> Option<&str> {
        match self {
            Self::Text { from_profile, .. } | Self::Choice { from_profile, .. } => {
                from_profile.as_deref()
            }
            _ => None,
        }
    }

    fn checks(&self) -> Vec<&Check> {
        match self {
            Self::Text { check, .. } => check.iter().collect(),
            Self::Choice { alternatives, .. } => alternatives.iter().map(|a| &a.check).collect(),
            _ => Vec::new(),
        }
    }

    fn parse(&self, input: &str) -> Option<(String, Option<Adif>, Option<&str>)> {
        let input = input.trim();
        if input.is_empty() {
            return None;
        }
        let plain = || Some(input.to_ascii_uppercase());
        let parsed = match self {
            Self::Rst => (plain()?, None, None),
            Self::Serial => (
                input.parse::<i64>().ok().filter(|&n| n > 0)?.to_string(),
                None,
                None,
            ),
            Self::Text { adif, check, .. } => {
                let value = match check {
                    Some(check) => check.normalize(input)?,
                    None => plain()?,
                };
                (value, *adif, None)
            }
            Self::Choice { alternatives, .. } => alternatives.iter().find_map(|variant| {
                Some((
                    variant.check.normalize(input)?,
                    variant.adif,
                    Some(variant.kind.as_str()),
                ))
            })?,
        };
        match parsed.1 {
            Some(Adif::Cqz) if !parsed.0.parse::<u8>().is_ok_and(|n| (1..=40).contains(&n)) => None,
            Some(Adif::Ituz) if !parsed.0.parse::<u8>().is_ok_and(|n| (1..=90).contains(&n)) => {
                None
            }
            Some(Adif::Grid) if !is_exchange_grid(&parsed.0) => None,
            _ => Some(parsed),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Multiplier {
    /// Kraj własnej stacji.
    pub when: When,
    /// Kraj korespondenta (add-uba-ref-contests D1).
    #[serde(default)]
    pub other: When,
    pub kind: MultKind,
    /// Wartości pola wymiany, które nie są mnożnikiem, np. `XXX` w UBA DX.
    #[serde(default)]
    pub except: Vec<String>,
    pub per: Scope,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize)]
pub enum MultKind {
    Dxcc,
    CountrySet(String),
    Cont,
    CqZone,
    ItuZone,
    /// Prefiks znaku według zasad WPX.
    Prefix,
    Field(String),
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub enum Scope {
    Once,
    Band,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct ExchangeRecord {
    pub rst: Option<String>,
    pub serial: Option<i64>,
    pub text: Vec<String>,
    pub cqz: Option<u8>,
    pub ituz: Option<u8>,
    pub state: Option<String>,
    pub grid: Option<String>,
    pub cnty: Option<String>,
}

impl ExchangeRecord {
    pub fn text_value(&self) -> Option<String> {
        (!self.text.is_empty()).then(|| self.text.join(" "))
    }
}

pub fn to_record(
    fields: &[Field],
    values: &BTreeMap<String, String>,
) -> Result<ExchangeRecord, String> {
    let mut record = ExchangeRecord::default();
    for field in fields {
        let name = field.name();
        let (value, adif, _) = values
            .get(name)
            .and_then(|v| field.parse(v))
            .ok_or_else(|| name.to_owned())?;
        match field {
            Field::Rst => record.rst = Some(value),
            Field::Serial => record.serial = value.parse().ok(),
            _ => {
                match adif {
                    Some(Adif::Cqz) => record.cqz = value.parse().ok(),
                    Some(Adif::Ituz) => record.ituz = value.parse().ok(),
                    Some(Adif::State) => record.state = Some(value.clone()),
                    Some(Adif::Grid) => record.grid = Some(value.clone()),
                    Some(Adif::Cnty) => record.cnty = Some(value.clone()),
                    None => {}
                }
                record.text.push(value);
            }
        }
    }
    Ok(record)
}

impl Definition {
    pub fn parse(text: &str) -> Result<Self, String> {
        let def: Self = ron::from_str(text).map_err(|error| error.to_string())?;
        if def.name.trim().is_empty()
            || def.contest_id.trim().is_empty()
            || def.exchange.is_empty()
        {
            return Err("name, contest_id i exchange są wymagane".into());
        }
        for exchange in &def.exchange {
            for fields in [&exchange.sent, &exchange.rcvd] {
                let mut names = std::collections::HashSet::new();
                if fields.is_empty() || fields.iter().any(|field| {
                    let name = field.name();
                    name.trim().is_empty() || !names.insert(name)
                        || matches!(field, Field::Choice { alternatives, .. } if alternatives.is_empty())
                }) {
                    return Err("exchange zawiera puste lub powtórzone pole".into());
                }
                if let Some(field) = fields.iter().find(|f| f.checks().iter().any(|c| !c.is_usable())) {
                    return Err(format!(
                        "exchange: wzór pola {} może mieć tylko znaki A (litera) i 9 (cyfra)",
                        field.name()
                    ));
                }
            }
        }
        if def
            .multipliers
            .iter()
            .any(|m| matches!(&m.kind, MultKind::CountrySet(name) if name != "cq-ww"))
        {
            return Err("nieznany zbiór podmiotów dla mnożnika krajowego".into());
        }
        if def.multipliers.iter().any(|m| !m.except.is_empty() && !matches!(m.kind, MultKind::Field(_))) {
            return Err("multipliers: except działa tylko z kind: Field(…)".into());
        }
        if let Some(format) = &def.cabrillo { format.validate()?; }
        score::check(&def.scoring, &def.exchange_kinds())?;
        Ok(def)
    }

    /// Czy emisja z logu jest dozwolona w zawodach: wprost albo przez emisję ogólną ADIF
    /// (USB i LSB w zawodach SSB). Definicja bez emisji dopuszcza każdą.
    pub fn allows_mode(&self, mode: &str) -> bool {
        self.modes.is_empty() || self.modes.iter().any(|allowed| crate::band::mode_matches(allowed, mode))
    }

    /// Czy pasmo jest dozwolone; definicja bez pasm dopuszcza każde, także nieznane.
    pub fn allows_band(&self, band: Option<&str>) -> bool {
        self.bands.is_empty() || band.is_some_and(|band| self.bands.iter().any(|b| b.eq_ignore_ascii_case(band)))
    }

    /// Czy stacje z tych krajów mogą zrobić QSO; nieznany kraj nie wyklucza łączności.
    pub fn allows_opponent(&self, station: Option<u16>, other: Option<u16>) -> bool {
        match (station, other) {
            (Some(_), Some(_)) if !self.opponents.is_empty() => {
                self.opponents.iter().any(|rule| rule.station.matches(station) && rule.other.matches(other))
            }
            _ => true,
        }
    }

    pub fn allows(
        &self,
        station: Option<u16>,
        other: Option<u16>,
        band: Option<&str>,
        mode: &str,
    ) -> bool {
        (mode.trim().is_empty() || self.allows_mode(mode)) && self.allows_band(band) && self.allows_opponent(station, other)
    }

    /// Rodzaje wariantów pól `Choice` w odbieranej wymianie.
    pub fn exchange_kinds(&self) -> Vec<&str> {
        self.exchange
            .iter()
            .flat_map(|exchange| &exchange.rcvd)
            .flat_map(|field| match field {
                Field::Choice { alternatives, .. } => alternatives.as_slice(),
                _ => &[],
            })
            .map(|alternative| alternative.kind.as_str())
            .collect()
    }

    /// Definicja określa punktację QSO.
    pub fn has_scoring(&self) -> bool {
        !self.scoring.is_empty()
    }

    pub fn needs_country(&self) -> bool {
        self.exchange
            .iter()
            .any(|exchange| !matches!(exchange.when, When::Any))
    }

    pub fn fields(&self, country: Option<u16>, sent: bool) -> &[Field] {
        let exchange = self
            .exchange
            .iter()
            .find(|exchange| exchange.when.matches(country))
            .or_else(|| self.exchange.first());
        exchange.map_or(
            &[],
            |exchange| if sent { &exchange.sent } else { &exchange.rcvd },
        )
    }
}

#[derive(Debug, Default)]
pub struct Catalog {
    pub definitions: BTreeMap<String, Definition>,
    pub errors: Vec<String>,
}

/// Nazwa zawodów według `CONTEST_ID` wielkimi literami.
pub type ContestNames = BTreeMap<String, String>;

impl Catalog {
    pub fn read(path: &Path) -> Self {
        let mut catalog = Self::default();
        let entries = match fs::read_dir(path) {
            Ok(entries) => entries,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return catalog,
            Err(error) => {
                catalog.errors.push(format!("{}: {error}", path.display()));
                return catalog;
            }
        };
        for entry in entries {
            let path = match entry {
                Ok(entry) => entry.path(),
                Err(error) => {
                    catalog.errors.push(error.to_string());
                    continue;
                }
            };
            let Some(id) = path.file_stem().and_then(|name| name.to_str()) else {
                continue;
            };
            if path.extension().is_none_or(|ext| ext != "ron") {
                continue;
            }
            match fs::read_to_string(&path)
                .map_err(|error| error.to_string())
                .and_then(|text| Definition::parse(&text))
            {
                Ok(definition) => {
                    catalog.definitions.insert(id.to_owned(), definition);
                }
                Err(error) => catalog.errors.push(format!("{id}.ron: {error}")),
            }
        }
        catalog.errors.sort();
        catalog
    }

    /// Nazwy zawodów do nazw profili w imporcie Auto (name-import-profiles-by-contest D1).
    /// Identyfikator z kilku definicji jest pominięty: nie wiadomo, której nazwy użyć.
    pub fn names(&self) -> ContestNames {
        let mut names: BTreeMap<String, Option<&str>> = BTreeMap::new();
        for definition in self.definitions.values() {
            names
                .entry(definition.contest_id.trim().to_uppercase())
                .and_modify(|name| *name = None)
                .or_insert(Some(definition.name.trim()));
        }
        names
            .into_iter()
            .filter_map(|(id, name)| Some((id, name?.to_owned())))
            .collect()
    }

    /// Nakłada definicje użytkownika na definicje z paczki (add-bundled-contests D3): plik
    /// o tej samej nazwie zastępuje całą definicję, a plik z błędem niczego nie zmienia, bo nie
    /// ma go w `definitions`. Zwraca posortowane nazwy zastąpionych definicji.
    pub fn overlay(&mut self, user: Catalog) -> Vec<String> {
        let mut replaced = Vec::new();
        for (id, definition) in user.definitions {
            if self.definitions.insert(id.clone(), definition).is_some() {
                replaced.push(id);
            }
        }
        self.errors.extend(user.errors);
        replaced
    }
}

pub mod group;
mod prefix;
mod score;
mod state;
#[cfg(test)]
mod summary_tests;
pub use score::{CONTINENTS, Cond, PointRule, Points};
pub use state::{BandSummary, ContestQso, ContestState, MultEntry, SpotMark, StationSide, Summary};

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    pub(super) fn repo() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../contests")
    }

    /// Stan z QSO oznaczonych identyfikatorem zawodów definicji.
    pub(super) fn build(
        def: &Definition,
        country: Option<u16>,
        cty: Option<&crate::dxcc::CtyList>,
        rows: &[ContestQso],
    ) -> ContestState {
        let rows: Vec<_> = rows
            .iter()
            .cloned()
            .map(|mut qso| {
                qso.contest_id.get_or_insert_with(|| def.contest_id.clone());
                qso
            })
            .collect();
        ContestState::from_qsos(def, country, cty, &rows)
    }

    pub(super) fn values(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs
            .iter()
            .map(|(key, value)| ((*key).into(), (*value).into()))
            .collect()
    }

    #[test]
    fn definicje_i_wymiana_z_zaleznoscia_od_kraju() {
        let catalog = Catalog::read(&repo());
        assert!(catalog.errors.is_empty(), "{:?}", catalog.errors);
        assert_eq!(catalog.definitions.len(), 12);
        let sp = &catalog.definitions["spdxcontest"];
        let sent = to_record(
            sp.fields(Some(230), true),
            &values(&[("rst", "599"), ("serial", "007")]),
        )
        .unwrap();
        let received = to_record(
            sp.fields(Some(269), false),
            &values(&[("rst", "599"), ("province", "k")]),
        )
        .unwrap();
        assert_eq!(sent.serial, Some(7));
        assert_eq!(sent.text_value(), None);
        assert_eq!(received.state.as_deref(), Some("K"));
        assert_eq!(received.text_value().as_deref(), Some("K"));
        assert!(
            to_record(
                sp.fields(Some(269), false),
                &values(&[("rst", "599"), ("province", "X")])
            )
            .is_err()
        );
    }

    /// name-import-profiles-by-contest 1.1: identyfikator wielkimi literami, a wspólny dla
    /// dwóch definicji bez nazwy.
    #[test]
    fn nazwy_zawodow_wedlug_identyfikatora() {
        let mut catalog = Catalog::read(&repo());
        let names = catalog.names();
        assert_eq!(names["CQ-WW-CW"], "CQ WW DX CW");
        assert_eq!(names["SPDXCONTEST"], "SP DX Contest");
        let mut own = catalog.definitions["cq-ww-cw"].clone();
        own.contest_id = "cq-ww-cw".into();
        own.name = "Moje CQ WW".into();
        catalog.definitions.insert("moje".into(), own);
        let names = catalog.names();
        assert!(!names.contains_key("CQ-WW-CW"));
        assert_eq!(names["CQ-WW-SSB"], "CQ WW DX SSB");
    }

    #[test]
    fn walidacja_wymiany_cq_ww_i_iaru() {
        let catalog = Catalog::read(&repo());
        let cq = &catalog.definitions["cq-ww-cw"];
        let received = cq.fields(Some(339), false);
        assert_eq!(
            to_record(received, &values(&[("rst", "599"), ("zone", "25")]))
                .unwrap()
                .cqz,
            Some(25)
        );
        assert!(to_record(received, &values(&[("rst", "599"), ("zone", "41")])).is_err());
        let iaru = &catalog.definitions["iaru-hf"];
        for (input, saved, zone) in [
            ("028", "28", Some(28)),
            ("darc", "DARC", None),
            ("r1", "R1", None),
        ] {
            let received = to_record(
                iaru.fields(Some(230), false),
                &values(&[("rst", "599"), ("itu_or_hq", input)]),
            )
            .unwrap();
            assert_eq!(received.ituz, zone);
            assert_eq!(received.text_value().as_deref(), Some(saved));
        }
    }

    /// add-contest-grid-exchange 1.1: reguła i cel `Grid` oraz grupa z numerem i lokatorem.
    #[test]
    fn lokator_w_wymianie() {
        for (input, saved) in [
            ("jo90", Some("JO90")),
            (" jo90ab ", Some("JO90AB")),
            ("JO90AB12", Some("JO90AB12")),
            ("JO", None),
            ("JO9O", None),
            ("JO90A", None),
            ("JO90AZ", None),
            ("ŁO90", None),
            ("", None),
        ] {
            assert_eq!(Check::Grid.normalize(input).as_deref(), saved, "{input}");
        }

        // `adif` bez `check`, `check` bez `adif` i oba razem.
        let definition = |options: &str| {
            Definition::parse(&LEGACY.replace(
                "[Rst, Serial]",
                &format!(r#"[Rst, Serial, Text(name: "locator", {options})]"#),
            ))
            .unwrap()
        };
        for (options, grid) in [
            ("adif: Some(Grid)", Some("JO90AB")),
            ("check: Some(Grid)", None),
            ("adif: Some(Grid), check: Some(Grid)", Some("JO90AB")),
        ] {
            let def = definition(options);
            let fields = def.fields(Some(230), false);
            let mut group = group::split(fields, "015 jo90ab").unwrap();
            group.insert("rst".into(), "59".into());
            let received = to_record(fields, &group).unwrap();
            assert_eq!(received.serial, Some(15));
            assert_eq!(received.text_value().as_deref(), Some("JO90AB"));
            assert_eq!(received.grid.as_deref(), grid, "{options}");
            for wrong in ["015 JO9O", "015 JO"] {
                assert_eq!(
                    group::split(fields, wrong),
                    Err(group::GroupError::Invalid("locator".into())),
                    "{options}: {wrong}"
                );
            }
        }

        // Wariant `Choice` bez `adif` nie ustawia lokatora.
        let def = Definition::parse(&LEGACY.replace(
            "[Rst, Serial]",
            r#"[Rst, Choice(name: "locator", alternatives: [
                (kind: "grid", check: Grid, adif: Some(Grid)),
                (kind: "none", check: OneOf(["DX"])),
            ])]"#,
        ))
        .unwrap();
        for (input, grid) in [("jo90", Some("JO90")), ("dx", None)] {
            let received = to_record(
                def.fields(Some(230), false),
                &values(&[("rst", "59"), ("locator", input)]),
            )
            .unwrap();
            assert_eq!(received.grid.as_deref(), grid);
        }
    }

    /// add-pga-contests 1.1: wzór wartości i kod gminy w `cnty`.
    #[test]
    fn kod_gminy_w_wymianie() {
        let check = Check::Pattern("AA99".into());
        for (input, saved) in [
            ("el09", Some("EL09")),
            (" KS01 ", Some("KS01")),
            ("ELO9", None),
            ("E109", None),
            ("LN", None),
            ("LN021", None),
            ("ŁN2", None),
            ("", None),
        ] {
            assert_eq!(check.normalize(input).as_deref(), saved, "{input}");
        }
        for (pattern, ok) in [("AA99", true), ("9", true), ("", false), ("AB99", false), ("aa99", false)] {
            let text = LEGACY.replacen(
                "[Rst, Serial]",
                &format!(r#"[Rst, Text(name: "commune", check: Some(Pattern("{pattern}")))]"#),
                1,
            );
            let error = Definition::parse(&text).err();
            assert_eq!(error.is_none(), ok, "{pattern}: {error:?}");
            assert!(error.is_none_or(|e| e.contains("commune")), "{pattern}");
        }
        let nested = LEGACY.replacen(
            "[Rst, Serial]",
            r#"[Rst, Choice(name: "code", alternatives: [(kind: "x", check: Pattern("?"))])]"#,
            1,
        );
        assert!(Definition::parse(&nested).unwrap_err().contains("code"));

        let pga = &Catalog::read(&repo()).definitions["pga-test"];
        let record = |country, text: &str| {
            let fields = pga.fields(Some(country), false);
            let mut values = group::split(fields, text)?;
            values.insert("rst".into(), "599".into());
            Ok::<_, group::GroupError>(to_record(fields, &values).unwrap())
        };
        let polish = record(269, "001ks01").unwrap();
        assert_eq!((polish.serial, polish.text_value().as_deref(), polish.cnty.as_deref()), (Some(1), Some("KS01"), Some("KS01")));
        let foreign = record(230, "031").unwrap();
        assert_eq!((foreign.serial, foreign.text_value(), foreign.cnty), (Some(31), None, None));
    }

    /// add-pga-contests 1.2: numer sklejony z sąsiednim składnikiem, tak samo z `joined` i bez.
    #[test]
    fn grupa_bez_odstepu() {
        use group::GroupError::{Invalid, Missing};
        let section = r#"Text(name: "section", check: Some(OneOf(["ACC", "NNV"])))"#;
        let code = r#"Text(name: "code", check: Some(Pattern("AA99")))"#;
        let region = r#"Text(name: "region", check: Some(OneOf(["MA", "CA"])))"#;
        let zone = r#"Text(name: "zone", adif: Some(Cqz), check: Some(Range(1, 40)))"#;
        for joined in [false, true] {
            let split = |fields: &str, text: &str| {
                let def = Definition::parse(
                    &LEGACY
                        .replace("[Rst, Serial]", &format!("[Rst, {fields}]"))
                        .replace("dupe:", &format!("joined: {joined}, dupe:")),
                )
                .unwrap();
                assert_eq!(def.joined, joined);
                group::split(def.fields(None, false), text)
            };
            let with = |field: &str| format!("Serial, {field}");
            for (text, serial) in [("004ACC", "004"), ("4ACC", "4"), ("004 ACC", "004")] {
                assert_eq!(split(&with(section), text), Ok(values(&[("serial", serial), ("section", "ACC")])), "{text}");
            }
            assert_eq!(split(&with(section), "4 acc"), Ok(values(&[("serial", "4"), ("section", "acc")])));
            assert_eq!(split(&with(code), "1000KS01"), Ok(values(&[("serial", "1000"), ("code", "KS01")])));
            assert_eq!(split(&with(code), "001KS1"), Err(Invalid("code".into())));
            assert_eq!(split(&with(code), "001"), Err(Missing("code".into())));
            assert_eq!(split(&with(code), "KS01"), Err(Invalid("serial".into())));
            assert_eq!(split(&with(code), "000KS01"), Err(Invalid("serial".into())));
            for text in ["MA015", "MA 015"] {
                assert_eq!(split(&format!("{region}, Serial"), text), Ok(values(&[("region", "MA"), ("serial", "015")])), "{text}");
            }
            assert_eq!(split(&with(zone), "0015"), Err(Missing("zone".into())));
            assert_eq!(split(&with(zone), "001 5"), Ok(values(&[("serial", "001"), ("zone", "5")])));
            // Dwa składniki tekstowe obok siebie nadal wymagają odstępu.
            assert_eq!(split(&format!("{region}, {code}"), "MAKS01"), Err(Invalid("region".into())));
        }
    }

    const LEGACY: &str = r#"(
        name: "Sprint",
        contest_id: "SPRINT",
        modes: ["CW"],
        dupe: PerBand,
        exchange: [(when: Any, sent: [Rst, Serial], rcvd: [Rst, Serial])],
        multipliers: [(when: Any, kind: Dxcc, per: Band)],
    )"#;

    #[test]
    fn warunki_pasma_i_kraju() {
        let with = |text: &str| Definition::parse(&LEGACY.replace("dupe:", &format!("{text} dupe:"))).unwrap();
        let def = with("bands: [\"20M\"], opponents: [(station: Dxcc([269]), other: NotDxcc([269]))],");
        assert!(def.allows_band(Some("20m")) && !def.allows_band(Some("30M")) && !def.allows_band(None));
        assert!(def.allows_opponent(Some(269), Some(230)) && !def.allows_opponent(Some(269), Some(269)));
        assert!(def.allows_opponent(Some(269), None) && def.allows_opponent(None, Some(269)), "nieznany kraj");
        assert!(with("").allows_band(None) && with("").allows_opponent(Some(269), Some(269)), "definicja bez list");
    }

    /// improve-contest-entry-mode D4: brak pola i pusta lista dopuszczają każdą emisję.
    #[test]
    fn definicja_bez_emisji() {
        let row = |call: &str, mode: &str| ContestQso { call: call.into(), band: Some("20M".into()), mode: mode.into(), dxcc: Some(230), ..ContestQso::default() };
        let rows = [row("DL1ABC", "CW"), row("DL2ABC", "FT8")];
        for modes in ["", "modes: [],"] {
            let def = Definition::parse(&LEGACY.replace("modes: [\"CW\"],", modes)).unwrap();
            assert!(def.allows_mode("FT8") && def.allows(Some(269), Some(230), Some("20M"), "RTTY"));
            assert_eq!(build(&def, Some(269), None, &rows).summary.qsos, 2);
        }
        assert_eq!(build(&Definition::parse(LEGACY).unwrap(), Some(269), None, &rows).summary.qsos, 1);
    }

    #[test]
    fn starsza_definicja_bez_punktacji_i_bledna_regula() {
        let legacy = Definition::parse(LEGACY).unwrap();
        assert!(!legacy.has_scoring());
        let rows = [ContestQso {
            call: "DL1ABC".into(),
            band: Some("20M".into()),
            mode: "CW".into(),
            dxcc: Some(230),
            ..ContestQso::default()
        }];
        let summary = build(&legacy, Some(269), None, &rows).summary;
        assert_eq!((summary.qsos, summary.multiplier_count()), (1, 1));
        assert_eq!((summary.points, summary.score(), summary.unscored), (None, None, 0));

        let with = |rules: &str| {
            Definition::parse(&LEGACY.replace(
                "multipliers:",
                &format!("scoring: {rules}, multipliers:"),
            ))
        };
        assert!(with("[(when: [SameCont], points: 1), (points: 2)]").unwrap().has_scoring());
        let error = with("[(when: [OtherCont([\"EUROPA\"])], points: 1)]").unwrap_err();
        assert!(error.contains("scoring[0]"), "{error}");
        assert!(with("[(when: [Exchange(\"hq\")], points: 1)]").is_err());
        assert!(with("[(points: -1)]").is_err());
    }

    /// add-bundled-contests: plik użytkownika zastępuje definicję z paczki o tej samej nazwie,
    /// nowy plik dodaje zawody, a błędny albo usunięty zostawia definicję z paczki.
    #[test]
    fn definicje_uzytkownika_nakladane_na_paczke() {
        let user = std::env::temp_dir().join(format!("oxilog-overlay-{}", uuid::Uuid::now_v7()));
        fs::create_dir(&user).unwrap();
        let sp_dx = fs::read_to_string(repo().join("spdxcontest.ron")).unwrap();
        let packaged = Catalog::read(&repo());
        let name = packaged.definitions["spdxcontest"].name.clone();
        let renamed = |new: &str| sp_dx.replacen(&format!("\"{name}\""), &format!("\"{new}\""), 1);
        let read = || {
            let mut catalog = Catalog::read(&repo());
            let replaced = catalog.overlay(Catalog::read(&user));
            (catalog, replaced)
        };
        let count = packaged.definitions.len();

        fs::write(user.join("spdxcontest.ron"), renamed("SP DX klubowy")).unwrap();
        fs::write(user.join("sp9-sprint.ron"), renamed("SP9 Sprint")).unwrap();
        let (catalog, replaced) = read();
        assert_eq!(replaced, ["spdxcontest"]);
        assert_eq!(catalog.definitions.len(), count + 1);
        assert_eq!(catalog.definitions["spdxcontest"].name, "SP DX klubowy");
        assert_eq!(catalog.definitions["sp9-sprint"].name, "SP9 Sprint");
        assert!(catalog.definitions.values().all(|d| d.name != name));
        for (id, definition) in packaged.definitions.iter().filter(|(id, _)| *id != "spdxcontest") {
            assert_eq!(catalog.definitions[id].name, definition.name);
        }

        fs::write(user.join("spdxcontest.ron"), "???").unwrap();
        let (catalog, replaced) = read();
        assert!(replaced.is_empty());
        assert_eq!(catalog.definitions["spdxcontest"].name, name);
        assert!(catalog.errors.len() == 1 && catalog.errors[0].starts_with("spdxcontest.ron:"), "{:?}", catalog.errors);

        fs::remove_file(user.join("spdxcontest.ron")).unwrap();
        let (catalog, replaced) = read();
        assert!(replaced.is_empty() && catalog.errors.is_empty());
        assert_eq!(catalog.definitions["spdxcontest"].name, name);
        assert_eq!(fs::read_dir(&user).unwrap().count(), 1, "katalog użytkownika bez nowych plików");
        fs::remove_dir_all(user).unwrap();
    }

    #[test]
    fn katalog_pomija_bledy_i_nie_tworzy_plikow() {
        let path = std::env::temp_dir().join(format!("oxilog-contests-{}", uuid::Uuid::now_v7()));
        assert!(Catalog::read(&path).definitions.is_empty());
        assert!(!path.exists());
        fs::create_dir(&path).unwrap();
        fs::copy(repo().join("spdxcontest.ron"), path.join("sprint.ron")).unwrap();
        fs::write(path.join("bad.ron"), "???").unwrap();
        let catalog = Catalog::read(&path);
        assert!(catalog.definitions.contains_key("sprint"));
        assert!(catalog.errors[0].starts_with("bad.ron:"));
        fs::remove_file(path.join("sprint.ron")).unwrap();
        assert!(Catalog::read(&path).definitions.is_empty());
        assert_eq!(fs::read_dir(&path).unwrap().count(), 1);
        fs::remove_file(path.join("bad.ron")).unwrap();
        fs::remove_dir(path).unwrap();
    }
}
