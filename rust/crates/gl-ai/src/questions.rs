//! Perguntas tipadas do GeoLeads Pro e quem as responde (d1 local ou regras fixas).
//!
//! Cada pergunta tem um `id` com versão (`nicho@1`). Mudou o texto, sobe a versão: assim o
//! histórico de decisões no banco diz exatamente qual pergunta foi feita.

use std::collections::BTreeMap;

use gl_db::{Db, LeadId, LeadRow};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tracing::warn;

use crate::rules;
use crate::systemone::{Answer, Question, SystemOne};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kind {
    YesNo,
    Choice(&'static [(&'static str, &'static str)]),
    Score(&'static [&'static str]),
}

/// Uma pergunta: nome, versão, texto, opções e limite de confiança.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spec {
    pub id: &'static str,
    pub version: u32,
    pub instructions: &'static str,
    pub kind: Kind,
    /// Abaixo disso o lead vai para revisão.
    pub threshold: f64,
}

impl Spec {
    pub fn key(&self) -> String {
        format!("{}@{}", self.id, self.version)
    }

    fn to_question(self, vars: &BTreeMap<&str, String>) -> Question {
        let mut text = self.instructions.to_string();
        for (k, v) in vars {
            text = text.replace(&format!("{{{k}}}"), v);
        }
        match self.kind {
            Kind::YesNo => Question::Noul {
                instructions: text,
                criteria: None,
            },
            Kind::Choice(opts) => Question::Choice {
                instructions: text,
                criteria: opts
                    .iter()
                    .map(|(k, d)| (k.to_string(), Some(d.to_string())))
                    .collect(),
            },
            Kind::Score(levels) => Question::Score {
                instructions: text,
                criteria: levels.iter().map(|s| s.to_string()).collect(),
            },
        }
    }
}

pub const NICHE: Spec = Spec {
    id: "nicho",
    version: 1,
    instructions: "A empresa descrita no estado atende o que o usuário procura: \"{busca}\"? Considere nome, categorias e descrição. Lojas que só revendem, fornecedores e empresas de outro ramo não contam.",
    kind: Kind::YesNo,
    threshold: 0.7,
};

/// Versão 2 (teste no Windows, 12/2026). A versão 1 só perguntava "que tipo de cadastro é", e
/// o d1 ficava perto de 50% entre "empresa" e "autonomo" num dentista sem endereço. A 2 diz
/// quais sinais olhar e quando cada opção vale. Com o d1-2B real: 13 de 14 casos rotulados
/// certos (a v1 acertava 10 de 13) e confiança média de 87% (75% na v1); nos 40 leads reais de
/// uma coleta de padarias, todos "empresa" com 86% de média, sem nenhum descarte errado.
pub const LISTING: Spec = Spec {
    id: "tipo_cadastro",
    version: 2,
    instructions: "Que tipo de negócio é este cadastro do Google Maps? Use o nome, as categorias, o endereço, o site e as avaliações. Um estabelecimento com endereço e clientes avaliando é \"empresa\", a menos que o nome ou o site mostre que é de uma rede conhecida, um órgão do governo ou um site que lista outras empresas. Sem endereço e com nome de pessoa ou \"a domicílio\" é \"autonomo\".",
    kind: Kind::Choice(&[
        (
            "empresa",
            "Negócio local independente com endereço próprio: loja, clínica, consultório, restaurante, oficina",
        ),
        (
            "rede",
            "Unidade de marca ou franquia com muitas lojas no país (nome ou site da marca)",
        ),
        (
            "agregador",
            "Site, guia, marketplace ou plataforma de agendamento que lista profissionais ou empresas de outros (nome com \"em <cidade>\", site com /categoria/cidade); não atende ninguém no local",
        ),
        (
            "publico",
            "Órgão do governo, escola ou posto de saúde públicos (site .gov.br, nome oficial)",
        ),
        (
            "autonomo",
            "Pessoa que trabalha sozinha, sem estabelecimento aberto ao público (atende em casa ou a domicílio)",
        ),
    ]),
    threshold: 0.6,
};

