//! `gl-browser`: o motor de navegador do GeoLeads Pro, escrito do zero sobre o Chrome DevTools
//! Protocol (CDP). Substitui o DrissionPage (Python), sem WebDriver e sem dependência de
//! terceiros para conversar com o navegador.
//!
//! ```no_run
//! # async fn exemplo() -> gl_browser::Result<()> {
//! use gl_browser::{Browser, Options};
//! use std::time::Duration;
//!
//! let browser = Browser::launch(Options::default().headless(true)).await?;
//! let tab = browser.new_tab().await?;
//! let mut maps = tab.listen(&["/maps/preview/place", "tbm=map"]).await?;
//! tab.get("https://www.google.com/maps/search/padaria+curitiba").await?;
//! let cards = tab.wait_for("@role=article", Duration::from_secs(10)).await?;
//! if let Some(pacote) = maps.wait(Duration::from_secs(5)).await {
//!     println!("{} bytes de {}", pacote.body.len(), pacote.url);
//! }
//! # let _ = cards; Ok(()) }
//! ```

mod browser;
mod element;
mod launch;
pub mod locator;
mod network;
mod screencast;
mod tab;
mod transport;

pub use browser::Browser;
pub use element::{Element, Rect};
pub use launch::{LoadMode, Options, find_browser};
pub use locator::Locator;
pub use network::{Cookie, Listener, Packet};
pub use screencast::{Frame, Screencast, ScreencastOptions};
pub use tab::Tab;
pub use transport::{Connection, Event};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("nenhum Chrome, Edge ou Chromium encontrado neste computador")]
    BrowserNotFound,
    #[error("não foi possível abrir o navegador: {0}")]
    Launch(String),
    #[error("não foi possível conectar ao navegador: {0}")]
    Connect(String),
    #[error("a conexão com o navegador foi fechada")]
    Closed,
    #[error("tempo esgotado: {0}")]
    Timeout(String),
    #[error("o navegador recusou o comando ({code}): {message}")]
    Protocol { code: i64, message: String },
    #[error("falha ao abrir a página: {0}")]
    Navigation(String),
    #[error("erro no script da página: {0}")]
    Script(String),
    #[error("elemento não encontrado: {0}")]
    NotFound(String),
}

pub type Result<T> = std::result::Result<T, Error>;
