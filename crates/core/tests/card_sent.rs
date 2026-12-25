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

    let (lb, q, _) = import("<QSL_RCVD:1>X").await;
    assert!(!q.qsl.card.received());
    assert_eq!(extra(&lb, &q).await, ["QSL_RCVD=X"]);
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

// ---- Kolejka i oznaczanie po druku (add-qsl-label-printing 3.1) ----

fn w_kolejce(call: &str, time: &str, extra: Option<&str>) -> QsoRecord {
    QsoRecord {
        id: uuid::Uuid::now_v7(),
        profile_id: None,
        qso_time: time.into(),
        operator: None,
        qso: qso(call),
        qsl: Default::default(),
        upload: Default::default(),
        card_sent: card(CardState::Queued, None, Some(CardVia::Bureau), Some("DL9XYZ")),
        adif_extra: extra.map(Into::into),
    }
}

/// Tylko karty w kolejce, od najstarszego QSO, ze znakiem i lokatorem z profilu albo z QSO.
#[tokio::test]
async fn kolejka_z_efektywnymi_danymi_stacji() {
    let lb = logbook().await;
    let p = profile(&lb, "Dom", &[("station_call", "SP9XYZ"), ("my_grid", "JO90")]).await;
    let mut later = QsoRecord { profile_id: Some(p.id), ..w_kolejce("DL1ABC", "2026-12-02T10:00:00Z", None) };
    later.qso.overrides = station(&[("station_call", "SP9XYZ/P"), ("my_grid", "KN09AB")]);
    let earlier = QsoRecord { profile_id: Some(p.id), ..w_kolejce("DL1ABC", "2026-12-01T10:00:00Z", None) };
    let mut other = Vec::new();
    for state in CardState::ALL.into_iter().filter(|s| *s != CardState::Queued) {
        other.push(QsoRecord { card_sent: card(state, None, None, None), ..w_kolejce("OK1XYZ", "2026-12-03T10:00:00Z", None) });
    }
    lb.import_qsos([vec![later, earlier], other].concat(), None).await.unwrap();
    let cards = lb.queued_cards().await.unwrap();
    let seen: Vec<_> = cards.iter().map(|q| (q.qso_time.as_str(), q.station.text("station_call"), q.station.text("my_grid"))).collect();
    assert_eq!(
        seen,
        [("2026-12-01T10:00:00Z", Some("SP9XYZ"), Some("JO90")), ("2026-12-02T10:00:00Z", Some("SP9XYZ/P"), Some("KN09AB"))]
    );
}

/// Data trafia do kart w kolejce, a karta zmieniona w międzyczasie i jej pola dodatkowe zostają.
#[tokio::test]
async fn oznaczanie_kart_jako_wyslanych() {
    let lb = logbook().await;
    let bad = "<QSL_SENT:3>Bad <QSLSDATE:3>zle <NOTES:4>Hans";
    let queued = w_kolejce("DL1ABC", "2026-12-01T10:00:00Z", Some(bad));
    let ignored = QsoRecord { card_sent: card(CardState::Ignored, None, None, None), ..w_kolejce("DL2ABC", "2026-12-01T10:01:00Z", Some(bad)) };
    let untouched = w_kolejce("DL3ABC", "2026-12-01T10:02:00Z", None);
    let ids = [queued.id, ignored.id, untouched.id];
    lb.import_qsos(vec![queued, ignored, untouched], None).await.unwrap();

    assert!(lb.mark_cards_sent(&ids[..1], "2026-12-24").await.is_err(), "zła data");
    assert_eq!(lb.queued_cards().await.unwrap().len(), 2);

    let printed = [ids[0], ids[1], uuid::Uuid::now_v7()];
    assert_eq!(lb.mark_cards_sent(&printed, "20261224").await.unwrap(), 1);
    let a = lb.qso(ids[0]).await.unwrap();
    assert_eq!(a.card_sent, card(CardState::Sent, Some("20261224"), Some(CardVia::Bureau), Some("DL9XYZ")), "droga i manager bez zmian");
    assert_eq!(extra(&lb, &a).await, ["NOTES=Hans"]);
    let b = lb.qso(ids[1]).await.unwrap();
    assert_eq!(b.card_sent.state, CardState::Ignored);
    assert_eq!(extra(&lb, &b).await.len(), 3);
    assert_eq!(lb.qso(ids[2]).await.unwrap().card_sent.state, CardState::Queued, "spoza wydruku");
}

