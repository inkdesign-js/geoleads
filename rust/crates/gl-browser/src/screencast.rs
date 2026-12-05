//! Transmissão ao vivo da aba: o navegador manda quadros JPEG e o app os mostra no mosaico.
//!
//! A fila guarda só os quadros mais recentes. Se a interface atrasar, os quadros velhos são
//! descartados em vez de acumular memória.

use std::time::Duration;

use base64::Engine;
use serde_json::json;
use tokio::sync::{broadcast, mpsc};
use tokio::task::JoinHandle;

use crate::Result;
use crate::tab::Tab;

#[derive(Debug, Clone, Copy)]
pub struct ScreencastOptions {
    /// Qualidade JPEG de 10 a 100.
    pub quality: u8,
    /// Tamanho máximo do quadro (o tamanho do bloco no mosaico).
    pub max_width: u32,
    pub max_height: u32,
    /// Manda 1 a cada N quadros pintados. Use 1: página parada pinta pouco, e com N maior o
    /// Chrome 158 no Windows pode descartar o único quadro (o bloco do mosaico fica vazio).
    /// Para limitar os quadros por segundo, descarte do lado de quem recebe.
    pub every_nth_frame: u32,
}

impl Default for ScreencastOptions {
    fn default() -> Self {
        Self {
            quality: 60,
            max_width: 640,
            max_height: 400,
            every_nth_frame: 1,
        }
    }
}

/// Um quadro: JPEG pronto para exibir.
#[derive(Debug, Clone)]
pub struct Frame {
    pub jpeg: Vec<u8>,
    pub width: u32,
    pub height: u32,
    /// Segundos desde a época Unix, como o navegador informa.
    pub timestamp: f64,
}

pub struct Screencast {
    tab: Tab,
    rx: mpsc::Receiver<Frame>,
    task: JoinHandle<()>,
}

impl Screencast {
    pub(crate) async fn start(tab: Tab, opts: ScreencastOptions) -> Result<Self> {
        let mut events = tab.conn().subscribe();
        let (tx, rx) = mpsc::channel::<Frame>(2);
        let session = tab.session_id().to_string();
        let conn = tab.conn().clone();
        let task = tokio::spawn(async move {
            loop {
                let ev = match events.recv().await {
                    Ok(ev) => ev,
                    Err(broadcast::error::RecvError::Lagged(_)) => continue,
                    Err(_) => break,
                };
                if ev.method != "Page.screencastFrame"
                    || ev.session_id.as_deref() != Some(session.as_str())
                {
                    continue;
                }
                // Sem a confirmação o navegador para de mandar quadros.
                conn.send(
                    Some(&session),
                    "Page.screencastFrameAck",
                    json!({ "sessionId": ev.params["sessionId"] }),
                );
                let Ok(jpeg) = base64::engine::general_purpose::STANDARD
                    .decode(ev.params["data"].as_str().unwrap_or(""))
                else {
                    continue;
                };
                let meta = &ev.params["metadata"];
                let frame = Frame {
                    jpeg,
                    width: meta["deviceWidth"].as_f64().unwrap_or(0.0) as u32,
                    height: meta["deviceHeight"].as_f64().unwrap_or(0.0) as u32,
                    timestamp: meta["timestamp"].as_f64().unwrap_or(0.0),
                };
                match tx.try_send(frame) {
                    Ok(()) | Err(mpsc::error::TrySendError::Full(_)) => {}
                    Err(mpsc::error::TrySendError::Closed(_)) => break,
                }
            }
        });
        tab.cdp(
            "Page.startScreencast",
            json!({
                "format": "jpeg",
                "quality": opts.quality.clamp(10, 100),
                "maxWidth": opts.max_width,
                "maxHeight": opts.max_height,
                "everyNthFrame": opts.every_nth_frame.max(1),
            }),
        )
        .await?;
        Ok(Self { tab, rx, task })
    }

    /// Próximo quadro, ou `None` se o tempo acabar.
    pub async fn next(&mut self, timeout: Duration) -> Option<Frame> {
        tokio::time::timeout(timeout, self.rx.recv())
            .await
            .ok()
            .flatten()
    }

    /// Para a transmissão (o bloco saiu da tela ou o app foi minimizado).
    pub async fn stop(self) -> Result<()> {
        self.task.abort();
        self.tab.cdp("Page.stopScreencast", json!({})).await?;
        Ok(())
    }
}
