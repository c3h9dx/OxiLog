//! Klient z prawdziwym serwerem przez 127.0.0.1 (add-log-sync-network 3.1) i lista logów (2.3).

use std::sync::Arc;

use oxilog_core::sync::{FieldDiff, QuestionKind};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

use super::*;
use crate::sync_api::tests::{full_profile, full_qso};
use crate::sync_server::tests::{Server, target};
use crate::sync_server::{Answer, ShareRequest};

fn log() -> LogSnapshot {
    let p = full_profile();
    LogSnapshot { qsos: vec![full_qso(&p)], profiles: vec![p] }
}

/// Serwer, który na każde połączenie odpowiada stałą treścią i je zamyka.
async fn raw(response: String) -> String {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap().to_string();
    tokio::spawn(async move {
        while let Ok((mut socket, _)) = listener.accept().await {
            let _ = socket.read(&mut [0u8; 4096]).await;
            let _ = socket.write_all(response.as_bytes()).await;
        }
    });
    address
}

fn http(status: &str, length: usize, body: &str) -> String {
    format!("HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {length}\r\nconnection: close\r\n\r\n{body}")
}

#[test]
fn adres_z_pola() {
    for (text, ok) in [
        ("192.168.1.20:51234", Some("192.168.1.20:51234")),
        (" laptop.local:80 ", Some("laptop.local:80")),
        ("http://100.64.0.7:51234/", Some("100.64.0.7:51234")),
        ("192.168.1.20", None),
        ("192.168.1.20:", None),
        ("192.168.1.20:0", None),
        ("192.168.1.20:70000", None),
        (":51234", None),
        ("a b:80", None),
        ("host/x:80", None),
        ("", None),
    ] {
        assert_eq!(parse_address(text).as_deref(), ok, "{text}");
    }
}

#[tokio::test]
async fn pobranie_logu() {
    let data = Arc::new(log());
    let served = data.clone();
    let server = Server::start(move |r| match r {
        ShareRequest::Snapshot => Some(Answer::Snapshot(served.clone())),
        _ => None,
    })
    .await;
    assert_eq!(snapshot(server.address()).await.unwrap(), *data);
    assert_eq!(info(server.address()).await, Err(SyncError::LogClosed));
    let address = server.address();
    server.stop().await;
    assert!(matches!(snapshot(address).await, Err(SyncError::Connection(_))));
}

#[tokio::test]
async fn zerwanie_w_trakcie() {
    let body = String::from_utf8(api::encode(&api::Snapshot::from(&log()))).unwrap();
    let address = raw(http("200 OK", body.len(), &body[..body.len() / 2])).await;
    assert!(matches!(snapshot(address).await, Err(SyncError::Connection(_))));
}

#[tokio::test]
async fn inna_wersja_programu() {
    crate::i18n::set_lang(crate::i18n::Lang::Pl);
    let mut data: serde_json::Value = serde_json::from_slice(&api::encode(&api::Snapshot::from(&log()))).unwrap();
    data["version"] = "9.9.9".into();
    data["qsos"][0]["nowe_pole"] = 1.into();
    let body = data.to_string();
    let e = snapshot(raw(http("200 OK", body.len(), &body)).await).await.unwrap_err();
    assert!(matches!(&e, SyncError::Incompatible { theirs: Some(v), .. } if v == "9.9.9"), "{e:?}");
    for text in [e.message(), e.to_string()] {
        assert!(text.contains("9.9.9") && text.contains(api::VERSION), "{text}");
    }

    // Slave nie zna naszych pól: w błędzie jego wersja.
    let problem = Problem { version: "9.9.9".into(), ..Problem::new(ProblemType::FormatMismatch, "") };
    let body = String::from_utf8(api::encode(&problem)).unwrap();
    let e = send_profiles(raw(http("400 Bad Request", body.len(), &body)).await, vec![], vec![]).await.unwrap_err();
    assert!(matches!(e, SyncError::Incompatible { theirs: Some(v), .. } if v == "9.9.9"));

    // Pod adresem jest coś innego niż OxiLog.
    let e = info(raw(http("200 OK", 6, "<html>")).await).await.unwrap_err();
    assert!(matches!(e, SyncError::Incompatible { theirs: None, .. }));
}

