//! Wysyłanie spotów z New QSO (add-cluster-spotting): wybór serwera, okno Spot i wynik wysłania.

use oxilog_core::model::Qso;
use oxilog_core::spot::{SpotError, spot_comment, spot_line};

use super::main_dialogs::MainDialog;
use super::*;
use crate::cluster::{ClusterCommand, ClusterConn, ClusterServer, PendingSpot};
use crate::fields::spot_khz;
use crate::state::{Entry, RefFields, RefKind};

/// Pole komentarza okna Spot, w którym po otwarciu stoi kursor.
pub const SPOT_COMMENT_ID: &str = "spot-comment";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpotField {
    Call,
    Freq,
    Comment,
}

/// Okno Spot. Dane są kopią z chwili otwarcia; serwer i znak zgłaszającego są zawsze bieżące (D5).
#[derive(Debug, Default)]
pub struct SpotDialog {
    pub call: String,
    pub freq: String,
    pub comment: String,
    /// Numer próby, na której wynik okno czeka.
    pub pending: Option<u64>,
    /// Przyczyna ostatniego niepowodzenia.
    pub error: Option<String>,
    /// Kursor ma trafić do komentarza.
    pub focus: bool,
}

impl SpotDialog {
    fn new(call: &str, freq: String, mode: &str, refs: &RefFields) -> Self {
        let comment = spot_comment(mode, RefKind::ALL.map(|k| (k.programme(), refs.get(k))));
        Self { call: call.trim().to_uppercase(), freq, comment, focus: true, ..Default::default() }
    }

    /// `split`: wpis pokazuje częstotliwość odbioru, więc jest ona częstotliwością stacji DX.
    fn from_entry(e: &Entry, split: bool) -> Self {
        let freq = if split && !e.freq_rx_khz.trim().is_empty() { &e.freq_rx_khz } else { &e.freq_khz };
        // Błędny wpis zostaje taki, jaki jest, do poprawienia w oknie.
        let freq = crate::fields::parse_khz(freq).ok().flatten().map_or_else(|| freq.trim().to_owned(), spot_khz);
        Self::new(&e.call, freq, &e.mode, &e.refs)
    }

    fn from_qso(q: &Qso) -> Self {
        let freq = q.prop.freq_rx.or(q.freq_hz).map(spot_khz).unwrap_or_default();
        Self::new(&q.call, freq, &q.mode, &RefFields::from_refs(&q.refs))
    }

    fn freq_hz(&self) -> Option<i64> {
        crate::fields::parse_khz(&self.freq).ok().flatten()
    }

    /// Polecenie dla serwera albo pierwsze błędne pole.
    pub fn line(&self) -> Result<String, SpotError> {
        spot_line(&self.call, self.freq_hz(), &self.comment)
    }
}

impl App {
    /// Czy serwer może przyjąć spot: program wysłał mu znak logowania, a operator nie zabronił (D2).
    pub(crate) fn takes_spots(&self, server: &ClusterServer) -> bool {
        !server.no_spots && self.clusters.get(&server.id).is_some_and(|c| c.logged_in)
    }

    /// Serwer do spotów: wskazany ręcznie, a gdy nie może przyjąć spotu, pierwszy z listy, który może.
    pub(crate) fn spot_server(&self) -> Option<&ClusterServer> {
        let c = &self.settings.cluster;
        let chosen = c.spot_server.and_then(|id| c.server(id)).filter(|s| self.takes_spots(s));
        chosen.or_else(|| c.servers.iter().find(|s| self.takes_spots(s)))
    }

