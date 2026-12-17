//! Reguły ze specyfikacji: Profile QSO, zapis QSO, dziedziczenie i operator.
//!
//! [`Logbook`] łączy otwarty log z sesją tej kopii programu. UI wywołuje tylko te metody.

use uuid::Uuid;

use crate::error::{Error, Result};
use crate::log::{Log, LogInfo};
use crate::model::{NewQso, Qso, QsoProfile, QsoRecord, new_id};
use crate::session::Session;
use crate::station_fields::by_column;
use crate::store::{OperatorRepository, ProfileRepository, QsoRepository};
use crate::time::now_utc;
use crate::values::{StationValues, Value};

/// Potwierdzenie operacji, która zmienia powiązane QSO.
///
/// Wywołanie z [`Confirm::No`] kończy się [`Error::NeedsConfirmation`] z liczbą QSO,
/// których dotyczy zmiana. Po potwierdzeniu przez użytkownika ponawiamy je z
/// [`Confirm::Yes`] i tą samą liczbą. Jeśli liczba w międzyczasie się zmieniła,
/// rdzeń prosi o potwierdzenie ponownie.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Confirm {
    No,
    Yes { affected: u64 },
}

/// Ścieżka usuwania Profilu QSO (design.md, D5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeleteMode {
    /// Profil razem z powiązanymi QSO.
    WithQsos,
    /// Profil bez QSO: QSO dostają na stałe wartości efektywne i tracą powiązanie.
    KeepQsos,
}

fn check_confirm(affected: u64, confirm: Confirm) -> Result<()> {
    match confirm {
        _ if affected == 0 => Ok(()),
        Confirm::Yes { affected: a } if a == affected => Ok(()),
        _ => Err(Error::NeedsConfirmation { affected }),
    }
}

fn required(value: &str, field: &'static str, upper: bool) -> Result<String> {
    let v = value.trim();
    if v.is_empty() {
        return Err(Error::Validation { field, message: "pole jest wymagane" });
    }
    Ok(if upper { v.to_uppercase() } else { v.to_owned() })
}

fn optional(value: Option<&str>, upper: bool) -> Option<String> {
    value.map(str::trim).filter(|v| !v.is_empty()).map(|v| if upper { v.to_uppercase() } else { v.to_owned() })
}

fn validate_profile(name: &str, station: &StationValues) -> Result<String> {
    let name = required(name, "Nazwa", false)?;
    if station.text("station_call").is_none() {
        return Err(Error::Validation { field: "Znak stacji", message: "pole jest wymagane" });
    }
    Ok(name)
}

fn validate_qso(q: NewQso) -> Result<NewQso> {
    let call = required(&q.call, "Znak korespondenta", true)?;
    let band = optional(q.band.as_deref(), true);
    if q.freq_hz.is_some_and(|f| f <= 0) {
        return Err(Error::Validation { field: "Częstotliwość", message: "musi być większa od zera" });
    }
    if q.freq_hz.is_none() && band.is_none() {
        return Err(Error::Validation { field: "Pasmo lub częstotliwość", message: "pole jest wymagane" });
    }
    let mode = required(&q.mode, "Emisja", true)?;
    Ok(NewQso {
        call,
        freq_hz: q.freq_hz,
        band,
        mode,
        rst_sent: optional(q.rst_sent.as_deref(), true),
        rst_rcvd: optional(q.rst_rcvd.as_deref(), true),
        overrides: q.overrides,
    })
}

/// Otwarty log z sesją tej kopii programu.
#[derive(Debug)]
pub struct Logbook {
    log: Log,
    session: Session,
}

impl Logbook {
    /// Rozpoczyna sesję na logu. `multi_op` to ustawienie tej kopii programu.
    pub fn new(log: Log, multi_op: bool) -> Self {
        Self { log, session: Session::start(multi_op) }
    }

    pub fn info(&self) -> &LogInfo {
        self.log.info()
    }

