//! Własna karta QSL: zapis, edycja i ADIF (add-qsl-card-sending).

mod common;
use common::*;
use oxilog_core::adif::{Adif, ImportSummary, from_qso, get, parse};
use oxilog_core::model::{CardEdit, CardSent, CardState, CardVia, QsoRecord, SentState, UploadService};
use oxilog_core::{Error, Invalid, Logbook, Qso, QsoEdit, QsoProfile};

async fn z_profilem() -> (Logbook, QsoProfile) {
    let mut lb = logbook().await;
    let p = profile(&lb, "Dom", &[("station_call", "SP9ABC")]).await;
    lb.set_active_profile(p.id).await.unwrap();
    (lb, p)
}

/// Import jednego rekordu z polami `fields` do nowego logu.
async fn import(fields: &str) -> (Logbook, Qso, ImportSummary) {
    let (lb, p) = z_profilem().await;
    let text = format!("<CALL:6>DL1ABC<QSO_DATE:8>20261201<TIME_ON:4>1234<BAND:3>20m<MODE:2>CW{fields}<EOR>\n");
    let summary = lb.import_adif(&parse(text.as_bytes()).unwrap(), oxilog_core::ImportProfile::Profile(p.id), None).await.unwrap();
    let q = lb.qsos().await.unwrap().pop().unwrap();
    (lb, q, summary)
}

async fn export(lb: &Logbook) -> Adif {
    let mut out = Vec::new();
    lb.export_adif(None, &mut out, None).await.unwrap();
    parse(&out).unwrap()
}

async fn extra(lb: &Logbook, q: &Qso) -> Vec<String> {
    lb.adif_extra(q.id).await.unwrap().into_iter().map(|f| format!("{}={}", f.name, f.value)).collect()
}

async fn edit(lb: &Logbook, q: &Qso, card_sent: CardEdit) -> Qso {
    lb.edit_qso(q.id, QsoEdit { card_sent, ..q.to_edit() }).await.unwrap()
}

fn state(state: CardState, date: Option<&str>) -> CardEdit {
    CardEdit { state: Some((state, date.map(Into::into))), ..Default::default() }
}

fn card(state: CardState, date: Option<&str>, via: Option<CardVia>, manager: Option<&str>) -> CardSent {
    CardSent { state, date: date.map(Into::into), via, manager: manager.map(Into::into) }
}

// ---- Zapis (1.2) ----

/// „Nowe QSO”, także z WSJT-X: rekord nie ustawia stanu ani daty.
#[tokio::test]
async fn nowe_qso_bez_karty() {
    let (lb, _) = z_profilem().await;
    assert_eq!(save(&lb, "DL1ABC").await.card_sent, CardSent::default());
    let rec = "<CALL:6>OK1ABC<QSO_DATE:8>20261201<TIME_ON:6>101500<BAND:3>20m<MODE:3>FT8<QSL_SENT:1>Y<QSLSDATE:8>20261201<EOR>";
    let q = lb.save_logged_adif(rec, None, None).await.unwrap().unwrap().qso;
    assert_eq!(q.card_sent, CardSent::default());
}

#[tokio::test]
async fn zapis_i_odczyt_kazdego_stanu_i_drogi() {
    let (lb, _) = z_profilem().await;
    let mut expected = Vec::new();
    for s in CardState::ALL {
        for via in std::iter::once(None).chain(CardVia::ALL.map(Some)) {
            let date = (s == CardState::Sent).then_some("20261205");
            expected.push((uuid::Uuid::now_v7(), card(s, date, via, via.map(|_| "via Bureau"))));
        }
    }
    let records = expected
        .iter()
        .enumerate()
        .map(|(i, (id, card_sent))| QsoRecord {
            id: *id,
            profile_id: None,
            qso_time: format!("2026-12-01T10:{i:02}:00Z"),
            operator: None,
            qso: qso("DL1ABC"),
            qsl: Default::default(),
            upload: Default::default(),
            card_sent: card_sent.clone(),
            adif_extra: None,
        })
        .collect();
    lb.import_qsos(records, None).await.unwrap();
    for (id, card) in expected {
        assert_eq!(lb.qso(id).await.unwrap().card_sent, card);
    }
}

/// „Wysłana karta nie potwierdza”.
#[tokio::test]
async fn wyslana_karta_nie_potwierdza() {
    let (lb, q, _) = import("<DXCC:3>230").await;
    let q = edit(&lb, &q, state(CardState::Sent, None)).await;
    assert_eq!(q.qsl, Default::default());
    let worked = lb.worked_summary().await.unwrap();
    assert_eq!((worked.len(), worked[0].dxcc, worked[0].confirmed, worked[0].eqsl), (1, Some(230), false, false));
}

