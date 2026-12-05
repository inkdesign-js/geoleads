//! Projetos, Base de dados, planilha e importação do app anterior.

use std::collections::BTreeMap;

use gl_db::{Activity, Contact, Decision, Event, LeadRow, NewProject, Project, ProjectId};
use gl_export::{ExportLead, LeadWorkbook, Summary, leads_sheet};
use serde::Serialize;
use serde_json::{Value, json};
use tauri::{AppHandle, Emitter, State};

use crate::state::{AppState, CmdResult, err};

/// Números da tela inicial.
#[derive(Debug, Serialize)]
pub struct Painel {
    pub projetos: usize,
    pub leads: i64,
    pub por_etapa: BTreeMap<String, i64>,
    pub ligacoes_hoje: usize,
}

#[tauri::command(async)]
pub fn painel(state: State<'_, AppState>) -> CmdResult<Painel> {
    let db = state.db();
    let projetos = db.projects().map_err(err)?;
    let mut por_etapa = BTreeMap::new();
    let mut stmt = db
        .connection()
        .prepare("SELECT stage, COUNT(*) FROM leads WHERE deleted_at IS NULL GROUP BY stage")
        .map_err(err)?;
    let rows = stmt
        .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)))
        .map_err(err)?;
    for row in rows.flatten() {
        por_etapa.insert(row.0, row.1);
    }
    let now = gl_db::now_ms();
    let fim = now + 24 * 3_600_000;
    let ligacoes_hoje = db
        .events_between(now - 12 * 3_600_000, fim)
        .map_err(err)?
        .iter()
        .filter(|e| e.outcome.is_none())
        .count();
    Ok(Painel {
        projetos: projetos.len(),
        leads: por_etapa.values().sum(),
        por_etapa,
        ligacoes_hoje,
    })
}

#[tauri::command(async)]
pub fn projetos(state: State<'_, AppState>) -> CmdResult<Vec<Project>> {
    state.db().projects().map_err(err)
}

#[tauri::command(async)]
pub fn criar_projeto(
    state: State<'_, AppState>,
    nome: String,
    palavra: String,
    local: String,
) -> CmdResult<ProjectId> {
    let nome = if nome.trim().is_empty() {
        format!("{} em {}", palavra.trim(), local.trim())
    } else {
        nome.trim().to_string()
    };
    state
        .db()
        .create_project(&NewProject::new(&nome, palavra.trim(), local.trim()))
        .map_err(err)
}

#[tauri::command(async)]
pub fn renomear_projeto(state: State<'_, AppState>, id: ProjectId, nome: String) -> CmdResult<()> {
    state.db().rename_project(id, nome.trim()).map_err(err)
}

#[tauri::command(async)]
pub fn excluir_projeto(state: State<'_, AppState>, id: ProjectId) -> CmdResult<()> {
    state.db().trash_project(id).map_err(err)
}

/// Leads de um projeto (ou de todos), com busca de texto opcional.
#[tauri::command(async)]
pub fn leads(
    state: State<'_, AppState>,
    projeto: Option<ProjectId>,
    busca: Option<String>,
) -> CmdResult<Vec<LeadRow>> {
    let db = state.db();
    match busca.as_deref().map(str::trim).filter(|b| !b.is_empty()) {
        Some(text) => db.search(text, projeto).map_err(err),
        None => match projeto {
            Some(p) => db.leads(p).map_err(err),
            None => {
                let mut all = Vec::new();
                for p in db.projects().map_err(err)? {
                    all.extend(db.leads(p.id).map_err(err)?);
                }
                Ok(all)
            }
        },
    }
}

/// Tudo de um lead para o painel lateral.
#[derive(Debug, Serialize)]
pub struct LeadDetalhe {
    pub lead: LeadRow,
    pub contatos: Vec<Contact>,
    pub atividades: Vec<Activity>,
    pub decisoes: Vec<Decision>,
    pub eventos: Vec<Event>,
    /// Horário de funcionamento por dia, quando o Maps informou.
    pub horario: Vec<(String, String)>,
}

pub fn business_data(db: &gl_db::Db, business: i64) -> Option<gl_core::maps::Place> {
    let data: Option<String> = db
        .connection()
        .query_row(
            "SELECT data FROM businesses WHERE id = ?1",
            [business],
            |r| r.get(0),
        )
        .ok()
        .flatten();
    data.and_then(|d| serde_json::from_str(&d).ok())
}