    pub fn session(&self) -> &Session {
        &self.session
    }

    /// Zamyka log.
    pub async fn close(self) {
        self.log.close().await;
    }

    // ---- Profile QSO ----------------------------------------------------

    pub async fn create_profile(&self, name: &str, station: StationValues) -> Result<QsoProfile> {
        let name = validate_profile(name, &station)?;
        let p = QsoProfile { id: new_id(), name, locked: false, station };
        self.log.store().insert_profile(&p).await?;
        Ok(p)
    }

    pub async fn profiles(&self) -> Result<Vec<QsoProfile>> {
        self.log.store().list_profiles().await
    }

    pub async fn profile(&self, id: Uuid) -> Result<QsoProfile> {
        self.log.store().get_profile(id).await?.ok_or(Error::ProfileNotFound)
    }

    /// Zmienia nazwę i pola stacji profilu. Gdy zmiana dotyczy QSO, które dziedziczą
    /// zmieniane pola, wymaga potwierdzenia. Zwraca liczbę tych QSO.
    pub async fn edit_profile(&self, id: Uuid, name: &str, station: StationValues, confirm: Confirm) -> Result<u64> {
        let current = self.profile(id).await?;
        if current.locked {
            return Err(Error::ProfileLocked);
        }
        let name = validate_profile(name, &station)?;
        let changed = current.station.changed_columns(&station);
        let affected = self.log.store().count_qsos_inheriting(id, &changed).await?;
        check_confirm(affected, confirm)?;
        let updated = QsoProfile { id, name, locked: false, station };
        if !self.log.store().update_profile(&updated).await? {
            // Profil zablokowano albo usunięto w międzyczasie (np. w innej kopii programu).
            return Err(self.profile(id).await.map_or(Error::ProfileNotFound, |_| Error::ProfileLocked));
        }
        Ok(affected)
    }

    /// Usuwa nadpisania pól stacji we wszystkich QSO profilu, po potwierdzeniu.
    /// Zwraca liczbę zmienionych QSO.
    pub async fn restore_profile_data(&self, id: Uuid, confirm: Confirm) -> Result<u64> {
        if self.profile(id).await?.locked {
            return Err(Error::ProfileLocked);
        }
        let affected = self.log.store().count_qsos_with_overrides(id).await?;
        check_confirm(affected, confirm)?;
        self.log.store().clear_overrides(id).await
    }

    /// Zakłada albo zdejmuje blokadę profilu.
    pub async fn set_profile_locked(&self, id: Uuid, locked: bool) -> Result<()> {
        if self.log.store().set_profile_locked(id, locked).await? { Ok(()) } else { Err(Error::ProfileNotFound) }
    }

    /// Liczba QSO powiązanych z profilem (do ostrzeżeń w UI).
    pub async fn profile_qso_count(&self, id: Uuid) -> Result<u64> {
        self.log.store().count_profile_qsos(id).await
    }

    /// Usuwa profil wybraną ścieżką. Usunięcie razem z QSO wymaga potwierdzenia
    /// liczby usuwanych QSO. Usunięty aktywny profil przestaje być aktywny.
    /// Zwraca liczbę usuniętych albo zachowanych QSO.
    pub async fn delete_profile(&mut self, id: Uuid, mode: DeleteMode, confirm: Confirm) -> Result<u64> {
        if self.profile(id).await?.locked {
            return Err(Error::ProfileLocked);
        }
        let store = self.log.store();
        let n = match mode {
            DeleteMode::WithQsos => {
                check_confirm(store.count_profile_qsos(id).await?, confirm)?;
                store.delete_profile_with_qsos(id).await?
            }
            DeleteMode::KeepQsos => store.delete_profile_keep_qsos(id).await?,
        };
        if self.session.active_profile() == Some(id) {
            self.session.set_active_profile(None);
        }
        Ok(n)
    }

