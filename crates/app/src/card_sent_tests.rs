//! Własna karta QSL w Edycji QSO i w rekordach dla serwisów (add-qsl-card-sending 2.1, 4.1).

use oxilog_core::model::{CardSent, CardState, CardVia, QsoRecord};

use super::integration::{log_with_profile, open_book, until};
use super::*;

fn edit(app: &App) -> &crate::state::EditQso {
    app.core.log.as_ref().unwrap().edit.as_ref().unwrap()
}

async fn open(app: &mut App, id: Uuid) {
    let _task = app.open_edit(id);
    until(app, |app| app.core.log.as_ref().unwrap().edit.as_ref().is_some_and(|e| e.qso.is_some())).await;
}

/// Otwiera Edycję QSO, wykonuje zmiany, zapisuje i zwraca kartę odczytaną ponownie w oknie.
async fn change(app: &mut App, id: Uuid, messages: Vec<Message>) -> CardSent {
    open(app, id).await;
    for m in messages {
        let _task = app.handle(m);
    }
    let _task = app.handle(Message::EditSave);
    until(app, |app| app.core.log.as_ref().unwrap().edit.is_none()).await;
    open(app, id).await;
    let card = edit(app).qso.as_ref().unwrap().card_sent.clone();
    let _task = app.handle(Message::Close(WindowKind::EditQso));
    app.core.log.as_mut().unwrap().edit = None;
    card
}

fn date(s: &str) -> Message {
    Message::Edit(EditField::CardDate, s.into())
}

#[tokio::test]
async fn karta_w_edycji_qso() {
    let (path, _, profile) = log_with_profile("Dom").await;
    let book = open_book(&path).await;
    let id = Uuid::now_v7();
    let imported = CardSent { state: CardState::Sent, ..Default::default() };
    book.import_qsos(
        vec![QsoRecord {
            id,
            profile_id: Some(profile),
            qso_time: "2026-12-01T12:34:00Z".into(),
            operator: None,
            qso: oxilog_core::NewQso { call: "DL1ABC".into(), band: Some("20M".into()), mode: "CW".into(), ..Default::default() },
            qsl: Default::default(),
            upload: Default::default(),
            card_sent: imported.clone(),
            adif_extra: None,
        }],
        None,
    )
    .await
    .unwrap();
    book.close().await;
    let (mut app, _task) = App::boot_with(Settings::default().upgraded(Lang::Pl), Some(path.clone()));
    until(&mut app, |app| app.core.log.as_ref().is_some_and(|log| log.rows.len() == 1)).await;

    // Zapis bez zmian i zmiana innego pola nie dopisują daty.
    assert_eq!(change(&mut app, id, vec![]).await, imported);
    assert_eq!(change(&mut app, id, vec![Message::Edit(EditField::RstRcvd, "559".into())]).await, imported);

    // Każdy stan; data z formularza liczy się tylko przy „wysłana”.
    for state in CardState::ALL {
        let card = change(&mut app, id, vec![Message::EditCardState(state), date("2026-12-05")]).await;
        let expected = (state == CardState::Sent).then(|| "20261205".to_owned());
        assert_eq!((card.state, card.date), (state, expected));
    }
    let card = change(&mut app, id, vec![Message::EditCardState(CardState::Sent)]).await;
    assert_eq!(card.date, Some(oxilog_core::time::today_adif()), "bez daty: dzisiejsza");

    // Droga i manager niezależnie od stanu.
    change(&mut app, id, vec![Message::EditCardState(CardState::No)]).await;
    for via in CardVia::ALL.map(Some).into_iter().chain([None]) {
        let card = change(&mut app, id, vec![Message::EditCardVia(via)]).await;
        assert_eq!((card.state, card.via), (CardState::No, via));
    }
    for (text, manager) in [("SP9ZZ ", Some("SP9ZZ")), ("", None)] {
        let card = change(&mut app, id, vec![Message::Edit(EditField::CardManager, text.into())]).await;
        assert_eq!(card.manager.as_deref(), manager);
    }

    // Niepoprawna data: okno zostaje z błędem wskazującym pole.
    open(&mut app, id).await;
    for m in [Message::EditCardState(CardState::Sent), date("2026-13-05"), Message::EditSave] {
        let _task = app.handle(m);
    }
    until(&mut app, |app| edit(app).error.is_some()).await;
    let error = edit(&app).error.clone().unwrap();
    assert!(error.contains("Wysłanie karty QSL"), "{error}");
    drop(app);
    let book = open_book(&path).await;
    assert_eq!(book.qso(id).await.unwrap().card_sent, CardSent::default());
    book.close().await;
    let _ = std::fs::remove_file(&path);
}

/// Rekordy dla LoTW, eQSL i Club Log nie mają danych własnej karty.
#[test]
fn karta_nie_trafia_do_serwisow() {
    let mut q = crate::clublog::tests::qso("DL1ABC");
    let plain = [crate::lotw::record(&q), crate::eqsl::record(&q, None), crate::clublog::record(&q)];
    q.card_sent =
        CardSent { state: CardState::Sent, date: Some("20261205".into()), via: Some(CardVia::Bureau), manager: Some("SP9ZZ".into()) };
    assert!(oxilog_core::adif::from_qso(&q).iter().any(|f| f.name == "QSL_VIA"));
    assert_eq!([crate::lotw::record(&q), crate::eqsl::record(&q, None), crate::clublog::record(&q)], plain);
}