#[tokio::test]
async fn wysylka_ze_zgoda() {
    let p = full_profile();
    let question = ProfileQuestion { kind: QuestionKind::Duplicate, master: p.clone(), slave: QsoProfile { id: uuid::Uuid::now_v7(), ..p.clone() } };
    let expected = question.clone();
    let sent = p.clone();
    let server = Server::start(move |r| {
        let ShareRequest::Profiles { profiles, approved } = r else { return None };
        assert_eq!(profiles, std::slice::from_ref(&sent));
        Some(if approved == std::slice::from_ref(&expected) {
            Answer::Profiles { created: 1, already_present: 0 }
        } else {
            Answer::NeedsApproval(vec![expected.clone()])
        })
    })
    .await;
    let Sent::NeedsApproval(q) = send_profiles(server.address(), vec![p.clone()], vec![]).await.unwrap() else { panic!() };
    assert_eq!(q, [question]);
    assert_eq!(send_profiles(server.address(), vec![p.clone()], q).await, Ok(Sent::Done { created: 1, already_present: 0 }));

    let diff = ProfileDiff { id: p.id, name: p.name.clone(), differences: vec![FieldDiff { field: "MY_CITY".into(), master: None, slave: Some("Tarnow".into()) }] };
    let answer = Answer::Differ(vec![diff.clone()]);
    let server = Server::start(move |_| Some(answer.clone())).await;
    assert_eq!(send_profiles(server.address(), vec![p], vec![]).await, Ok(Sent::Differ(vec![diff])));
}

fn found(instance: &str, addrs: &[Ipv4Addr], port: u16) -> Change {
    Change::Found { instance: instance.into(), addrs: addrs.to_vec(), port }
}

#[test]
fn lista_uslug() {
    let ip = [Ipv4Addr::new(192, 168, 1, 20)];
    let now = Instant::now();
    let mut peers = Peers::new("aaaaaaaa");
    peers.change(found("RUN1-aaaaaaaa", &ip, 1), now);
    peers.change(found("RUN1-bbbbbbbb", &[], 2), now);
    assert!(peers.due(now).is_empty(), "własny log i usługa bez adresu");

    // Dwie kopie z tą samą nazwą stanowiska.
    peers.change(found("RUN1-bbbbbbbb", &ip, 2), now);
    peers.change(found("RUN1-cccccccc", &ip, 3), now);
    assert_eq!(peers.due(now).len(), 2);
    assert!(peers.due(now).is_empty(), "sprawdzenie w toku");
    let log = |port: u16, log: &str| FoundLog { address: format!("192.168.1.20:{port}"), station: "RUN1".into(), log: log.into(), incompatible: None };
    peers.checked("RUN1-bbbbbbbb", Some(log(2, "sota.oxilog")));
    peers.checked("RUN1-cccccccc", None);
    assert_eq!(peers.logs(), [log(2, "sota.oxilog")], "bez logu, który nie odpowiada");

    // Nieodpowiadająca usługa (np. zapora) wraca po ponownym sprawdzeniu.
    peers.change(found("RUN1-cccccccc", &ip, 3), now);
    assert!(peers.due(now).is_empty(), "powtórzone ogłoszenie nie przyspiesza sprawdzenia");
    assert_eq!(peers.due(now + RECHECK).len(), 2);
    peers.checked("RUN1-bbbbbbbb", Some(log(2, "sota.oxilog")));
    peers.checked("RUN1-cccccccc", Some(log(3, "zawody.oxilog")));
    assert_eq!(peers.logs().len(), 2);

    // Nagle odłączony komputer i zwykłe wyłączenie.
    peers.due(now + 2 * RECHECK);
    peers.checked("RUN1-bbbbbbbb", None);
    peers.change(Change::Gone { instance: "RUN1-cccccccc".into() }, now);
    assert!(peers.logs().is_empty());
}

#[tokio::test]
async fn sprawdzenie_uslugi() {
    let t = target();
    let answer = Info { copy: t.instance.clone(), station: t.station, log: t.log, log_id: t.log_id, version: api::VERSION.into(), qsos: 1 };
    let server = Server::start(move |_| Some(Answer::Info(answer.clone()))).await;
    let local = vec![Ipv4Addr::LOCALHOST];
    let (_, log) = check(t.instance, local.clone(), server.port).await;
    assert_eq!(log.unwrap(), FoundLog { address: server.address(), station: "RUN1".into(), log: "sota.oxilog".into(), incompatible: None });
    let (_, log) = check("RUN1-00000000".into(), local.clone(), server.port).await;
    assert_eq!(log, None, "port przejęła inna kopia");
    let port = server.port;
    server.stop().await;
    assert_eq!(check("RUN1-7f3a9c2e".into(), local, port).await.1, None);
}