/// Błąd przy drugim QSO: także pierwsze zostaje w kolejce.
#[tokio::test]
async fn blad_oznaczania_nie_zmienia_zadnej_karty() {
    let log = new_log().await;
    let lb = Logbook::new(log.clone(), false);
    let records = vec![w_kolejce("DL1ABC", "2026-12-01T10:00:00Z", None), w_kolejce("DL2ABC", "2026-12-01T10:01:00Z", None)];
    let ids: Vec<_> = records.iter().map(|r| r.id).collect();
    lb.import_qsos(records, None).await.unwrap();
    fail_on(&log, "UPDATE", "DL2ABC").await;
    assert!(lb.mark_cards_sent(&ids, "20261224").await.is_err());
    assert_eq!(lb.queued_cards().await.unwrap().len(), 2);
}

// ---- Prośby o karty z Club Log (add-clublog-oqrs-bureau) ----

const REQUESTS: &[u8] = include_bytes!("fixtures/clublog-requests.adi");

/// QSO z próbki, z DL1ABC na 20M w USB, z kartą `card_sent`.
fn poproszone(profile: uuid::Uuid, card_sent: CardSent) -> QsoRecord {
    let mut r = QsoRecord { profile_id: Some(profile), card_sent, ..w_kolejce("DL1ABC", "2026-12-01T13:37:00Z", None) };
    (r.qso.freq_hz, r.qso.band, r.qso.mode) = (Some(14_255_000), Some("20M".into()), "USB".into());
    r
}

/// „Pole QSL_RCVD z pliku”, „Wcześniej oznaczona prośba”, „Karta direct”, „Ponowny import po
/// wydruku”, „Stan Club Log” i „Dwa znaki stacji” (także ze znakiem nadpisanym w QSO).
#[tokio::test]
async fn import_prosb_o_karty() {
    use CardState::*;
    let (bureau, direct) = (Some(CardVia::Bureau), Some(CardVia::Direct));
    for (before, after, counts) in [
        (card(No, None, None, Some("DL9XYZ")), card(Queued, None, bureau, Some("DL9XYZ")), (1, 0, 0)),
        (card(Requested, None, None, None), card(Queued, None, bureau, None), (1, 0, 0)),
        (card(Requested, None, direct, None), card(Queued, None, direct, None), (1, 0, 0)),
        (card(Queued, None, None, None), card(Queued, None, bureau, None), (0, 1, 0)),
        (card(Sent, Some("20261225"), None, None), card(Sent, Some("20261225"), None, None), (0, 0, 1)),
        (card(Ignored, None, None, None), card(Ignored, None, None, None), (0, 0, 1)),
    ] {
        let lb = logbook().await;
        let home = profile(&lb, "Dom", &[("station_call", "SP9ABC")]).await;
        let mut wanted = poproszone(home.id, before.clone());
        wanted.qso.overrides = station(&[("station_call", "JW/SP9ABC")]);
        wanted.upload.clublog = SentState { code: Some('Y'), date: Some("20261202".into()) };
        let other = poproszone(home.id, CardSent::default());
        let (id, other_id) = (wanted.id, other.id);
        lb.import_qsos(vec![other, wanted], None).await.unwrap();
        let old = lb.qso(id).await.unwrap();
        let old_other = lb.qso(other_id).await.unwrap();

        let r = lb.import_card_requests(REQUESTS).await.unwrap();
        assert_eq!((r.queued, r.route_filled, r.unchanged), counts, "{before:?}");
        assert_eq!((r.records, r.skipped, r.unmatched.len()), (3, 1, 1));
        let q = lb.qso(id).await.unwrap();
        assert_eq!(q.card_sent, after);
        assert_eq!(q, Qso { card_sent: after.clone(), ..old }, "reszta QSO, także potwierdzenia i Club Log, bez zmian");
        assert_eq!(lb.qso(other_id).await.unwrap(), old_other, "inny znak stacji");

        // Ponowny import niczego nie zmienia, także po wydruku.
        if after.state == Queued {
            lb.mark_cards_sent(&[id], "20261225").await.unwrap();
        }
        let r = lb.import_card_requests(REQUESTS).await.unwrap();
        assert_eq!((r.queued, r.route_filled, r.unchanged), (0, 0, 1));
        let expected = if after.state == Ignored { after } else { CardSent { state: Sent, date: Some("20261225".into()), ..after } };
        assert_eq!(lb.qso(id).await.unwrap().card_sent, expected);
    }
}

