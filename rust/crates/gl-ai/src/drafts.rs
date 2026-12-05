//! Rascunhos com o LFM3: abertura de mensagem, roteiro de ligação e resumo do lead.
//! Tudo sai como rascunho para o usuário revisar; sem IA, entram textos-base editáveis.

use serde::{Deserialize, Serialize};
use tracing::warn;

use crate::chat::{Chat, Message, Sampling};
use crate::questions::{Context, LeadState};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    /// Primeira mensagem de WhatsApp.
    WhatsappOpening,
    /// Primeiro e-mail (assunto na primeira linha).
    EmailOpening,
    /// Roteiro de ligação em tópicos.
    CallScript,
    /// Resumo de 2–3 linhas para a ficha do lead.
    Summary,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Draft {
    pub kind: Kind,
    pub text: String,
    /// Modelo que escreveu, ou "modelo-base" sem IA.
    pub model: String,
}

/// Quem assina.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Author {
    pub name: String,
    pub company: String,
}

const SYSTEM: &str = "Você escreve para um vendedor brasileiro que prospecta pequenas empresas locais. \
Português do Brasil, tom cordial e direto, sem exageros, sem emojis em excesso, sem inventar fatos. \
Use só os dados fornecidos. Nunca prometa resultados. Responda apenas com o texto pedido, sem comentários.";

/// 4.8 → "4,8".
fn comma(r: f64) -> String {
    format!("{r:.1}").replace('.', ",")
}

fn facts(lead: &LeadState) -> String {
    let mut f = vec![format!("Empresa: {}", lead.name)];
    if !lead.categories.is_empty() {
        f.push(format!("Ramo: {}", lead.categories.join(", ")));
    }
    if let Some(c) = &lead.city {
        f.push(format!("Cidade: {c}"));
    }
    if let (Some(r), Some(n)) = (lead.rating, lead.reviews) {
        f.push(format!("Nota no Google: {} com {n} avaliações", comma(r)));
    }
    f.push(
        match lead.website.as_deref().filter(|w| !w.trim().is_empty()) {
            Some(w) => format!("Site: {w}"),
            None => "Não tem site".into(),
        },
    );
    if let Some(d) = &lead.description {
        f.push(format!("Descrição no Maps: {d}"));
    }
    f.join("\n")
}

fn ask(kind: Kind, lead: &LeadState, ctx: &Context, author: &Author) -> (String, u32) {
    let offer = if ctx.offer.trim().is_empty() {
        "serviços de marketing digital"
    } else {
        ctx.offer.trim()
    };
    let me = format!(
        "Remetente: {} ({})",
        author.name.trim(),
        author.company.trim()
    );
    let base = format!("{}\n{me}\nO que vendemos: {offer}", facts(lead));
    match kind {
        Kind::WhatsappOpening => (
            format!(
                "{base}\n\nEscreva a primeira mensagem de WhatsApp para essa empresa, com no máximo 4 frases curtas: cumprimente, diga quem é, cite um dado real da empresa e termine com uma pergunta simples."
            ),
            220,
        ),
        Kind::EmailOpening => (
            format!(
                "{base}\n\nEscreva um primeiro e-mail curto. Primeira linha: \"Assunto: …\". Depois o corpo em até 5 frases, terminando com uma pergunta e a assinatura."
            ),
            320,
        ),
        Kind::CallScript => (
            format!(
                "{base}\n\nEscreva um roteiro de ligação em tópicos curtos: abertura (1 frase), 2 perguntas para entender a necessidade, como apresentar a oferta em 1 frase, 2 objeções prováveis com resposta e o fechamento pedindo uma reunião."
            ),
            450,
        ),
        Kind::Summary => (
            format!(
                "{base}\n\nResuma em até 3 linhas quem é a empresa e por que pode precisar do que vendemos."
            ),
            140,
        ),
    }
}

/// Limpa o que o modelo devolve: cercas de código, aspas em volta e espaços sobrando.
pub fn tidy(text: &str) -> String {
    let mut t = text.trim();
    if let Some(rest) = t.strip_prefix("```") {
        t = rest.split_once('\n').map_or(rest, |(_, r)| r);
        t = t.trim_end().trim_end_matches("```");
    }
    let t = t.trim();
    let t = t
        .strip_prefix('"')
        .and_then(|x| x.strip_suffix('"'))
        .unwrap_or(t);
    let mut out = String::new();
    let mut blank = 0;
    for line in t.lines() {
        if line.trim().is_empty() {
            blank += 1;
            if blank > 1 {
                continue;
            }
        } else {
            blank = 0;
        }
        out.push_str(line.trim_end());
        out.push('\n');
    }
    out.trim().to_string()
}

