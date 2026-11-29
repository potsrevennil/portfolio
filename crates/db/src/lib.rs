//! All SQLite access: the schema, its migrations and every query. Other crates
//! hold no SQL; where their logic needs storage they declare a trait
//! (`prices::PriceStore`, `prices::rates::RateStore`, `portfolio::SplitStore`)
//! and this crate implements it.

pub mod assertions;
pub mod bill_split;
pub mod broker;
pub mod chart;
pub mod check;
pub mod connect;
pub mod coverage;
pub mod events;
pub mod hledger;
pub mod holdings;
pub mod import;
pub mod import_batch;
pub mod import_run;
pub mod journal;
pub mod load;
pub mod market;

pub mod query;
pub mod quotes;
pub mod review;
pub mod series;
pub mod splits;

pub use connect::{connect, init_db, open_db};
// The handles callers pass around, so only this crate depends on sqlx.
pub use sqlx::{SqliteConnection, SqlitePool};
