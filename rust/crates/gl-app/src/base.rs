//! Tela Base de dados: números do arquivo, tabelas, cópias de segurança, duplicados e consultas
//! somente leitura.

use std::path::Path;
use std::time::Instant;

use serde::Serialize;
use serde_json::Value;
use tauri::State;

use crate::state::{AppState, CmdResult, err};

/// Tabelas mostradas na tela, com o nome que o usuário vê.
const TABELAS: [(&str, &str); 9] = [
    ("businesses", "empresas"),
    ("leads", "leads"),
    ("contacts", "contatos"),
    ("activities", "anotacoes"),
    ("decisions", "decisoes_ia"),
    ("events", "agenda"),
    ("runs", "coletas"),
    ("automations", "automacoes"),
    ("templates", "modelos"),
];

#[derive(Debug, Serialize)]
pub struct Copia {
    pub nome: String,
    pub bytes: u64,
    /// Data da última modificação (ms desde 1970).
    pub quando: i64,
}

#[derive(Debug, Serialize)]
pub struct BaseInfo {
    pub caminho: String,
    pub bytes: u64,
    pub tabelas: Vec<(String, i64)>,
    pub copias: Vec<Copia>,
    pub integridade: String,
}

fn copias(dir: &Path) -> Vec<Copia> {
    let mut out: Vec<Copia> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let meta = e.metadata().ok()?;
            let nome = e.file_name().to_string_lossy().into_owned();
            if !meta.is_file() || !nome.ends_with(".db") {
                return None;
            }
            let quando = meta
                .modified()
                .ok()?
                .duration_since(std::time::UNIX_EPOCH)
                .ok()?
                .as_millis() as i64;
            Some(Copia {
                nome,
                bytes: meta.len(),
                quando,
            })
        })
        .collect();
    out.sort_by_key(|c| std::cmp::Reverse(c.quando));
    out
}

#[tauri::command(async)]
pub fn base_info(state: State<'_, AppState>) -> CmdResult<BaseInfo> {
    let db = state.db();
    let conn = db.connection();
    let mut tabelas = Vec::new();
    for (tabela, nome) in TABELAS {
        let n: i64 = conn
            .query_row(&format!("SELECT COUNT(*) FROM {tabela}"), [], |r| r.get(0))
            .map_err(err)?;
        tabelas.push((nome.to_string(), n));
    }
    let integridade: String = conn
        .query_row("PRAGMA quick_check", [], |r| r.get(0))
        .map_err(err)?;
    let bytes = std::fs::metadata(&state.db_path)
        .map(|m| m.len())
        .unwrap_or(0);
    Ok(BaseInfo {
        caminho: state.db_path.to_string_lossy().into_owned(),
        bytes,
        tabelas,
        copias: copias(&state.dir.join("copias")),
        integridade,
    })
}

/// Cópia de segurança agora, além da diária (guarda as 14 últimas).
#[tauri::command(async)]
pub fn backup_agora(state: State<'_, AppState>) -> CmdResult<String> {
    let rotulo = jiff::ZonedDateTime::now()
        .strftime("%Y-%m-%d-%H%M%S")
        .to_string();
    let path = state
        .db()
        .backup(state.dir.join("copias"), &rotulo, 14)
        .map_err(err)?;
    Ok(path.to_string_lossy().into_owned())
}

#[derive(Debug, Serialize)]
pub struct Consulta {
    pub colunas: Vec<String>,
    pub linhas: Vec<Vec<Value>>,
    /// Havia mais linhas do que as devolvidas.
    pub cortada: bool,
    pub ms: u64,
}

const MAX_LINHAS: usize = 500;