#[tauri::command(async)]
pub fn lead(state: State<'_, AppState>, id: i64) -> CmdResult<LeadDetalhe> {
    let db = state.db();
    let lead = db.lead(id).map_err(err)?;
    let horario = business_data(&db, lead.business_id)
        .map(|p| {
            p.opening_hours
                .into_iter()
                .map(|d| (d.day, d.text))
                .collect()
        })
        .unwrap_or_default();
    Ok(LeadDetalhe {
        contatos: db.contacts(lead.business_id).map_err(err)?,
        atividades: db.activities(id).map_err(err)?,
        decisoes: db.decisions(id).map_err(err)?,
        eventos: db.events_for_lead(id).map_err(err)?,
        horario,
        lead,
    })
}

#[tauri::command(async)]
pub fn mudar_etapa(state: State<'_, AppState>, id: i64, etapa: String) -> CmdResult<()> {
    let db = state.db();
    // `set_stage` já registra "antiga → nova" no histórico.
    db.set_stage(id, &etapa).map_err(err)?;
    crate::agenda::disparar(
        &db,
        &state.config(),
        |t| matches!(t, gl_automation::Trigger::StageChanged { to } if *to == etapa),
        &[id],
    );
    Ok(())
}

/// Anotação no histórico do lead.
#[tauri::command(async)]
pub fn anotar(state: State<'_, AppState>, id: i64, texto: String) -> CmdResult<i64> {
    let texto = texto.trim();
    if texto.is_empty() {
        return Err("Escreva a anotação antes de salvar.".into());
    }
    state.db().add_activity(id, "nota", texto).map_err(err)
}

#[tauri::command(async)]
pub fn salvar_notas(state: State<'_, AppState>, id: i64, notas: String) -> CmdResult<()> {
    state.db().set_notes(id, &notas).map_err(err)
}

#[tauri::command(async)]
pub fn salvar_etiquetas(
    state: State<'_, AppState>,
    id: i64,
    etiquetas: Vec<String>,
) -> CmdResult<()> {
    let tags: Vec<String> = etiquetas
        .iter()
        .map(|t| t.trim().to_string())
        .filter(|t| !t.is_empty())
        .collect();
    state.db().set_tags(id, &tags).map_err(err)
}

/// E-mail que vai para a planilha: o qualificado; senão um aproveitável; senão o primeiro.
/// Devolve também se ele é qualificado.
pub fn melhor_email(contacts: &[Contact]) -> (String, bool) {
    use gl_enrich::email::{Deliverability, Quality, is_qualified};
    let emails: Vec<(&Contact, Option<gl_enrich::Verified>)> = contacts
        .iter()
        .filter(|c| c.kind == "email")
        .map(|c| {
            let v = c
                .verification
                .as_deref()
                .and_then(|v| serde_json::from_str(v).ok());
            (c, v)
        })
        .collect();
    if let Some((c, _)) = emails
        .iter()
        .find(|(_, v)| v.as_ref().is_some_and(is_qualified))
    {
        return (c.value.clone(), true);
    }
    let aproveitavel = |v: &Option<gl_enrich::Verified>| {
        v.as_ref().is_some_and(|v| {
            v.deliverability != Deliverability::Invalid && v.quality != Quality::Unusable
        })
    };
    let c = emails
        .iter()
        .find(|(_, v)| aproveitavel(v))
        .or_else(|| emails.first())
        .map(|(c, _)| c.value.clone())
        .unwrap_or_default();
    (c, false)
}

/// Situação do melhor e-mail do lead: qualificado, arriscado, invalido ou sem verificar.
fn situacao_email(contacts: &[Contact]) -> Option<&'static str> {
    use gl_enrich::email::{Deliverability, Quality, is_qualified};
    let vs: Vec<gl_enrich::Verified> = contacts
        .iter()
        .filter(|c| c.kind == "email")
        .filter_map(|c| serde_json::from_str(c.verification.as_deref()?).ok())
        .collect();
    if vs.is_empty() {
        return None;
    }
    if vs.iter().any(is_qualified) {
        return Some("qualificado");
    }
    if vs
        .iter()
        .any(|v| v.deliverability != Deliverability::Invalid && v.quality != Quality::Unusable)
    {
        return Some("arriscado");
    }
    Some("invalido")
}

