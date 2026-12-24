//! Zamiana wartości pól stacji na tekst w polach edycji i z powrotem.

use oxilog_core::station_fields::{FieldType, StationField};
use oxilog_core::{StationValues, Value};

/// Tekst wartości do pokazania w polu edycji.
pub fn format_value(v: Option<&Value>) -> String {
    match v {
        None => String::new(),
        Some(Value::Text(s)) => s.clone(),
        Some(Value::Integer(i)) => i.to_string(),
    }
}

/// Wartość z tekstu wpisanego w pole. Pusty tekst to brak wartości.
pub fn parse_value(field: &StationField, text: &str) -> Result<Option<Value>, String> {
    let t = text.trim();
    if t.is_empty() {
        return Ok(None);
    }
    match field.ty {
        FieldType::Text => Ok(Some(Value::Text(t.to_owned()))),
        FieldType::Integer => t
            .parse::<i64>()
            .map(|v| Some(Value::Integer(v)))
            .map_err(|_| tr!("error-integer", field = crate::i18n::field_label(field.column))),
    }
}

/// Zestaw wartości z tekstów pól (kolumna → tekst).
pub fn parse_station<'a>(
    texts: impl IntoIterator<Item = (&'static StationField, &'a String)>,
) -> Result<StationValues, String> {
    let mut v = StationValues::new();
    for (field, text) in texts {
        if let Some(value) = parse_value(field, text)? {
            v.set(field.column, value).map_err(|e| crate::i18n::core_error(&e))?;
        }
    }
    Ok(v)
}

/// Moc w watach, z kropką albo przecinkiem dziesiętnym; zakres jak w rdzeniu.
pub fn parse_power(text: &str) -> Result<Option<f64>, String> {
    let t = text.trim();
    if t.is_empty() {
        return Ok(None);
    }
    let field = oxilog_core::field::TX_PWR;
    match t.replace(',', ".").parse::<f64>().ok().filter(|v| v.is_finite()) {
        None => Err(tr!("error-number", field = crate::i18n::field_label(field))),
        Some(v) if v < 0.0 => Err(crate::i18n::core_error(&oxilog_core::Error::Validation { field, kind: oxilog_core::Invalid::OutOfRange })),
        v => Ok(v),
    }
}

/// Częstotliwość wpisana w kHz (np. „14025” albo „14025,5”) jako liczba Hz.
pub fn parse_khz(text: &str) -> Result<Option<i64>, String> {
    let t = text.trim();
    if t.is_empty() {
        return Ok(None);
    }
    t.replace(',', ".")
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite() && *v > 0.0)
        .map(|khz| Some((khz * 1000.0).round() as i64))
        .ok_or_else(|| tr!("error-freq"))
}

/// Częstotliwość odbioru w kHz jako liczba Hz; błąd wskazuje pole odbioru.
pub fn parse_rx_khz(text: &str) -> Result<Option<i64>, String> {
    parse_khz(text).map_err(|_| tr!("error-number", field = crate::i18n::field_label(oxilog_core::field::FREQ_RX)))
}

/// Częstotliwość w Hz jako tekst w kHz.
pub fn format_khz(hz: Option<i64>) -> String {
    hz.map(|hz| {
        let khz = hz as f64 / 1000.0;
        khz.to_string()
    })
    .unwrap_or_default()
}

/// Częstotliwość spotu w polu okna Spot: tyle miejsc, ile dostaje serwer („14062,0”).
pub fn spot_khz(hz: i64) -> String {
    display_khz(hz, crate::i18n::lang()).chars().filter(|c| !matches!(c, '\u{a0}')).collect()
}

/// Częstotliwość z dokładnością do 1 Hz („14116,125”).
pub fn exact_khz(hz: i64) -> String {
    let point = if crate::i18n::lang() == crate::i18n::Lang::Pl { ',' } else { '.' };
    format!("{}{point}{:03}", hz / 1000, hz % 1000)
}

/// Częstotliwość do pokazania w interfejsie: kHz z jedną cyfrą po przecinku, tysiące
/// oddzielone spacją, przecinek dziesiętny po polsku („14 025,0”), kropka po angielsku.
pub fn display_khz(hz: i64, lang: crate::i18n::Lang) -> String {
    let tenths = (hz + 50).div_euclid(100);
    let (int, frac) = (tenths / 10, tenths % 10);
    let digits = int.to_string();
    let mut grouped = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            grouped.push(if lang == crate::i18n::Lang::Pl { '\u{a0}' } else { ',' });
        }
        grouped.push(c);
    }
    let dec = if lang == crate::i18n::Lang::Pl { ',' } else { '.' };
    format!("{grouped}{dec}{frac}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use oxilog_core::station_fields::by_column;

    #[test]
    fn parsowanie_wartosci() {
        let dxcc = by_column("my_dxcc").unwrap();
        assert_eq!(parse_value(dxcc, "269").unwrap(), Some(Value::Integer(269)));
        assert_eq!(parse_value(dxcc, " ").unwrap(), None);
        assert!(parse_value(dxcc, "SP").is_err());
        assert_eq!(format_value(Some(&Value::Integer(5))), "5");
    }

    #[test]
    fn moc() {
        for (text, power) in [("10", Some(10.0)), ("5,5", Some(5.5)), (" 0.5 ", Some(0.5)), ("0", Some(0.0)), (" ", None)] {
            assert_eq!(parse_power(text), Ok(power), "{text}");
        }
        for bad in ["-5", "QRP", "inf", "NaN", "5 W"] {
            assert!(parse_power(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn czestotliwosc() {
        assert_eq!(parse_khz("14025").unwrap(), Some(14_025_000));
        assert_eq!(parse_khz("7030,5").unwrap(), Some(7_030_500));
        assert!(parse_khz("abc").is_err());
        assert_eq!(format_khz(Some(14_025_000)), "14025");
        assert_eq!(format_khz(Some(7_030_500)), "7030.5");
    }

    #[test]
    fn czestotliwosc_do_pokazania() {
        use crate::i18n::Lang;
        assert_eq!(display_khz(14_025_000, Lang::Pl), "14\u{a0}025,0");
        assert_eq!(display_khz(7_012_500, Lang::En), "7,012.5");
        assert_eq!(display_khz(144_300_000, Lang::En), "144,300.0");
        assert_eq!(display_khz(1_836_640, Lang::Pl), "1\u{a0}836,6");
        assert_eq!(display_khz(500_000, Lang::Pl), "500,0");
    }
}
