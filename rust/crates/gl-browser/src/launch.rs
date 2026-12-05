//! Acha o Chrome ou o Edge instalado e o abre com a porta de depuração.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use tokio::process::{Child, Command};

use crate::{Error, Result};

/// Como a página espera ao navegar (mesmos modos do motor anterior).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LoadMode {
    /// Espera o evento `load` (imagens e scripts incluídos).
    Normal,
    /// Espera o DOM pronto (`DOMContentLoaded`). Padrão: o Maps já entrega os dados aqui.
    #[default]
    Eager,
    /// Não espera nada: a navegação só é disparada.
    None,
}

/// Opções de abertura do navegador.
#[derive(Debug, Clone)]
pub struct Options {
    /// Caminho do executável; vazio = procura Chrome, Edge ou Chromium instalados.
    pub browser_path: Option<PathBuf>,
    /// Perfil do navegador; vazio = perfil temporário, apagado ao fechar.
    pub user_data_dir: Option<PathBuf>,
    pub headless: bool,
    pub width: u32,
    pub height: u32,
    pub language: String,
    pub proxy: Option<String>,
    pub no_images: bool,
    pub load_mode: LoadMode,
    /// Argumentos extras passados ao navegador.
    pub args: Vec<String>,
    /// Quanto esperar o navegador abrir. A primeira abertura num PC lento (ou com antivírus
    /// conferindo o executável) passa fácil de 20 s.
    pub launch_timeout: Duration,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            browser_path: None,
            user_data_dir: None,
            headless: true,
            width: 1366,
            height: 755,
            language: "pt-BR".into(),
            proxy: None,
            no_images: false,
            load_mode: LoadMode::Eager,
            args: Vec::new(),
            launch_timeout: Duration::from_secs(60),
        }
    }
}

impl Options {
    pub fn launch_timeout(mut self, timeout: Duration) -> Self {
        self.launch_timeout = timeout;
        self
    }
    pub fn headless(mut self, on: bool) -> Self {
        self.headless = on;
        self
    }
    pub fn browser_path(mut self, path: impl Into<PathBuf>) -> Self {
        self.browser_path = Some(path.into());
        self
    }
    pub fn user_data_dir(mut self, path: impl Into<PathBuf>) -> Self {
        self.user_data_dir = Some(path.into());
        self
    }
    pub fn size(mut self, width: u32, height: u32) -> Self {
        self.width = width.clamp(320, 3840);
        self.height = height.clamp(240, 2160);
        self
    }
    pub fn load_mode(mut self, mode: LoadMode) -> Self {
        self.load_mode = mode;
        self
    }
    pub fn arg(mut self, arg: impl Into<String>) -> Self {
        self.args.push(arg.into());
        self
    }
}

/// Executáveis conhecidos, na ordem de preferência. `GL_BROWSER_PATH` vence todos.
pub fn find_browser() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("GL_BROWSER_PATH").map(PathBuf::from)
        && p.is_file()
    {
        return Some(p);
    }
    let mut candidates: Vec<PathBuf> = Vec::new();
    if cfg!(windows) {
        for base in ["ProgramFiles", "ProgramFiles(x86)", "LOCALAPPDATA"] {
            if let Some(root) = std::env::var_os(base).map(PathBuf::from) {
                candidates.push(root.join(r"Google\Chrome\Application\chrome.exe"));
                candidates.push(root.join(r"Microsoft\Edge\Application\msedge.exe"));
            }
        }
    } else if cfg!(target_os = "macos") {
        candidates.push("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome".into());
        candidates.push("/Applications/Microsoft Edge.app/Contents/MacOS/Microsoft Edge".into());
        candidates.push("/Applications/Chromium.app/Contents/MacOS/Chromium".into());
    } else {
        for name in [
            "google-chrome",
            "google-chrome-stable",
            "chromium",
            "chromium-browser",
            "microsoft-edge",
        ] {
            for dir in ["/usr/bin", "/usr/local/bin", "/snap/bin"] {
                candidates.push(Path::new(dir).join(name));
            }
        }
        candidates.push("/opt/pw-browsers/chromium".into());
    }
    candidates.into_iter().find(|p| p.is_file())
}

/// Processo do navegador em execução e o endereço WebSocket do CDP.
pub(crate) struct Launched {
    pub child: Child,
    pub ws_url: String,
    pub temp_profile: Option<tempfile::TempDir>,
}

pub(crate) async fn launch(opts: &Options) -> Result<Launched> {
    let exe = opts
        .browser_path
        .clone()
        .or_else(find_browser)
        .ok_or(Error::BrowserNotFound)?;
    let (profile, temp_profile) = match &opts.user_data_dir {
        Some(p) => {
            std::fs::create_dir_all(p).map_err(|e| Error::Launch(e.to_string()))?;
            (p.clone(), None)
        }
        None => {
            let t = tempfile::Builder::new()
                .prefix("geoleads-perfil-")
                .tempdir()
                .map_err(|e| Error::Launch(e.to_string()))?;
            (t.path().to_path_buf(), Some(t))
        }
    };
    // Uma porta antiga no perfil faria a leitura abaixo apontar para um navegador fechado.
    let port_file = profile.join("DevToolsActivePort");
    let _ = std::fs::remove_file(&port_file);

    let mut cmd = Command::new(&exe);
    cmd.arg("--remote-debugging-port=0")
        .arg(format!("--user-data-dir={}", profile.display()))
        .arg("--no-first-run")
        .arg("--no-default-browser-check")
        .arg("--disable-dev-shm-usage")
        .arg("--mute-audio")
        .arg(format!("--lang={}", opts.language))
        .arg(format!("--window-size={},{}", opts.width, opts.height));
    if opts.headless {
        cmd.arg("--headless=new");
    }
    if opts.no_images {
        cmd.arg("--blink-settings=imagesEnabled=false");
    }
    if let Some(proxy) = &opts.proxy {
        cmd.arg(format!("--proxy-server={proxy}"));
    }
    // Rodando como root (contêineres, CI) o Chromium exige --no-sandbox.
    #[cfg(unix)]
    if std::env::var("USER").as_deref() == Ok("root") || std::env::var_os("GL_NO_SANDBOX").is_some()
    {
        cmd.arg("--no-sandbox");
    }
    cmd.args(&opts.args).arg("about:blank");
    cmd.stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .kill_on_drop(true);
    let mut child = cmd
        .spawn()
        .map_err(|e| Error::Launch(format!("{}: {e}", exe.display())))?;

    // O navegador grava "porta\ncaminho" nesse arquivo quando o CDP está pronto.
    let deadline = Instant::now() + opts.launch_timeout;
    loop {
        if let Ok(text) = std::fs::read_to_string(&port_file) {
            let mut lines = text.lines();
            if let (Some(port), Some(path)) = (lines.next(), lines.next())
                && !port.trim().is_empty()
            {
                return Ok(Launched {
                    child,
                    ws_url: format!("ws://127.0.0.1:{}{}", port.trim(), path.trim()),
                    temp_profile,
                });
            }
        }
        if let Ok(Some(status)) = child.try_wait() {
            return Err(Error::Launch(format!(
                "o navegador fechou ao abrir ({status})"
            )));
        }
        if Instant::now() > deadline {
            let _ = child.kill().await;
            return Err(Error::Launch(format!(
                "o navegador não abriu a porta de depuração em {} s",
                opts.launch_timeout.as_secs()
            )));
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}