/// Karta wysłana między odczytem a zapisem zostaje; niepoprawne pola karty znikają z pól
/// dodatkowych, a błąd przy drugim QSO cofa także pierwsze.
#[tokio::test]
async fn zapis_poproszonych_kart() {
    use oxilog_core::qsl::CardChange;
    use oxilog_core::store::QsoRepository;
    let log = new_log().await;
    let lb = Logbook::new(log.clone(), false);
    let p = profile(&lb, "Dom", &[("station_call", "SP9ABC")]).await;
    let sent = poproszone(p.id, card(CardState::Sent, Some("20261225"), None, None));
    let bad = QsoRecord { adif_extra: Some("<QSL_SENT:3>Bad <QSL_SENT_VIA:1>X <NOTES:4>Hans".into()), ..poproszone(p.id, CardSent::default()) };
    let mut second = poproszone(p.id, CardSent::default());
    second.qso.call = "DL2ABC".into();
    let ids = [sent.id, bad.id, second.id];
    lb.import_qsos(vec![sent, bad, second], None).await.unwrap();
    let change = |id| CardChange { id, queue: true, fill_via: true };

    assert_eq!(log.store().queue_cards(&[change(ids[0]), change(ids[1])]).await.unwrap(), [ids[1]]);
    assert_eq!(lb.qso(ids[0]).await.unwrap().card_sent, card(CardState::Sent, Some("20261225"), None, None));
    let q = lb.qso(ids[1]).await.unwrap();
    assert_eq!((q.card_sent.state, q.card_sent.via), (CardState::Queued, Some(CardVia::Bureau)));
    assert_eq!(extra(&lb, &q).await, ["NOTES=Hans"]);

    lb.edit_qso(ids[1], QsoEdit { card_sent: state(CardState::No, None), ..q.to_edit() }).await.unwrap();
    fail_on(&log, "UPDATE", "DL2ABC").await;
    assert!(log.store().queue_cards(&[change(ids[1]), change(ids[2])]).await.is_err());
    assert_eq!(lb.qso(ids[1]).await.unwrap().card_sent.state, CardState::No);
}

/// Odrzucony plik nie zmienia logu.
#[tokio::test]
async fn zly_plik_prosb() {
    let lb = logbook().await;
    let p = profile(&lb, "Dom", &[("station_call", "JW/SP9ABC")]).await;
    lb.import_qsos(vec![poproszone(p.id, CardSent::default())], None).await.unwrap();
    let before = lb.qsos().await.unwrap();
    assert!(matches!(lb.import_card_requests(include_bytes!("fixtures/clublog-log.adi")).await, Err(Error::NotCardRequests)));
    let text = String::from_utf8(REQUESTS.to_vec()).unwrap().replace("Log export of", "Export of");
    assert!(matches!(lb.import_card_requests(text.as_bytes()).await, Err(Error::NoRequestStation)));
    assert_eq!(lb.qsos().await.unwrap(), before);
}

// ---- Zamówione karty (add-clublog-oqrs) ----

fn zamowienie(station: &str, call: &str, time: &str) -> Vec<oxilog_core::adif::Field> {
    [("STATION_CALLSIGN", station), ("CALL", call), ("QSO_DATE", "20260307"), ("TIME_ON", time), ("BAND", "10M"), ("MODE", "SSB")]
        .map(|(name, value)| oxilog_core::adif::Field { name: name.into(), value: value.into() })
        .to_vec()
}