/// Versão 2 (teste no Windows, 12/2026). A versão 1 só pedia para "pesar" os sinais, sem dizer o
/// que cada nível significa: em 160 leads reais o d1 deu nível 3 para 129 e 2 para 31, com 46% de
/// confiança, e a lista inteira ficava com nota 60. Com a régua explícita: níveis de 1 a 5 (21,
/// 60, 6, 53, 20), 70% de confiança e 100% dos leads a até 1 nível da régua das regras fixas.
pub const SALES_SCORE: Spec = Spec {
    id: "score_venda",
    version: 2,
    instructions: "Qual a chance de esta empresa comprar {oferta}? Olhe o estado: não ter site (website vazio) é o sinal mais forte de necessidade; nota 4,3 ou mais e 30 avaliações ou mais mostram empresa ativa, com clientes e dinheiro para investir; sem telefone, sem site e sem e-mail não há como vender. Escolha o nível pela descrição que mais combina.",
    kind: Kind::Score(&[
        "1: sem telefone, sem site e sem e-mail, ou fechada",
        "2: já tem site e é bem avaliada; pouca necessidade",
        "3: tem site, ou não tem site mas tem poucas avaliações e nota baixa",
        "4: não tem site, tem telefone e boa nota ou muitas avaliações",
        "5: não tem site, tem telefone, nota 4,3 ou mais e 30 avaliações ou mais",
    ]),
    threshold: 0.45,
};

pub const REPLY_STAGE: Spec = Spec {
    id: "etapa_resposta",
    version: 1,
    instructions: "Pela resposta do lead à nossa mensagem, em que etapa do funil ele está agora?",
    kind: Kind::Choice(&[
        (
            "respondeu",
            "Respondeu, tem dúvidas ou pediu mais informações",
        ),
        (
            "reuniao",
            "Aceitou conversar, marcou reunião, ligação ou visita",
        ),
        (
            "cliente",
            "Fechou, pediu proposta final para assinar ou pagar",
        ),
        (
            "descartado",
            "Recusou, não tem interesse ou pediu para não ser contatado",
        ),
    ]),
    threshold: 0.6,
};

pub const CALL_OUTCOME: Spec = Spec {
    id: "resultado_ligacao",
    version: 1,
    instructions: "Pela anotação do vendedor, qual foi o resultado da ligação?",
    kind: Kind::Choice(&[
        ("interessado", "Falou com o responsável e houve interesse"),
        ("ligar depois", "Pediu para ligar em outro momento"),
        ("não atendeu", "Ninguém atendeu, caixa postal ou ocupado"),
        ("sem interesse", "Recusou"),
        ("reunião marcada", "Marcou reunião, visita ou apresentação"),
        ("número errado", "Número errado ou de outra empresa"),
        ("fechou", "Fechou negócio"),
    ]),
    threshold: 0.6,
};

pub const ALL: [Spec; 5] = [NICHE, LISTING, SALES_SCORE, REPLY_STAGE, CALL_OUTCOME];

/// Resposta final de uma pergunta.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Decision {
    /// `id@versão` da pergunta.
    pub question: String,
    /// "sim"/"nao", a opção escolhida ou o nível 1–5.
    pub option: String,
    pub probability: f64,
    /// Modelo que respondeu, ou "regras".
    pub model: String,
    pub needs_review: bool,
}

impl Decision {
    pub fn from_answer(spec: &Spec, answer: &Answer, model: &str) -> Self {
        let (option, probability) = match answer {
            Answer::Noul { noul } => {
                if *noul >= 0.5 {
                    ("sim".to_string(), *noul)
                } else {
                    ("nao".to_string(), 1.0 - noul)
                }
            }
            Answer::Choice {
                choice,
                probabilities,
                confidence,
            } => {
                let p = probabilities.get(choice).copied().unwrap_or(*confidence);
                (choice.clone(), p)
            }
            Answer::Score {
                score, confidence, ..
            } => {
                // Índice 0–4 vira nota 1–5.
                (
                    format!("{}", (score.round() as i64).clamp(0, 4) + 1),
                    *confidence,
                )
            }
        };
        Self {
            question: spec.key(),
            needs_review: probability < spec.threshold,
            option,
            probability,
            model: model.to_string(),
        }
    }

    /// Nota 1–5 de uma decisão de score.
    pub fn level(&self) -> Option<i64> {
        self.option.parse().ok()
    }
}

/// O que as perguntas sobre o lead enxergam.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct LeadState {
    pub name: String,
    pub categories: Vec<String>,
    pub address: Option<String>,
    pub city: Option<String>,
    pub website: Option<String>,
    pub phone: Option<String>,
    pub emails: Vec<String>,
    pub rating: Option<f64>,
    pub reviews: Option<i64>,
    pub description: Option<String>,
    pub photos: Option<u32>,
    pub closed: bool,
}