    /// Ustawia aktywny Profil QSO. Nie zmienia operatora sesji.
    pub async fn set_active_profile(&mut self, id: Uuid) -> Result<()> {
        self.profile(id).await?;
        self.session.set_active_profile(Some(id));
        Ok(())
    }

    // ---- QSO --------------------------------------------------------------

    /// Zapisuje QSO z czasem UTC chwili zapisu, aktywnym Profilem QSO i operatorem sesji.
    pub async fn save_qso(&self, qso: NewQso) -> Result<Qso> {
        if self.session.operator_pending() {
            return Err(Error::OperatorNotChosen);
        }
        let profile_id = self.session.active_profile().ok_or(Error::NoActiveProfile)?;
        let record = QsoRecord {
            id: new_id(),
            profile_id: Some(profile_id),
            qso_time: now_utc(),
            operator: self.session.operator().map(str::to_owned),
            qso: validate_qso(qso)?,
        };
        self.log.store().insert_qso(&record).await?;
        self.qso(record.id).await
    }

    pub async fn qso(&self, id: Uuid) -> Result<Qso> {
        self.log.store().get_qso(id).await?.ok_or(Error::QsoNotFound)
    }

    /// Wszystkie QSO logu, od najstarszego.
    pub async fn qsos(&self) -> Result<Vec<Qso>> {
        self.log.store().list_qsos().await
    }

    /// Nadpisuje pole stacji w jednym QSO. Pusta wartość tekstowa cofa nadpisanie.
    pub async fn set_qso_override(&self, id: Uuid, column: &str, value: impl Into<Value>) -> Result<Qso> {
        let mut v = StationValues::new();
        v.set(column, value)?;
        let field = by_column(column).ok_or_else(|| Error::UnknownField(column.to_owned()))?;
        match v.get(field.column).cloned() {
            Some(value) => self.write_override(id, field.column, Some(value)).await,
            None => self.clear_qso_override(id, column).await,
        }
    }

    /// Cofa nadpisanie pola w jednym QSO, tak że pole znów dziedziczy wartość z profilu.
    pub async fn clear_qso_override(&self, id: Uuid, column: &str) -> Result<Qso> {
        let field = by_column(column).ok_or_else(|| Error::UnknownField(column.to_owned()))?;
        if self.qso(id).await?.profile_id.is_none() {
            // Bez profilu pole straciłoby wartość zamiast ją odziedziczyć.
            return Err(Error::Validation { field: field.label, message: "QSO nie jest powiązane z Profilem QSO" });
        }
        self.write_override(id, field.column, None).await
    }

    async fn write_override(&self, id: Uuid, column: &'static str, value: Option<Value>) -> Result<Qso> {
        if !self.log.store().set_qso_override(id, column, value).await? {
            return Err(Error::QsoNotFound);
        }
        self.qso(id).await
    }

    // ---- Operator -----------------------------------------------------------

    /// Otwarcie okna zmiany operatora (Ctrl/Cmd+O).
    pub fn request_operator_change(&mut self) {
        self.session.request_operator_change();
    }

    /// Jawny wybór operatora w oknie zmiany operatora. `None` to „brak operatora”,
    /// dozwolony tylko bez multi-op. Nowy znak trafia na listę znanych operatorów.
    pub async fn choose_operator(&mut self, call: Option<&str>) -> Result<()> {
        let call = match call {
            Some(c) => Some(required(c, "Operator", true)?),
            None if self.session.allows_no_operator() => None,
            None => return Err(Error::OperatorRequired),
        };
        if let Some(c) = &call {
            self.log.store().add_operator(c).await?;
        }
        self.session.set_operator(call);
        Ok(())
    }

    /// Znani operatorzy logu.
    pub async fn known_operators(&self) -> Result<Vec<String>> {
        self.log.store().list_operators().await
    }

    /// Zmiana opcji multi-op tej kopii programu w trakcie sesji.
    pub fn set_multi_op(&mut self, on: bool) {
        self.session.set_multi_op(on);
    }
}
