//! Coleta do Google Maps em cima do motor próprio ([`gl_browser`]).
//!
//! O caminho principal não lê HTML: a aba escuta as respostas JSON que o próprio Maps pede
//! (`tbm=map` na lista, `/maps/preview/place` na ficha) e o [`gl_core::maps::parser`] as
//! interpreta. O HTML só serve para reconhecer bloqueio (CAPTCHA, consentimento) e para achar
//! links de fichas quando a lista não chegou em JSON.
//!
//! ```no_run
//! # async fn exemplo() -> Result<(), gl_collect::Error> {
//! use gl_browser::{Browser, Options};
//! use gl_collect::{Collector, Flow, Progress, Search};
//! let browser = Browser::launch(Options::default()).await?;
//! let mut collector = Collector::new(browser.new_tab().await?).await?;
//! let search = Search::new("padaria", "Batel, Curitiba - PR");
//! let totals = collector
//!     .run(&search, |p| {
//!         if let Progress::Place(found) = p {
//!             println!("{}", found.place.name);
//!         }
//!         Flow::Continue
//!     })
//!     .await?;
//! println!("{} lugares", totals.places);
//! # Ok(()) }
//! ```

mod collector;
pub mod query;
pub mod scripts;
mod sink;

pub use collector::{Collector, CollectorOptions};
pub use gl_core::maps::challenge::Challenge;
pub use sink::DbSink;

use gl_core::maps::Place;
use gl_core::maps::grid::Cell;
use serde::{Deserialize, Serialize};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Browser(#[from] gl_browser::Error),
    #[error(transparent)]
    Db(#[from] gl_db::Error),
    #[error("o Google pediu verificação ({0:?}); a coleta parou para não piorar o bloqueio")]
    Blocked(Challenge),
}

pub type Result<T> = std::result::Result<T, Error>;

/// Grade de buscas: divide a área em células menores para passar do limite de ~120 resultados
/// que o Maps mostra por busca.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Grid {
    pub center: Cell,
    pub max_cells: usize,
    pub cell_zoom: u8,
}

/// O que buscar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Search {
    pub keyword: String,
    pub location: String,
    pub language: String,
    pub grid: Option<Grid>,
    /// Para depois de tantos lugares aceitos (0 = sem limite).
    pub max_places: usize,
    /// Descarta lugares cuja categoria não é a buscada (ex.: administradora numa busca por condomínios).
    pub strict_category: bool,
    /// Áreas exatas a varrer, nesta ordem (vale mais que `grid`). É como o app reparte uma busca
    /// entre as janelas do mosaico: cada janela recebe uma parte da grade da cidade.
    #[serde(default)]
    pub cells: Option<Vec<Cell>>,
}

impl Search {
    pub fn new(keyword: &str, location: &str) -> Self {
        Self {
            keyword: keyword.into(),
            location: location.into(),
            language: "pt-BR".into(),
            grid: None,
            max_places: 0,
            strict_category: true,
            cells: None,
        }
    }

    pub fn grid(mut self, grid: Grid) -> Self {
        self.grid = Some(grid);
        self
    }

    pub fn cells(mut self, cells: Vec<Cell>) -> Self {
        self.cells = Some(cells);
        self
    }

    pub fn max_places(mut self, max: usize) -> Self {
        self.max_places = max;
        self
    }
}

/// Um lugar novo encontrado na coleta.
#[derive(Debug, Clone)]
pub struct Found {
    pub place: Place,
    /// Endereço da ficha no Maps.
    pub maps_url: String,
    /// Ordem em que apareceu (1, 2, 3…), somando todas as células.
    pub position: usize,
    /// A categoria bate com a busca? `None` quando não dá para dizer.
    pub category_matches: Option<bool>,
}

/// Por que um lugar ficou de fora.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkipReason {
    OtherCategory,
    ServiceProvider,
    PermanentlyClosed,
}

/// Eventos da coleta, na ordem em que acontecem: a interface mostra o andamento com eles.
#[derive(Debug, Clone)]
pub enum Progress {
    CellStarted {
        index: usize,
        total: usize,
        url: String,
    },
    Place(Box<Found>),
    Skipped {
        name: String,
        reason: SkipReason,
    },
    /// A lista desceu mais uma vez (`new` lugares novos nesta rolagem).
    Scrolled {
        scrolls: usize,
        new: usize,
    },
    CellFinished {
        index: usize,
        places: usize,
        reached_end: bool,
    },
}

/// Resposta do chamador a cada evento: seguir ou parar já.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Flow {
    Continue,
    Stop,
}

/// Contadores da coleta inteira.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Totals {
    pub cells: usize,
    /// Lugares aceitos (sem repetição).
    pub places: usize,
    pub skipped: usize,
    /// Repetidos entre células ou rolagens.
    pub duplicates: usize,
    pub scrolls: usize,
    pub stopped: bool,
}
