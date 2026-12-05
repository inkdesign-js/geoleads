//! Regras: "quando [gatilho], se [condições], então [ações]".
//!
//! As regras ficam em JSON na tabela `automations`. Ações que mexem no banco (etapa, etiqueta,
//! ligação) são aplicadas aqui; as que dependem da tela ou do motor (mensagem pronta para o
//! usuário enviar, nova coleta) voltam como [`Effect`] para o app executar. Nada é enviado
//! sem o usuário apertar o botão.

use gl_agenda::{OpenHours, WorkWeek};
use gl_db::{ContactKind, Db, LeadId, LeadRow, NewEvent, ProjectId};
use jiff::civil::Time;
use serde::{Deserialize, Serialize};

use crate::template::{self, Sender, Vars};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Trigger {
    /// Lead novo entrou pela coleta.
    LeadCollected,
    /// O lead chegou a esta etapa do funil.
    StageChanged { to: String },
    /// Ligação registrada com este resultado (rótulo do `gl_agenda::Outcome`).
    CallOutcome { outcome: String },
    /// Pelo horário da automação, sobre todos os leads do projeto.
    Scheduled,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Condition {
    HasWebsite(bool),
    HasEmail(bool),
    HasWhatsapp(bool),
    StageIs(String),
    MinRating(f64),
    MinReviews(i64),
    MaxReviews(i64),
    ScoreAtLeast(i64),
    /// Parte do texto da categoria, sem acento ("odonto" casa "Clínica odontológica").
    CategoryContains(String),
    CityIs(String),
    HasTag(String),
    LacksTag(String),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    SetStage(String),
    AddTag(String),
    /// Marca ligação no primeiro horário livre a partir de N dias úteis.
    ScheduleCall {
        after_work_days: u32,
    },
    /// Prepara a mensagem do modelo (o usuário revisa e envia).
    PrepareMessage {
        template: String,
    },
    /// Pede uma coleta nova (só faz sentido com gatilho `Scheduled`).
    Collect {
        keyword: String,
        location: String,
        max_places: usize,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Rule {
    pub trigger: Trigger,
    #[serde(default)]
    pub conditions: Vec<Condition>,
    pub actions: Vec<Action>,
    /// Limite de leads por execução agendada (evita encher a agenda de uma vez).
    #[serde(default = "default_limit")]
    pub limit: usize,
}

fn default_limit() -> usize {
    25
}

impl Rule {
    pub fn from_json(json: &str) -> crate::Result<Self> {
        let r: Self = serde_json::from_str(json)?;
        r.validate()?;
        Ok(r)
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    pub fn validate(&self) -> crate::Result<()> {
        if self.actions.is_empty() {
            return Err(crate::Error::Invalid(
                "a regra precisa de pelo menos uma ação".into(),
            ));
        }
        for a in &self.actions {
            match a {
                Action::SetStage(s) if !gl_db::STAGES.contains(&s.as_str()) => {
                    return Err(crate::Error::Invalid(format!("etapa desconhecida: {s}")));
                }
                Action::Collect { .. } if self.trigger != Trigger::Scheduled => {
                    return Err(crate::Error::Invalid(
                        "coleta automática só com horário".into(),
                    ));
                }
                Action::Collect {
                    keyword, location, ..
                } if keyword.trim().is_empty() || location.trim().is_empty() => {
                    return Err(crate::Error::Invalid("coleta sem termo ou local".into()));
                }
                _ => {}
            }
        }
        Ok(())
    }

    pub fn fires_on(&self, event: &Trigger) -> bool {
        match (&self.trigger, event) {
            (Trigger::StageChanged { to: a }, Trigger::StageChanged { to: b }) => a == b,
            (Trigger::CallOutcome { outcome: a }, Trigger::CallOutcome { outcome: b }) => {
                gl_core::text::key(a) == gl_core::text::key(b)
            }
            (a, b) => a == b,
        }
    }
}

/// O que a regra precisa saber do lead.
#[derive(Debug, Clone)]
pub struct Facts {
    pub lead: LeadRow,
    pub has_whatsapp: bool,
}

impl Facts {
    pub fn load(db: &Db, lead: LeadId) -> crate::Result<Self> {
        let lead = db.lead(lead)?;
        let has_whatsapp = db
            .contacts(lead.business_id)?
            .iter()
            .any(|c| c.kind == ContactKind::Whatsapp.as_str())
            || lead
                .phone
                .as_deref()
                .is_some_and(|p| gl_core::br::phone::whatsapp_url(p).is_some());
        Ok(Self { lead, has_whatsapp })
    }

    pub fn matches(&self, c: &Condition) -> bool {
        let l = &self.lead;
        let has = |o: &Option<String>| o.as_deref().is_some_and(|s| !s.trim().is_empty());
        let key = gl_core::text::key;
        match c {
            Condition::HasWebsite(want) => has(&l.website) == *want,
            Condition::HasEmail(want) => !l.emails.is_empty() == *want,
            Condition::HasWhatsapp(want) => self.has_whatsapp == *want,
            Condition::StageIs(s) => l.stage == *s,
            Condition::MinRating(r) => l.rating.is_some_and(|x| x >= *r),
            Condition::MinReviews(n) => l.reviews.unwrap_or(0) >= *n,
            Condition::MaxReviews(n) => l.reviews.unwrap_or(0) <= *n,
            Condition::ScoreAtLeast(n) => l.score.is_some_and(|s| s >= *n),
            Condition::CategoryContains(t) => l
                .category
                .as_deref()
                .is_some_and(|c| key(c).contains(&key(t))),
            Condition::CityIs(t) => l.city.as_deref().is_some_and(|c| key(c) == key(t)),
            Condition::HasTag(t) => l.tags.iter().any(|x| key(x) == key(t)),
            Condition::LacksTag(t) => !l.tags.iter().any(|x| key(x) == key(t)),
        }
    }

    pub fn passes(&self, rule: &Rule) -> bool {
        rule.conditions.iter().all(|c| self.matches(c))
    }
}

/// Resultado de uma ação.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Effect {
    StageChanged {
        lead: LeadId,
        to: String,
    },
    Tagged {
        lead: LeadId,
        tag: String,
    },
    CallScheduled {
        lead: LeadId,
        event: i64,
        starts_at: i64,
    },
    /// Mensagem pronta para revisão, com o link do WhatsApp ou do e-mail quando houver.
    MessageReady {
        lead: LeadId,
        channel: String,
        text: String,
        link: Option<String>,
        missing: Vec<String>,
    },
    CollectRequested {
        keyword: String,
        location: String,
        max_places: usize,
    },
    /// Ação pulada (ex.: ligação já marcada, modelo apagado).
    Skipped {
        lead: Option<LeadId>,
        reason: String,
    },
}

/// Contexto de execução.
pub struct Context<'a> {
    pub db: &'a Db,
    pub week: &'a WorkWeek,
    pub sender: &'a Sender,
    pub now_ms: i64,
    /// Nome da automação, para o histórico do lead.
    pub name: &'a str,
}

/// Aplica a regra a um lead (gatilhos de evento). Não faz nada se as condições falham.
pub fn run_for_lead(rule: &Rule, lead: LeadId, ctx: &Context) -> crate::Result<Vec<Effect>> {
    let facts = Facts::load(ctx.db, lead)?;
    if !facts.passes(rule) {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    for a in &rule.actions {
        apply(a, &facts, ctx, &mut out)?;
    }
    if out.iter().any(|e| !matches!(e, Effect::Skipped { .. })) {
        ctx.db.add_activity(lead, "automacao", ctx.name)?;
    }
    Ok(out)
}

/// Execução agendada: ações de projeto (coleta) uma vez e ações de lead nos leads que passam,
/// até o limite da regra.
pub fn run_scheduled(
    rule: &Rule,
    project: Option<ProjectId>,
    ctx: &Context,
) -> crate::Result<Vec<Effect>> {
    let mut out = Vec::new();
    for a in &rule.actions {
        if let Action::Collect {
            keyword,
            location,
            max_places,
        } = a
        {
            out.push(Effect::CollectRequested {
                keyword: keyword.clone(),
                location: location.clone(),
                max_places: *max_places,
            });
        }
    }
    let per_lead = rule
        .actions
        .iter()
        .any(|a| !matches!(a, Action::Collect { .. }));
    let Some(project) = project.filter(|_| per_lead) else {
        return Ok(out);
    };
    let mut done = 0;
    for l in ctx.db.leads(project)? {
        if done >= rule.limit {
            break;
        }
        let effects = run_for_lead(
            &Rule {
                actions: lead_actions(rule),
                ..rule.clone()
            },
            l.id,
            ctx,
        )?;
        if effects.iter().any(|e| !matches!(e, Effect::Skipped { .. })) {
            done += 1;
        }
        out.extend(effects);
    }
    Ok(out)
}

fn lead_actions(rule: &Rule) -> Vec<Action> {
    rule.actions
        .iter()
        .filter(|a| !matches!(a, Action::Collect { .. }))
        .cloned()
        .collect()
}

fn apply(
    action: &Action,
    facts: &Facts,
    ctx: &Context,
    out: &mut Vec<Effect>,
) -> crate::Result<()> {
    let lead = facts.lead.id;
    match action {
        Action::SetStage(to) => {
            if facts.lead.stage != *to {
                ctx.db.set_stage(lead, to)?;
                out.push(Effect::StageChanged {
                    lead,
                    to: to.clone(),
                });
            }
        }
        Action::AddTag(tag) => {
            let k = gl_core::text::key(tag);
            if !facts.lead.tags.iter().any(|t| gl_core::text::key(t) == k) {
                let mut tags = facts.lead.tags.clone();
                tags.push(tag.trim().to_string());
                ctx.db.set_tags(lead, &tags)?;
                out.push(Effect::Tagged {
                    lead,
                    tag: tag.trim().into(),
                });
            }
        }
        Action::ScheduleCall { after_work_days } => {
            let pending = ctx
                .db
                .events_for_lead(lead)?
                .iter()
                .any(|e| e.outcome.is_none() && e.ends_at >= ctx.now_ms);
            if pending {
                out.push(Effect::Skipped {
                    lead: Some(lead),
                    reason: "já tem compromisso marcado".into(),
                });
                return Ok(());
            }
            let week = ctx.week;
            let mut day = week.local(ctx.now_ms)?.date();
            for _ in 0..*after_work_days {
                day = week.next_work_day(day);
            }
            let busy: Vec<(i64, i64)> = ctx
                .db
                .events_between(ctx.now_ms, ctx.now_ms + 30 * 86_400_000)?
                .iter()
                .map(|e| (e.starts_at, e.ends_at))
                .collect();
            let cand = gl_agenda::CallCandidate {
                lead_id: lead,
                name: template::short_name(&facts.lead.name),
                priority: 0,
                hours: OpenHours::unknown(),
            };
            // Hoje só vale a partir de agora.
            let busy_today = [(week.to_ms(day, Time::midnight())?, ctx.now_ms)];
            let all_busy: Vec<(i64, i64)> = busy.into_iter().chain(busy_today).collect();
            match gl_agenda::plan_calls(week, &[cand], day, 10, &all_busy)?
                .into_iter()
                .next()
            {
                Some(p) => {
                    let event = ctx.db.schedule(&NewEvent {
                        lead_id: Some(lead),
                        kind: "ligacao".into(),
                        title: p.title,
                        starts_at: p.starts_at,
                        ends_at: p.ends_at,
                        notes: Some(format!("Marcada pela automação \"{}\"", ctx.name)),
                    })?;
                    out.push(Effect::CallScheduled {
                        lead,
                        event,
                        starts_at: p.starts_at,
                    });
                }
                None => out.push(Effect::Skipped {
                    lead: Some(lead),
                    reason: "agenda cheia nos próximos dias".into(),
                }),
            }
        }
        Action::PrepareMessage { template: name } => {
            let Ok(t) = ctx.db.template(name) else {
                out.push(Effect::Skipped {
                    lead: Some(lead),
                    reason: format!("modelo \"{name}\" não existe"),
                });
                return Ok(());
            };
            let hour = ctx.week.local(ctx.now_ms)?.hour();
            let r = template::render(&t.body, &Vars::for_lead(&facts.lead, ctx.sender, hour));
            let link = match t.channel.as_str() {
                "whatsapp" => facts
                    .lead
                    .phone
                    .as_deref()
                    .and_then(|p| template::whatsapp_link(p, &r.text)),
                "email" => facts
                    .lead
                    .emails
                    .first()
                    .map(|e| template::mailto_link(e, &t.name, &r.text)),
                _ => None,
            };
            out.push(Effect::MessageReady {
                lead,
                channel: t.channel,
                text: r.text,
                link,
                missing: r.missing,
            });
        }
        Action::Collect { .. } => {}
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_legivel_e_validado() {
        let json = r#"{"trigger":"lead_collected","conditions":[{"has_website":false},{"min_rating":4.5}],
            "actions":[{"add_tag":"sem site"},{"schedule_call":{"after_work_days":1}}]}"#;
        let r = Rule::from_json(json).unwrap();
        assert_eq!(r.limit, 25);
        assert_eq!(Rule::from_json(&r.to_json()).unwrap(), r);
        assert!(Rule::from_json(r#"{"trigger":"lead_collected","actions":[]}"#).is_err());
        assert!(
            Rule::from_json(r#"{"trigger":"lead_collected","actions":[{"set_stage":"vip"}]}"#)
                .is_err()
        );
        assert!(
            Rule::from_json(r#"{"trigger":"lead_collected","actions":[{"collect":{"keyword":"a","location":"b","max_places":5}}]}"#)
                .is_err()
        );
        let r = Rule::from_json(
            r#"{"trigger":{"call_outcome":{"outcome":"Não atendeu"}},"actions":[{"add_tag":"x"}]}"#,
        )
        .unwrap();
        assert!(r.fires_on(&Trigger::CallOutcome {
            outcome: "nao atendeu".into()
        }));
        assert!(!r.fires_on(&Trigger::LeadCollected));
    }
}
