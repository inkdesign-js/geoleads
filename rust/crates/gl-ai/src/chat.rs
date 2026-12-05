//! Geração de texto (`POST /v1/chat/completions`) para os rascunhos com o LFM3.

use std::time::Duration;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Message {
    pub role: String,
    pub content: String,
}

impl Message {
    pub fn system(text: impl Into<String>) -> Self {
        Self {
            role: "system".into(),
            content: text.into(),
        }
    }
    pub fn user(text: impl Into<String>) -> Self {
        Self {
            role: "user".into(),
            content: text.into(),
        }
    }
}

/// Amostragem recomendada pela Liquid AI para o LFM3 (temperatura 0,1, top-k 50, penalidade 1,1).
#[derive(Debug, Clone, Serialize)]
pub struct Sampling {
    pub temperature: f32,
    pub top_k: u32,
    pub repeat_penalty: f32,
    pub max_tokens: u32,
}

impl Default for Sampling {
    fn default() -> Self {
        Self {
            temperature: 0.1,
            top_k: 50,
            repeat_penalty: 1.1,
            max_tokens: 400,
        }
    }
}

#[derive(Serialize)]
struct Request<'a> {
    messages: &'a [Message],
    #[serde(flatten)]
    sampling: &'a Sampling,
    stream: bool,
}

#[derive(Deserialize)]
struct Response {
    choices: Vec<Choice>,
}

#[derive(Deserialize)]
struct Choice {
    message: Message,
}

#[derive(Debug, Clone)]
pub struct Chat {
    base: String,
    client: reqwest::Client,
}

impl Chat {
    pub fn new(base: impl Into<String>) -> Self {
        Self {
            base: base.into().trim_end_matches('/').to_string(),
            client: crate::local_client(Duration::from_secs(120)),
        }
    }

    pub async fn complete(
        &self,
        messages: &[Message],
        sampling: &Sampling,
    ) -> crate::Result<String> {
        let resp = self
            .client
            .post(format!("{}/v1/chat/completions", self.base))
            .json(&Request {
                messages,
                sampling,
                stream: false,
            })
            .send()
            .await?;
        let status = resp.status().as_u16();
        let text = resp.text().await?;
        if status != 200 {
            return Err(crate::Error::Status {
                status,
                body: text.chars().take(500).collect(),
            });
        }
        let r: Response =
            serde_json::from_str(&text).map_err(|e| crate::Error::Protocol(e.to_string()))?;
        r.choices
            .into_iter()
            .next()
            .map(|c| c.message.content)
            .ok_or_else(|| crate::Error::Protocol("sem texto na resposta".into()))
    }
}
