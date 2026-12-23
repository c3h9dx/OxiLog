//! Próba mDNS dla add-log-sync-network (zadanie 1.1): ogłasza usługę i szuka innych.
//!
//! `mdns-spike [stanowisko] [sekundy]`: po podanym czasie wyrejestrowuje usługę i kończy.
//! Bez sekund działa do Ctrl+C, czyli kończy bez pożegnania (jak zerwana sieć).

use std::time::{Duration, Instant};

use mdns_sd::{ServiceDaemon, ServiceEvent, ServiceInfo};

const SERVICE: &str = "_oxilog-sync._tcp.local.";

/// Nazwa stanowiska skrócona do 54 bajtów na granicy znaku i losowa końcówka (design D2).
fn instance(station: &str) -> String {
    let mut end = station.len().min(54);
    while !station.is_char_boundary(end) {
        end -= 1;
    }
    let mut id = [0u8; 4];
    getrandom::fill(&mut id).expect("losowe bajty");
    format!("{}-{:08x}", &station[..end], u32::from_be_bytes(id))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let station = args.next().unwrap_or_else(|| gethostname::gethostname().to_string_lossy().into_owned());
    let seconds: Option<u64> = args.next().map(|s| s.parse()).transpose()?;

    // Prawdziwe gniazdo, żeby port był wolny i żeby dało się sprawdzić połączenie TCP.
    let listener = std::net::TcpListener::bind("0.0.0.0:0")?;
    let port = listener.local_addr()?.port();
    std::thread::spawn(move || for _ in listener.incoming() {});

    let name = instance(&station);
    // Własna nazwa hosta: nazwę komputera ogłasza już usługa systemowa.
    let host = format!("oxilog-{}.local.", &name[name.len() - 8..]);
    let txt = [("station", station.as_str()), ("log", "sota.oxilog")];
    let info = ServiceInfo::new(SERVICE, &name, &host, "", port, &txt[..])?.enable_addr_auto();
    let own = info.get_fullname().to_owned();

    let start = Instant::now();
    let daemon = ServiceDaemon::new()?;
    let monitor = daemon.monitor()?;
    daemon.register(info)?;
    let found = daemon.browse(SERVICE)?;
    println!("{} | ogłaszam {name} na porcie {port}", std::env::consts::OS);

    // Biblioteka zgłasza tę samą usługę wiele razy; wypisywane są tylko zmiany adresów.
    let mut shown = std::collections::HashMap::new();
    while seconds.is_none_or(|s| start.elapsed() < Duration::from_secs(s)) {
        while let Ok(e) = monitor.try_recv() {
            if let mdns_sd::DaemonEvent::Error(e) = e {
                println!("{:6.1}s BŁĄD {e}", start.elapsed().as_secs_f32());
            }
        }
        let t = || start.elapsed().as_secs_f32();
        match found.recv_timeout(Duration::from_millis(200)) {
            Ok(ServiceEvent::ServiceResolved(s)) => {
                let who = if s.get_fullname() == own { "WŁASNA " } else { "ZNALEZIONA" };
                let mut ips: Vec<_> = s.get_addresses_v4().into_iter().collect();
                ips.sort();
                if shown.insert(s.get_fullname().to_owned(), ips.clone()).as_ref() == Some(&ips) {
                    continue;
                }
                let tcp: Vec<_> = ips
                    .iter()
                    .map(|ip| std::net::TcpStream::connect_timeout(&(*ip, s.get_port()).into(), Duration::from_secs(1)).is_ok())
                    .collect();
                let station = s.get_property_val_str("station").unwrap_or("?");
                println!("{:6.1}s {who} {} | {station} | {ips:?}:{} | TCP {tcp:?}", t(), s.get_fullname(), s.get_port());
            }
            Ok(ServiceEvent::ServiceRemoved(_, name)) => {
                if shown.remove(&name).is_some() {
                    println!("{:6.1}s ZNIKŁA {name}", t());
                }
            }
            _ => {}
        }
    }
    daemon.unregister(&own)?.recv_timeout(Duration::from_secs(2))?;
    daemon.shutdown()?.recv_timeout(Duration::from_secs(2))?;
    println!("koniec, usługa wyrejestrowana");
    Ok(())
}
