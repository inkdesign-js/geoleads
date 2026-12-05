//! Importador dos projetos do app anterior (WPF/.NET) para o banco novo.
//!
//! O app anterior guardava cada projeto numa pasta:
//!
//! ```text
//! projects/2026-11-30-<guid>/
//!   project.json                 busca, data, estado (Newtonsoft)
//!   project-manifest.v2.json     nome e estado (versões 1.34+), opcional
//!   lead-annotations/<sha>.json  etapa comercial, notas e etiquetas por lead
//!   <pasta do lead>/organization-data.json
//! ```
//!
//! A importação só lê esses arquivos (nunca altera a pasta antiga), é repetível (projeto já
//! importado é pulado pelo id antigo) e não para num arquivo quebrado: ele entra no relatório.

#![forbid(unsafe_code)]

pub mod legacy;

use std::path::{Path, PathBuf};

use gl_db::{Db, NewProject};
use serde_json::Value;
use tracing::{info, warn};

pub use legacy::{LegacyLead, LegacyProject, read_project};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Db(#[from] gl_db::Error),
    #[error("arquivo {path}: {message}")]
    File { path: PathBuf, message: String },
}

pub type Result<T> = std::result::Result<T, Error>;

/// Pastas onde o app anterior guardava projetos neste PC (as que existirem).
pub fn default_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    if let Some(local) = std::env::var_os("LOCALAPPDATA").map(PathBuf::from) {
        roots.push(local.join("GeoLeadsPro").join("projects"));
        roots.push(local.join("GeoLeadsPro-v2-preview").join("projects"));
    }
    if let Some(shared) = std::env::var_os("PROGRAMDATA").map(PathBuf::from) {
        roots.push(shared.join("PIC").join("GeoLeadsPro").join("projects"));
    }
    roots.into_iter().filter(|p| p.is_dir()).collect()
}

/// Pastas de projeto (com `project.json`) dentro de uma raiz.
pub fn find_projects(root: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(root) else {
        return Vec::new();
    };
    let mut out: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir() && p.join("project.json").is_file())
        .collect();
    out.sort();
    out
}

/// Resultado da importação de um projeto.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProjectReport {
    pub folder: PathBuf,
    pub name: String,
    pub project_id: Option<i64>,
    /// Já tinha sido importado antes.
    pub already_imported: bool,
    pub leads: usize,
    pub duplicates: usize,
    pub contacts: usize,
    pub annotations: usize,
    /// Arquivos que não puderam ser lidos (caminho e motivo).
    pub problems: Vec<(PathBuf, String)>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Report {
    pub projects: Vec<ProjectReport>,
}

impl Report {
    pub fn imported(&self) -> usize {
        self.projects
            .iter()
            .filter(|p| p.project_id.is_some() && !p.already_imported)
            .count()
    }
    pub fn leads(&self) -> usize {
        self.projects.iter().map(|p| p.leads).sum()
    }
    pub fn problems(&self) -> usize {
        self.projects.iter().map(|p| p.problems.len()).sum()
    }
}

/// Importa todos os projetos das raízes.
pub fn import_all(
    db: &Db,
    roots: &[PathBuf],
    mut on_project: impl FnMut(&ProjectReport),
) -> Report {
    let mut report = Report::default();
    for root in roots {
        for folder in find_projects(root) {
            let r = import_project(db, &folder);
            on_project(&r);
            report.projects.push(r);
        }
    }
    report
}

/// Etapa do funil nova a partir do status comercial antigo, mais etiquetas extras.
pub fn stage_for(status: &Value) -> (&'static str, Option<&'static str>) {
    let code = match status {
        Value::Number(n) => n.as_i64().unwrap_or(0),
        Value::String(s) => match gl_core::text::key(s).replace(' ', "").as_str() {
            "qualified" => 1,
            "contacted" => 2,
            "negotiating" => 3,
            "won" | "converted" => 4,
            "lost" | "disqualified" => 5,
            "donotcontact" => 6,
            other => other.parse().unwrap_or(0),
        },
        _ => 0,
    };
    match code {
        1 => ("novo", Some("qualificado")),
        2 => ("contatado", None),
        3 => ("respondeu", Some("negociando")),
        4 => ("cliente", None),
        5 => ("descartado", None),
        6 => ("descartado", Some("não contatar")),
        _ => ("novo", None),
    }
}

