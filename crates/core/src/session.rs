//! Stan sesji tej kopii programu: aktywny Profil QSO i operator (operator-session).
//!
//! Sesja żyje tylko w pamięci. Nic z niej nie jest zapisywane w logu.

use uuid::Uuid;

/// Sesja pracy na logu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Session {
    multi_op: bool,
    operator: Option<String>,
    operator_pending: bool,
    active_profile: Option<Uuid>,
}

impl Session {
    /// Początek sesji. Przy multi-op operator musi zostać wybrany przed zapisem
    /// pierwszego QSO; bez multi-op sesja zaczyna się z pustym operatorem.
    pub fn start(multi_op: bool) -> Self {
        Self { multi_op, operator: None, operator_pending: multi_op, active_profile: None }
    }

    pub fn multi_op(&self) -> bool {
        self.multi_op
    }

    /// Operator sesji; `None` oznacza brak operatora.
    pub fn operator(&self) -> Option<&str> {
        self.operator.as_deref()
    }

    /// Okno wyboru operatora czeka na jawny wybór. Dopóki tak jest, zapis QSO jest zablokowany.
    pub fn operator_pending(&self) -> bool {
        self.operator_pending
    }

    /// Czy w oknie wyboru operatora jest pozycja „brak operatora”.
    pub fn allows_no_operator(&self) -> bool {
        !self.multi_op
    }

    pub fn active_profile(&self) -> Option<Uuid> {
        self.active_profile
    }

    /// Otwarcie okna zmiany operatora (Ctrl/Cmd+O). Zamknąć je może tylko wybór.
    pub fn request_operator_change(&mut self) {
        self.operator_pending = true;
    }

    /// Zmiana opcji multi-op w trakcie sesji. Włączenie przy pustym operatorze
    /// wymaga wyboru operatora przed zapisem kolejnego QSO.
    pub fn set_multi_op(&mut self, on: bool) {
        self.multi_op = on;
        if on && self.operator.is_none() {
            self.operator_pending = true;
        }
    }

    pub(crate) fn set_operator(&mut self, operator: Option<String>) {
        self.operator = operator;
        self.operator_pending = false;
    }

    pub(crate) fn set_active_profile(&mut self, id: Option<Uuid>) {
        self.active_profile = id;
    }
}
