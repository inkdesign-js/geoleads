//! Enriquecimento dos leads a partir do site da empresa: e-mails (com verificação do domínio),
//! telefones, WhatsApp, redes sociais e CNPJ.

#![forbid(unsafe_code)]

pub mod crawl;
pub mod dns;
pub mod email;
pub mod fetch;
pub mod html;
pub mod site;

pub use crawl::{CrawlOptions, SiteReport, crawl};
pub use dns::DnsVerifier;
pub use email::{Candidate, DomainCheck, DomainVerifier, Quality, Verified, verify_all};
pub use fetch::{FetchOptions, Fetcher};
pub use site::Findings;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("falha HTTP: {0}")]
    Http(String),
    #[error("HTTP {0} em {1}")]
    Status(u16, String),
    #[error("não é HTML: {0}")]
    NotHtml(String),
    #[error("bloqueado pelo robots.txt: {0}")]
    Robots(String),
}
