//! O llama-server como processo separado: sobe sob demanda, espera ficar pronto, fecha
//! depois de um tempo parado. Uma falha no modelo derruba só esse processo, nunca o app.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use tokio::process::{Child, Command};
use tokio::sync::Mutex;
use tracing::{info, warn};

/// Como iniciar o servidor. Em `args` e `env`, `{port}` vira a porta escolhida.
#[derive(Debug, Clone)]
pub struct ServerConfig {
    pub program: PathBuf,
    pub args: Vec<String>,
    pub env: Vec<(String, String)>,
    /// Fecha depois desse tempo sem uso.
    pub idle: Duration,
    /// Quanto esperar o modelo carregar.
    pub startup: Duration,
    /// Arquivo que recebe a saída do servidor (refeito a cada partida). Sem ele, uma falha ao
    /// iniciar não deixa rastro nenhum (teste no Windows, 12/2026).
    pub log: Option<PathBuf>,
}

impl ServerConfig {
    pub fn with_log(mut self, path: impl Into<PathBuf>) -> Self {
        self.log = Some(path.into());
        self
    }

    /// Últimas linhas do log, para a mensagem de erro.
    fn log_tail(&self) -> String {
        let Some(text) = self.log.as_ref().and_then(|p| std::fs::read(p).ok()) else {
            return String::new();
        };
        let text = String::from_utf8_lossy(&text);
        let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
        let tail = lines[lines.len().saturating_sub(4)..].join(" | ");
        if tail.is_empty() {
            String::new()
        } else {
            format!(" — {tail}")
        }
    }
}

impl ServerConfig {
    /// llama-server para o d1 (decisões): lote grande, porque a pergunta é lida de uma vez.
    pub fn decisions(program: impl Into<PathBuf>, model: impl Into<PathBuf>) -> Self {
        Self::llama(program, model, &["-b", "8192", "-ub", "8192", "-c", "8192"])
    }

    /// llama-server para o LFM3 (rascunhos).
    pub fn drafts(program: impl Into<PathBuf>, model: impl Into<PathBuf>) -> Self {
        Self::llama(
            program,
            model,
            &[
                "-c",
                "4096",
                "--temp",
                "0.1",
                "--top-k",
                "50",
                "--repeat-penalty",
                "1.1",
            ],
        )
    }

    fn llama(program: impl Into<PathBuf>, model: impl Into<PathBuf>, extra: &[&str]) -> Self {
        let model: PathBuf = model.into();
        let mut args: Vec<String> = vec![
            "-m".into(),
            model.to_string_lossy().into_owned(),
            "--host".into(),
            "127.0.0.1".into(),
            "--port".into(),
            "{port}".into(),
            "--no-webui".into(),
        ];
        args.extend(extra.iter().map(|s| s.to_string()));
        Self {
            program: program.into(),
            args,
            env: Vec::new(),
            idle: Duration::from_secs(5 * 60),
            startup: Duration::from_secs(120),
            log: None,
        }
    }
}

struct Running {
    child: Child,
    base: String,
    last_used: Instant,
}

/// Um llama-server gerenciado.
pub struct Sidecar {
    config: ServerConfig,
    state: Mutex<Option<Running>>,
    client: reqwest::Client,
}

fn free_port() -> std::io::Result<u16> {
    Ok(std::net::TcpListener::bind("127.0.0.1:0")?
        .local_addr()?
        .port())
}

impl Sidecar {
    pub fn new(config: ServerConfig) -> Arc<Self> {
        Arc::new(Self {
            config,
            state: Mutex::new(None),
            client: crate::local_client(Duration::from_secs(2)),
        })
    }

    /// Endereço do servidor pronto, subindo-o se preciso. Marca o uso (adia o desligamento).
    pub async fn base_url(&self) -> crate::Result<String> {
        let mut state = self.state.lock().await;
        if let Some(r) = state.as_mut() {
            match r.child.try_wait() {
                Ok(None) => {
                    r.last_used = Instant::now();
                    return Ok(r.base.clone());
                }
                Ok(Some(status)) => warn!("llama-server saiu ({status}); reiniciando"),
                Err(e) => warn!("llama-server inacessível ({e}); reiniciando"),
            }
            *state = None;
        }
        let running = self.start().await?;
        let base = running.base.clone();
        *state = Some(running);
        Ok(base)
    }

    async fn start(&self) -> crate::Result<Running> {
        let port = free_port()?.to_string();
        let fill = |s: &String| s.replace("{port}", &port);
        let mut cmd = Command::new(&self.config.program);
        let (out, err) = match self
            .config
            .log
            .as_ref()
            .and_then(|p| std::fs::File::create(p).ok())
        {
            Some(f) => match f.try_clone() {
                Ok(f2) => (std::process::Stdio::from(f), std::process::Stdio::from(f2)),
                Err(_) => (std::process::Stdio::from(f), std::process::Stdio::null()),
            },
            None => (std::process::Stdio::null(), std::process::Stdio::null()),
        };
        cmd.args(self.config.args.iter().map(fill))
            .envs(self.config.env.iter().map(|(k, v)| (k.clone(), fill(v))))
            .stdin(std::process::Stdio::null())
            .stdout(out)
            .stderr(err)
            .kill_on_drop(true);
        #[cfg(windows)]
        {
            // Sem janela de console piscando no Windows.
            cmd.creation_flags(0x0800_0000);
        }
        let mut child = cmd
            .spawn()
            .map_err(|e| crate::Error::Spawn(format!("{}: {e}", self.config.program.display())))?;
        let base = format!("http://127.0.0.1:{port}");
        let deadline = Instant::now() + self.config.startup;
        loop {
            if let Ok(Some(status)) = child.try_wait() {
                return Err(crate::Error::Spawn(format!(
                    "o processo terminou ao iniciar ({status}){}",
                    self.config.log_tail()
                )));
            }
            // /health responde 503 enquanto o modelo carrega e 200 quando está pronto.
            if let Ok(r) = self.client.get(format!("{base}/health")).send().await
                && r.status().is_success()
            {
                info!("llama-server pronto em {base}");
                return Ok(Running {
                    child,
                    base,
                    last_used: Instant::now(),
                });
            }
            if Instant::now() >= deadline {
                let _ = child.kill().await;
                return Err(crate::Error::Spawn(format!(
                    "o modelo não ficou pronto a tempo{}",
                    self.config.log_tail()
                )));
            }
            tokio::time::sleep(Duration::from_millis(250)).await;
        }
    }

    pub async fn is_running(&self) -> bool {
        self.state.lock().await.is_some()
    }

    /// Fecha o servidor agora (devolve a memória).
    pub async fn stop(&self) {
        if let Some(mut r) = self.state.lock().await.take() {
            let _ = r.child.kill().await;
            info!("llama-server fechado");
        }
    }

    /// Fecha se passou do tempo sem uso. Devolve `true` se fechou.
    pub async fn reap_idle(&self) -> bool {
        let idle = {
            let state = self.state.lock().await;
            state
                .as_ref()
                .is_some_and(|r| r.last_used.elapsed() >= self.config.idle)
        };
        if idle {
            self.stop().await;
        }
        idle
    }

    /// Tarefa que confere a ociosidade a cada `every` até o sidecar ser solto.
    pub fn spawn_reaper(self: &Arc<Self>, every: Duration) -> tokio::task::JoinHandle<()> {
        let weak = Arc::downgrade(self);
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(every).await;
                let Some(me) = weak.upgrade() else { break };
                me.reap_idle().await;
            }
        })
    }
}