/// Executa uma consulta numa conexão só de leitura: nada que o usuário digite altera o banco.
pub fn consultar_em(path: &Path, sql: &str) -> CmdResult<Consulta> {
    let sql = sql.trim().trim_end_matches(';');
    let inicio = sql
        .split_whitespace()
        .next()
        .unwrap_or_default()
        .to_lowercase();
    if !matches!(inicio.as_str(), "select" | "with") {
        return Err("Use uma consulta que comece com SELECT ou WITH.".into());
    }
    let conn = rusqlite::Connection::open_with_flags(
        path,
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY | rusqlite::OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .map_err(err)?;
    conn.pragma_update(None, "query_only", true).map_err(err)?;
    let t = Instant::now();
    let mut st = conn.prepare(sql).map_err(err)?;
    let colunas: Vec<String> = st.column_names().iter().map(|c| c.to_string()).collect();
    let n = colunas.len();
    let mut rows = st.query([]).map_err(err)?;
    let mut linhas = Vec::new();
    let mut cortada = false;
    while let Some(row) = rows.next().map_err(err)? {
        if linhas.len() == MAX_LINHAS {
            cortada = true;
            break;
        }
        let mut linha = Vec::with_capacity(n);
        for i in 0..n {
            use rusqlite::types::ValueRef;
            linha.push(match row.get_ref(i).map_err(err)? {
                ValueRef::Null => Value::Null,
                ValueRef::Integer(v) => Value::from(v),
                ValueRef::Real(v) => Value::from(v),
                ValueRef::Text(v) => Value::from(String::from_utf8_lossy(v).into_owned()),
                ValueRef::Blob(v) => Value::from(format!("({} bytes)", v.len())),
            });
        }
        linhas.push(linha);
    }
    Ok(Consulta {
        colunas,
        linhas,
        cortada,
        ms: t.elapsed().as_millis() as u64,
    })
}

#[tauri::command(async)]
pub fn consultar(state: State<'_, AppState>, sql: String) -> CmdResult<Consulta> {
    consultar_em(&state.db_path, &sql)
}

#[derive(Debug, Serialize)]
pub struct Duplicado {
    pub a: (i64, String, i64),
    pub b: (i64, String, i64),
    pub telefone: String,
}

/// Leads diferentes com o mesmo telefone (mesma empresa achada em projetos ou buscas diferentes).
#[tauri::command(async)]
pub fn duplicados(state: State<'_, AppState>) -> CmdResult<Vec<Duplicado>> {
    let db = state.db();
    let mut st = db
        .connection()
        .prepare(
            "SELECT la.id, ba.name, la.project_id, lb.id, bb.name, lb.project_id, ba.phone
             FROM leads la JOIN businesses ba ON ba.id = la.business_id
             JOIN businesses bb ON bb.phone = ba.phone AND bb.id > ba.id
             JOIN leads lb ON lb.business_id = bb.id
             WHERE ba.phone IS NOT NULL AND ba.phone <> ''
               AND la.deleted_at IS NULL AND lb.deleted_at IS NULL
             ORDER BY ba.name LIMIT 200",
        )
        .map_err(err)?;
    let rows = st
        .query_map([], |r| {
            Ok(Duplicado {
                a: (r.get(0)?, r.get(1)?, r.get(2)?),
                b: (r.get(3)?, r.get(4)?, r.get(5)?),
                telefone: r.get(6)?,
            })
        })
        .map_err(err)?;
    Ok(rows.flatten().collect())
}

/// Situação do melhor e-mail de cada lead: "qualificado", "arriscado", "invalido" ou
/// "sem_verificar". Leads sem e-mail ficam de fora.
#[tauri::command(async)]
pub fn emails_situacao(
    state: State<'_, AppState>,
    projeto: Option<i64>,
) -> CmdResult<std::collections::HashMap<i64, &'static str>> {
    use gl_enrich::email::{Deliverability, Quality, Verified, is_qualified};
    let db = state.db();
    let mut st = db
        .connection()
        .prepare(
            "SELECT l.id, c.verification FROM leads l
             JOIN contacts c ON c.business_id = l.business_id AND c.kind = 'email'
             WHERE l.deleted_at IS NULL AND (?1 IS NULL OR l.project_id = ?1)",
        )
        .map_err(err)?;
    let rows = st
        .query_map([projeto], |r| {
            Ok((r.get::<_, i64>(0)?, r.get::<_, Option<String>>(1)?))
        })
        .map_err(err)?;
    let rank = |s: &str| match s {
        "qualificado" => 3,
        "arriscado" => 2,
        "sem_verificar" => 1,
        _ => 0,
    };
    let mut out = std::collections::HashMap::new();
    for (lead, verification) in rows.flatten() {
        let situacao = match verification
            .as_deref()
            .and_then(|v| serde_json::from_str::<Verified>(v).ok())
        {
            None => "sem_verificar",
            Some(v) if is_qualified(&v) => "qualificado",
            Some(v)
                if v.deliverability == Deliverability::Invalid
                    || v.quality == Quality::Unusable =>
            {
                "invalido"
            }
            Some(_) => "arriscado",
        };
        let atual = out.entry(lead).or_insert(situacao);
        if rank(situacao) > rank(atual) {
            *atual = situacao;
        }
    }
    Ok(out)
}

/// Coletas de um projeto, da mais recente à mais antiga.
#[tauri::command(async)]
pub fn coletas(state: State<'_, AppState>, projeto: i64) -> CmdResult<Vec<gl_db::Run>> {
    state.db().runs(projeto).map_err(err)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn consulta_so_le() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("t.db");
        {
            let c = rusqlite::Connection::open(&path).unwrap();
            c.execute_batch(
                "CREATE TABLE t (a INTEGER, b TEXT); INSERT INTO t VALUES (1, 'x'), (2, NULL);",
            )
            .unwrap();
        }
        let r = consultar_em(&path, "SELECT a, b FROM t ORDER BY a;").unwrap();
        assert_eq!(r.colunas, ["a", "b"]);
        assert_eq!(r.linhas.len(), 2);
        assert_eq!(r.linhas[1][1], Value::Null);
        assert!(consultar_em(&path, "DELETE FROM t").is_err());
        // Mesmo escondida num WITH, a escrita é recusada pela conexão só de leitura.
        assert!(consultar_em(&path, "WITH x AS (SELECT 1) DELETE FROM t").is_err());
    }
}
