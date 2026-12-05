//! Escuta de rede: captura as respostas (ex.: o JSON do Maps) direto do navegador, sem ler o HTML.

use std::collections::HashMap;
use std::time::Duration;

use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tokio::sync::{broadcast, mpsc};
use tokio::task::JoinHandle;

use crate::Result;
use crate::tab::Tab;

/// Uma resposta capturada.
#[derive(Debug, Clone)]
pub struct Packet {
    pub url: String,
    pub status: u16,
    pub mime_type: String,
    pub body: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Cookie {
    pub name: String,
    pub value: String,
    pub domain: String,
    pub path: String,
    #[serde(default)]
    pub secure: bool,
    #[serde(rename = "httpOnly", default)]
    pub http_only: bool,
}

pub(crate) async fn cookies(tab: &Tab) -> Result<Vec<Cookie>> {
    let r = tab.cdp("Network.getCookies", json!({})).await?;
    Ok(serde_json::from_value(r["cookies"].clone()).unwrap_or_default())
}

/// Ouvinte ativo. Ao ser descartado, para de escutar.
pub struct Listener {
    rx: mpsc::UnboundedReceiver<Packet>,
    task: JoinHandle<()>,
}

impl Listener {
    pub(crate) async fn start(tab: Tab, patterns: Vec<String>) -> Result<Self> {
        let mut events = tab.conn().subscribe();
        tab.cdp("Network.enable", json!({ "maxPostDataSize": 0 }))
            .await?;
        let (tx, rx) = mpsc::unbounded_channel();
        let session = tab.session_id().to_string();
        let task = tokio::spawn(async move {
            // requestId → (url, status, mime) das respostas que interessam.
            let mut wanted: HashMap<String, (String, u16, String)> = HashMap::new();
            loop {
                let ev = match events.recv().await {
                    Ok(ev) => ev,
                    Err(broadcast::error::RecvError::Lagged(_)) => continue,
                    Err(_) => break,
                };
                if ev.session_id.as_deref() != Some(session.as_str()) {
                    continue;
                }
                match ev.method.as_str() {
                    "Network.responseReceived" => {
                        let url = ev.params["response"]["url"].as_str().unwrap_or("");
                        if patterns.iter().any(|p| url.contains(p.as_str())) {
                            let id = ev.params["requestId"].as_str().unwrap_or("").to_string();
                            let status =
                                ev.params["response"]["status"].as_u64().unwrap_or(0) as u16;
                            let mime = ev.params["response"]["mimeType"]
                                .as_str()
                                .unwrap_or("")
                                .to_string();
                            wanted.insert(id, (url.to_string(), status, mime));
                        }
                    }
                    "Network.loadingFinished" => {
                        let id = ev.params["requestId"].as_str().unwrap_or("");
                        if let Some((url, status, mime_type)) = wanted.remove(id) {
                            let body = body_of(&tab, id).await.unwrap_or_default();
                            if tx
                                .send(Packet {
                                    url,
                                    status,
                                    mime_type,
                                    body,
                                })
                                .is_err()
                            {
                                break;
                            }
                        }
                    }
                    "Network.loadingFailed" => {
                        if let Some(id) = ev.params["requestId"].as_str() {
                            wanted.remove(id);
                        }
                    }
                    _ => {}
                }
            }
        });
        Ok(Self { rx, task })
    }

    /// Próxima resposta capturada, ou `None` se o tempo acabar.
    pub async fn wait(&mut self, timeout: Duration) -> Option<Packet> {
        tokio::time::timeout(timeout, self.rx.recv())
            .await
            .ok()
            .flatten()
    }

    /// Tudo o que já chegou, sem esperar.
    pub fn drain(&mut self) -> Vec<Packet> {
        let mut out = Vec::new();
        while let Ok(p) = self.rx.try_recv() {
            out.push(p);
        }
        out
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        self.task.abort();
    }
}

async fn body_of(tab: &Tab, request_id: &str) -> Result<String> {
    let r: Value = tab
        .cdp(
            "Network.getResponseBody",
            json!({ "requestId": request_id }),
        )
        .await?;
    let body = r["body"].as_str().unwrap_or("");
    if r["base64Encoded"].as_bool() == Some(true) {
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(body)
            .unwrap_or_default();
        Ok(String::from_utf8_lossy(&bytes).into_owned())
    } else {
        Ok(body.to_string())
    }
}