impl LeadState {
    pub fn from_lead(l: &LeadRow) -> Self {
        Self {
            name: l.name.clone(),
            categories: l.category.iter().cloned().collect(),
            address: l.address.clone(),
            city: l.city.clone(),
            website: l.website.clone(),
            phone: l.phone.clone(),
            emails: l.emails.clone(),
            rating: l.rating,
            reviews: l.reviews,
            ..Default::default()
        }
    }

    pub fn from_place(p: &gl_core::maps::Place) -> Self {
        Self {
            name: p.name.clone(),
            categories: p.categories.clone(),
            address: p.address.clone(),
            city: p.city.clone(),
            website: p.website.clone(),
            phone: p.phone.clone(),
            emails: Vec::new(),
            rating: p.rating,
            reviews: p.review_count.map(i64::from),
            description: p.description.clone(),
            photos: p.photos_total,
            closed: p.is_permanently_closed,
        }
    }
}

/// O que se vende e o que se procura (entra no texto das perguntas).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Context {
    /// Termo da busca ("dentista").
    pub keyword: String,
    /// O que o usuário vende ("criação de sites").
    pub offer: String,
}

impl Context {
    fn vars(&self) -> BTreeMap<&'static str, String> {
        let offer = if self.offer.trim().is_empty() {
            "serviços de marketing digital"
        } else {
            self.offer.trim()
        };
        [
            ("busca", self.keyword.trim().to_string()),
            ("oferta", offer.to_string()),
        ]
        .into()
    }
}

/// Quem responde às perguntas.
pub trait Brain {
    /// Nicho, tipo de cadastro e score de uma vez (uma passada no d1).
    fn screen(&self, lead: &LeadState, ctx: &Context)
    -> impl Future<Output = Vec<Decision>> + Send;
    fn stage_from_reply(
        &self,
        lead: &LeadState,
        reply: &str,
    ) -> impl Future<Output = Decision> + Send;
    fn outcome_from_note(&self, note: &str) -> impl Future<Output = Decision> + Send;
}

/// Regras fixas: o app sem IA.
#[derive(Debug, Clone, Copy, Default)]
pub struct Fallback;

impl Brain for Fallback {
    async fn screen(&self, lead: &LeadState, ctx: &Context) -> Vec<Decision> {
        rules::screen(lead, ctx)
    }
    async fn stage_from_reply(&self, _lead: &LeadState, reply: &str) -> Decision {
        rules::stage_from_reply(reply)
    }
    async fn outcome_from_note(&self, note: &str) -> Decision {
        rules::outcome_from_note(note)
    }
}

/// d1 no llama-server, caindo para as regras se o servidor falhar.
#[derive(Debug, Clone)]
pub struct Local {
    pub client: SystemOne,
}

impl Local {
    pub fn new(client: SystemOne) -> Self {
        Self { client }
    }

    async fn ask(
        &self,
        specs: &[Spec],
        state: Value,
        vars: &BTreeMap<&str, String>,
    ) -> crate::Result<Vec<Decision>> {
        let questions: BTreeMap<String, Question> = specs
            .iter()
            .map(|s| (s.id.to_string(), s.to_question(vars)))
            .collect();
        let a = self.client.ask(&state, &questions, &[]).await?;
        // O llama-server devolve o caminho inteiro do arquivo; no histórico basta o nome.
        let model = std::path::Path::new(&a.model)
            .file_stem()
            .and_then(|s| s.to_str())
            .filter(|s| !s.is_empty())
            .unwrap_or("d1")
            .to_string();
        Ok(specs
            .iter()
            .map(|s| Decision::from_answer(s, &a.answers[s.id], &model))
            .collect())
    }
}

impl Brain for Local {
    async fn screen(&self, lead: &LeadState, ctx: &Context) -> Vec<Decision> {
        let mut specs = vec![LISTING, SALES_SCORE];
        if !ctx.keyword.trim().is_empty() {
            specs.insert(0, NICHE);
        }
        match self.ask(&specs, json!(lead), &ctx.vars()).await {
            Ok(d) => d,
            Err(e) => {
                warn!("IA local falhou, usando regras: {e}");
                rules::screen(lead, ctx)
            }
        }
    }

    async fn stage_from_reply(&self, lead: &LeadState, reply: &str) -> Decision {
        let state = json!({"lead": lead, "resposta_do_lead": reply});
        match self.ask(&[REPLY_STAGE], state, &BTreeMap::new()).await {
            Ok(mut d) => d.remove(0),
            Err(e) => {
                warn!("IA local falhou, usando regras: {e}");
                rules::stage_from_reply(reply)
            }
        }
    }