/// Se o arquivo já existe, acrescenta " (2)", " (3)"… antes da extensão.
pub fn caminho_livre(caminho: &str) -> String {
    let p = std::path::Path::new(caminho);
    if !p.exists() {
        return caminho.to_string();
    }
    let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or("leads");
    let ext = p
        .extension()
        .and_then(|s| s.to_str())
        .map(|e| format!(".{e}"))
        .unwrap_or_default();
    let dir = p.parent().unwrap_or(std::path::Path::new(""));
    (2..)
        .map(|n| dir.join(format!("{stem} ({n}){ext}")))
        .find(|c| !c.exists())
        .map(|c| c.to_string_lossy().into_owned())
        .unwrap_or_else(|| caminho.to_string())
}

/// Cabeçalho da planilha → chave do CSV/JSON (para o filtro de colunas).
const CHAVES: &[(&str, &[&str])] = &[
    ("Nome", &["nome"]),
    ("Categoria", &["categoria"]),
    ("Nota", &["nota"]),
    ("Avaliações", &["avaliacoes"]),
    ("Telefone", &["telefone"]),
    ("E-mail", &["email", "email_qualificado"]),
    ("Site", &["site"]),
    ("Instagram", &["instagram"]),
    ("Facebook", &["facebook"]),
    ("Endereço", &["endereco"]),
    ("Etapa", &["etapa"]),
    ("Score", &["score"]),
    ("Latitude", &["latitude"]),
    ("Longitude", &["longitude"]),
    ("Mapa", &["maps"]),
];

fn chave_escolhida(colunas: &Option<Vec<String>>, chave: &str) -> bool {
    let Some(cols) = colunas else { return true };
    CHAVES
        .iter()
        .filter(|(_, ks)| ks.contains(&chave))
        .any(|(h, _)| *h == "Nome" || cols.iter().any(|c| c == h))
}

/// Linha da planilha a partir do lead e dos contatos gravados.
pub fn export_lead(
    lead: &LeadRow,
    contacts: &[Contact],
    place: Option<&gl_core::maps::Place>,
) -> ExportLead {
    let social = |host: &str| {
        contacts
            .iter()
            .find(|c| c.kind == "social" && c.value.contains(host))
            .map(|c| c.value.clone())
            .unwrap_or_default()
    };
    let (email, qualified) = melhor_email(contacts);
    let hours: serde_json::Map<String, Value> = place
        .map(|p| {
            p.opening_hours
                .iter()
                .map(|d| (d.day.clone(), Value::String(d.text.clone())))
                .collect()
        })
        .unwrap_or_default();
    let opt = |o: &Option<String>| o.clone().unwrap_or_default();
    ExportLead {
        name: lead.name.clone(),
        category: opt(&lead.category),
        rating: lead.rating,
        reviews: lead.reviews,
        phone: opt(&lead.phone),
        email,
        email_qualified: qualified,
        website: opt(&lead.website),
        instagram: social("instagram.com"),
        facebook: social("facebook.com"),
        address: opt(&lead.address),
        opening_hours: if hours.is_empty() {
            String::new()
        } else {
            Value::Object(hours).to_string()
        },
        stage: lead.stage.clone(),
        score: lead.score,
        latitude: lead.latitude,
        longitude: lead.longitude,
        maps_url: opt(&lead.maps_url),
    }
}

#[derive(Debug, Serialize)]
pub struct Exportado {
    pub caminho: String,
    pub linhas: usize,
}

/// Colunas dos arquivos CSV e JSON, na ordem da planilha.
fn campos(l: &ExportLead) -> Vec<(&'static str, Value)> {
    let opt = |v: &str| {
        if v.is_empty() {
            Value::Null
        } else {
            Value::from(v)
        }
    };
    vec![
        ("nome", Value::from(l.name.as_str())),
        ("categoria", opt(&l.category)),
        ("nota", json!(l.rating)),
        ("avaliacoes", json!(l.reviews)),
        ("telefone", opt(&l.phone)),
        ("email", opt(&l.email)),
        ("email_qualificado", Value::from(l.email_qualified)),
        ("site", opt(&l.website)),
        ("instagram", opt(&l.instagram)),
        ("facebook", opt(&l.facebook)),
        ("endereco", opt(&l.address)),
        ("etapa", opt(&l.stage)),
        ("score", json!(l.score)),
        ("latitude", json!(l.latitude)),
        ("longitude", json!(l.longitude)),
        ("maps", opt(&l.maps_url)),
    ]
}

