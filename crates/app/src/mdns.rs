//! Ogłaszanie i szukanie usług w sieci lokalnej przez mDNS (add-log-sync-network D1, D2).
//!
//! Rodzaj usługi i pola TXT podaje wywołujący. Transfer danych nie zależy od tego modułu:
//! działa też na adres wpisany ręcznie.

use std::net::Ipv4Addr;

use mdns_sd::{IfKind, ServiceDaemon, ServiceEvent, ServiceInfo};

/// Najdłuższa nazwa instancji mDNS w bajtach.
const INSTANCE_MAX: usize = 63;
/// Najdłuższa wartość pola TXT w bajtach (całe `nazwa=wartość` mieści najwyżej 255).
const TXT_MAX: usize = 200;

/// Losowy identyfikator tej kopii programu: 8 znaków szesnastkowych, tylko w pamięci (D2).
pub fn random_id() -> String {
    let mut id = [0u8; 4];
    getrandom::fill(&mut id).expect("losowe bajty systemu");
    format!("{:08x}", u32::from_be_bytes(id))
}

fn cut(s: &str, max: usize) -> &str {
    let mut end = s.len().min(max);
    while !s.is_char_boundary(end) {
        end -= 1;
    }
    &s[..end]
}

/// Nazwa instancji `<stanowisko>-<identyfikator kopii>`, przycięta na granicy znaku.
pub fn instance(station: &str, copy: &str) -> String {
    format!("{}-{copy}", cut(station, INSTANCE_MAX - 1 - copy.len()))
}

fn start() -> Result<ServiceDaemon, String> {
    let daemon = ServiceDaemon::new().map_err(|e| e.to_string())?;
    // Serwer słucha tylko na IPv4 (D6).
    daemon.disable_interface(IfKind::IPv6).map_err(|e| e.to_string())?;
    Ok(daemon)
}

/// Ogłoszona usługa; usunięcie wartości ją wycofuje.
pub struct Announcement {
    daemon: ServiceDaemon,
    fullname: String,
}

impl Drop for Announcement {
    fn drop(&mut self) {
        // Biblioteka wykonuje polecenia po kolei we własnym wątku.
        let _ = self.daemon.unregister(&self.fullname);
        let _ = self.daemon.shutdown();
    }
}

fn service_info(service: &str, instance: &str, port: u16, txt: &[(&str, &str)]) -> Result<ServiceInfo, String> {
    // Własna nazwa hosta: nazwę komputera ogłasza już usługa systemowa.
    let id = instance.rsplit('-').next().unwrap_or(instance);
    let txt: Vec<(&str, &str)> = txt.iter().map(|(k, v)| (*k, cut(v, TXT_MAX))).collect();
    let info = ServiceInfo::new(service, instance, &format!("oxilog-{id}.local."), "", port, &txt[..]).map_err(|e| e.to_string())?;
    Ok(info.enable_addr_auto())
}

/// Ogłasza usługę pod nazwą `instance` do usunięcia zwróconej wartości.
pub fn announce(service: &str, instance: &str, port: u16, txt: &[(&str, &str)]) -> Result<Announcement, String> {
    let info = service_info(service, instance, port, txt)?;
    let fullname = info.get_fullname().to_owned();
    let daemon = start()?;
    daemon.register(info).map_err(|e| e.to_string())?;
    Ok(Announcement { daemon, fullname })
}

/// Zmiana na liście usług.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Change {
    /// Usługa znaleziona albo ze zmienionym adresem.
    Found { instance: String, addrs: Vec<Ipv4Addr>, port: u16 },
    Gone { instance: String },
}

/// Szukanie usług; usunięcie wartości je kończy.
pub struct Browser {
    daemon: ServiceDaemon,
    events: mdns_sd::Receiver<ServiceEvent>,
}

impl Drop for Browser {
    fn drop(&mut self) {
        let _ = self.daemon.shutdown();
    }
}

pub fn browse(service: &str) -> Result<Browser, String> {
    let daemon = start()?;
    let events = daemon.browse(service).map_err(|e| e.to_string())?;
    Ok(Browser { daemon, events })
}

impl Browser {
    /// Następna zmiana; `None`, gdy szukanie przestało działać.
    pub async fn next(&self) -> Option<Change> {
        loop {
            match self.events.recv_async().await.ok()? {
                ServiceEvent::ServiceResolved(s) => {
                    let mut addrs: Vec<Ipv4Addr> = s.get_addresses_v4().into_iter().collect();
                    addrs.sort();
                    let instance = mdns_sd::instance_name_unescaped(s.get_fullname());
                    return Some(Change::Found { instance, addrs, port: s.get_port() });
                }
                ServiceEvent::ServiceRemoved(_, name) => return Some(Change::Gone { instance: mdns_sd::instance_name_unescaped(&name) }),
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nazwa_instancji() {
        let (a, b) = (random_id(), random_id());
        assert!(a.len() == 8 && a != b, "{a} {b}");
        assert_eq!(instance("RUN1", "7f3a9c2e"), "RUN1-7f3a9c2e");
        let polish = "żółćżółćżółćżółćżółćżółćżółćżółć";
        assert_eq!((polish.chars().count(), polish.len()), (32, 64));
        let name = instance(polish, "7f3a9c2e");
        assert!(name.len() <= INSTANCE_MAX && name.starts_with("żółćżółć") && name.ends_with("-7f3a9c2e"), "{name}");
        let info = service_info("_oxilog-sync._tcp.local.", &name, 1234, &[("station", polish), ("log", &"ż".repeat(200))]).unwrap();
        assert_eq!(info.get_property_val_str("station"), Some(polish), "pełna nazwa w TXT");
        assert_eq!(mdns_sd::instance_name_unescaped(info.get_fullname()), name);
        // Kropka w nazwie stanowiska nie dzieli nazwy usługi.
        let info = service_info("_oxilog-sync._tcp.local.", "SP9.ABC-7f3a9c2e", 1234, &[]).unwrap();
        assert_eq!(mdns_sd::instance_name_unescaped(info.get_fullname()), "SP9.ABC-7f3a9c2e");
    }
}