// ---- Edycja (1.3) ----

/// „Droga przed wysłaniem”: droga i manager nie zależą od stanu; pusty manager to brak.
#[tokio::test]
async fn droga_przed_wyslaniem() {
    let (lb, _) = z_profilem().await;
    let q = save(&lb, "DL1ABC").await;
    let change = CardEdit { via: Some(Some(CardVia::Bureau)), manager: Some(Some(" SP9ZZ ".into())), state: None };
    let q = edit(&lb, &q, change).await;
    assert_eq!(q.card_sent, card(CardState::No, None, Some(CardVia::Bureau), Some("SP9ZZ")));
    let q = edit(&lb, &q, CardEdit { via: Some(None), manager: Some(Some(" ".into())), state: None }).await;
    assert_eq!(q.card_sent, CardSent::default());
}

/// „Karta do druku”, „Karta wysłana bez daty” i „Cofnięcie wysłania”.
#[tokio::test]
async fn stany_karty_w_edycji() {
    let (lb, _) = z_profilem().await;
    let q = save(&lb, "DL1ABC").await;
    let q = edit(&lb, &q, state(CardState::Queued, Some("20261201"))).await;
    assert_eq!(q.card_sent, card(CardState::Queued, None, None, None));
    let q = edit(&lb, &q, state(CardState::Sent, None)).await;
    assert_eq!(q.card_sent, card(CardState::Sent, Some(&oxilog_core::time::today_adif()), None, None));
    let q = edit(&lb, &q, state(CardState::Sent, Some("20261201"))).await;
    assert_eq!(q.card_sent.date.as_deref(), Some("20261201"));

    let bad = QsoEdit { card_sent: state(CardState::Sent, Some("2026-12-01")), ..q.to_edit() };
    let err = lb.edit_qso(q.id, bad).await.unwrap_err();
    assert!(matches!(err, Error::Validation { field: "qslsdate", kind: Invalid::NotADate }), "{err:?}");
    assert_eq!(lb.qso(q.id).await.unwrap(), q, "błąd niczego nie zapisuje");

    let q = edit(&lb, &q, state(CardState::Queued, None)).await;
    assert_eq!(q.card_sent, card(CardState::Queued, None, None, None));
}

/// „Edycja innego pola”: karta i jej pola dodatkowe bez zmian.
#[tokio::test]
async fn edycja_innego_pola_nie_zmienia_karty() {
    let (lb, q, _) = import("<QSL_SENT:1>Y<QSL_SENT_VIA:1>M").await;
    let q = lb.edit_qso(q.id, QsoEdit { rst_rcvd: Some("559".into()), ..q.to_edit() }).await.unwrap();
    assert_eq!(q.card_sent, card(CardState::Sent, None, None, None));
    assert_eq!(extra(&lb, &q).await, ["QSL_SENT_VIA=M"]);
}

/// „Karta wysłana po wysyłce do Club Log”.
#[tokio::test]
async fn karta_nie_zmienia_stanu_club_log() {
    let (lb, _) = z_profilem().await;
    let q = save(&lb, "DL1ABC").await;
    lb.mark_uploaded(UploadService::ClubLog, &[q.id], "20261202").await.unwrap();
    let change = CardEdit { via: Some(Some(CardVia::Direct)), manager: Some(Some("SP9ZZ".into())), ..state(CardState::Sent, None) };
    let e = lb.edit_qso_checked(q.id, QsoEdit { card_sent: change, ..q.to_edit() }).await.unwrap();
    assert!(!e.clublog_modified);
    assert_eq!(e.qso.upload.clublog, SentState { code: Some('Y'), date: Some("20261202".into()) });
}

// ---- ADIF (2.1) ----

/// „Import wysłanej karty” i „Wysłana bez daty”; litery bez rozróżniania wielkości.
#[tokio::test]
async fn import_wyslanej_karty() {
    let (_, q, s) = import("<QSLSDATE:8>20261201<QSL_SENT:1>Y<QSL_SENT_VIA:1>B<QSL_VIA:5>SP9ZZ").await;
    assert_eq!(q.card_sent, card(CardState::Sent, Some("20261201"), Some(CardVia::Bureau), Some("SP9ZZ")));
    assert!(s.extra_fields.is_empty(), "{:?}", s.extra_fields);
    let (_, q, _) = import("<QSL_SENT:1>y<QSL_SENT_VIA:1>d<QSL_VIA:10>via bureau").await;
    assert_eq!(q.card_sent, card(CardState::Sent, None, Some(CardVia::Direct), Some("via bureau")));
    for (letter, state) in [("R", CardState::Requested), ("q", CardState::Queued), ("I", CardState::Ignored)] {
        assert_eq!(import(&format!("<QSL_SENT:1>{letter}")).await.1.card_sent, card(state, None, None, None));
    }
}

