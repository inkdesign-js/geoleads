//! As mesmas perguntas respondidas por regras fixas (app sem IA, ou IA fora do ar).

use gl_core::maps::category;
use gl_core::text::key;

use crate::questions::{
    CALL_OUTCOME, Context, Decision, LISTING, LeadState, NICHE, REPLY_STAGE, SALES_SCORE, Spec,
};

fn decision(spec: &Spec, option: &str, probability: f64) -> Decision {
    Decision {
        question: spec.key(),
        option: option.into(),
        probability,
        model: "regras".into(),
        needs_review: probability < spec.threshold,
    }
}

const AGGREGATOR_WORDS: &[&str] = &[
    "guia",
    "catalogo",
    "portal",
    "classificados",
    "marketplace",
    "ifood",
    "rappi",
    "doctoralia",
    "booking",
    "olx",
    "mercado livre",
    "getninjas",
    "listas",
    "diretorio",
];
const CHAIN_WORDS: &[&str] = &[
    "mcdonald",
    "burger king",
    "subway",
    "o boticario",
    "cacau show",
    "drogasil",
    "droga raia",
    "pague menos",
    "carrefour",
    "assai",
    "atacadao",
    "renner",
    "riachuelo",
    "magazine luiza",
    "casas bahia",
    "odontocompany",
    "sorridents",
    "oral sin",
    "smart fit",
    "bluefit",
];
const PUBLIC_WORDS: &[&str] = &[
    "prefeitura",
    "secretaria",
    "ubs ",
    "unidade basica",
    "posto de saude",
    "escola estadual",
    "escola municipal",
    "cmei",
    "detran",
    "receita federal",
    "tribunal",
    "camara municipal",
    "delegacia",
    "policia",
];

fn has_any(text: &str, words: &[&str]) -> bool {
    let t = format!(" {} ", key(text));
    words.iter().any(|w| t.contains(&format!(" {w}")))
}

pub fn screen(lead: &LeadState, ctx: &Context) -> Vec<Decision> {
    let mut out = Vec::new();
    if !ctx.keyword.trim().is_empty() {
        out.push(match category::matches(&ctx.keyword, &lead.categories) {
            Some(true) => decision(&NICHE, "sim", 0.9),
            Some(false) if category::name_looks_like_service(&ctx.keyword, &lead.name) => {
                decision(&NICHE, "sim", 0.6)
            }
            Some(false) => decision(&NICHE, "nao", 0.85),
            None => decision(&NICHE, "sim", 0.5),
        });
    }
    let all = format!("{} {}", lead.name, lead.categories.join(" "));
    out.push(if has_any(&all, PUBLIC_WORDS) {
        decision(&LISTING, "publico", 0.8)
    } else if has_any(&all, AGGREGATOR_WORDS) {
        decision(&LISTING, "agregador", 0.75)
    } else if has_any(&lead.name, CHAIN_WORDS) {
        decision(&LISTING, "rede", 0.8)
    } else {
        decision(&LISTING, "empresa", 0.7)
    });
    out.push(score(lead));
    out
}

/// Nota 1–5: empresa ativa e bem avaliada sem site é o melhor alvo de quem vende presença digital.
fn score(l: &LeadState) -> Decision {
    if l.closed || (l.phone.is_none() && l.website.is_none() && l.emails.is_empty()) {
        return decision(&SALES_SCORE, "1", 0.8);
    }
    let mut points = 0;
    if l.website.as_deref().is_none_or(|w| w.trim().is_empty()) {
        points += 2;
    }
    if l.rating.is_some_and(|r| r >= 4.3) {
        points += 1;
    }
    if l.reviews.is_some_and(|r| r >= 30) {
        points += 1;
    }
    if l.photos.is_some_and(|p| p < 10) {
        points += 1;
    }
    let level = match points {
        0 => 2,
        1 | 2 => 3,
        3 => 4,
        _ => 5,
    };
    decision(&SALES_SCORE, &level.to_string(), 0.5)
}

fn first_match(text: &str, table: &[(&str, &[&str])]) -> Option<String> {
    let t = format!(" {} ", key(text));
    table
        .iter()
        .find(|(_, words)| words.iter().any(|w| t.contains(w)))
        .map(|(opt, _)| opt.to_string())
}

