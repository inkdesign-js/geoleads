//! Confere se as categorias do Maps de um lugar são o que foi buscado. Porte de `CategoryMatcher.cs`.
//!
//! A busca "condomínios residenciais" também traz administradoras e contabilidades
//! ("Administradora de condomínios"): uma categoria só conta quando tem uma palavra da busca
//! (ou sinônimo) e não é de serviço, a menos que a própria busca peça o serviço.

use std::collections::HashSet;

use crate::text::key;

const STOP_WORDS: [&str; 25] = [
    "de", "da", "do", "das", "dos", "e", "em", "para", "com", "a", "o", "as", "os", "no", "na",
    "nos", "nas", "loja", "lojas", "empresa", "empresas", "melhor", "melhores", "perto", "proximo",
];

/// Grupos de sinônimos (radicais de 6 letras): uma busca por um deles aceita os outros.
const SYNONYM_GROUPS: &[&[&str]] = &[
    &[
        "condom", "reside", "aparta", "edific", "predio", "habita", "flat", "loteam",
    ],
    &["padari", "panifi", "confei", "boulan"],
    &["dentis", "odonto"],
    &["cabele", "salao", "barbea", "beleza"],
    &["academ", "fitnes", "cross", "pilate"],
    &["restau", "bistro", "cantin"],
    &["advoga", "advoca", "juridi"],
    &["contab", "contad"],
    &["imobil", "imovei", "imovel", "corret"],
    &["clinic", "medico"],
    &["escola", "colegi", "ensino"],
    &["petsho", "veteri", "pet"],
    &["farmac", "drogar"],
];

/// Radicais de categorias de serviço prestado ao alvo da busca.
const SERVICE_STEMS: &[&str] = &[
    "admini", "contab", "contad", "assess", "consul", "gestao", "gestor", "servic", "imobil",
    "constr", "incorp", "advoga", "advoca", "portar", "segura", "limpez", "manute", "sindic",
    "escrit", "agenci", "corret", "despac", "imovei", "imovel", "fornec", "instal", "reform",
    "dedeti", "jardin", "elevad", "vigila",
];

/// No nome só termos inequívocos ("Residencial Segurança" é condomínio).
const NAME_SERVICE_STEMS: &[&str] = &[
    "admini", "contab", "contad", "assess", "consul", "imobil", "imovei", "imovel", "portar",
    "advoga", "advoca", "corret", "despac", "sindic",
];

fn stems(text: &str) -> Vec<String> {
    key(text)
        .split([' ', '-', '/', ',', '.', '(', ')', '&'])
        .filter(|t| t.chars().count() >= 3 && !STOP_WORDS.contains(t) && *t != "mim")
        .map(|t| t.chars().take(6).collect())
        .collect()
}

/// Radicais da busca, já com os sinônimos.
pub fn keyword_stems(keyword: &str) -> HashSet<String> {
    let mut set: HashSet<String> = stems(keyword).into_iter().collect();
    for group in SYNONYM_GROUPS {
        if group.iter().any(|s| set.contains(*s)) {
            set.extend(group.iter().map(|s| s.to_string()));
        }
    }
    set
}

fn category_matches(wanted: &HashSet<String>, category: &str) -> bool {
    let st = stems(category);
    st.iter().any(|s| wanted.contains(s))
        && !st
            .iter()
            .any(|s| SERVICE_STEMS.contains(&s.as_str()) && !wanted.contains(s))
}

/// `Some(true/false)` quando dá para decidir; `None` sem categoria conhecida ou com busca vazia.
pub fn matches<S: AsRef<str>>(keyword: &str, categories: &[S]) -> Option<bool> {
    let wanted = keyword_stems(keyword);
    let list: Vec<&str> = categories
        .iter()
        .map(AsRef::as_ref)
        .filter(|c| !c.trim().is_empty())
        .collect();
    if wanted.is_empty() || list.is_empty() {
        return None;
    }
    Some(list.iter().any(|c| category_matches(&wanted, c)))
}

/// Nome de empresa de serviço ("Carvalho Imóveis") numa busca que não pede o serviço.
pub fn name_looks_like_service(keyword: &str, name: &str) -> bool {
    let wanted = keyword_stems(keyword);
    if wanted.is_empty() || name.trim().is_empty() {
        return false;
    }
    stems(name)
        .iter()
        .any(|s| NAME_SERVICE_STEMS.contains(&s.as_str()) && !wanted.contains(s))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn categoria_da_busca_e_sinonimos() {
        assert_eq!(matches("padaria", &["Padaria"]), Some(true));
        assert_eq!(
            matches("padarias em curitiba", &["Confeitaria"]),
            Some(true)
        );
        assert_eq!(matches("padaria", &["Pet shop"]), Some(false));
        assert_eq!(matches("padaria", &[] as &[&str]), None);
        assert_eq!(matches("", &["Padaria"]), None);
    }

    #[test]
    fn servico_ao_alvo_so_quando_pedido() {
        assert_eq!(
            matches(
                "condomínios residenciais",
                &["Administradora de condomínios"]
            ),
            Some(false)
        );
        assert_eq!(
            matches("condomínios residenciais", &["Complexo de condomínio"]),
            Some(true)
        );
        assert_eq!(
            matches(
                "administradora de condomínios",
                &["Administradora de condomínios"]
            ),
            Some(true)
        );
        assert!(name_looks_like_service("condomínios", "Carvalho Imóveis"));
        assert!(!name_looks_like_service(
            "condomínios",
            "Residencial Segurança"
        ));
        assert!(!name_looks_like_service("imobiliária", "Carvalho Imóveis"));
    }
}
