//! Agenda de ligações, modelos de mensagem e automações (com o relógio que roda as agendadas).

use gl_agenda::{CallCandidate, OpenHours, Outcome, WorkWeek, plan_calls, record_outcome};
use gl_automation::rule::{Context, run_for_lead, run_scheduled};
use gl_automation::{Rule, Schedule, Sender, Trigger, Vars, render, template};
use gl_db::{Automation, Event, NewEvent, ProjectId, Template};
use serde::Serialize;
use serde_json::{Value, json};
use tauri::{AppHandle, Emitter, Manager, State};

use crate::dados::business_data;
use crate::state::{AppState, CmdResult, err};

#[tauri::command(async)]
pub fn agenda(state: State<'_, AppState>, de: i64, ate: i64) -> CmdResult<Vec<Event>> {
    state.db().events_between(de, ate).map_err(err)
}

/// Encaixa ligações para os leads "novo" com telefone, nos horários em que a empresa abre.
#[tauri::command(async)]
pub fn planejar_ligacoes(
    state: State<'_, AppState>,
    projeto: Option<ProjectId>,
    dias: usize,
) -> CmdResult<Vec<Event>> {
    let db = state.db();
    let week = WorkWeek::default();
    let mut leads = Vec::new();
    for p in db.projects().map_err(err)? {
        if projeto.is_none_or(|id| id == p.id) {
            leads.extend(db.leads(p.id).map_err(err)?);
        }
    }
    let now = gl_db::now_ms();
    let horizon = now + (dias.max(1) as i64 + 2) * 86_400_000;
    let existing = db.events_between(now, horizon).map_err(err)?;
    let candidates: Vec<CallCandidate> = leads
        .iter()
        .filter(|l| l.stage == "novo" && l.phone.is_some())
        .filter(|l| !existing.iter().any(|e| e.lead_id == Some(l.id)))
        .map(|l| CallCandidate {
            lead_id: l.id,
            name: l.name.clone(),
            priority: l.score.unwrap_or(0),
            hours: business_data(&db, l.business_id)
                .map(|p| OpenHours::from_maps(&p.opening_hours))
                .unwrap_or_else(OpenHours::unknown),
        })
        .collect();
    let busy: Vec<(i64, i64)> = existing.iter().map(|e| (e.starts_at, e.ends_at)).collect();
    let today = week.local(now).map_err(err)?.date();
    let planned = plan_calls(&week, &candidates, today, dias.max(1), &busy).map_err(err)?;
    let mut out = Vec::new();
    for p in planned {
        if p.starts_at <= now {
            continue;
        }
        let id = db
            .schedule(&NewEvent {
                lead_id: Some(p.lead_id),
                kind: "ligacao".into(),
                title: p.title,
                starts_at: p.starts_at,
                ends_at: p.ends_at,
                notes: None,
            })
            .map_err(err)?;
        out.push(db.event(id).map_err(err)?);
    }
    Ok(out)
}

#[tauri::command(async)]
pub fn registrar_resultado(
    state: State<'_, AppState>,
    evento: i64,
    resultado: String,
    retorno_em: Option<i64>,
) -> CmdResult<gl_agenda::NextStep> {
    let outcome = Outcome::from_label(&resultado)
        .ok_or_else(|| format!("Resultado desconhecido: {resultado}"))?;
    let db = state.db();
    let next =
        record_outcome(&db, evento, outcome, &WorkWeek::default(), retorno_em).map_err(err)?;
    let lead: Option<i64> = db
        .connection()
        .query_row("SELECT lead_id FROM events WHERE id = ?1", [evento], |r| {
            r.get(0)
        })
        .ok()
        .flatten();
    if let Some(lead) = lead {
        let rotulo = resultado.trim().to_lowercase();
        disparar(
            &db,
            &state.config(),
            |t| matches!(t, Trigger::CallOutcome { outcome } if outcome.trim().to_lowercase() == rotulo),
            &[lead],
        );
        // O resultado pode ter mudado a etapa: as regras "quando mudar para…" também valem.
        if let Some(to) = &next.stage {
            disparar(
                &db,
                &state.config(),
                |t| matches!(t, Trigger::StageChanged { to: alvo } if alvo == to),
                &[lead],
            );
        }
    }
    Ok(next)
}

/// Grava a agenda dos próximos 60 dias num arquivo .ics (Google Agenda, Outlook…).
#[tauri::command(async)]
pub fn exportar_agenda(state: State<'_, AppState>, caminho: String) -> CmdResult<usize> {
    let now = gl_db::now_ms();
    let events = state
        .db()
        .events_between(now - 86_400_000, now + 60 * 86_400_000)
        .map_err(err)?;
    let ics = gl_agenda::ics::calendar("GeoLeads Pro", &events, now);
    std::fs::write(&caminho, ics).map_err(err)?;
    Ok(events.len())
}