/// CSV com `;` e BOM, que o Excel em português abre com acentos e colunas certas.
pub fn to_csv(rows: &[ExportLead], colunas: &Option<Vec<String>>) -> String {
    let cell = |v: &Value| {
        let t = match v {
            Value::Null => String::new(),
            Value::String(s) => s.clone(),
            Value::Bool(b) => {
                if *b {
                    "sim".into()
                } else {
                    "não".into()
                }
            }
            Value::Number(n) => n.to_string().replace('.', ","),
            other => other.to_string(),
        };
        if t.contains([';', '"', '\n', '\r']) {
            format!("\"{}\"", t.replace('"', "\"\""))
        } else {
            t
        }
    };
    let mut out = String::from("\u{feff}");
    let campos = |r: &ExportLead| -> Vec<(&'static str, Value)> {
        campos(r)
            .into_iter()
            .filter(|(k, _)| chave_escolhida(colunas, k))
            .collect()
    };
    let header = campos(&ExportLead::default());
    out.push_str(&header.iter().map(|(k, _)| *k).collect::<Vec<_>>().join(";"));
    out.push_str("\r\n");
    for r in rows {
        out.push_str(
            &campos(r)
                .iter()
                .map(|(_, v)| cell(v))
                .collect::<Vec<_>>()
                .join(";"),
        );
        out.push_str("\r\n");
    }
    out
}

#[tauri::command(async)]
pub fn exportar_planilha(
    state: State<'_, AppState>,
    projeto: ProjectId,
    caminho: String,
    formato: Option<String>,
    so_qualificados: Option<bool>,
    incluir_arriscados: Option<bool>,
    colunas: Option<Vec<String>>,
) -> CmdResult<Exportado> {
    let db = state.db();
    let p = db.project(projeto).map_err(err)?;
    let now = jiff::ZonedDateTime::now().with_time_zone(gl_agenda::brasilia());
    let mut summary = Summary::new(
        &p.name,
        &p.keyword,
        &p.location,
        &now.strftime("%d/%m/%Y %H:%M").to_string(),
    );
    let mut rows = Vec::new();
    let caminho = caminho_livre(&caminho);
    let so = so_qualificados.unwrap_or(false);
    let arriscados = incluir_arriscados.unwrap_or(false);
    for l in db.leads(projeto).map_err(err)? {
        let contacts = db.contacts(l.business_id).map_err(err)?;
        let row = export_lead(&l, &contacts, business_data(&db, l.business_id).as_ref());
        // "Só qualificados" deixa de fora o resto; com "arriscados", entra também o e-mail
        // que o domínio aceita mas tem algum risco (provedor gratuito, papel genérico…).
        let entra = !so
            || row.email_qualified
            || (arriscados && situacao_email(&contacts) == Some("arriscado"));
        if entra {
            rows.push(row);
        }
    }
    match formato.as_deref().unwrap_or("xlsx") {
        "csv" => std::fs::write(&caminho, to_csv(&rows, &colunas)).map_err(err)?,
        "json" => {
            let list: Vec<Value> = rows
                .iter()
                .map(|r| {
                    Value::Object(
                        campos(r)
                            .into_iter()
                            .filter(|(k, _)| chave_escolhida(&colunas, k))
                            .map(|(k, v)| (k.to_string(), v))
                            .collect(),
                    )
                })
                .collect();
            let text = serde_json::to_string_pretty(&list).map_err(err)?;
            std::fs::write(&caminho, text).map_err(err)?;
        }
        _ => {
            let mut sheet = leads_sheet(&rows, &mut summary);
            if let Some(cols) = &colunas {
                sheet.retain_columns(|h| h == "Nome" || cols.iter().any(|c| c == h));
            }
            let mut book = LeadWorkbook::new(summary);
            book.add_sheet(sheet);
            book.save(&caminho).map_err(err)?;
        }
    }
    Ok(Exportado {
        caminho,
        linhas: rows.len(),
    })
}

