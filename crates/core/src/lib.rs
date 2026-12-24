//! Rdzeń logu krótkofalarskiego: model domeny, dostęp do danych, migracje i reguły.
//!
//! Ten crate nie zależy od biblioteki UI (design.md, D2). Punktem wejścia jest
//! [`Log`] (tworzenie i otwieranie logu) i [`Logbook`] (reguły ze specyfikacji).

pub mod adif;
pub mod band;
pub mod cabrillo;
pub mod cluster_json;
pub mod contest;
pub mod dxcc;
pub mod entry_messages;
pub mod db;
pub mod error;
pub mod geo;
pub mod log;
pub mod logbook;
pub mod migrate;
pub mod model;
pub mod pg;
pub mod qsl;
pub mod refs;
pub mod segments;
pub mod service;
pub mod session;
pub mod sota;
pub mod spot;
pub mod station_fields;
pub mod store;
pub mod sync;
pub mod time;
pub mod values;
pub mod vucc;
pub mod wsjtx;

#[cfg(test)]
mod schema_tests;

pub use error::{Error, Invalid, Result, field};
pub use log::{Backend, Log, LogInfo, LogLocation};
pub use logbook::{Confirm, DeleteMode, ImportProfile, DxccRecalc, Logbook, PendingUploads, ProfileEdited, QsoEdited};
pub use model::{NewQso, Qso, QsoEdit, QsoProfile, QsoRow};
pub use pg::{PgConfig, PgState, PgTls};
pub use service::{Reply, Request, RequestId, Service};
pub use session::Session;
pub use values::{StationValues, Value};
