//! Valores para a planilha: texto seguro, números no formato brasileiro, links e horários.
//! Porte das funções puras de `LeadWorkbook.cs`.

use std::sync::LazyLock;

use regex::Regex;

/// Limite de texto por célula (o Excel aceita 32.767).
pub const MAX_CELL_TEXT: usize = 32_000;

static NUMBER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"-?\d[\d.,]*").unwrap());
static LINK_SEPARATOR: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i);\s*|,\s*(?:https?://|www\.)|\s+").unwrap());

fn is_invalid_xml(c: char) -> bool {
    matches!(c, '\u{0}'..='\u{8}' | '\u{B}' | '\u{C}' | '\u{E}'..='\u{1F}' | '\u{FFFE}' | '\u{FFFF}')
}

/// Entidades nomeadas comuns em textos brasileiros (acentos e pontuação).
fn named(name: &str) -> Option<char> {
    const TABLE: &[(&str, char)] = &[
        ("aacute", 'á'),
        ("agrave", 'à'),
        ("acirc", 'â'),
        ("atilde", 'ã'),
        ("eacute", 'é'),
        ("ecirc", 'ê'),
        ("iacute", 'í'),
        ("oacute", 'ó'),
        ("ocirc", 'ô'),
        ("otilde", 'õ'),
        ("uacute", 'ú'),
        ("uuml", 'ü'),
        ("ccedil", 'ç'),
        ("Aacute", 'Á'),
        ("Agrave", 'À'),
        ("Acirc", 'Â'),
        ("Atilde", 'Ã'),
        ("Eacute", 'É'),
        ("Ecirc", 'Ê'),
        ("Iacute", 'Í'),
        ("Oacute", 'Ó'),
        ("Ocirc", 'Ô'),
        ("Otilde", 'Õ'),
        ("Uacute", 'Ú'),
        ("Ccedil", 'Ç'),
        ("ordf", 'ª'),
        ("ordm", 'º'),
        ("deg", '°'),
        ("middot", '·'),
        ("hellip", '…'),
        ("ndash", '–'),
        ("mdash", '—'),
        ("lsquo", '‘'),
        ("rsquo", '’'),
        ("ldquo", '“'),
        ("rdquo", '”'),
        ("copy", '©'),
        ("reg", '®'),
        ("trade", '™'),
    ];
    TABLE.iter().find(|(n, _)| *n == name).map(|(_, c)| *c)
}

/// Decodifica as entidades HTML que aparecem nos dados do Maps e de sites.
pub fn html_decode(text: &str) -> String {
    if !text.contains('&') {
        return text.to_string();
    }
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        rest = &rest[i..];
        let decoded = rest.find(';').filter(|&e| e <= 10).and_then(|end| {
            let name = &rest[1..end];
            let c = match name {
                "amp" => Some('&'),
                "lt" => Some('<'),
                "gt" => Some('>'),
                "quot" => Some('"'),
                "apos" => Some('\''),
                "nbsp" => Some('\u{A0}'),
                _ if named(name).is_some() => named(name),
                _ if name.starts_with("#x") || name.starts_with("#X") => {
                    u32::from_str_radix(&name[2..], 16)
                        .ok()
                        .and_then(char::from_u32)
                }
                _ if name.starts_with('#') => name[1..].parse().ok().and_then(char::from_u32),
                _ => None,
            };
            c.map(|c| (c, end + 1))
        });
        match decoded {
            Some((c, len)) => {
                out.push(c);
                rest = &rest[len..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// Texto seguro para a planilha: entidades decodificadas, sem caracteres que o Excel rejeita
/// ("conteúdo ilegível"), espaços especiais trocados e dentro do limite por célula.
pub fn clean(value: &str) -> String {
    let text: String = html_decode(value)
        .chars()
        .filter(|c| !is_invalid_xml(*c))
        .map(|c| {
            if c == '\u{A0}' || c == '\u{202F}' {
                ' '
            } else {
                c
            }
        })
        .collect();
    let text = text.trim();
    if text.chars().count() > MAX_CELL_TEXT {
        let cut: String = text.chars().take(MAX_CELL_TEXT).collect();
        format!("{cut}…")
    } else {
        text.to_string()
    }
}

/// "4,5", "4.5", "1.234,5" (milhar com vírgula decimal), "-25.4616" → número.
/// Um ponto sozinho é decimal ("1.234" vira 1,234): contagens usam [`parse_integer`].
pub fn parse_decimal(raw: &str) -> Option<f64> {
    let text: String = raw.trim().replace('\u{A0}', " ").replace(' ', "");
    let mut number = NUMBER.find(&text)?.as_str().to_string();
    match (number.rfind(','), number.rfind('.')) {
        (Some(comma), Some(dot)) if comma > dot => {
            number = number.replace('.', "").replace(',', ".")
        }
        (Some(_), Some(_)) => number = number.replace(',', ""),
        (Some(_), None) => number = number.replace(',', "."),
        _ => {}
    }
    number.parse().ok()
}

/// Contagens do Maps ("6.028" → 6028); "1,2 mil" fica de fora por ser aproximado.
pub fn parse_integer(raw: &str) -> Option<i64> {
    if raw.trim().is_empty() || raw.to_lowercase().contains("mil") {
        return None;
    }
    let digits = gl_core::text::digits(raw);
    (!digits.is_empty() && digits.len() <= 15)
        .then(|| digits.parse().ok())
        .flatten()
}

/// URL navegável: acrescenta https:// a "padaria.com.br"; `None` quando não é um link.
pub fn normalize_url(raw: &str) -> Option<String> {
    let mut text = clean(raw);
    if text.is_empty() || text.contains(' ') {
        return None;
    }
    let lower = text.to_lowercase();
    if !lower.starts_with("http://") && !lower.starts_with("https://") {
        if text.find('.').is_none_or(|i| i < 1) {
            return None;
        }
        // "mailto:", "tel:", "javascript:"… não são sites.
        let head = text.split('/').next().unwrap_or("");
        if head.contains(':')
            && !head
                .rsplit(':')
                .next()
                .is_some_and(|port| port.chars().all(|c| c.is_ascii_digit()))
        {
            return None;
        }
        text = format!("https://{}", text.trim_start_matches('/'));
    }
    // O Excel não aceita endereços de link com mais de 2.079 caracteres.
    if text.len() > 2000 {
        return None;
    }
    let u = url::Url::parse(&text).ok()?;
    (matches!(u.scheme(), "http" | "https") && u.host_str().is_some()).then_some(text)
}

/// Primeiro link de uma lista ("url1, url2", "url1;url2"): a vírgula só separa quando vem outra
/// URL depois, para não cortar a URL do Maps ("…/@-25.43,-49.27,17z/…").
pub fn first_link(value: &str) -> Option<String> {
    let value = value.trim();
    if value.is_empty() {
        return None;
    }
    // O separador "vírgula + URL" consome o começo da URL seguinte, mas só o primeiro pedaço interessa.
    LINK_SEPARATOR
        .split(value)
        .map(|p| p.trim().trim_end_matches([',', ';']))
        .find(|p| !p.is_empty())
        .map(str::to_string)
}

fn short_day(day: &str) -> String {
    let name = clean(day).to_lowercase();
    for (prefix, short) in [
        ("seg", "seg"),
        ("ter", "ter"),
        ("qua", "qua"),
        ("qui", "qui"),
        ("sex", "sex"),
        ("sáb", "sáb"),
        ("sab", "sáb"),
        ("dom", "dom"),
    ] {
        if name.starts_with(prefix) {
            return short.to_string();
        }
    }
    name.chars().take(3).collect()
}

/// Horário do Maps (`{"segunda-feira":"07:00–22:00", ...}`) numa linha só, agrupando dias
/// iguais: "seg a sex 07:00–22:00 · sáb 08:00–13:00 · dom Fechado".
pub fn format_opening_hours(raw: &str) -> String {
    let text = clean(raw);
    if !text.starts_with('{') {
        return text;
    }
    let Ok(serde_json::Value::Object(days)) = serde_json::from_str::<serde_json::Value>(&text)
    else {
        return text;
    };
    let entries: Vec<(String, String)> = days
        .iter()
        .map(|(day, v)| {
            let hours = v.as_str().map_or_else(|| v.to_string(), str::to_string);
            (short_day(day), clean(&hours).replace(['\r', '\n'], " "))
        })
        .collect();
    format_days(&entries)
}

/// Agrupa dias seguidos com o mesmo horário.
pub fn format_days(entries: &[(String, String)]) -> String {
    let mut groups = Vec::new();
    let mut start = 0;
    for index in 1..=entries.len() {
        if index < entries.len()
            && entries[index].1.to_lowercase() == entries[start].1.to_lowercase()
        {
            continue;
        }
        let days = if start == index - 1 {
            entries[start].0.clone()
        } else {
            format!("{} a {}", entries[start].0, entries[index - 1].0)
        };
        groups.push(format!("{days} {}", entries[start].1));
        start = index;
    }
    groups.join(" · ")
}

const TRANSLATION_MARKERS: [&str; 4] = [
    "(Translated by Google)",
    "(Tradução do Google)",
    "(Traduzido pelo Google)",
    "(Traducido por Google)",
];

/// Texto da avaliação → (original, tradução). Quando o Maps traduz, entrega
/// "(Tradução do Google) texto traduzido (Original) texto original".
pub fn split_review_text(review: &str) -> (String, String) {
    let Some(marker) = TRANSLATION_MARKERS.iter().find(|m| review.contains(*m)) else {
        return (review.to_string(), String::new());
    };
    match review.find("(Original)") {
        None => (String::new(), review.replace(marker, "").trim().to_string()),
        Some(i) => (
            review[i..].replace("(Original)", "").trim().to_string(),
            review[..i].replace(marker, "").trim().to_string(),
        ),
    }
}

/// Quantas linhas o Excel usará para o texto quebrado numa coluna com esta largura
/// (estimativa conservadora para Calibri 11).
pub fn estimate_wrapped_lines(text: &str, column_width: f64) -> usize {
    if text.is_empty() {
        return 1;
    }
    let per_line = ((column_width * 1.1) as usize).max(8);
    text.split('\n')
        .map(|p| {
            p.trim_end_matches('\r')
                .chars()
                .count()
                .div_ceil(per_line)
                .max(1)
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limpa_texto_para_o_excel() {
        assert_eq!(
            clean("  Caf&eacute; &amp; P&atilde;o\u{1}\u{A0} "),
            "Café & Pão"
        );
        assert_eq!(clean("&naoexiste; &"), "&naoexiste; &");
        assert_eq!(clean("&#231;&#xE3;o &lt;b&gt;"), "ção <b>");
        assert_eq!(clean("a & b"), "a & b");
        let long = "x".repeat(MAX_CELL_TEXT + 10);
        assert_eq!(clean(&long).chars().count(), MAX_CELL_TEXT + 1);
    }

    #[test]
    fn numeros_no_formato_brasileiro() {
        assert_eq!(parse_decimal("4,5"), Some(4.5));
        assert_eq!(parse_decimal("4.5"), Some(4.5));
        assert_eq!(parse_decimal("1.234,5"), Some(1234.5));
        assert_eq!(parse_decimal("1,234.5"), Some(1234.5));
        assert_eq!(parse_decimal("-25.4616"), Some(-25.4616));
        assert_eq!(parse_decimal("nota 4,8 (120)"), Some(4.8));
        assert_eq!(parse_decimal("sem nota"), None);
        assert_eq!(parse_integer("6.028"), Some(6028));
        assert_eq!(parse_integer("(1.234 avaliações)"), Some(1234));
        assert_eq!(parse_integer("1,2 mil"), None);
        assert_eq!(parse_integer(""), None);
    }

    #[test]
    fn links() {
        assert_eq!(
            normalize_url("padaria.com.br").as_deref(),
            Some("https://padaria.com.br")
        );
        assert_eq!(
            normalize_url("HTTP://x.com/a").as_deref(),
            Some("HTTP://x.com/a")
        );
        assert_eq!(normalize_url("sem link"), None);
        assert_eq!(normalize_url("localhost"), None);
        assert_eq!(normalize_url("mailto:a@b.com"), None);
        assert_eq!(normalize_url("javascript:alert(1).x"), None);
        assert_eq!(
            normalize_url("loja.com.br:8080/a").as_deref(),
            Some("https://loja.com.br:8080/a")
        );
        let maps = "https://www.google.com/maps/place/X/@-25.43,-49.27,17z/data=!3d1";
        assert_eq!(
            first_link(&format!("{maps}, https://b.com")).as_deref(),
            Some(maps)
        );
        assert_eq!(
            first_link("https://a.com;https://b.com").as_deref(),
            Some("https://a.com")
        );
        assert_eq!(first_link("  "), None);
    }

    #[test]
    fn horario_agrupado() {
        let raw = r#"{"segunda-feira":"07:00–22:00","terça-feira":"07:00–22:00","quarta-feira":"07:00–22:00","quinta-feira":"07:00–22:00","sexta-feira":"07:00–22:00","sábado":"08:00–13:00","domingo":"Fechado"}"#;
        assert_eq!(
            format_opening_hours(raw),
            "seg a sex 07:00–22:00 · sáb 08:00–13:00 · dom Fechado"
        );
        assert_eq!(format_opening_hours("Aberto 24 horas"), "Aberto 24 horas");
        assert_eq!(format_opening_hours("{quebrado"), "{quebrado");
    }

    #[test]
    fn avaliacao_traduzida() {
        let (o, t) = split_review_text("(Tradução do Google) Muito bom (Original) Very good");
        assert_eq!((o.as_str(), t.as_str()), ("Very good", "Muito bom"));
        assert_eq!(
            split_review_text("Ótimo atendimento"),
            ("Ótimo atendimento".into(), String::new())
        );
        assert_eq!(split_review_text("(Translated by Google) Bom").1, "Bom");
    }

    #[test]
    fn estima_linhas() {
        assert_eq!(estimate_wrapped_lines("", 40.0), 1);
        assert_eq!(estimate_wrapped_lines(&"a".repeat(100), 40.0), 3);
        assert_eq!(estimate_wrapped_lines("a\nb\r\nc", 40.0), 3);
    }
}
