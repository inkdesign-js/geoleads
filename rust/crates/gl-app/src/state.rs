//! Estado do app: onde ficam banco, modelos e configurações, e os trabalhos em andamento.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use gl_db::Db;
use serde::{Deserialize, Serialize};
use tauri::State;

/// Erro que a interface recebe: sempre uma frase em português.
pub type CmdResult<T> = Result<T, String>;

pub fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}

/// Preferências do usuário, gravadas em `config.json` na pasta de dados.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// Quem assina as mensagens.
    pub nome: String,
    pub empresa: String,
    /// O que o usuário vende, para a IA julgar o encaixe ("sites para restaurantes").
    pub oferta: String,
    /// Caminho do `llama-server` (llama.cpp b11960 ou mais novo). Vazio: IA por regras.
    pub llama_server: String,
    /// Janelas do navegador trabalhando ao mesmo tempo na coleta (1 a 6).
    pub janelas: usize,
    /// Mostrar as janelas do navegador (além do mosaico).
    pub navegador_visivel: bool,
    /// Páginas visitadas por site ao procurar e-mails (1 a 15).
    pub paginas_site: usize,
    /// A coleta para ao gravar este número de leads novos (0: sem limite).
    pub limite_total: usize,
    /// Ticket médio de um cliente fechado, em reais (tela Resultados).
    pub ticket_medio: f64,
    /// Metas do mês: leads, contatos, reuniões e clientes.
    pub metas: Metas,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Metas {
    pub leads: u32,
    pub contatos: u32,
    pub reunioes: u32,
    pub clientes: u32,
}

impl Default for Metas {
    fn default() -> Self {
        Self {
            leads: 1000,
            contatos: 300,
            reunioes: 30,
            clientes: 10,
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            nome: String::new(),
            empresa: String::new(),
            oferta: String::new(),
            llama_server: String::new(),
            janelas: 3,
            navegador_visivel: false,
            paginas_site: 5,
            limite_total: 0,
            ticket_medio: 1200.0,
            metas: Metas::default(),
        }
    }
}

pub struct AppState {
    pub dir: PathBuf,
    pub db_path: PathBuf,
    db: Mutex<Db>,
    config: Mutex<Config>,
    next_job: AtomicU64,
    jobs: Mutex<HashMap<u64, Arc<AtomicBool>>>,
    pub ai: crate::ia::Engines,
}

impl AppState {
    pub fn open(dir: PathBuf) -> Result<Self, Box<dyn std::error::Error>> {
        std::fs::create_dir_all(&dir)?;
        let db_path = dir.join("geoleads.db");
        let db = Db::open(&db_path)?;
        // Cópia de segurança diária antes de qualquer alteração (guarda as 7 últimas).
        let today = jiff::ZonedDateTime::now().date().to_string();
        if let Err(e) = db.backup(dir.join("copias"), &today, 7) {
            tracing::warn!("cópia de segurança falhou: {e}");
        }
        let config = std::fs::read_to_string(dir.join("config.json"))
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        Ok(Self {
            db_path,
            db: Mutex::new(db),
            config: Mutex::new(config),
            next_job: AtomicU64::new(1),
            jobs: Mutex::new(HashMap::new()),
            ai: crate::ia::Engines::default(),
            dir,
        })
    }

    pub fn db(&self) -> MutexGuard<'_, Db> {
        self.db.lock().unwrap_or_else(|p| p.into_inner())
    }

    /// Conexão própria para uma thread de trabalho (o SQLite em WAL aceita várias).
    pub fn open_db(&self) -> CmdResult<Db> {
        Db::open(&self.db_path).map_err(err)
    }

    pub fn config(&self) -> Config {
        self.config
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .clone()
    }

    pub fn models_dir(&self) -> PathBuf {
        self.dir.join("modelos")
    }

    /// llama.cpp baixado pelo app quando não há outro servidor da IA no PC.
    pub fn llama_dir(&self) -> PathBuf {
        self.dir.join("llama")
    }

    /// Chromium embarcado, baixado só quando o PC não tem Chrome nem Edge.
    pub fn browser_dir(&self) -> PathBuf {
        self.dir.join("navegador")
    }

    /// Registra um trabalho longo e devolve o id e a bandeira de parada.
    pub fn start_job(&self) -> (u64, Arc<AtomicBool>) {
        let id = self.next_job.fetch_add(1, Ordering::Relaxed);
        let stop = Arc::new(AtomicBool::new(false));
        self.jobs
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .insert(id, stop.clone());
        (id, stop)
    }

    pub fn finish_job(&self, id: u64) {
        self.jobs
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .remove(&id);
    }

    pub fn stop_job(&self, id: u64) -> bool {
        match self.jobs.lock().unwrap_or_else(|p| p.into_inner()).get(&id) {
            Some(flag) => {
                flag.store(true, Ordering::Relaxed);
                true
            }
            None => false,
        }
    }
}

#[tauri::command]
pub fn config(state: State<'_, AppState>) -> Config {
    state.config()
}

#[tauri::command]
pub fn salvar_config(state: State<'_, AppState>, mut config: Config) -> CmdResult<Config> {
    config.janelas = config.janelas.clamp(1, 6);
    config.paginas_site = config.paginas_site.clamp(1, 15);
    config.ticket_medio = config.ticket_medio.max(0.0);
    let text = serde_json::to_string_pretty(&config).map_err(err)?;
    std::fs::write(state.dir.join("config.json"), text).map_err(err)?;
    *state.config.lock().unwrap_or_else(|p| p.into_inner()) = config.clone();
    state.ai.forget();
    Ok(config)
}