    async fn outcome_from_note(&self, note: &str) -> Decision {
        match self
            .ask(&[CALL_OUTCOME], json!({"anotacao": note}), &BTreeMap::new())
            .await
        {
            Ok(mut d) => d.remove(0),
            Err(e) => {
                warn!("IA local falhou, usando regras: {e}");
                rules::outcome_from_note(note)
            }
        }
    }
}

/// Grava as decisões no histórico do lead e aplica o score (nível × 20) quando houver. Uma nota
/// abaixo do limite de confiança fica só no histórico: substituir a nota estimada pelos dados por
/// um palpite em cima do muro achatava a lista inteira (teste no Windows, 12/2026).
pub fn save(db: &Db, lead: LeadId, decisions: &[Decision]) -> gl_db::Result<()> {
    for d in decisions {
        db.record_decision(lead, &d.question, &d.option, d.probability, &d.model)?;
        if d.question == SALES_SCORE.key()
            && !d.needs_review
            && let Some(level) = d.level()
        {
            let tier = match level {
                5 => "A",
                4 => "B",
                3 => "C",
                _ => "D",
            };
            db.set_score(lead, level * 20, Some(tier))?;
        }
    }
    Ok(())
}

/// O lead deve sair da lista? Fora do nicho ou agregador, com confiança acima do limite.
pub fn should_drop(decisions: &[Decision]) -> Option<&'static str> {
    for d in decisions.iter().filter(|d| !d.needs_review) {
        if d.question == NICHE.key() && d.option == "nao" {
            return Some("fora do nicho");
        }
        if d.question == LISTING.key() && (d.option == "agregador" || d.option == "publico") {
            return Some(if d.option == "agregador" {
                "agregador"
            } else {
                "órgão público"
            });
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn perguntas_validas_para_a_api() {
        for s in ALL {
            let q = s.to_question(
                &Context {
                    keyword: "dentista".into(),
                    offer: String::new(),
                }
                .vars(),
            );
            let v = serde_json::to_value(&q).unwrap();
            let text = v["instructions"].as_str().unwrap();
            assert!(
                !text.contains('{'),
                "variável sem trocar em {}: {text}",
                s.id
            );
            if let Some(c) = v["criteria"].as_object() {
                assert!(c.len() <= 26);
            }
        }
        assert_eq!(NICHE.key(), "nicho@1");
    }

    /// Teste no Windows (12/2026): a nota "em cima do muro" do d1 substituía a nota estimada pelos
    /// dados e achatava a lista. Abaixo do limite, a nota fica só no histórico.
    #[test]
    fn nota_sem_confianca_nao_substitui_a_do_lead() {
        let db = Db::open_in_memory().unwrap();
        let p = db
            .create_project(&gl_db::NewProject::new("P", "dentista", "Curitiba"))
            .unwrap();
        let place = gl_core::maps::Place {
            cid: "1".into(),
            feature_id: "0x1:1".into(),
            name: "Sorriso".into(),
            ..Default::default()
        };
        let (lead, _) = db.save_place(p, &place, None, None).unwrap();
        let nota = |confidence: f64| {
            Decision::from_answer(
                &SALES_SCORE,
                &Answer::Score {
                    score: 3.0,
                    probabilities: BTreeMap::new(),
                    legend: BTreeMap::new(),
                    confidence,
                },
                "d1",
            )
        };
        save(&db, lead, &[nota(0.30)]).unwrap();
        assert_eq!(
            db.lead(lead).unwrap().score,
            None,
            "palpite fraco não vira nota"
        );
        assert_eq!(
            db.decisions(lead).unwrap().len(),
            1,
            "mas fica no histórico"
        );
        save(&db, lead, &[nota(0.70)]).unwrap();
        assert_eq!(db.lead(lead).unwrap().score, Some(80));
    }

    #[test]
    fn respostas_viram_decisoes() {
        let d = Decision::from_answer(&NICHE, &Answer::Noul { noul: 0.2 }, "d1");
        assert_eq!((d.option.as_str(), d.needs_review), ("nao", false));
        assert!((d.probability - 0.8).abs() < 1e-9);
        let d = Decision::from_answer(&NICHE, &Answer::Noul { noul: 0.55 }, "d1");
        assert!(d.needs_review);
        let d = Decision::from_answer(
            &SALES_SCORE,
            &Answer::Score {
                score: 3.4,
                probabilities: BTreeMap::new(),
                legend: BTreeMap::new(),
                confidence: 0.6,
            },
            "d1",
        );
        assert_eq!(d.level(), Some(4));
        assert_eq!(should_drop(&[d]), None);
    }
}
