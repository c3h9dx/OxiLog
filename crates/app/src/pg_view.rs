//! Okno połączenia z logiem PostgreSQL (add-postgres-backend D10).

use iced::widget::column;
use oxilog_core::PgTls;

use super::*;
use crate::app::pg_app::{Action, Field, PgWindow};

fn act(a: Action) -> Message {
    Message::Postgres(a)
}

fn tls_label(tls: PgTls) -> String {
    match tls {
        PgTls::Verify => tr!("pg-tls-verify"),
        PgTls::Encrypt => tr!("pg-tls-encrypt"),
        PgTls::Off => tr!("pg-tls-off"),
    }
}

impl App {
    pub(super) fn pg_dialog<'a>(&'a self, w: &'a PgWindow) -> El<'a> {
        let c = &w.connection;
        let line = |name: String, field: El<'a>, wrong: Option<Field>| -> El<'a> {
            let row = row![container(label(name)).width(110), field].spacing(8).align_y(Alignment::Center);
            let wrong = wrong.filter(|f| w.invalid.contains(f)).map(|f| error(f.error()));
            column![row].push(wrong).spacing(2).into()
        };
        let edit = |hint: &str, value: &str, width: f32, on: fn(String) -> Action| input(hint, value, width, move |v| act(on(v))).on_submit(act(Action::Submit));
        let secret = secret_field_text(&c.password);
        let password = edit("", &secret.value, 280.0, |v| Action::Password(crate::secret::Secret::new(v))).secure(true);
        let mut tls = column![].spacing(4);
        for mode in PgTls::ALL {
            tls = tls.push(radio(tls_label(mode), mode, Some(c.tls), |m| act(Action::Tls(m))).size(14).text_size(SIZE));
        }
        let mut body = column![
            weak(if w.create { tr!("pg-create-hint") } else { tr!("pg-open-hint") }),
            line(tr!("pg-host"), edit("192.168.1.20", &c.host, 280.0, Action::Host).into(), Some(Field::Host)),
            line(tr!("pg-port"), edit("5432", &w.port, 80.0, Action::Port).into(), Some(Field::Port)),
            line(tr!("pg-database"), edit("", &c.database, 280.0, Action::Database).into(), Some(Field::Database)),
            line(tr!("pg-user"), edit("", &c.user, 280.0, Action::User).into(), Some(Field::User)),
            line(tr!("pg-password"), password.into(), None),
        ]
        .push(secret.reenter.map(error))
        .push(line(tr!("pg-tls"), tls.into(), None))
        .spacing(10);
        if w.busy {
            body = body.push(label(tr!("pg-busy")));
        } else if let Some((text, wrong)) = &w.result {
            body = body.push(if *wrong { error(text.clone()) } else { label(text.clone()) });
        }
        let ready = |a: Action| (!w.busy).then(|| act(a));
        let submit = if w.create { tr!("pg-create") } else { tr!("pg-open") };
        body.push(
            row![
                btn(tr!("pg-check"), ready(Action::Check)),
                Space::new().width(Fill),
                btn(tr!("edit-cancel"), ready(Action::Close)),
                btn(submit, ready(Action::Submit)),
            ]
            .spacing(8),
        )
        .into()
    }
}
