//! IA local: d1-2B (triagem) e LFM3-1.7B (rascunhos) pelo llama-server, com regras quando
//! não há servidor ou modelo. Os servidores sobem na primeira pergunta e fecham sozinhos ociosos.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use gl_ai::chat::Chat;
use gl_ai::drafts::{self, Author, Draft, Kind};
use gl_ai::questions::{self, Brain, Context, Decision, Fallback, LeadState, Local};
use gl_ai::sidecar::{ServerConfig, Sidecar};
use gl_ai::{SystemOne, models};
use serde_json::{Value, json};
use tauri::{AppHandle, Emitter, State};

use crate::state::{AppState, CmdResult, err};

/// Os dois servidores, criados sob demanda a partir da configuração.
#[derive(Default)]
pub struct Engines {
    servers: Mutex<Option<(Arc<Sidecar>, Arc<Sidecar>)>>,
}

impl Engines {
    /// Esquece os servidores (configuração mudou); eles fecham quando ficarem ociosos.
    pub fn forget(&self) {
        if let Some((a, b)) = self
            .servers
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .take()
        {
            tauri::async_runtime::spawn(async move {
                a.stop().await;
                b.stop().await;
            });
        }
    }

    fn get(&self, state: &AppState) -> Option<(Arc<Sidecar>, Arc<Sidecar>)> {
        let mut guard = self.servers.lock().unwrap_or_else(|p| p.into_inner());
        if guard.is_none() {
            let program = crate::llama::find(&state.config().llama_server, &state.llama_dir())?;
            let dir = state.models_dir();
            let (d1, lfm) = (models::D1_2B.path_in(&dir), models::LFM3_1_7B.path_in(&dir));
            if !d1.is_file() || !lfm.is_file() {
                return None;
            }
            // A saída de cada servidor fica num log na pasta dos modelos; o erro traz o final dele.
            let a = Sidecar::new(
                ServerConfig::decisions(&program, d1).with_log(dir.join("llama-d1.log")),
            );
            let b = Sidecar::new(
                ServerConfig::drafts(&program, lfm).with_log(dir.join("llama-lfm3.log")),
            );
            a.spawn_reaper(Duration::from_secs(30));
            b.spawn_reaper(Duration::from_secs(30));
            *guard = Some((a, b));
        }
        guard.clone()
    }
}

/// Os dois modelos já estão na pasta do app?
async fn models_ready(state: &AppState) -> bool {
    let dir = state.models_dir();
    for m in models::CATALOG {
        if !models::is_installed(&m, &dir).await {
            return false;
        }
    }
    true
}

type Servers = (Arc<Sidecar>, Arc<Sidecar>);

/// Os servidores da IA, ou o motivo de não haver. Com os modelos baixados e nenhum
/// llama-server no PC, baixa o llama.cpp (36 MB) uma vez, avisando o progresso ("download").
async fn servers(app: &AppHandle, state: &AppState) -> Result<Servers, String> {
    if let Some(s) = state.ai.get(state) {
        return Ok(s);
    }
    if !models_ready(state).await {
        return Err("os modelos ainda não foram baixados (Configurações → IA local)".into());
    }
    let mut last = u64::MAX;
    let result = crate::llama::ensure(&state.config().llama_server, &state.llama_dir(), |step| {
        if let crate::navegador::Step::Download(p) = step {
            let pct = (p.done * 100).checked_div(p.total).unwrap_or(0);
            if pct != last {
                last = pct;
                let _ = app.emit(
                    "download",
                    json!({ "nome": "llama.cpp", "feito": p.done, "total": p.total }),
                );
            }
        }
    })
    .await;
    result?;
    state
        .ai
        .get(state)
        .ok_or_else(|| "não deu para preparar o servidor da IA".into())
}

/// Avisa a interface como a avaliação foi feita: pela IA local ou pelas regras, e por quê.
fn report(app: &AppHandle, tipo: &str, model: &str, total: usize, reason: Option<&str>) {
    if let Some(r) = reason {
        tracing::warn!("IA local não usada em {tipo}: {r}");
    }
    let _ = app.emit(
        "ia",
        json!({ "tipo": tipo, "modelo": model, "total": total, "motivo": reason }),
    );
}

#[tauri::command]
pub async fn ia_estado(state: State<'_, AppState>) -> CmdResult<Value> {
    let dir = state.models_dir();
    let mut list = Vec::new();
    for m in models::CATALOG {
        list.push(json!({
            "nome": m.name, "papel": m.role, "tamanho": m.size,
            "instalado": models::is_installed(&m, &dir).await,
        }));
    }
    let configured = state.config().llama_server;
    let found = crate::llama::find(&configured, &state.llama_dir());
    Ok(json!({
        "modelos": list,
        "servidor": found.as_ref().map_or(configured, |p| p.display().to_string()),
        // Sem servidor no PC, o llama.cpp é baixado na primeira avaliação (só no Windows).
        "servidorOk": found.is_some() || cfg!(windows),
        "pasta": dir,
    }))
}