/// Importa uma pasta de projeto. Nunca entra em pânico: problemas vão para o relatório.
pub fn import_project(db: &Db, folder: &Path) -> ProjectReport {
    let mut r = ProjectReport {
        folder: folder.to_path_buf(),
        ..Default::default()
    };
    let project = match read_project(folder) {
        Ok(p) => p,
        Err(e) => {
            r.problems.push((folder.join("project.json"), e));
            return r;
        }
    };
    r.name = project.name.clone();
    match db.project_by_legacy_id(&project.legacy_id) {
        Ok(Some(id)) => {
            r.project_id = Some(id);
            r.already_imported = true;
            return r;
        }
        Ok(None) => {}
        Err(e) => {
            r.problems.push((folder.to_path_buf(), e.to_string()));
            return r;
        }
    }
    if let Err(e) = import_into_db(db, &project, &mut r) {
        // A transação foi desfeita: nada deste projeto ficou no banco.
        r.project_id = None;
        (r.leads, r.duplicates, r.contacts, r.annotations) = (0, 0, 0, 0);
        r.problems.push((folder.to_path_buf(), e.to_string()));
        return r;
    }
    info!("importado \"{}\": {} leads", r.name, r.leads);
    r
}

fn import_into_db(db: &Db, p: &LegacyProject, r: &mut ProjectReport) -> Result<()> {
    let tx = db
        .connection()
        .unchecked_transaction()
        .map_err(gl_db::Error::from)?;
    let id = db.create_project(&NewProject::new(&p.name, &p.keyword, &p.location))?;
    r.project_id = Some(id);
    let mut by_legacy_id = std::collections::HashMap::new();
    for item in &p.leads {
        let lead = match item {
            Ok(l) => l,
            Err((path, why)) => {
                r.problems.push((path.clone(), why.clone()));
                continue;
            }
        };
        let business = db.upsert_business(&lead.business)?;
        let (lead_id, new) = db.add_lead(id, business, lead.position)?;
        if !new {
            r.duplicates += 1;
            continue;
        }
        r.leads += 1;
        for (kind, value, verification) in &lead.contacts {
            if db.add_contact(business, *kind, value, "app anterior")? {
                r.contacts += 1;
            }
            if let Some(v) = verification
                && let Some(cid) = db.contact_id(business, *kind, value)?
            {
                db.set_contact_verification(cid, v)?;
            }
        }
        for key in &lead.legacy_ids {
            by_legacy_id.insert(key.clone(), lead_id);
        }
    }
    for (path, ann) in &p.annotations {
        let Some(&lead) = ann
            .get("LeadId")
            .and_then(Value::as_str)
            .and_then(|k| by_legacy_id.get(k))
        else {
            warn!("anotação sem lead: {}", path.display());
            continue;
        };
        let (stage, tag) = stage_for(
            ann.get("CommercialStatus")
                .or_else(|| ann.get("Status"))
                .unwrap_or(&Value::Null),
        );
        if stage != "novo" {
            db.set_stage(lead, stage)?;
        }
        let mut tags: Vec<String> = ann
            .get("Tags")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(Value::as_str)
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default();
        if let Some(t) = tag
            && !tags.iter().any(|x| x == t)
        {
            tags.push(t.to_string());
        }
        if !tags.is_empty() {
            db.set_tags(lead, &tags)?;
        }
        if let Some(notes) = ann
            .get("Notes")
            .and_then(Value::as_str)
            .filter(|n| !n.trim().is_empty())
        {
            db.set_notes(lead, notes)?;
        }
        r.annotations += 1;
    }
    let run = db.start_run(id)?;
    let note = format!("Importado do app anterior ({} leads)", r.leads);
    db.finish_run(
        run,
        "importada",
        gl_db::RunTotals {
            leads_added: r.leads as i64,
            ..Default::default()
        },
        Some(&note),
    )?;
    // Por último: `finish_run` muda o estado do projeto; aqui ele volta ao estado original.
    db.set_project_origin(id, &p.legacy_id, p.created_at, &p.status)?;
    tx.commit().map_err(gl_db::Error::from)?;
    Ok(())
}