    /// Polecenie „Wyślij spot…” (D6).
    pub(super) fn open_spot_dialog(&mut self) {
        if self.top_main_dialog() == Some(MainDialog::Spot) {
            self.raise_dialog = true;
            if let Some(d) = self.core.log.as_mut().and_then(|l| l.spot.as_mut()) {
                d.focus = true;
            }
            return;
        }
        if self.dialog_open() {
            return;
        }
        if self.spot_server().is_none() {
            self.core.error(tr!("spot-no-server"));
            return;
        }
        // Układ Contest nie pokazuje częstotliwości odbioru i nie zapisuje jej w QSO.
        let split = self.active_contest.is_none();
        let Some(log) = &mut self.core.log else { return };
        log.spot = Some(match &log.last_saved {
            Some(q) if log.entry.call.trim().is_empty() => SpotDialog::from_qso(q),
            _ => SpotDialog::from_entry(&log.entry, split),
        });
    }

    pub(super) fn edit_spot(&mut self, field: SpotField, value: String) {
        let Some(d) = self.core.log.as_mut().and_then(|l| l.spot.as_mut()) else { return };
        match field {
            SpotField::Call => d.call = value,
            SpotField::Freq => d.freq = value,
            SpotField::Comment => d.comment = value,
        }
    }

    /// Czy „Wyślij” jest aktywne.
    pub(crate) fn spot_ready(&self) -> bool {
        let dialog = self.core.log.as_ref().and_then(|l| l.spot.as_ref());
        dialog.is_some_and(|d| d.pending.is_none() && d.line().is_ok()) && self.spot_server().is_some()
    }

    /// Przekazuje spot zadaniu połączenia; okno czeka na wynik (D3).
    pub(super) fn send_spot(&mut self) {
        if !self.spot_ready() {
            return;
        }
        let Some((id, server)) = self.spot_server().map(|s| (s.id, s.label().to_owned())) else { return };
        let Some(d) = self.core.log.as_mut().and_then(|l| l.spot.as_mut()) else { return };
        let (Ok(line), Some(freq_hz)) = (d.line(), d.freq_hz()) else { return };
        let Some(conn) = self.clusters.get_mut(&id) else { return };
        self.spot_attempt += 1;
        let attempt = self.spot_attempt;
        d.pending = Some(attempt);
        d.error = None;
        conn.pending.push(PendingSpot { attempt, call: d.call.trim().to_uppercase(), freq_hz, server, line: line.clone() });
        let sent = conn.cmd.as_ref().is_some_and(|tx| tx.send(ClusterCommand::Spot { attempt, line }).is_ok());
        if !sent {
            self.spot_result(id, attempt, false);
        }
    }

    /// Wynik próby od zadania połączenia. Okno zmienia tylko próba, na którą czeka, a Dziennik
    /// dostaje każdą.
    pub(super) fn spot_result(&mut self, id: u32, attempt: u64, sent: bool) {
        let Some(conn) = self.clusters.get_mut(&id) else { return };
        let Some(at) = conn.pending.iter().position(|p| p.attempt == attempt) else { return };
        let spot = conn.pending.remove(at);
        if !sent {
            return self.spot_failed(&spot);
        }
        self.console.push(id, format!("> {}", spot.line));
        self.core.info(tr!("spot-sent", call = spot.call, freq = shown_khz(spot.freq_hz), server = spot.server));
        if let Some(log) = &mut self.core.log
            && log.spot.as_ref().is_some_and(|d| d.pending == Some(attempt))
        {
            log.spot = None;
        }
    }

    /// Zdarzenia usuniętego albo zastąpionego połączenia już nie przyjdą, więc jego spoty kończą
    /// się niepowodzeniem.
    pub(super) fn drop_connection(&mut self, conn: &ClusterConn) {
        for spot in &conn.pending {
            self.spot_failed(spot);
        }
    }

    fn spot_failed(&mut self, spot: &PendingSpot) {
        let text = tr!("spot-failed", call = spot.call.as_str(), freq = shown_khz(spot.freq_hz), server = spot.server.as_str());
        self.core.error(text.clone());
        if let Some(d) = self.core.log.as_mut().and_then(|l| l.spot.as_mut()).filter(|d| d.pending == Some(spot.attempt)) {
            d.pending = None;
            d.error = Some(text);
        }
    }
}

fn shown_khz(hz: i64) -> String {
    crate::fields::display_khz(hz, crate::i18n::lang())
}