/// Baixa um modelo do catálogo (retoma downloads interrompidos) e avisa o progresso.
#[tauri::command]
pub async fn baixar_modelo(
    app: AppHandle,
    state: State<'_, AppState>,
    nome: String,
) -> CmdResult<String> {
    let model = models::CATALOG
        .into_iter()
        .find(|m| m.name == nome)
        .ok_or_else(|| format!("Modelo desconhecido: {nome}"))?;
    let mut last = 0u64;
    let path = models::ensure(&model, &state.models_dir(), |p| {
        // Avisa a cada ~1% para não inundar a interface.
        if p.total == 0 || p.done >= last + p.total / 100 || p.done == p.total {
            last = p.done;
            let _ = app.emit(
                "download",
                json!({ "nome": model.name, "feito": p.done, "total": p.total }),
            );
        }
    })
    .await
    .map_err(err)?;
    state.ai.forget();
    Ok(path.display().to_string())
}

fn context(state: &AppState, keyword: &str) -> Context {
    Context {
        keyword: keyword.to_string(),
        offer: state.config().oferta,
    }
}

/// Triagem dos leads (nicho, tipo de cadastro e chance de venda). Grava e devolve as decisões.
#[tauri::command]
pub async fn triar(
    app: AppHandle,
    state: State<'_, AppState>,
    leads: Vec<i64>,
) -> CmdResult<Vec<(i64, Vec<Decision>)>> {
    let mut items = Vec::new();
    {
        let db = state.db();
        for id in &leads {
            let l = db.lead(*id).map_err(err)?;
            let keyword = db
                .project(l.project_id)
                .map(|p| p.keyword)
                .unwrap_or_default();
            items.push((*id, LeadState::from_lead(&l), keyword));
        }
    }
    let (mut d1, mut reason) = match servers(&app, &state).await {
        Ok((d1, _)) => (Some(d1), None),
        Err(e) => (None, Some(e)),
    };
    let mut model = String::from("regras");
    let mut out = Vec::new();
    let total = items.len();
    for (index, (id, lead, keyword)) in items.into_iter().enumerate() {
        let ctx = context(&state, &keyword);
        // A tela mostra qual lead a IA está lendo agora (teste no Windows, 12/2026: sem isso não
        // havia como ver o trabalho da IA acontecendo).
        let _ = app.emit(
            "triagem",
            json!({ "fase": "avaliando", "lead": id, "nome": lead.name, "feitos": index, "total": total }),
        );
        let url = match &d1 {
            Some(s) => match s.base_url().await {
                Ok(url) => Some(url),
                // Uma falha basta: o resto da leva vai pelas regras na hora, em vez de esperar
                // o servidor de novo a cada lead.
                Err(e) => {
                    reason = Some(format!("o llama-server não subiu: {e}"));
                    d1 = None;
                    None
                }
            },
            None => None,
        };
        let decisions = match url {
            Some(url) => Local::new(SystemOne::new(url)).screen(&lead, &ctx).await,
            None => Fallback.screen(&lead, &ctx).await,
        };
        if let Some(d) = decisions.first() {
            if d.model == "regras" && reason.is_none() && d1.is_some() {
                reason = Some("o d1 não respondeu; veja llama-d1.log na pasta dos modelos".into());
            } else if d.model != "regras" {
                model = d.model.clone();
            }
        }
        {
            let db = state.db();
            questions::save(&db, id, &decisions).map_err(err)?;
            if let Some(why) = questions::should_drop(&decisions) {
                db.add_activity(id, "ia", &format!("Sugestão da IA: descartar ({why})"))
                    .map_err(err)?;
            }
        }
        // Resultado deste lead para a tela: quem avaliou, a nota (nível × 20) e se a IA sugere
        // descartar.
        let level = decisions
            .iter()
            .find(|d| d.question == questions::SALES_SCORE.key())
            .and_then(|d| d.level());
        let _ = app.emit(
            "triagem",
            json!({
                "fase": "avaliado", "lead": id, "nome": lead.name, "feitos": index + 1,
                "total": leads.len(), "modelo": decisions.first().map(|d| d.model.as_str()),
                "score": level.map(|n| n * 20), "descartar": questions::should_drop(&decisions),
            }),
        );
        out.push((id, decisions));
    }
    report(&app, "triagem", &model, out.len(), reason.as_deref());
    Ok(out)
}

/// Rascunho de mensagem para o lead (WhatsApp, e-mail, roteiro de ligação ou resumo).
#[tauri::command]
pub async fn rascunho(
    app: AppHandle,
    state: State<'_, AppState>,
    lead: i64,
    tipo: Kind,
) -> CmdResult<Draft> {
    let (lead_state, keyword) = {
        let db = state.db();
        let l = db.lead(lead).map_err(err)?;
        let keyword = db
            .project(l.project_id)
            .map(|p| p.keyword)
            .unwrap_or_default();
        (LeadState::from_lead(&l), keyword)
    };
    let config = state.config();
    let author = Author {
        name: config.nome,
        company: config.empresa,
    };
    let ctx = context(&state, &keyword);
    let (chat, reason) = match servers(&app, &state).await {
        Ok((_, lfm)) => match lfm.base_url().await {
            Ok(url) => (Some(Chat::new(url)), None),
            Err(e) => (None, Some(format!("o llama-server não subiu: {e}"))),
        },
        Err(e) => (None, Some(e)),
    };
    let draft = drafts::write(chat.as_ref(), tipo, &lead_state, &ctx, &author).await;
    report(&app, "rascunho", &draft.model, 1, reason.as_deref());
    Ok(draft)
}