/// Pastas do app anterior neste PC e quantos projetos há nelas.
#[tauri::command(async)]
pub fn legado_encontrado() -> Value {
    let roots = gl_import::default_roots();
    let projetos: usize = roots
        .iter()
        .map(|r| gl_import::find_projects(r).len())
        .sum();
    json!({ "pastas": roots, "projetos": projetos })
}

#[tauri::command(async)]
pub fn importar_legado(
    app: AppHandle,
    state: State<'_, AppState>,
    pastas: Option<Vec<String>>,
) -> CmdResult<Value> {
    let roots: Vec<std::path::PathBuf> = match pastas {
        Some(p) if !p.is_empty() => p.into_iter().map(Into::into).collect(),
        _ => gl_import::default_roots(),
    };
    let db = state.open_db()?;
    let report = gl_import::import_all(&db, &roots, |p| {
        let _ = app.emit(
            "importacao",
            json!({ "nome": p.name, "leads": p.leads, "ja": p.already_imported, "problemas": p.problems.len() }),
        );
    });
    let problemas: Vec<String> = report
        .projects
        .iter()
        .flat_map(|p| p.problems.iter())
        .map(|(f, why)| format!("{}: {why}", f.display()))
        .take(50)
        .collect();
    Ok(json!({
        "importados": report.imported(),
        "leads": report.leads(),
        "problemas": problemas,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn caminho_livre_numera() {
        let dir = std::env::temp_dir().join(format!("gl-livre-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let a = dir.join("leads.csv");
        let a = a.to_string_lossy().into_owned();
        assert_eq!(caminho_livre(&a), a);
        std::fs::write(&a, "x").unwrap();
        assert!(caminho_livre(&a).ends_with("leads (2).csv"));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn csv_com_ponto_e_virgula_e_aspas() {
        let r = ExportLead {
            name: "Bar \"do Zé\"; Centro".into(),
            rating: Some(4.5),
            email_qualified: true,
            ..Default::default()
        };
        let csv = to_csv(std::slice::from_ref(&r), &None);
        assert!(csv.starts_with("\u{feff}nome;categoria;nota;"));
        let linha = csv.lines().nth(1).unwrap();
        assert!(linha.starts_with("\"Bar \"\"do Zé\"\"; Centro\";;4,5;;;;sim;"));
        // Filtro de colunas: o nome sempre fica; o e-mail leva junto a marca de qualificado.
        let so = to_csv(&[r], &Some(vec!["E-mail".into()]));
        assert!(so.starts_with("\u{feff}nome;email;email_qualificado\r\n"));
    }

    #[test]
    fn planilha_usa_contatos_gravados() {
        let db = gl_db::Db::open_in_memory().unwrap();
        let p = db
            .create_project(&NewProject::new("x", "padaria", "Curitiba"))
            .unwrap();
        let place = gl_core::maps::Place {
            name: "Padaria Sol".into(),
            cid: "123".into(),
            phone: Some("(41) 3333-4444".into()),
            opening_hours: vec![gl_core::maps::OpeningDay {
                day: "segunda-feira".into(),
                text: "07:00–19:00".into(),
                ..Default::default()
            }],
            ..Default::default()
        };
        let (lead, _) = db.save_place(p, &place, None, Some(1)).unwrap();
        let row = db.lead(lead).unwrap();
        db.add_contact(
            row.business_id,
            gl_db::ContactKind::Email,
            "Oi@Sol.com.br",
            "site",
        )
        .unwrap();
        db.add_contact(
            row.business_id,
            gl_db::ContactKind::Social,
            "https://instagram.com/sol",
            "site",
        )
        .unwrap();
        let contacts = db.contacts(row.business_id).unwrap();
        let data = business_data(&db, row.business_id);
        let e = export_lead(&row, &contacts, data.as_ref());
        assert_eq!(e.email, "oi@sol.com.br");
        assert_eq!(e.instagram, "https://instagram.com/sol");
        assert!(e.opening_hours.contains("segunda-feira"));
        assert!(!e.email_qualified);
    }
}