/// „Zamówiona karta od ekspedycji” i „Karta już otrzymana”: zmienia się tylko `qsl_rcvd` N,
/// tylko w QSO znaku stacji z zamówienia (także nadpisanego) i tylko raz.
#[tokio::test]
async fn zamowione_karty() {
    use oxilog_core::model::{Confirmation, QslRcvd};
    let lb = logbook().await;
    let p = profile(&lb, "Dom", &[("station_call", "SP9XYZ")]).await;
    let received = |date: &str| Confirmation { rcvd: QslRcvd::Yes, date: Some(date.into()) };
    let state = |rcvd| Confirmation { rcvd, date: None };
    let mut ids = Vec::new();
    for (before, station_call) in [
        (state(QslRcvd::No), "SP9ABC"),
        (received("20260501"), "SP9ABC"),
        (state(QslRcvd::Requested), "SP9ABC"),
        (state(QslRcvd::Ignored), "SP9ABC"),
        (state(QslRcvd::No), "SP9ABC/P"),
    ] {
        let call = format!("J5{}A", ids.len());
        let mut r = QsoRecord { profile_id: Some(p.id), ..w_kolejce(&call, "2026-03-07T09:22:19Z", Some("<QSL_RCVD:3>Bad <NOTES:4>Hans")) };
        (r.qso.freq_hz, r.qso.band, r.qso.mode) = (Some(28_500_000), Some("10M".into()), "USB".into());
        r.qso.overrides = station(&[("station_call", station_call)]);
        r.qsl.card = before;
        r.qsl.lotw = received("20260401");
        r.card_sent = card(CardState::Requested, None, None, None);
        r.upload.clublog = SentState { code: Some('Y'), date: Some("20260308".into()) };
        ids.push(r.id);
        lb.import_qsos(vec![r], None).await.unwrap();
    }
    let mut before = Vec::new();
    for id in &ids {
        before.push(lb.qso(*id).await.unwrap());
    }
    let orders: Vec<_> = (0..5).map(|i| zamowienie("SP9ABC", &format!("J5{i}A"), "092254")).collect();
    for (marked, unchanged) in [(1, 3), (0, 4)] {
        let r = lb.apply_card_orders(&orders).await.unwrap();
        assert_eq!((r.orders, r.marked, r.unchanged, r.unmatched.len()), (5, marked, unchanged, 1));
    }
    let q = lb.qso(ids[0]).await.unwrap();
    assert_eq!(q.qsl.card, state(QslRcvd::Requested));
    assert_eq!(extra(&lb, &q).await, ["NOTES=Hans"]);
    before[0].qsl.card = state(QslRcvd::Requested);
    for (id, old) in ids.iter().zip(before) {
        assert_eq!(lb.qso(*id).await.unwrap(), old, "pozostałe pola bez zmian");
    }
}

/// Błąd przy drugim QSO cofa także pierwsze; karta otrzymana w międzyczasie zostaje.
#[tokio::test]
async fn zapis_zamowionych_kart() {
    use oxilog_core::model::QslRcvd;
    use oxilog_core::store::QsoRepository;
    let log = new_log().await;
    let lb = Logbook::new(log.clone(), false);
    let mut records = ["DL1ABC", "DL2ABC", "DL3ABC"].map(|call| w_kolejce(call, "2026-03-07T09:22:19Z", None));
    records[1].qsl.card.rcvd = QslRcvd::Yes;
    let ids = [records[0].id, records[1].id, records[2].id];
    lb.import_qsos(records.to_vec(), None).await.unwrap();
    fail_on(&log, "UPDATE", "DL3ABC").await;
    assert!(log.store().order_cards(&ids).await.is_err());
    assert_eq!(lb.qso(ids[0]).await.unwrap().qsl.card.rcvd, QslRcvd::No);
    assert_eq!(log.store().order_cards(&ids[..2]).await.unwrap(), [ids[0]]);
    assert_eq!(lb.qso(ids[1]).await.unwrap().qsl.card.rcvd, QslRcvd::Yes);
}
