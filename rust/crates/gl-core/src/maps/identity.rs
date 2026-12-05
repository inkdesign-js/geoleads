//! Identidade de um lugar do Google Maps tirada da URL: feature id ("0x…:0x…"), CID (o segundo
//! hexadecimal em decimal, o mesmo de "?cid="), id do Knowledge Graph ("/g/…") e uma chave
//! canônica sem "@lat,lng" nem "data=". Serve para deduplicar a mesma empresa achada por buscas
//! diferentes.

use std::sync::LazyLock;

use regex::Regex;
use sha1::{Digest, Sha1};

static FEATURE_ID: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new("(?i)(?:1s|ftid=|!1s)?(0x[0-9a-f]{1,16}):(0x[0-9a-f]{1,16})").unwrap()
});
static CID_QUERY: LazyLock<Regex> =
    LazyLock::new(|| Regex::new("(?i)[?&](?:cid|ludocid)=([0-9]{5,20})").unwrap());
static KNOWLEDGE_GRAPH: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new("(?i)(?:!16s|%2116s)(?:%2F|/)g(?:%2F|/)([0-9a-z_-]{4,20})").unwrap()
});
static PLACE_COORDS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"!3d(-?[0-9]{1,3}[.][0-9]+)!4d(-?[0-9]{1,3}[.][0-9]+)").unwrap());

/// Feature id no formato "0x…:0x…" (minúsculo) ou vazio.
pub fn feature_id(url: &str) -> String {
    FEATURE_ID
        .captures(url)
        .map(|m| format!("{}:{}", &m[1], &m[2]).to_lowercase())
        .unwrap_or_default()
}

/// CID decimal (o que o Maps aceita em "maps?cid=") ou vazio.
pub fn cid(url_or_id: &str) -> String {
    if let Some(q) = CID_QUERY.captures(url_or_id) {
        return q[1].trim_start_matches('0').to_string();
    }
    let Some(m) = FEATURE_ID.captures(url_or_id) else {
        return String::new();
    };
    match u64::from_str_radix(&m[2][2..], 16) {
        Ok(v) if v != 0 => v.to_string(),
        _ => String::new(),
    }
}

/// Id do Knowledge Graph ("/g/11abc…") quando a URL traz o trecho "!16s".
pub fn knowledge_graph_id(url: &str) -> String {
    KNOWLEDGE_GRAPH
        .captures(url)
        .map(|m| format!("/g/{}", &m[1]))
        .unwrap_or_default()
}

/// Id estável do lead: "1s0x…:0x…" (mesmo formato das versões anteriores) ou, sem feature id,
/// "url-" + 16 hex do SHA-1 da chave canônica.
pub fn stable_id(url: &str) -> String {
    let f = feature_id(url);
    if !f.is_empty() {
        return format!("1s{f}");
    }
    let canonical = canonical_place_key(url);
    if canonical.is_empty() {
        return String::new();
    }
    let hash = Sha1::digest(canonical.as_bytes());
    let mut out = String::from("url-");
    for b in &hash[..8] {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

/// Chave canônica: "/maps/place/{nome}" decodificado e em minúsculas, mais as coordenadas do
/// lugar ("!3d…!4d…", arredondadas a ~100 m) quando existem. O "@lat,lng" não entra: é o centro
/// do mapa e muda de uma busca para outra.
pub fn canonical_place_key(url: &str) -> String {
    let value = url.trim();
    if value.is_empty() {
        return String::new();
    }
    let lower = value.to_lowercase();
    let Some(place) = lower.find("/place/") else {
        return match url::Url::parse(value) {
            Ok(mut u) => {
                u.set_query(None);
                u.set_fragment(None);
                u.as_str().trim_end_matches('/').to_lowercase()
            }
            Err(_) => value.trim_end_matches('/').to_lowercase(),
        };
    };
    let start = place + "/place/".len();
    let end = value[start..]
        .find(['/', '?', '#'])
        .map_or(value.len(), |e| start + e);
    let raw = value[start..end].replace('+', " ");
    let name = percent_encoding::percent_decode_str(&raw)
        .decode_utf8_lossy()
        .trim()
        .to_lowercase();
    let name = name
        .split(' ')
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    if name.is_empty() {
        return String::new();
    }
    let mut key = format!("/maps/place/{name}");
    if let Some(c) = PLACE_COORDS.captures(value)
        && let (Ok(lat), Ok(lng)) = (c[1].parse::<f64>(), c[2].parse::<f64>())
    {
        key.push_str(&format!("@{:.3},{:.3}", round3(lat), round3(lng)));
    }
    key
}

fn round3(v: f64) -> f64 {
    (v * 1000.0).round() / 1000.0
}

/// Mesma empresa? Ids iguais ou CIDs iguais decidem; quando os dois lados têm CID e eles
/// diferem, são empresas diferentes. Sem CID em algum lado, compara a chave canônica.
pub fn same_place(left_id: &str, left_url: &str, right_id: &str, right_url: &str) -> bool {
    if !left_id.trim().is_empty() && left_id.trim().eq_ignore_ascii_case(right_id.trim()) {
        return true;
    }
    let first = |a: String, b: String| if a.is_empty() { b } else { a };
    let lc = first(cid(left_id), cid(left_url));
    let rc = first(cid(right_id), cid(right_url));
    if !lc.is_empty() && !rc.is_empty() {
        return lc == rc;
    }
    let l = canonical_place_key(left_url);
    !l.is_empty() && l == canonical_place_key(right_url)
}

#[cfg(test)]
mod tests {
    use super::*;

    const URL: &str = "https://www.google.com/maps/place/Padaria+Exemplo+Batel/@-25.44,-49.27,17z/data=!4m6!3m5!1s0x94dce40000a1b2c3:0x9000000000a1b2c3!8m2!3d-25.441!4d-49.278!16s%2Fg%2F11ex0001";

    #[test]
    fn extrai_feature_id_cid_e_kg() {
        assert_eq!(feature_id(URL), "0x94dce40000a1b2c3:0x9000000000a1b2c3");
        assert_eq!(cid(URL), "10376293541472219843");
        assert_eq!(knowledge_graph_id(URL), "/g/11ex0001");
        assert_eq!(stable_id(URL), "1s0x94dce40000a1b2c3:0x9000000000a1b2c3");
        assert_eq!(cid("https://maps.google.com/?cid=00123456"), "123456");
    }

    #[test]
    fn chave_canonica_ignora_centro_do_mapa() {
        let a = "https://www.google.com/maps/place/Padaria+X/@-25.1,-49.1,15z/data=!3d-25.44221!4d-49.27911";
        let b = "https://www.google.com/maps/place/padaria%20x/@-20.0,-40.0,12z/data=!3d-25.44234!4d-49.27908";
        assert_eq!(
            canonical_place_key(a),
            "/maps/place/padaria x@-25.442,-49.279"
        );
        assert_eq!(canonical_place_key(a), canonical_place_key(b));
        assert!(stable_id(a).starts_with("url-") && stable_id(a).len() == 20);
    }

    #[test]
    fn mesmo_lugar_por_cid_ou_chave() {
        assert!(same_place(
            "",
            URL,
            "",
            "https://maps.google.com/?cid=10376293541472219843"
        ));
        assert!(!same_place(
            "",
            URL,
            "",
            "https://maps.google.com/?cid=1048056872881403942"
        ));
        assert!(same_place("ABC", "", "abc", ""));
    }
}