pub fn stage_from_reply(reply: &str) -> Decision {
    let table: &[(&str, &[&str])] = &[
        (
            "descartado",
            &[
                "nao tenho interesse",
                "nao temos interesse",
                "sem interesse",
                "nao quero",
                "pare de",
                "nao me mande",
                "remova",
                "descadastr",
            ],
        ),
        (
            "cliente",
            &[
                "fechado",
                "pode fazer",
                "vamos fechar",
                "manda o contrato",
                "manda o pix",
                "aceito a proposta",
            ],
        ),
        (
            "reuniao",
            &[
                "pode me ligar",
                "pode ligar",
                "vamos marcar",
                "marcar uma",
                "agendar",
                "reuniao",
                "passa aqui",
                "amanha as",
                "hoje as",
            ],
        ),
    ];
    match first_match(reply, table) {
        Some(o) => decision(&REPLY_STAGE, &o, 0.7),
        None => decision(&REPLY_STAGE, "respondeu", 0.5),
    }
}

pub fn outcome_from_note(note: &str) -> Decision {
    let table: &[(&str, &[&str])] = &[
        (
            "número errado",
            &[
                "numero errado",
                "engano",
                "nao e a empresa",
                "outra empresa",
            ],
        ),
        (
            "não atendeu",
            &[
                "nao atendeu",
                "caixa postal",
                "ocupado",
                "ninguem atendeu",
                "chamou e nao",
            ],
        ),
        ("fechou", &["fechou", "fechamos", "contratou", "assinou"]),
        (
            "reunião marcada",
            &[
                "reuniao marcada",
                "marcamos",
                "marquei",
                "visita marcada",
                "agendado",
                "agendei",
            ],
        ),
        (
            "sem interesse",
            &["sem interesse", "nao tem interesse", "nao quer", "recusou"],
        ),
        (
            "ligar depois",
            &[
                "ligar depois",
                "ligar amanha",
                "retornar",
                "ligar semana",
                "pediu para ligar",
            ],
        ),
        (
            "interessado",
            &[
                "interess",
                "gostou",
                "mandar proposta",
                "pediu proposta",
                "pediu orcamento",
            ],
        ),
    ];
    match first_match(note, table) {
        Some(o) => decision(&CALL_OUTCOME, &o, 0.7),
        None => decision(&CALL_OUTCOME, "interessado", 0.3),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lead(name: &str, cat: &str, site: Option<&str>) -> LeadState {
        LeadState {
            name: name.into(),
            categories: vec![cat.into()],
            website: site.map(str::to_string),
            phone: Some("4130224567".into()),
            rating: Some(4.8),
            reviews: Some(120),
            ..Default::default()
        }
    }

    #[test]
    fn triagem_por_regras() {
        let ctx = Context {
            keyword: "dentista".into(),
            offer: String::new(),
        };
        let d = screen(&lead("Sorriso Batel", "Dentista", None), &ctx);
        assert_eq!(
            (
                d[0].option.as_str(),
                d[1].option.as_str(),
                d[2].option.as_str()
            ),
            ("sim", "empresa", "5")
        );
        let d = screen(&lead("Padaria X", "Padaria", Some("https://x.com")), &ctx);
        assert_eq!(d[0].option, "nao");
        assert_eq!(crate::questions::should_drop(&d), Some("fora do nicho"));
        let d = screen(
            &lead("Doctoralia - Dentistas em Curitiba", "Dentista", None),
            &ctx,
        );
        assert_eq!(d[1].option, "agregador");
        let d = screen(
            &lead("UBS Batel", "Posto de saúde", None),
            &Context::default(),
        );
        assert_eq!(d.len(), 2, "sem busca não pergunta nicho");
        assert_eq!(d[0].option, "publico");
    }

    #[test]
    fn funil_e_ligacao_por_palavras() {
        assert_eq!(
            stage_from_reply("Pode me ligar amanhã às 10h").option,
            "reuniao"
        );
        assert_eq!(
            stage_from_reply("Não tenho interesse, obrigado").option,
            "descartado"
        );
        assert_eq!(stage_from_reply("Quanto custa?").option, "respondeu");
        assert!(stage_from_reply("Quanto custa?").needs_review);
        assert_eq!(
            outcome_from_note("Caixa postal de novo").option,
            "não atendeu"
        );
        assert_eq!(
            outcome_from_note("Falei com a dona, marcamos visita quinta").option,
            "reunião marcada"
        );
        assert!(outcome_from_note("???").needs_review);
    }
}