/// Texto-base sem IA.
pub fn template(kind: Kind, lead: &LeadState, ctx: &Context, author: &Author) -> String {
    let short = lead.name.split(" - ").next().unwrap_or(&lead.name);
    let name = short.split(" | ").next().unwrap_or(short).trim();
    let offer = if ctx.offer.trim().is_empty() {
        "marketing digital"
    } else {
        ctx.offer.trim()
    };
    let hook = match (
        lead.website.as_deref().filter(|w| !w.trim().is_empty()),
        lead.rating,
        lead.reviews,
    ) {
        (None, Some(r), Some(n)) if r >= 4.0 => {
            format!(
                "Vi que a {name} tem nota {} no Google com {n} avaliações, mas ainda não tem site.",
                comma(r)
            )
        }
        (None, _, _) => format!("Vi que a {name} ainda não tem site."),
        (Some(_), Some(r), _) if r >= 4.0 => {
            format!("Vi o perfil da {name} no Google, com nota {}.", comma(r))
        }
        _ => format!("Encontrei a {name} no Google Maps."),
    };
    let me = if author.company.trim().is_empty() {
        author.name.trim().to_string()
    } else {
        format!("{}, da {}", author.name.trim(), author.company.trim())
    };
    match kind {
        Kind::WhatsappOpening => format!(
            "Olá! Aqui é {me}. {hook} Trabalho com {offer} para empresas da região. Posso te mandar uma ideia rápida?"
        ),
        Kind::EmailOpening => format!(
            "Assunto: Uma ideia para a {name}\n\nOlá, tudo bem?\n\n{hook} Trabalho com {offer} para empresas da região e separei uma sugestão para vocês.\n\nPosso enviar?\n\n{}",
            author.name.trim()
        ),
        Kind::CallScript => format!(
            "- Abertura: \"Oi, aqui é {me}. Falo com o responsável pela {name}?\"\n- Pergunta: como os clientes encontram vocês hoje?\n- Pergunta: já pensaram em {offer}?\n- Oferta: \"{hook} Ajudo empresas como a de vocês com {offer}.\"\n- Objeção \"não tenho tempo\": \"São 15 minutos, no horário que for melhor.\"\n- Objeção \"está caro\": \"Começamos pelo básico, sem compromisso.\"\n- Fechamento: \"Podemos marcar uma conversa rápida esta semana?\""
        ),
        Kind::Summary => {
            let ramo = lead
                .categories
                .first()
                .map_or("empresa local".to_string(), |c| c.to_lowercase());
            format!(
                "{name}: {ramo}{}. {hook}",
                lead.city
                    .as_deref()
                    .map(|c| format!(" em {c}"))
                    .unwrap_or_default()
            )
        }
    }
}

/// Escreve o rascunho com o LFM3; sem servidor ou com erro, usa o texto-base.
pub async fn write(
    chat: Option<&Chat>,
    kind: Kind,
    lead: &LeadState,
    ctx: &Context,
    author: &Author,
) -> Draft {
    if let Some(chat) = chat {
        let (prompt, max_tokens) = ask(kind, lead, ctx, author);
        let sampling = Sampling {
            max_tokens,
            ..Default::default()
        };
        match chat
            .complete(&[Message::system(SYSTEM), Message::user(prompt)], &sampling)
            .await
        {
            Ok(t) if !tidy(&t).is_empty() => {
                return Draft {
                    kind,
                    text: tidy(&t),
                    model: "LFM3-1.7B".into(),
                };
            }
            Ok(_) => warn!("rascunho vazio; usando texto-base"),
            Err(e) => warn!("rascunho falhou, usando texto-base: {e}"),
        }
    }
    Draft {
        kind,
        text: template(kind, lead, ctx, author),
        model: "modelo-base".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limpa_saida_do_modelo() {
        assert_eq!(
            tidy("```text\nOlá!\n\n\n\nTudo bem?\n```"),
            "Olá!\n\nTudo bem?"
        );
        assert_eq!(tidy("  \"Oi, tudo bem?\"  "), "Oi, tudo bem?");
    }

    #[test]
    fn textos_base() {
        let lead = LeadState {
            name: "Sorriso Batel - Odontologia".into(),
            categories: vec!["Dentista".into()],
            city: Some("Curitiba".into()),
            rating: Some(4.8),
            reviews: Some(120),
            ..Default::default()
        };
        let author = Author {
            name: "Ana".into(),
            company: "Studio Exemplo".into(),
        };
        let ctx = Context {
            keyword: "dentista".into(),
            offer: "criação de sites".into(),
        };
        let w = template(Kind::WhatsappOpening, &lead, &ctx, &author);
        assert_eq!(
            w,
            "Olá! Aqui é Ana, da Studio Exemplo. Vi que a Sorriso Batel tem nota 4,8 no Google com 120 avaliações, mas ainda não tem site. Trabalho com criação de sites para empresas da região. Posso te mandar uma ideia rápida?"
        );
        assert!(
            template(Kind::EmailOpening, &lead, &ctx, &author)
                .starts_with("Assunto: Uma ideia para a Sorriso Batel")
        );
        assert_eq!(
            template(Kind::Summary, &lead, &ctx, &author)
                .lines()
                .count(),
            1
        );
        assert!(facts(&lead).contains("Não tem site"));
    }
}
