//! Endereço brasileiro no formato do Maps: "R. Tal, 123 - Batel, Curitiba - PR, 80420-090".
//! Porte de `BrazilAddress` (GeoLeadsPro.Core/Geo/BrazilGeo.cs).

use std::sync::LazyLock;

use regex::Regex;

pub const STATES: [&str; 27] = [
    "AC", "AL", "AP", "AM", "BA", "CE", "DF", "ES", "GO", "MA", "MT", "MS", "MG", "PA", "PB", "PR",
    "PE", "PI", "RJ", "RN", "RS", "RO", "RR", "SC", "SP", "SE", "TO",
];

static CEP: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\b(\d{5})-?(\d{3})\b").unwrap());
static CITY_STATE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"([^,\-–]+?)\s*[-–/,]\s*([A-Z]{2})\b").unwrap());
static NUMBER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r",\s*(\d{1,6}[A-Za-z]?)\b").unwrap());
static SPACES: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+").unwrap());

/// Partes reconhecíveis; o que não aparece fica `None`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Address {
    pub street: Option<String>,
    pub number: Option<String>,
    pub district: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub postal_code: Option<String>,
}

fn trim_set<'a>(s: &'a str, set: &[char]) -> &'a str {
    s.trim_matches(|c| set.contains(&c))
}

pub fn parse(address: &str) -> Address {
    let mut parts = Address::default();
    if address.trim().is_empty() {
        return parts;
    }
    let value = SPACES
        .replace_all(&address.replace('\u{A0}', " "), " ")
        .trim()
        .to_string();
    let without_cep = match CEP.captures(&value) {
        Some(c) => {
            parts.postal_code = Some(format!("{}-{}", &c[1], &c[2]));
            let m = c.get(0).unwrap();
            format!("{}{}", &value[..m.start()], &value[m.end()..])
        }
        None => value.clone(),
    };
    let without_cep = without_cep.replace(", Brasil", "").replace(", Brazil", "");
    let without_cep = trim_set(&without_cep, &[' ', ',']).to_string();

    let city_state = CITY_STATE
        .captures_iter(&without_cep)
        .filter(|c| STATES.contains(&&c[2]))
        .last();
    match city_state {
        Some(c) => {
            parts.state = Some(c[2].to_string());
            parts.city = Some(c[1].trim().to_string());
            let start = c.get(0).unwrap().start();
            let mut before = trim_set(&without_cep[..start], &[' ', ',', '-']).to_string();
            if let Some(dash) = before.rfind(" - ").filter(|&d| d > 0) {
                parts.district = Some(trim_set(&before[dash + 3..], &[' ', ',']).to_string());
                before.truncate(dash);
            }
            parts.street = Some(trim_set(&before, &[' ', ',']).to_string());
        }
        None => parts.street = Some(without_cep),
    }
    if let Some(n) = parts.street.as_deref().and_then(|s| NUMBER.captures(s)) {
        parts.number = Some(n[1].to_string());
    }
    parts
}

/// Nome plausível de bairro ou cidade: 2 a 60 caracteres, sem dígitos.
fn plausible(candidate: Option<String>) -> Option<String> {
    let c = candidate?.trim().to_string();
    let len = c.chars().count();
    ((2..=60).contains(&len) && !c.chars().any(|ch| ch.is_numeric())).then_some(c)
}

/// "R. X, 146 - Vila Izabel, Curitiba - PR, 80320-090" → "Vila Izabel".
pub fn neighborhood(address: &str) -> Option<String> {
    plausible(parse(address).district)
}

/// "R. X, 146 - Vila Izabel, Curitiba - PR, 80320-090" → "Curitiba".
pub fn city(address: &str) -> Option<String> {
    plausible(parse(address).city)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn endereco_completo_do_maps() {
        let a = parse("R. Tal, 123 - Batel, Curitiba - PR, 80420-090");
        assert_eq!(a.street.as_deref(), Some("R. Tal, 123"));
        assert_eq!(a.number.as_deref(), Some("123"));
        assert_eq!(a.district.as_deref(), Some("Batel"));
        assert_eq!(a.city.as_deref(), Some("Curitiba"));
        assert_eq!(a.state.as_deref(), Some("PR"));
        assert_eq!(a.postal_code.as_deref(), Some("80420-090"));
    }

    #[test]
    fn sem_bairro_e_sem_cep() {
        let a = parse("Av. Paulista, 1000 - São Paulo - SP");
        assert_eq!(a.district, None);
        assert_eq!(a.city.as_deref(), Some("São Paulo"));
        assert_eq!(neighborhood("Av. Paulista, 1000 - São Paulo - SP"), None);
        assert_eq!(
            neighborhood("R. X, 146 - Vila Izabel, Curitiba - PR, 80320-090").as_deref(),
            Some("Vila Izabel")
        );
        assert_eq!(
            city("R. X, 146 - Vila Izabel, Curitiba - PR, 80320-090").as_deref(),
            Some("Curitiba")
        );
    }

    #[test]
    fn texto_sem_uf_vira_rua() {
        let a = parse("Rodovia BR-277 km 5");
        assert_eq!(a.state, None);
        assert_eq!(a.street.as_deref(), Some("Rodovia BR-277 km 5"));
    }
}
