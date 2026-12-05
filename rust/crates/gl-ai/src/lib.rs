//! IA local do GeoLeads Pro.
//!
//! - **Decisões** ([`questions`]): o d1-2B responde perguntas tipadas (sim/não, escolha, nota)
//!   com probabilidade calibrada, numa passada só, pela API `/v1/systemone` do llama-server.
//!   Cada pergunta tem nome, versão e limite de confiança; abaixo do limite o lead fica
//!   marcado para revisão.
//! - **Rascunhos** ([`drafts`]): o LFM3-1.7B escreve abertura de mensagem, roteiro de ligação e
//!   resumo do lead, sempre para o usuário revisar.
//! - **Sem IA** ([`rules`]): as mesmas perguntas respondidas por regras fixas. A coleta nunca
//!   para por causa da IA: se o modelo falhar, as regras respondem.
//! - **Processo separado** ([`sidecar`]): o llama-server sobe sob demanda e fecha depois de
//!   alguns minutos parado, devolvendo a memória.

#![forbid(unsafe_code)]

pub mod chat;
pub mod drafts;
pub mod models;
pub mod questions;
pub mod rules;
pub mod sidecar;
pub mod systemone;

pub use questions::{Brain, Decision, Fallback, LeadState, Local};
pub use systemone::{Answer, Question, SystemOne};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("IA local: {0}")]
    Http(String),
    #[error("IA local respondeu {status}: {body}")]
    Status { status: u16, body: String },
    #[error("IA local: resposta inesperada: {0}")]
    Protocol(String),
    #[error("não foi possível iniciar o llama-server: {0}")]
    Spawn(String),
    #[error("arquivo: {0}")]
    Io(#[from] std::io::Error),
    #[error("modelo corrompido: esperado {expected}, veio {actual}")]
    Checksum { expected: String, actual: String },
}

impl From<reqwest::Error> for Error {
    fn from(e: reqwest::Error) -> Self {
        Self::Http(e.to_string())
    }
}

pub type Result<T> = std::result::Result<T, Error>;

/// Cliente HTTP local: sem proxy (o servidor é 127.0.0.1) e com tempo limite.
pub(crate) fn local_client(timeout: std::time::Duration) -> reqwest::Client {
    reqwest::Client::builder()
        .no_proxy()
        .timeout(timeout)
        .build()
        .unwrap_or_default()
}
