//! Makra komunikatów i decyzje Enter Sends Message.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperatingMode {
    Run,
    SearchAndPounce,
}

pub struct MacroValues<'a> {
    pub my_call: &'a str,
    pub call: &'a str,
    pub rst: &'a str,
    pub exchange: &'a str,
}

pub fn expand(template: &str, values: &MacroValues<'_>) -> String {
    expand_with_serial(template, values, None)
}

pub fn expand_with_serial(template: &str, values: &MacroValues<'_>, serial: Option<&str>) -> String {
    let mut expanded = String::new();
    let mut remaining = template;
    while let Some((prefix, tail)) = remaining.split_once('{') {
        expanded.push_str(prefix);
        let Some((name, rest)) = tail.split_once('}') else {
            expanded.push('{');
            expanded.push_str(tail);
            return expanded;
        };
        match name {
            "MYCALL" => expanded.push_str(values.my_call),
            "CALL" => expanded.push_str(values.call),
            "RST" => expanded.push_str(values.rst),
            "EXCH" => expanded.push_str(values.exchange),
            "NR" if serial.is_some() => expanded.push_str(serial.unwrap_or_default()),
            _ => {
                expanded.push('{');
                expanded.push_str(name);
                expanded.push('}');
            }
        }
        remaining = rest;
    }
    expanded.push_str(remaining);
    expanded
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AfterMessage {
    KeepFocus,
    FocusExchange,
    Save,
}

#[derive(Debug, PartialEq, Eq)]
pub struct EsmStep {
    pub keys: &'static [u8],
    pub after: AfterMessage,
}

pub fn esm(mode: OperatingMode, call_empty: bool, exchange_empty: bool) -> EsmStep {
    use AfterMessage::{FocusExchange, KeepFocus, Save};
    use OperatingMode::{Run, SearchAndPounce};
    let (keys, after): (&[u8], _) = match (mode, call_empty, exchange_empty) {
        (Run, true, _) => (&[1], KeepFocus),
        (SearchAndPounce, true, _) => (&[], KeepFocus),
        (Run, false, true) => (&[5, 2], FocusExchange),
        (SearchAndPounce, false, true) => (&[4], FocusExchange),
        (Run, false, false) => (&[3], Save),
        (SearchAndPounce, false, false) => (&[2], Save),
    };
    EsmStep { keys, after }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rozwijanie_komunikatu() {
        let values = MacroValues { my_call: "SP9XYZ/P", call: "DL1ABC", rst: "599", exchange: "KN09" };
        assert_eq!(expand("{CALL} {RST} {EXCH}", &values), "DL1ABC 599 KN09");
        assert_eq!(expand("CQ {MYCALL} {UNKNOWN} {", &values), "CQ SP9XYZ/P {UNKNOWN} {");
    }

    #[test]
    fn kroki_esm() {
        use AfterMessage::{FocusExchange, KeepFocus, Save};
        use OperatingMode::{Run, SearchAndPounce};
        for (mode, call_empty, exchange_empty, keys, after) in [
            (Run, true, true, &[1][..], KeepFocus),
            (Run, false, true, &[5, 2], FocusExchange),
            (Run, false, false, &[3], Save),
            (SearchAndPounce, true, true, &[], KeepFocus),
            (SearchAndPounce, false, true, &[4], FocusExchange),
            (SearchAndPounce, false, false, &[2], Save),
        ] {
            assert_eq!(esm(mode, call_empty, exchange_empty), EsmStep { keys, after });
        }
    }
}
