//! Agenda do vendedor: monta a semana de ligações respeitando o expediente e o horário de
//! funcionamento de cada empresa, registra o resultado da ligação com o próximo passo e
//! exporta para o Google Agenda e o Outlook (.ics).
//!
//! Horários são guardados em milissegundos UTC (como no `gl-db`) e convertidos no fuso do
//! usuário só para decidir "que dia é" e "que horas são".

#![forbid(unsafe_code)]

pub mod hours;
pub mod ics;
pub mod outcome;
pub mod week;

pub use hours::OpenHours;
pub use outcome::{NextStep, Outcome, record_outcome};
pub use week::{CallCandidate, Planned, WorkWeek, plan_calls};

use jiff::tz::TimeZone;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Db(#[from] gl_db::Error),
    #[error("data ou hora inválida: {0}")]
    Time(#[from] jiff::Error),
}

pub type Result<T> = std::result::Result<T, Error>;

/// Fuso padrão do app (Brasília). Sem a base de fusos do sistema, cai para UTC−3 fixo,
/// que é o horário de Brasília desde o fim do horário de verão (2019).
pub fn brasilia() -> TimeZone {
    TimeZone::get("America/Sao_Paulo").unwrap_or_else(|_| TimeZone::fixed(jiff::tz::offset(-3)))
}
