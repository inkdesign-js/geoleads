//! Cliente da API de decisões (`POST /v1/systemone`) do llama-server com o d1.

use std::collections::BTreeMap;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Pergunta tipada, no formato da API.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Question {
    /// Sim/não: devolve a probabilidade de "sim".
    Noul {
        instructions: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        criteria: Option<BTreeMap<String, String>>,
    },
    /// Uma opção entre várias (nome → descrição).
    Choice {
        instructions: String,
        criteria: BTreeMap<String, Option<String>>,
    },
    /// Nível ordenado do menor para o maior.
    Score {
        instructions: String,
        criteria: Vec<String>,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Answer {
    Noul {
        noul: f64,
    },
    Choice {
        choice: String,
        probabilities: BTreeMap<String, f64>,
        #[serde(default)]
        confidence: f64,
    },
    Score {
        score: f64,
        probabilities: BTreeMap<String, f64>,
        #[serde(default)]
        legend: BTreeMap<String, String>,
        #[serde(default)]
        confidence: f64,
    },
}

#[derive(Serialize)]
struct Request<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    model: Option<&'a str>,
    state: &'a Value,
    questions: &'a BTreeMap<String, Question>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    assets: BTreeMap<String, Value>,
}

#[derive(Deserialize)]
struct Response {
    #[serde(default)]
    model: String,
    answers: BTreeMap<String, Answer>,
}

/// Respostas de uma chamada, com o nome do modelo que respondeu.
#[derive(Debug, Clone, PartialEq)]
pub struct Answers {
    pub model: String,
    pub answers: BTreeMap<String, Answer>,
}

/// Imagem para perguntas sobre o print do site (PNG ou JPEG).
#[derive(Debug, Clone)]
pub struct Image {
    pub placeholder: String,
    pub format: &'static str,
    pub base64: String,
}

#[derive(Debug, Clone)]
pub struct SystemOne {
    base: String,
    model: Option<String>,
    client: reqwest::Client,
}

impl SystemOne {
    /// `base` é a raiz do servidor (ex.: `http://127.0.0.1:8081`).
    pub fn new(base: impl Into<String>) -> Self {
        Self {
            base: base.into().trim_end_matches('/').to_string(),
            model: None,
            client: crate::local_client(Duration::from_secs(60)),
        }
    }

    pub fn with_model(mut self, model: impl Into<String>) -> Self {
        self.model = Some(model.into());
        self
    }

    pub async fn ask(
        &self,
        state: &Value,
        questions: &BTreeMap<String, Question>,
        images: &[Image],
    ) -> crate::Result<Answers> {
        let assets = images
            .iter()
            .map(|i| {
                (
                    i.placeholder.clone(),
                    serde_json::json!({"type": "image", "format": i.format, "data_base64": i.base64}),
                )
            })
            .collect();
        let req = Request {
            model: self.model.as_deref(),
            state,
            questions,
            assets,
        };
        let resp = self
            .client
            .post(format!("{}/v1/systemone", self.base))
            .json(&req)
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
        for name in questions.keys() {
            if !r.answers.contains_key(name) {
                return Err(crate::Error::Protocol(format!(
                    "sem resposta para \"{name}\""
                )));
            }
        }
        Ok(Answers {
            model: r.model,
            answers: r.answers,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formato_da_api() {
        let q = Question::Choice {
            instructions: "Que tipo de cadastro é?".into(),
            criteria: [
                ("empresa".to_string(), None),
                ("agregador".to_string(), Some("Diretório".to_string())),
            ]
            .into(),
        };
        assert_eq!(
            serde_json::to_value(&q).unwrap(),
            serde_json::json!({"type":"choice","instructions":"Que tipo de cadastro é?","criteria":{"agregador":"Diretório","empresa":null}})
        );
        let a: Answer = serde_json::from_str(
            r#"{"type":"score","score":1.67,"legend":{"0":"low"},"probabilities":{"0":0.1,"1":0.2,"2":0.7},"confidence":0.5}"#,
        )
        .unwrap();
        assert!(matches!(a, Answer::Score { score, .. } if (score - 1.67).abs() < 1e-9));
        let n: Answer = serde_json::from_str(r#"{"type":"noul","noul":0.85}"#).unwrap();
        assert_eq!(n, Answer::Noul { noul: 0.85 });
    }
}
