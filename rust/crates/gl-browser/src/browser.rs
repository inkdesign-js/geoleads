//! O navegador: um processo, uma conexão CDP e quantas abas forem precisas.

use serde_json::{Value, json};
use tokio::process::Child;
use tokio::sync::Mutex;

use crate::Result;
use crate::launch::{self, LoadMode, Options};
use crate::tab::Tab;
use crate::transport::Connection;

pub struct Browser {
    conn: Connection,
    child: Mutex<Option<Child>>,
    opts: Options,
    // Mantido vivo até o navegador fechar: o perfil temporário é apagado no Drop.
    _temp_profile: Option<tempfile::TempDir>,
}

impl Browser {
    /// Abre um navegador novo com as opções dadas.
    pub async fn launch(opts: Options) -> Result<Self> {
        let launched = launch::launch(&opts).await?;
        let conn = Connection::connect(&launched.ws_url).await?;
        Ok(Self {
            conn,
            child: Mutex::new(Some(launched.child)),
            opts,
            _temp_profile: launched.temp_profile,
        })
    }

    /// Conecta a um navegador já aberto (endereço `ws://…/devtools/browser/…`).
    pub async fn connect(ws_url: &str, load_mode: LoadMode) -> Result<Self> {
        let conn = Connection::connect(ws_url).await?;
        let opts = Options {
            load_mode,
            headless: false,
            ..Options::default()
        };
        Ok(Self {
            conn,
            child: Mutex::new(None),
            opts,
            _temp_profile: None,
        })
    }

    pub fn connection(&self) -> &Connection {
        &self.conn
    }

    /// Versão do navegador (`product`, `userAgent`…).
    pub async fn version(&self) -> Result<Value> {
        self.conn.call(None, "Browser.getVersion", json!({})).await
    }

    /// Nova aba, já preparada: localizadores instalados e, sem janela, viewport e user agent de
    /// navegador comum (sem "HeadlessChrome").
    pub async fn new_tab(&self) -> Result<Tab> {
        let created = self
            .conn
            .call(None, "Target.createTarget", json!({ "url": "about:blank" }))
            .await?;
        let target_id = created["targetId"].as_str().unwrap_or_default().to_string();
        let tab = Tab::attach(self.conn.clone(), target_id, self.opts.load_mode).await?;
        if self.opts.headless {
            let version = self.version().await.unwrap_or(Value::Null);
            let ua = version["userAgent"]
                .as_str()
                .unwrap_or("")
                .replace("HeadlessChrome/", "Chrome/");
            if !ua.is_empty() {
                let lang = &self.opts.language;
                let accept = if lang.to_lowercase().starts_with("pt") {
                    format!("{lang},pt;q=0.9,en-US;q=0.8,en;q=0.7")
                } else {
                    format!("{lang},en-US;q=0.8,en;q=0.7")
                };
                tab.set_user_agent(&ua, &accept).await?;
            }
            tab.cdp(
                "Emulation.setDeviceMetricsOverride",
                json!({ "width": self.opts.width, "height": self.opts.height, "deviceScaleFactor": 1, "mobile": false }),
            )
            .await?;
        }
        Ok(tab)
    }

    /// Fecha o navegador e espera o processo terminar.
    pub async fn close(&self) -> Result<()> {
        let _ = self.conn.call(None, "Browser.close", json!({})).await;
        if let Some(mut child) = self.child.lock().await.take() {
            let wait = tokio::time::timeout(std::time::Duration::from_secs(5), child.wait()).await;
            if wait.is_err() {
                let _ = child.kill().await;
            }
        }
        Ok(())
    }
}