/// „Niepoprawny stan karty”, „Data przy karcie w kolejce” i niepoprawna data: wracają w eksporcie.
#[tokio::test]
async fn wartosci_zostajace_dodatkowe() {
    let (lb, q, s) = import("<QSL_SENT:1>X<QSL_SENT_VIA:1>M").await;
    assert_eq!(q.card_sent, CardSent::default());
    assert_eq!(s.extra_fields.keys().collect::<Vec<_>>(), ["QSL_SENT", "QSL_SENT_VIA"]);
    let rec = &export(&lb).await.records[0];
    assert_eq!((get(rec, "QSL_SENT"), get(rec, "QSL_SENT_VIA")), (Some("X"), Some("M")));

    let (lb, q, _) = import("<QSL_SENT:1>Q<QSLSDATE:8>20261201").await;
    assert_eq!(q.card_sent, card(CardState::Queued, None, None, None));
    assert_eq!(extra(&lb, &q).await, ["QSLSDATE=20261201"]);
    let rec = &export(&lb).await.records[0];
    assert_eq!((get(rec, "QSL_SENT"), get(rec, "QSLSDATE")), (Some("Q"), Some("20261201")));

    let (lb, q, _) = import("<QSL_SENT:1>Y<QSLSDATE:8>20261341").await;
    assert_eq!(q.card_sent, card(CardState::Sent, None, None, None));
    assert_eq!(extra(&lb, &q).await, ["QSLSDATE=20261341"]);

    for letter in ["R", "I", "V"] {
        let (lb, q, _) = import(&format!("<QSL_RCVD:1>{letter}")).await;
        assert!(!q.qsl.card.rcvd);
        assert_eq!(extra(&lb, &q).await, [format!("QSL_RCVD={letter}")]);
    }
}

/// „Domyślne stany karty”.
#[tokio::test]
async fn domyslne_stany_bez_pol() {
    let (lb, _, s) = import("<QSL_SENT:1>N<QSL_RCVD:1>n").await;
    assert!(s.extra_fields.is_empty(), "{:?}", s.extra_fields);
    let rec = &export(&lb).await.records[0];
    assert_eq!((get(rec, "QSL_SENT"), get(rec, "QSL_RCVD")), (None, None));
}

/// „Eksport wysłanej karty” i ponowny import tego samego pliku.
#[tokio::test]
async fn eksport_wyslanej_karty() {
    let (lb, _) = z_profilem().await;
    let q = save(&lb, "DL1ABC").await;
    let q = edit(&lb, &q, CardEdit { via: Some(Some(CardVia::Direct)), ..state(CardState::Sent, Some("20261201")) }).await;
    let file = export(&lb).await;
    let rec = &file.records[0];
    assert_eq!((get(rec, "QSL_SENT"), get(rec, "QSLSDATE"), get(rec, "QSL_SENT_VIA")), (Some("Y"), Some("20261201"), Some("D")));
    assert_eq!(get(rec, "QSL_VIA"), None);
    let (other, p) = z_profilem().await;
    other.import_adif(&file, oxilog_core::ImportProfile::Profile(p.id), None).await.unwrap();
    assert_eq!(other.qsos().await.unwrap()[0].card_sent, q.card_sent);
}

/// „Stan poprawiony po imporcie”: zmieniana dana usuwa tylko swoje pola dodatkowe.
#[tokio::test]
async fn stan_poprawiony_po_imporcie() {
    let (lb, q, _) = import("<QSL_SENT:1>X<QSLSDATE:8>20261201<QSL_SENT_VIA:1>M<NOTES:3>tnx").await;
    let q = edit(&lb, &q, state(CardState::Sent, None)).await;
    assert_eq!(extra(&lb, &q).await, ["QSL_SENT_VIA=M", "NOTES=tnx"]);
    let q = edit(&lb, &q, state(CardState::No, None)).await;
    let rec = &export(&lb).await.records[0];
    assert_eq!((get(rec, "QSL_SENT"), get(rec, "QSLSDATE")), (None, None));
    let q = edit(&lb, &q, CardEdit { via: Some(None), ..Default::default() }).await;
    assert_eq!(extra(&lb, &q).await, ["NOTES=tnx"]);
    assert!(from_qso(&q).iter().all(|f| !f.name.starts_with("QSL")));
}
