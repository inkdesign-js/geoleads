//! Automações do GeoLeads Pro.
//!
//! - [`template`]: mensagens com `[variáveis]` preenchidas com os dados do lead.
//! - [`schedule`]: horários recorrentes ("toda segunda às 9h") sem sintaxe de cron.
//! - [`rule`]: "quando X, se Y, faça Z", gravado em JSON no banco e executado em cima do `gl-db`.

#![forbid(unsafe_code)]

pub mod rule;
pub mod schedule;
pub mod template;

pub use rule::{Action, Condition, Effect, Rule, Trigger};
pub use schedule::{Clock, Schedule};
pub use template::{Rendered, Sender, Vars, render};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Db(#[from] gl_db::Error),
    #[error(transparent)]
    Agenda(#[from] gl_agenda::Error),
    #[error("data ou hora inválida: {0}")]
    Time(#[from] jiff::Error),
    #[error("regra inválida: {0}")]
    Json(#[from] serde_json::Error),
    #[error("{0}")]
    Invalid(String),
}

pub type Result<T> = std::result::Result<T, Error>;
