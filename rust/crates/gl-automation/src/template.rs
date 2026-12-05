//! Modelos de mensagem: `Olá, [nome]! Vi que vocês estão em [bairro|Curitiba]…`
//!
//! - `[variavel]` é trocada pelo dado do lead; o nome aceita acento e maiúsculas
//!   (`[Avaliações]` = `[avaliacoes]`).
//! - `[variavel|padrão]` usa o padrão quando o lead não tem o dado.
//! - `[[` escreve um colchete literal.

use std::collections::BTreeMap;

use gl_db::LeadRow;
use percent_encoding::{NON_ALPHANUMERIC, utf8_percent_encode};
use serde::{Deserialize, Serialize};

/// Quem envia (vem das configurações do app).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sender {
    pub name: String,
    pub company: String,
}

/// Variáveis conhecidas, com a descrição que aparece no editor de modelos.
pub const KNOWN: &[(&str, &str)] = &[
    (
        "nome",
        "Nome da empresa, sem o complemento depois de \" - \" ou \" | \"",
    ),
    ("nome_completo", "Nome da empresa como está no Maps"),
    ("categoria", "Categoria principal no Maps"),
    ("bairro", "Bairro"),
    ("cidade", "Cidade"),
    ("endereco", "Endereço completo"),
    ("telefone", "Telefone"),
    ("site", "Site"),
    ("email", "Primeiro e-mail"),
    ("nota", "Nota no Google, com vírgula (4,7)"),
    ("avaliacoes", "Quantidade de avaliações"),
    (
        "saudacao",
        "Bom dia, Boa tarde ou Boa noite, pela hora do envio",
    ),
    ("meu_nome", "Seu nome, das configurações"),
    ("minha_empresa", "Nome da sua empresa, das configurações"),
];

/// Nome canônico da variável: minúsculas, sem acento, espaços viram "_".
pub fn var_key(name: &str) -> String {
    gl_core::text::key(name).replace([' ', '-'], "_")
}

/// "Padaria São João - Batel | Pães e Doces" → "Padaria São João".
pub fn short_name(name: &str) -> String {
    let mut n = name.trim();
    for sep in [" | ", " - ", " – ", " — "] {
        if let Some((head, _)) = n.split_once(sep)
            && head.trim().chars().count() >= 3
        {
            n = head.trim();
        }
    }
    n.to_string()
}

fn greeting(hour: i8) -> &'static str {
    match hour {
        5..=11 => "Bom dia",
        12..=17 => "Boa tarde",
        _ => "Boa noite",
    }
}

/// Valores das variáveis para um envio.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Vars(BTreeMap<String, String>);

impl Vars {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set(&mut self, name: &str, value: impl Into<String>) -> &mut Self {
        let v: String = value.into();
        if !v.trim().is_empty() {
            self.0.insert(var_key(name), v.trim().to_string());
        }
        self
    }

    pub fn get(&self, name: &str) -> Option<&str> {
        self.0.get(&var_key(name)).map(String::as_str)
    }

