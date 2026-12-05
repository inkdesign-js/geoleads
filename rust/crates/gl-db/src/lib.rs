//! Banco local do GeoLeads Pro: um arquivo SQLite com projetos, negócios, leads, contatos,
//! agenda, histórico e decisões da IA.
//!
//! Regras do desenho:
//! - **Negócio separado de lead.** O mesmo lugar em dois projetos é um negócio só
//!   ([`Db::upsert_business`]); o lead é o negócio dentro de um projeto.
//! - **Nada se apaga de verdade.** Projetos, leads e eventos vão para a lixeira
//!   (`deleted_at`) e voltam com `restore_*`, até [`Db::empty_trash`].
//! - **Decisões auditáveis.** Cada resposta do modelo de decisão fica gravada com
//!   probabilidade e versão ([`Db::record_decision`]).
//! - **Backup diário** com `VACUUM INTO`, mantendo as últimas cópias ([`Db::backup`]).
//!
//! ```no_run
//! use gl_db::{Db, NewProject};
//! let db = Db::open("geoleads.db")?;
//! let projeto = db.create_project(&NewProject::new("Padarias Curitiba", "padaria", "Curitiba - PR"))?;
//! let achados = db.search("padaria batel", Some(projeto))?;
//! # Ok::<(), gl_db::Error>(())
//! ```

mod agenda;
mod automation;
mod backup;
mod leads;
mod model;
mod projects;

use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::Connection;

pub use model::*;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("banco: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("arquivo: {0}")]
    Io(#[from] std::io::Error),
    #[error("não encontrado: {0}")]
    NotFound(String),
    #[error(
        "o banco é de uma versão mais nova do app (esquema {found}, este app conhece até {known})"
    )]
    NewerSchema { found: i64, known: i64 },
}

pub type Result<T> = std::result::Result<T, Error>;

/// Migrações em ordem. A posição na lista é a versão (`PRAGMA user_version`).
const MIGRATIONS: &[&str] = &[
    include_str!("migrations/0001_inicial.sql"),
    include_str!("migrations/0002_importacao.sql"),
];

/// Conexão com o banco. Uma por thread; o SQLite em modo WAL deixa ler enquanto outro grava.
pub struct Db {
    conn: Connection,
}

impl Db {
    /// Abre (ou cria) o arquivo e aplica as migrações pendentes.
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let conn = Connection::open(path)?;
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.pragma_update(None, "synchronous", "NORMAL")?;
        Self::setup(conn)
    }

    /// Banco só na memória (testes e prévias).
    pub fn open_in_memory() -> Result<Self> {
        Self::setup(Connection::open_in_memory()?)
    }

    fn setup(mut conn: Connection) -> Result<Self> {
        conn.pragma_update(None, "foreign_keys", "ON")?;
        conn.busy_timeout(std::time::Duration::from_secs(5))?;
        migrate(&mut conn)?;
        Ok(Self { conn })
    }

    /// Versão do esquema aplicada.
    pub fn schema_version(&self) -> Result<i64> {
        Ok(self
            .conn
            .query_row("PRAGMA user_version", [], |r| r.get(0))?)
    }

    /// Acesso cru, para consultas que ainda não têm método próprio.
    pub fn connection(&self) -> &Connection {
        &self.conn
    }
}

fn migrate(conn: &mut Connection) -> Result<()> {
    let current: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
    let known = MIGRATIONS.len() as i64;
    if current > known {
        return Err(Error::NewerSchema {
            found: current,
            known,
        });
    }
    for (index, sql) in MIGRATIONS.iter().enumerate().skip(current as usize) {
        let tx = conn.transaction()?;
        tx.execute_batch(sql)?;
        tx.pragma_update(None, "user_version", index as i64 + 1)?;
        tx.commit()?;
    }
    Ok(())
}

/// Agora, em milissegundos Unix.
pub fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as i64)
}
