//! Uma aba: navegar, rodar scripts, localizar elementos, escutar a rede e transmitir a tela.

use std::time::{Duration, Instant};

use base64::Engine;
use serde_json::{Value, json};

use crate::element::Element;
use crate::launch::LoadMode;
use crate::locator::{FINDER_JS, Locator};
use crate::network::{self, Cookie, Listener};
use crate::screencast::{Screencast, ScreencastOptions};
use crate::transport::Connection;
use crate::{Error, Result};

#[derive(Clone)]
pub struct Tab {
    conn: Connection,
    session: String,
    target_id: String,
    load_mode: LoadMode,
    nav_timeout: Duration,
}

impl Tab {
    pub(crate) async fn attach(
        conn: Connection,
        target_id: String,
        load_mode: LoadMode,
    ) -> Result<Self> {
        let attached = conn
            .call(
                None,
                "Target.attachToTarget",
                json!({ "targetId": target_id, "flatten": true }),
            )
            .await?;
        let session = attached["sessionId"]
            .as_str()
            .unwrap_or_default()
            .to_string();
        let tab = Self {
            conn,
            session,
            target_id,
            load_mode,
            nav_timeout: Duration::from_secs(60),
        };
        tab.cdp("Page.enable", json!({})).await?;
        tab.cdp("Runtime.enable", json!({})).await?;
        tab.add_init_script(FINDER_JS).await?;
        Ok(tab)
    }

    pub fn session_id(&self) -> &str {
        &self.session
    }

    pub fn target_id(&self) -> &str {
        &self.target_id
    }

    pub(crate) fn conn(&self) -> &Connection {
        &self.conn
    }

    /// Tempo máximo de uma navegação (padrão 60 s).
    pub fn set_navigation_timeout(&mut self, timeout: Duration) {
        self.nav_timeout = timeout;
    }

    /// Comando CDP cru, nesta aba.
    pub async fn cdp(&self, method: &str, params: Value) -> Result<Value> {
        self.conn.call(Some(&self.session), method, params).await
    }