#[tauri::command(async)]
pub fn modelos(state: State<'_, AppState>) -> CmdResult<Vec<Template>> {
    state.db().templates().map_err(err)
}

#[tauri::command(async)]
pub fn salvar_modelo(
    state: State<'_, AppState>,
    nome: String,
    canal: String,
    corpo: String,
) -> CmdResult<i64> {
    state.db().save_template(&nome, &canal, &corpo).map_err(err)
}

#[tauri::command(async)]
pub fn excluir_modelo(state: State<'_, AppState>, nome: String) -> CmdResult<()> {
    state.db().delete_template(&nome).map_err(err)
}

#[derive(Debug, Serialize)]
pub struct Preenchido {
    pub texto: String,
    pub faltando: Vec<String>,
    pub desconhecidas: Vec<String>,
    pub whatsapp: Option<String>,
    pub email: Option<String>,
}

/// Modelo preenchido com os dados do lead, com os links prontos para abrir.
#[tauri::command(async)]
pub fn preencher_modelo(
    state: State<'_, AppState>,
    lead: i64,
    corpo: String,
    assunto: Option<String>,
) -> CmdResult<Preenchido> {
    let config = state.config();
    let db = state.db();
    let row = db.lead(lead).map_err(err)?;
    let hour = jiff::ZonedDateTime::now()
        .with_time_zone(gl_agenda::brasilia())
        .hour();
    let sender = Sender {
        name: config.nome,
        company: config.empresa,
    };
    let vars = Vars::for_lead(&row, &sender, hour);
    let r = render(&corpo, &vars);
    let whatsapp = row
        .phone
        .as_deref()
        .and_then(|p| template::whatsapp_link(p, &r.text));
    let email = row.emails.first().map(|e| {
        let subject = render(assunto.as_deref().unwrap_or(""), &vars).text;
        template::mailto_link(e, &subject, &r.text)
    });
    Ok(Preenchido {
        texto: r.text,
        faltando: r.missing,
        desconhecidas: r.unknown,
        whatsapp,
        email,
    })
}

#[tauri::command(async)]
pub fn automacoes(state: State<'_, AppState>) -> CmdResult<Vec<Value>> {
    let tz = gl_agenda::brasilia();
    let list = state.db().automations().map_err(err)?;
    Ok(list
        .into_iter()
        .map(|a| {
            let schedule: Option<Schedule> = a
                .schedule
                .as_deref()
                .and_then(|s| serde_json::from_str(s).ok());
            let proxima = schedule.as_ref().and_then(|s| {
                s.next_after(a.last_run_at.unwrap_or_else(gl_db::now_ms), &tz)
                    .ok()
            });
            json!({
                "id": a.id, "nome": a.name, "projeto": a.project_id, "ativa": a.enabled,
                "regra": serde_json::from_str::<Value>(&a.rule).unwrap_or(Value::Null),
                "quando": schedule.as_ref().map(Schedule::describe),
                "proxima": proxima, "ultima": a.last_run_at,
            })
        })
        .collect())
}

#[tauri::command(async)]
pub fn criar_automacao(
    state: State<'_, AppState>,
    nome: String,
    projeto: Option<ProjectId>,
    regra: Value,
    agenda: Option<Value>,
) -> CmdResult<i64> {
    let rule: Rule = serde_json::from_value(regra).map_err(|e| format!("Regra inválida: {e}"))?;
    let schedule: Option<Schedule> = agenda
        .map(serde_json::from_value)
        .transpose()
        .map_err(|e| format!("Agenda inválida: {e}"))?;
    if let Some(s) = &schedule {
        s.validate()?;
    }
    state
        .db()
        .create_automation(
            projeto,
            &nome,
            &serde_json::to_string(&rule).map_err(err)?,
            schedule
                .map(|s| serde_json::to_string(&s))
                .transpose()
                .map_err(err)?
                .as_deref(),
        )
        .map_err(err)
}

#[tauri::command(async)]
pub fn alternar_automacao(state: State<'_, AppState>, id: i64, ativa: bool) -> CmdResult<()> {
    state.db().set_automation_enabled(id, ativa).map_err(err)
}

#[tauri::command(async)]
pub fn excluir_automacao(state: State<'_, AppState>, id: i64) -> CmdResult<()> {
    state.db().delete_automation(id).map_err(err)
}

