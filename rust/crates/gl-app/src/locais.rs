//! Lista de municípios do IBGE para o modal "Onde buscar?".
//!
//! Busca na API pública de localidades do IBGE e guarda na memória enquanto o app está aberto.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

use serde::Deserialize;

use crate::state::{CmdResult, err};

/// As 27 unidades da federação.
pub const UFS: [&str; 27] = [
    "AC", "AL", "AM", "AP", "BA", "CE", "DF", "ES", "GO", "MA", "MG", "MS", "MT", "PA", "PB", "PE",
    "PI", "PR", "RJ", "RN", "RO", "RR", "RS", "SC", "SE", "SP", "TO",
];

static CACHE: LazyLock<Mutex<HashMap<String, Vec<String>>>> = LazyLock::new(Default::default);

#[derive(Deserialize)]
struct Municipio {
    nome: String,
}

/// Nomes dos municípios em ordem alfabética, a partir da resposta da API.
pub fn nomes(json: &str) -> Result<Vec<String>, serde_json::Error> {
    let mut v: Vec<String> = serde_json::from_str::<Vec<Municipio>>(json)?
        .into_iter()
        .map(|m| m.nome)
        .collect();
    v.sort_by_key(|n| gl_core::text::key(n));
    Ok(v)
}

/// Municípios de uma UF (ex.: "PR").
#[tauri::command(async)]
pub async fn cidades(uf: String) -> CmdResult<Vec<String>> {
    let uf = uf.trim().to_uppercase();
    if !UFS.contains(&uf.as_str()) {
        return Err(format!("UF desconhecida: {uf}"));
    }
    if let Some(v) = CACHE.lock().unwrap_or_else(|p| p.into_inner()).get(&uf) {
        return Ok(v.clone());
    }
    let url =
        format!("https://servicodados.ibge.gov.br/api/v1/localidades/estados/{uf}/municipios");
    let texto = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(15))
        .build()
        .map_err(err)?
        .get(url)
        .send()
        .await
        .and_then(|r| r.error_for_status())
        .map_err(|e| format!("Não deu para buscar a lista do IBGE: {e}"))?
        .text()
        .await
        .map_err(err)?;
    let v = nomes(&texto).map_err(err)?;
    CACHE
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .insert(uf, v.clone());
    Ok(v)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_resposta_do_ibge() {
        let v = nomes(
            r#"[{"id":1,"nome":"Londrina"},{"id":2,"nome":"Água Boa"},{"id":3,"nome":"Curitiba"}]"#,
        )
        .unwrap();
        assert_eq!(v, ["Água Boa", "Curitiba", "Londrina"]);
    }
}
