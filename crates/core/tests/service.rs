//! Usługa rdzenia w osobnym wątku (zadanie 8.1).

mod common;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use common::*;
use oxilog_core::{Error, Reply, Request, Service};

#[test]
fn polecenia_i_wyniki_w_kolejnosci_z_wybudzaniem_ui() {
    let tmp = TempLog::new();
    let wakes = Arc::new(AtomicUsize::new(0));
    let w = wakes.clone();
    let mut svc = Service::start(move || {
        w.fetch_add(1, Ordering::SeqCst);
    })
    .unwrap();
    let main_thread = std::thread::current().id();

    // Polecenie przed otwarciem logu kończy się czytelnym błędem.
    let r0 = svc.send(Request::ListQsos);
    let r1 = svc.send(Request::CreateLog { path: tmp.0.clone(), multi_op: false });
    let r2 = svc.send(Request::CreateProfile { name: "Dom".into(), station: station(&[("station_call", "SP9XYZ")]) });

    let next = |svc: &Service| svc.recv_timeout(Duration::from_secs(10)).expect("brak wyniku");
    let (id, res) = next(&svc);
    assert_eq!(id, r0);
    assert!(matches!(res, Err(Error::NoLogOpen)));
    let (id, res) = next(&svc);
    assert_eq!(id, r1);
    assert!(matches!(res, Ok(Reply::Opened { .. })));
    let (id, res) = next(&svc);
    assert_eq!(id, r2);
    let Ok(Reply::Profile(p)) = res else { panic!("{res:?}") };

    let r3 = svc.send(Request::SetActiveProfile { id: p.id });
    let r4 = svc.send(Request::SaveQso { qso: Box::new(qso("DL1ABC")), time: None });
    let r5 = svc.send(Request::ListQsos);
    assert_eq!(next(&svc).0, r3);
    let (id, res) = next(&svc);
    assert_eq!(id, r4);
    let Ok(Reply::Qso(q)) = res else { panic!("{res:?}") };
    assert_eq!(q.profile_id, Some(p.id));
    let (id, res) = next(&svc);
    assert_eq!(id, r5);
    let Ok(Reply::Qsos(all)) = res else { panic!("{res:?}") };
    assert_eq!(all, vec![q]);

    assert_eq!(wakes.load(Ordering::SeqCst), 6, "wybudzenie UI po każdym wyniku");
    assert_eq!(std::thread::current().id(), main_thread);
    assert!(svc.try_recv().is_none());
    drop(svc); // zamyka log i kończy wątek rdzenia
}