/// Automações agendadas vencidas (desde a última execução, ou desde a criação).
pub fn due(list: &[Automation], now: i64) -> Vec<(Automation, Rule)> {
    let tz = gl_agenda::brasilia();
    list.iter()
        .filter(|a| a.enabled)
        .filter_map(|a| {
            let schedule: Schedule = serde_json::from_str(a.schedule.as_deref()?).ok()?;
            let rule: Rule = serde_json::from_str(&a.rule).ok()?;
            let since = a.last_run_at.unwrap_or(now - 60_000);
            schedule
                .is_due(since, now, &tz)
                .ok()
                .filter(|d| *d)
                .map(|_| (a.clone(), rule))
        })
        .collect()
}

/// Confere a cada minuto se alguma automação agendada venceu e roda.
/// Roda as automações de evento ativas cujo gatilho casa com `casa`, em cada lead dado (respeitando
/// o projeto da automação). Devolve quantos efeitos foram aplicados.
pub fn disparar(
    db: &gl_db::Db,
    config: &crate::state::Config,
    casa: impl Fn(&Trigger) -> bool,
    leads: &[i64],
) -> usize {
    let Ok(list) = db.automations() else {
        return 0;
    };
    let regras: Vec<_> = list
        .iter()
        .filter(|a| a.enabled && a.schedule.is_none())
        .filter_map(|a| Some((a, serde_json::from_str::<Rule>(&a.rule).ok()?)))
        .filter(|(_, r)| casa(&r.trigger))
        .collect();
    if regras.is_empty() {
        return 0;
    }
    let sender = Sender {
        name: config.nome.clone(),
        company: config.empresa.clone(),
    };
    let week = WorkWeek::default();
    let mut total = 0;
    for &lead in leads {
        let projeto: Option<i64> = db
            .connection()
            .query_row("SELECT project_id FROM leads WHERE id = ?1", [lead], |r| {
                r.get(0)
            })
            .ok();
        for (a, rule) in &regras {
            if a.project_id.is_some() && a.project_id != projeto {
                continue;
            }
            let ctx = Context {
                db,
                week: &week,
                sender: &sender,
                now_ms: gl_db::now_ms(),
                name: &a.name,
            };
            match run_for_lead(rule, lead, &ctx) {
                Ok(effects) => total += effects.len(),
                Err(e) => tracing::warn!("automação {}: {e}", a.name),
            }
        }
    }
    total
}

pub fn spawn_scheduler(app: AppHandle) {
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(std::time::Duration::from_secs(60));
            let state = app.state::<AppState>();
            let Ok(db) = state.open_db() else { continue };
            let now = gl_db::now_ms();
            let Ok(list) = db.automations() else { continue };
            let config = state.config();
            let sender = Sender {
                name: config.nome.clone(),
                company: config.empresa.clone(),
            };
            let week = WorkWeek::default();
            for (a, rule) in due(&list, now) {
                let ctx = Context {
                    db: &db,
                    week: &week,
                    sender: &sender,
                    now_ms: now,
                    name: &a.name,
                };
                let effects = run_scheduled(&rule, a.project_id, &ctx);
                let _ = db.mark_automation_run(a.id, now);
                let _ = app.emit(
                    "automacao",
                    json!({ "id": a.id, "nome": a.name, "projeto": a.project_id, "efeitos": effects.as_ref().ok(), "erro": effects.as_ref().err().map(ToString::to_string) }),
                );
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn automacao_vencida() {
        let rule = json!({"trigger": "scheduled", "actions": []});
        let a = Automation {
            id: 1,
            project_id: None,
            name: "a".into(),
            rule: rule.to_string(),
            schedule: Some(json!({"every": {"hours": 1}}).to_string()),
            enabled: true,
            last_run_at: Some(0),
        };
        let now = 3 * 3_600_000;
        assert_eq!(due(std::slice::from_ref(&a), now).len(), 1);
        let off = Automation {
            enabled: false,
            ..a
        };
        assert!(due(&[off], now).is_empty());
    }
}

/// Marca um compromisso para um lead (ligação, reunião ou vídeo) e registra no histórico.
#[tauri::command(async)]
pub fn agendar(
    state: State<'_, AppState>,
    lead: i64,
    tipo: String,
    titulo: String,
    quando: i64,
    minutos: Option<i64>,
) -> CmdResult<i64> {
    let kind = match tipo.as_str() {
        "reuniao" | "video" | "visita" => tipo,
        _ => "ligacao".to_string(),
    };
    let db = state.db();
    let id = db
        .schedule(&NewEvent {
            lead_id: Some(lead),
            kind,
            title: titulo.clone(),
            starts_at: quando,
            ends_at: quando + minutos.unwrap_or(15).clamp(5, 480) * 60_000,
            notes: None,
        })
        .map_err(err)?;
    let _ = db.add_activity(lead, "agenda", &format!("Agendado: {titulo}"));
    Ok(id)
}