    /// Variáveis de um lead. `local_hour` é a hora do envio no fuso do usuário.
    pub fn for_lead(lead: &LeadRow, sender: &Sender, local_hour: i8) -> Self {
        let mut v = Self::new();
        let opt = |o: &Option<String>| o.clone().unwrap_or_default();
        v.set("nome", short_name(&lead.name))
            .set("nome_completo", lead.name.clone())
            .set("categoria", opt(&lead.category))
            .set("bairro", opt(&lead.neighborhood))
            .set("cidade", opt(&lead.city))
            .set("endereco", opt(&lead.address))
            .set(
                "telefone",
                lead.phone
                    .as_deref()
                    .map(gl_core::br::phone::format)
                    .unwrap_or_default(),
            )
            .set("site", opt(&lead.website))
            .set("email", lead.emails.first().cloned().unwrap_or_default())
            .set(
                "nota",
                lead.rating
                    .map(|r| format!("{r:.1}").replace('.', ","))
                    .unwrap_or_default(),
            )
            .set(
                "avaliacoes",
                lead.reviews.map(|r| r.to_string()).unwrap_or_default(),
            )
            .set("saudacao", greeting(local_hour))
            .set("meu_nome", sender.name.clone())
            .set("minha_empresa", sender.company.clone());
        v
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rendered {
    pub text: String,
    /// Variáveis conhecidas sem valor e sem padrão (ficaram em branco).
    pub missing: Vec<String>,
    /// Nomes que não existem (erro de digitação no modelo); ficam como estavam.
    pub unknown: Vec<String>,
}

impl Rendered {
    pub fn is_complete(&self) -> bool {
        self.missing.is_empty() && self.unknown.is_empty()
    }
}

enum Piece<'a> {
    Text(&'a str),
    Bracket,
    Var {
        raw: &'a str,
        name: &'a str,
        default: Option<&'a str>,
    },
}

fn pieces(body: &str) -> Vec<Piece<'_>> {
    let mut out = Vec::new();
    let mut rest = body;
    while let Some(i) = rest.find('[') {
        out.push(Piece::Text(&rest[..i]));
        let after = &rest[i + 1..];
        if let Some(tail) = after.strip_prefix('[') {
            out.push(Piece::Bracket);
            rest = tail;
            continue;
        }
        match after.find([']', '[', '\n']) {
            Some(j) if after.as_bytes()[j] == b']' && j > 0 => {
                let inner = &after[..j];
                let (name, default) = match inner.split_once('|') {
                    Some((n, d)) => (n, Some(d)),
                    None => (inner, None),
                };
                out.push(Piece::Var {
                    raw: &rest[i..i + j + 2],
                    name,
                    default,
                });
                rest = &after[j + 1..];
            }
            _ => {
                out.push(Piece::Text("["));
                rest = after;
            }
        }
    }
    out.push(Piece::Text(rest));
    out
}

fn is_known(key: &str) -> bool {
    KNOWN.iter().any(|(k, _)| *k == key)
}

/// Variáveis usadas no modelo (nome canônico, sem repetir).
pub fn variables(body: &str) -> Vec<String> {
    let mut out = Vec::new();
    for p in pieces(body) {
        if let Piece::Var { name, .. } = p {
            let k = var_key(name);
            if !out.contains(&k) {
                out.push(k);
            }
        }
    }
    out
}

/// Preenche o modelo. Espaços duplos deixados por variáveis vazias são limpos.
pub fn render(body: &str, vars: &Vars) -> Rendered {
    let mut r = Rendered::default();
    let mut text = String::with_capacity(body.len());
    for p in pieces(body) {
        match p {
            Piece::Text(t) => text.push_str(t),
            Piece::Bracket => text.push('['),
            Piece::Var { raw, name, default } => {
                let key = var_key(name);
                match (vars.get(&key), default) {
                    (Some(v), _) => text.push_str(v),
                    (None, Some(d)) => text.push_str(d.trim()),
                    (None, None) if is_known(&key) || vars.0.contains_key(&key) => {
                        if !r.missing.contains(&key) {
                            r.missing.push(key);
                        }
                    }
                    (None, None) => {
                        text.push_str(raw);
                        if !r.unknown.contains(&key) {
                            r.unknown.push(key);
                        }
                    }
                }
            }
        }
    }
    r.text = tidy(&text);
    r
}

fn tidy(text: &str) -> String {
    text.lines()
        .map(|l| {
            let mut s = l
                .split(' ')
                .filter(|w| !w.is_empty())
                .collect::<Vec<_>>()
                .join(" ");
            for p in [" ,", " .", " !", " ?"] {
                s = s.replace(p, &p[1..]);
            }
            s
        })
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_string()
}

/// Link que abre a conversa no WhatsApp com o texto pronto (o envio é sempre do usuário).
pub fn whatsapp_link(phone: &str, text: &str) -> Option<String> {
    let base = gl_core::br::phone::whatsapp_url(phone)?;
    Some(format!(
        "{base}?text={}",
        utf8_percent_encode(text, NON_ALPHANUMERIC)
    ))
}

pub fn mailto_link(email: &str, subject: &str, body: &str) -> String {
    format!(
        "mailto:{email}?subject={}&body={}",
        utf8_percent_encode(subject, NON_ALPHANUMERIC),
        utf8_percent_encode(&body.replace('\n', "\r\n"), NON_ALPHANUMERIC)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vars() -> Vars {
        let mut v = Vars::new();
        v.set("nome", "Padaria São João")
            .set("Avaliações", "312")
            .set("saudacao", "Boa tarde");
        v
    }

    #[test]
    fn preenche_variaveis() {
        let r = render(
            "[saudacao], [Nome]! Vi suas [avaliações] avaliações em [bairro|Curitiba].",
            &vars(),
        );
        assert_eq!(
            r.text,
            "Boa tarde, Padaria São João! Vi suas 312 avaliações em Curitiba."
        );
        assert!(r.is_complete());
    }

    #[test]
    fn aponta_faltas_e_erros() {
        let r = render(
            "Oi [nome], vi o site [site] [nmoe] [[sic]] [sem fim",
            &vars(),
        );
        assert_eq!(
            r.text,
            "Oi Padaria São João, vi o site [nmoe] [sic]] [sem fim"
        );
        assert_eq!(r.missing, ["site"]);
        assert_eq!(r.unknown, ["nmoe"]);
        assert_eq!(variables("[Nome] [nome] [cidade|x]"), ["nome", "cidade"]);
    }

    #[test]
    fn nomes_saudacao_e_links() {
        assert_eq!(
            short_name("Padaria São João - Batel | Pães"),
            "Padaria São João"
        );
        assert_eq!(short_name("A - B"), "A - B");
        assert_eq!(greeting(8), "Bom dia");
        assert_eq!(greeting(19), "Boa noite");
        assert_eq!(
            whatsapp_link("(41) 99812-3076", "Olá, tudo bem?").unwrap(),
            "https://wa.me/5541998123076?text=Ol%C3%A1%2C%20tudo%20bem%3F"
        );
        assert!(
            whatsapp_link("(41) 3022-4567", "x").is_none(),
            "fixo não tem WhatsApp"
        );
        assert!(mailto_link("a@b.com", "Oi", "l1\nl2").ends_with("body=l1%0D%0Al2"));
    }
}
