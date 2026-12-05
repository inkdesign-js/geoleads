//! Verificação de e-mails de um projeto (modal "Conferindo e-mails" do canvas).
//!
//! Nada é enviado: confere sintaxe, se o domínio recebe e-mail (MX) e os riscos comerciais.
//! Resultados já gravados são reaproveitados ("do cache"), a menos que o usuário peça para refazer.

use std::sync::Arc;
use std::sync::atomic::Ordering;

use gl_db::ProjectId;
use gl_enrich::email::{
    Candidate, Deliverability, Quality, Verified, is_qualified, is_valid_syntax,
};
use serde::Serialize;
use serde_json::json;
use tauri::{AppHandle, Emitter, Manager, State};

use crate::state::{AppState, CmdResult, err};

/// Como um lead ficou depois da verificação.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Situacao {
    Qualificado,
    Inconclusivo,
    Invalido,
    Erro,
}

/// Contagens que o modal mostra.
#[derive(Debug, Default, Clone, Serialize, PartialEq, Eq)]
pub struct Contagem {
    pub qualificados: usize,
    pub inconclusivos: usize,
    pub invalidos: usize,
    pub erros: usize,
    pub sem_email: usize,
    pub do_cache: usize,
}

impl Contagem {
    fn somar(&mut self, s: Situacao) {
        match s {
            Situacao::Qualificado => self.qualificados += 1,
            Situacao::Inconclusivo => self.inconclusivos += 1,
            Situacao::Invalido => self.invalidos += 1,
            Situacao::Erro => self.erros += 1,
        }
    }
}

/// Situação do lead pelo melhor e-mail dele.
pub fn situacao(verificados: &[Verified]) -> Situacao {
    if verificados.iter().any(is_qualified) {
        return Situacao::Qualificado;
    }
    let invalido = |v: &Verified| {
        v.deliverability == Deliverability::Invalid || v.quality == Quality::Unusable
    };
    if !verificados.is_empty() && verificados.iter().all(invalido) {
        return Situacao::Invalido;
    }
    // Falha passageira de DNS em todos: vale tentar de novo depois.
    let falhou = |v: &Verified| {
        v.deliverability == Deliverability::Unknown && !v.reasons.iter().any(|r| r == "ImplicitMX")
    };
    if !verificados.is_empty() && verificados.iter().all(|v| invalido(v) || falhou(v)) {
        return Situacao::Erro;
    }
    Situacao::Inconclusivo
}

/// Confere os e-mails dos leads do projeto. Eventos "verificacao": inicio, lead e fim.
#[tauri::command(async)]
pub fn verificar_emails(
    app: AppHandle,
    state: State<'_, AppState>,
    projeto: ProjectId,
    refazer: Option<bool>,
) -> CmdResult<u64> {
    let refazer = refazer.unwrap_or(false);
    let db = state.open_db()?;
    let leads = db.leads(projeto).map_err(err)?;
    // (lead, empresa, site, contatos de e-mail)
    let mut fila = Vec::new();
    let mut conta = Contagem::default();
    let mut sintaxe_ruim = 0usize;
    for l in leads {
        let emails: Vec<_> = db
            .contacts(l.business_id)
            .map_err(err)?
            .into_iter()
            .filter(|c| c.kind == "email")
            .collect();
        if emails.is_empty() {
            conta.sem_email += 1;
            continue;
        }
        sintaxe_ruim += emails.iter().filter(|c| !is_valid_syntax(&c.value)).count();
        let cache: Vec<Verified> = emails
            .iter()
            .filter_map(|c| serde_json::from_str(c.verification.as_deref()?).ok())
            .collect();
        if !refazer && cache.len() == emails.len() {
            conta.do_cache += 1;
            conta.somar(situacao(&cache));
            continue;
        }
        fila.push((l.id, l.website.unwrap_or_default(), emails));
    }
    let (job, stop) = state.start_job();
    std::thread::spawn(move || {
        let total = fila.len();
        let emails_total: usize = fila.iter().map(|(_, _, e)| e.len()).sum();
        let _ = app.emit(
            "verificacao",
            json!({ "job": job, "tipo": "inicio", "total": total, "emails": emails_total,
                    "sintaxeRuim": sintaxe_ruim, "contagem": conta }),
        );
        let rt = match tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
        {
            Ok(rt) => rt,
            Err(e) => {
                let _ = app.emit(
                    "verificacao",
                    json!({ "job": job, "tipo": "fim", "erro": e.to_string(), "contagem": conta }),
                );
                app.state::<AppState>().finish_job(job);
                return;
            }
        };
        let resultado = rt.block_on(async {
            let dns = Arc::new(gl_enrich::DnsVerifier::system()?);
            let mut feitos = 0usize;
            let mut conferidos = 0usize;
            for (lead, site, emails) in &fila {
                if stop.load(Ordering::Relaxed) {
                    break;
                }
                let candidatos: Vec<Candidate> = emails
                    .iter()
                    .map(|c| Candidate {
                        original: c.value.clone(),
                        address: c.value.clone(),
                        evidence: Vec::new(),
                    })
                    .collect();
                let verificados = gl_enrich::verify_all(&candidatos, site, &*dns).await;
                for (c, v) in emails.iter().zip(&verificados) {
                    if let Ok(js) = serde_json::to_string(v) {
                        let _ = db.set_contact_verification(c.id, &js);
                    }
                }
                let s = situacao(&verificados);
                conta.somar(s);
                if s == Situacao::Qualificado {
                    let _ = db.add_activity(*lead, "verificacao", "E-mail conferido: qualificado");
                }
                feitos += 1;
                conferidos += emails.len();
                let _ = app.emit(
                    "verificacao",
                    json!({ "job": job, "tipo": "lead", "feitos": feitos, "total": total,
                            "conferidos": conferidos, "emails": emails_total, "contagem": conta }),
                );
            }
            Ok::<_, String>(())
        });
        let _ = app.emit(
            "verificacao",
            json!({ "job": job, "tipo": "fim", "contagem": conta, "erro": resultado.err(),
                    "parado": stop.load(Ordering::Relaxed) }),
        );
        app.state::<AppState>().finish_job(job);
    });
    Ok(job)
}

#[cfg(test)]
mod tests {
    use super::*;
    use gl_enrich::email::Risks;

    fn v(d: Deliverability, q: Quality, primary: bool, reasons: &[&str]) -> Verified {
        Verified {
            address: "a@b.com.br".into(),
            primary,
            deliverability: d,
            quality: q,
            risks: Risks::default(),
            reasons: reasons.iter().map(|s| s.to_string()).collect(),
            suggested: None,
            provider: None,
            evidence: Vec::new(),
        }
    }

    #[test]
    fn situacoes() {
        use Deliverability as D;
        use Quality as Q;
        assert_eq!(
            situacao(&[v(D::DomainAcceptsMail, Q::Preferred, true, &[])]),
            Situacao::Qualificado
        );
        assert_eq!(
            situacao(&[v(D::Invalid, Q::Unusable, false, &[])]),
            Situacao::Invalido
        );
        assert_eq!(
            situacao(&[v(D::Unknown, Q::Unknown, false, &["Timeout"])]),
            Situacao::Erro
        );
        assert_eq!(
            situacao(&[v(D::Unknown, Q::Risky, false, &["ImplicitMX"])]),
            Situacao::Inconclusivo
        );
        assert_eq!(
            situacao(&[v(D::DomainAcceptsMail, Q::Risky, false, &[])]),
            Situacao::Inconclusivo
        );
    }
}
