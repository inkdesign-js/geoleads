//! Conexão WebSocket com o navegador (CDP). Um só socket atende o navegador e todas as abas:
//! cada aba é uma sessão "flatten", identificada pelo `sessionId` de cada mensagem.

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use serde_json::{Value, json};
use tokio::sync::{Mutex, broadcast, mpsc, oneshot};
use tokio_tungstenite::tungstenite::Message;

use crate::{Error, Result};

/// Evento CDP recebido (ex.: `Page.loadEventFired`), com a sessão (aba) que o gerou.
#[derive(Debug, Clone)]
pub struct Event {
    pub session_id: Option<String>,
    pub method: String,
    pub params: Value,
}

type Pending = Arc<Mutex<HashMap<u64, oneshot::Sender<Result<Value>>>>>;

/// Lado de envio da conexão. Barato de clonar: abas e ouvintes compartilham o mesmo socket.
#[derive(Clone)]
pub struct Connection {
    next_id: Arc<AtomicU64>,
    outbox: mpsc::UnboundedSender<String>,
    pending: Pending,
    events: broadcast::Sender<Event>,
    timeout: Duration,
}

impl Connection {
    /// Conecta ao endpoint `ws://…/devtools/browser/…` e inicia as tarefas de leitura e escrita.
    pub async fn connect(ws_url: &str) -> Result<Self> {
        let (socket, _) = tokio_tungstenite::connect_async(ws_url)
            .await
            .map_err(|e| Error::Connect(e.to_string()))?;
        let (mut sink, mut stream) = socket.split();
        let (outbox, mut rx) = mpsc::unbounded_channel::<String>();
        let pending: Pending = Arc::new(Mutex::new(HashMap::new()));
        // Capacidade alta: quadros de transmissão e respostas de rede chegam em rajadas.
        let (events, _) = broadcast::channel(4096);

        tokio::spawn(async move {
            while let Some(text) = rx.recv().await {
                if sink.send(Message::Text(text.into())).await.is_err() {
                    break;
                }
            }
        });

        let reader_pending = pending.clone();
        let reader_events = events.clone();
        tokio::spawn(async move {
            while let Some(Ok(msg)) = stream.next().await {
                let text = match msg {
                    Message::Text(t) => t.to_string(),
                    Message::Binary(b) => String::from_utf8_lossy(&b).into_owned(),
                    Message::Close(_) => break,
                    _ => continue,
                };
                let Ok(v) = serde_json::from_str::<Value>(&text) else {
                    continue;
                };
                if let Some(id) = v.get("id").and_then(Value::as_u64) {
                    if let Some(tx) = reader_pending.lock().await.remove(&id) {
                        let result = match v.get("error") {
                            Some(err) => Err(Error::Protocol {
                                code: err.get("code").and_then(Value::as_i64).unwrap_or(0),
                                message: err
                                    .get("message")
                                    .and_then(Value::as_str)
                                    .unwrap_or("")
                                    .to_string(),
                            }),
                            None => Ok(v.get("result").cloned().unwrap_or(Value::Null)),
                        };
                        let _ = tx.send(result);
                    }
                } else if let Some(method) = v.get("method").and_then(Value::as_str) {
                    let _ = reader_events.send(Event {
                        session_id: v
                            .get("sessionId")
                            .and_then(Value::as_str)
                            .map(str::to_string),
                        method: method.to_string(),
                        params: v.get("params").cloned().unwrap_or(Value::Null),
                    });
                }
            }
            // Socket fechado: quem ainda espera resposta recebe erro em vez de ficar preso.
            for (_, tx) in reader_pending.lock().await.drain() {
                let _ = tx.send(Err(Error::Closed));
            }
        });

        Ok(Self {
            next_id: Arc::new(AtomicU64::new(1)),
            outbox,
            pending,
            events,
            timeout: Duration::from_secs(30),
        })
    }

    /// Envia um comando CDP e espera a resposta. `session` = `None` fala com o navegador.
    pub async fn call(&self, session: Option<&str>, method: &str, params: Value) -> Result<Value> {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let mut msg = json!({ "id": id, "method": method, "params": params });
        if let Some(s) = session {
            msg["sessionId"] = Value::String(s.to_string());
        }
        let (tx, rx) = oneshot::channel();
        self.pending.lock().await.insert(id, tx);
        if self.outbox.send(msg.to_string()).is_err() {
            self.pending.lock().await.remove(&id);
            return Err(Error::Closed);
        }
        match tokio::time::timeout(self.timeout, rx).await {
            Ok(Ok(r)) => r,
            Ok(Err(_)) => Err(Error::Closed),
            Err(_) => {
                self.pending.lock().await.remove(&id);
                Err(Error::Timeout(format!("{method} sem resposta")))
            }
        }
    }

    /// Envia sem esperar resposta (ex.: confirmação de quadro da transmissão).
    pub fn send(&self, session: Option<&str>, method: &str, params: Value) {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let mut msg = json!({ "id": id, "method": method, "params": params });
        if let Some(s) = session {
            msg["sessionId"] = Value::String(s.to_string());
        }
        let _ = self.outbox.send(msg.to_string());
    }

    /// Assina todos os eventos. Quem assina depois não recebe os anteriores.
    pub fn subscribe(&self) -> broadcast::Receiver<Event> {
        self.events.subscribe()
    }
}