    /// Abre a URL e espera conforme o modo de carga da aba.
    pub async fn get(&self, url: &str) -> Result<()> {
        let wanted = match self.load_mode {
            LoadMode::Normal => Some("Page.loadEventFired"),
            LoadMode::Eager => Some("Page.domContentEventFired"),
            LoadMode::None => None,
        };
        // Assina antes de navegar para não perder o evento numa página rápida.
        let mut events = self.conn.subscribe();
        let nav = self.cdp("Page.navigate", json!({ "url": url })).await?;
        if let Some(err) = nav["errorText"].as_str().filter(|e| !e.is_empty()) {
            return Err(Error::Navigation(format!("{url}: {err}")));
        }
        // Sem loaderId é navegação dentro do mesmo documento (âncora): nada a esperar.
        let (Some(wanted), Some(_)) = (wanted, nav["loaderId"].as_str()) else {
            return Ok(());
        };
        let deadline = Instant::now() + self.nav_timeout;
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            match tokio::time::timeout(left, events.recv()).await {
                Err(_) => return Err(Error::Timeout(format!("carregar {url}"))),
                Ok(Err(tokio::sync::broadcast::error::RecvError::Lagged(_))) => continue,
                Ok(Err(_)) => return Err(Error::Closed),
                Ok(Ok(ev))
                    if ev.method == wanted && ev.session_id.as_deref() == Some(&self.session) =>
                {
                    return Ok(());
                }
                Ok(Ok(_)) => {}
            }
        }
    }

    /// Avalia uma expressão JavaScript e devolve o valor (promessas são aguardadas).
    pub async fn eval(&self, expression: &str) -> Result<Value> {
        let r = self
            .cdp(
                "Runtime.evaluate",
                json!({ "expression": expression, "returnByValue": true, "awaitPromise": true, "userGesture": true }),
            )
            .await?;
        if let Some(ex) = r.get("exceptionDetails") {
            let text = ex["exception"]["description"]
                .as_str()
                .or_else(|| ex["text"].as_str())
                .unwrap_or("exceção sem descrição");
            return Err(Error::Script(text.to_string()));
        }
        Ok(r["result"]["value"].clone())
    }

    /// Avalia com o localizador garantido na página (ele some a cada navegação).
    pub(crate) async fn eval_gl(&self, body: &str) -> Result<Value> {
        self.eval(&format!("{FINDER_JS};({body})")).await
    }

    pub async fn url(&self) -> Result<String> {
        Ok(self
            .eval("location.href")
            .await?
            .as_str()
            .unwrap_or_default()
            .to_string())
    }

    pub async fn title(&self) -> Result<String> {
        Ok(self
            .eval("document.title")
            .await?
            .as_str()
            .unwrap_or_default()
            .to_string())
    }

    pub async fn html(&self) -> Result<String> {
        Ok(self
            .eval("document.documentElement.outerHTML")
            .await?
            .as_str()
            .unwrap_or_default()
            .to_string())
    }

    /// Todos os elementos que batem com o localizador (veja [`crate::locator`]).
    pub async fn find_all(&self, locator: &str) -> Result<Vec<Element>> {
        self.find_from(None, locator).await
    }

    pub(crate) async fn find_from(&self, base: Option<u64>, locator: &str) -> Result<Vec<Element>> {
        let spec = serde_json::to_string(&Locator::parse(locator)).unwrap_or_default();
        let base = base.map_or("null".to_string(), |i| format!("window.__gl.reg[{i}]"));
        let ids = self
            .eval_gl(&format!(
                "window.__gl.find({spec}, {base}).map(window.__gl.keep)"
            ))
            .await?;
        Ok(ids
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(Value::as_u64)
                    .map(|i| Element::new(self.clone(), i))
                    .collect()
            })
            .unwrap_or_default())
    }

    /// O primeiro elemento, se houver.
    pub async fn find(&self, locator: &str) -> Result<Option<Element>> {
        Ok(self.find_all(locator).await?.into_iter().next())
    }

    /// Espera o elemento aparecer (consulta a cada 100 ms).
    pub async fn wait_for(&self, locator: &str, timeout: Duration) -> Result<Element> {
        let deadline = Instant::now() + timeout;
        loop {
            if let Some(el) = self.find(locator).await? {
                return Ok(el);
            }
            if Instant::now() >= deadline {
                return Err(Error::NotFound(locator.to_string()));
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    }

    /// Espera haver pelo menos `min` elementos; devolve quantos achou ao fim.
    pub async fn wait_count(&self, locator: &str, min: usize, timeout: Duration) -> Result<usize> {
        let spec = serde_json::to_string(&Locator::parse(locator)).unwrap_or_default();
        let deadline = Instant::now() + timeout;
        loop {
            let n = self
                .eval_gl(&format!("window.__gl.find({spec}, null).length"))
                .await?
                .as_u64()
                .unwrap_or(0) as usize;
            if n >= min || Instant::now() >= deadline {
                return Ok(n);
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    }

    /// Clique de mouse de verdade (mover, apertar, soltar) no ponto da página.
    pub async fn click_at(&self, x: f64, y: f64) -> Result<()> {
        for kind in ["mouseMoved", "mousePressed", "mouseReleased"] {
            let mut p = json!({ "type": kind, "x": x, "y": y });
            if kind != "mouseMoved" {
                p["button"] = json!("left");
                p["clickCount"] = json!(1);
            }
            self.cdp("Input.dispatchMouseEvent", p).await?;
        }
        Ok(())
    }

    /// Rolagem pela roda do mouse no ponto dado: dispara os mesmos ouvintes que um usuário.
    pub async fn wheel(&self, x: f64, y: f64, delta_x: f64, delta_y: f64) -> Result<()> {
        self.cdp(
            "Input.dispatchMouseEvent",
            json!({ "type": "mouseWheel", "x": x, "y": y, "deltaX": delta_x, "deltaY": delta_y }),
        )
        .await?;
        Ok(())
    }

    /// Digita o texto no elemento com foco.
    pub async fn type_text(&self, text: &str) -> Result<()> {
        self.cdp("Input.insertText", json!({ "text": text }))
            .await?;
        Ok(())
    }

    /// Captura da área visível em JPEG.
    pub async fn screenshot_jpeg(&self, quality: u8) -> Result<Vec<u8>> {
        let r = self
            .cdp(
                "Page.captureScreenshot",
                json!({ "format": "jpeg", "quality": quality.clamp(10, 100) }),
            )
            .await?;
        base64::engine::general_purpose::STANDARD
            .decode(r["data"].as_str().unwrap_or(""))
            .map_err(|e| Error::Script(e.to_string()))
    }

    /// Script que roda em toda página antes dos scripts dela.
    pub async fn add_init_script(&self, source: &str) -> Result<()> {
        self.cdp(
            "Page.addScriptToEvaluateOnNewDocument",
            json!({ "source": source }),
        )
        .await?;
        Ok(())
    }

    /// Bloqueia URLs por padrão com `*` (anúncios, vídeos, rastreadores).
    pub async fn set_blocked_urls(&self, patterns: &[&str]) -> Result<()> {
        self.cdp("Network.enable", json!({})).await?;
        self.cdp("Network.setBlockedURLs", json!({ "urls": patterns }))
            .await?;
        Ok(())
    }

    pub async fn set_user_agent(&self, user_agent: &str, accept_language: &str) -> Result<()> {
        self.cdp(
            "Emulation.setUserAgentOverride",
            json!({ "userAgent": user_agent, "acceptLanguage": accept_language }),
        )
        .await?;
        Ok(())
    }

    /// Cookies visíveis para esta aba: base do modo sessão (HTTP direto com o mesmo login).
    pub async fn cookies(&self) -> Result<Vec<Cookie>> {
        network::cookies(self).await
    }

    /// Cabeçalho `Cookie` pronto para um cliente HTTP chamar `url` com a sessão do navegador.
    pub async fn cookie_header(&self, url: &str) -> Result<String> {
        let r = self
            .cdp("Network.getCookies", json!({ "urls": [url] }))
            .await?;
        let parts: Vec<String> = r["cookies"]
            .as_array()
            .map(|a| {
                a.iter()
                    .map(|c| {
                        format!(
                            "{}={}",
                            c["name"].as_str().unwrap_or(""),
                            c["value"].as_str().unwrap_or("")
                        )
                    })
                    .collect()
            })
            .unwrap_or_default();
        Ok(parts.join("; "))
    }

    /// Passa a escutar respostas de rede cujas URLs contêm algum dos trechos.
    pub async fn listen(&self, patterns: &[&str]) -> Result<Listener> {
        Listener::start(
            self.clone(),
            patterns.iter().map(|p| p.to_string()).collect(),
        )
        .await
    }

    /// Transmite a tela da aba como quadros JPEG (para o mosaico ao vivo).
    pub async fn screencast(&self, opts: ScreencastOptions) -> Result<Screencast> {
        Screencast::start(self.clone(), opts).await
    }

    pub async fn close(&self) -> Result<()> {
        self.conn
            .call(
                None,
                "Target.closeTarget",
                json!({ "targetId": self.target_id }),
            )
            .await?;
        Ok(())
    }
}
