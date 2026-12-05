//! Normalização e classificação de telefones brasileiros (DDD + número).

use std::sync::LazyLock;

use fancy_regex::Regex;

use crate::text::digits;

// Exige separador ou parênteses no DDD para não confundir com CNPJ, CEP e números soltos.
static TEXT_PHONE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?<![\d/.-])(?:\+?55[\s.-]?)?(?:\((?<ddd>[1-9]{2})\)|(?<ddd2>[1-9]{2})[\s.-])[\s.-]?(?<a>9?\d{4})[\s.-]?(?<b>\d{4})(?![\d/-])",
    )
    .unwrap()
});

// Números de atendimento sem DDD: 0800/0300/0500/0900 + 7 dígitos e 4004/4003/3003… + 4 dígitos.
static SERVICE_NUMBER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?<![0-9])(?:(?<nat>0[3589]00)[ .-]?(?<a>[0-9]{3})[ .-]?(?<b>[0-9]{4})|(?<cap>400[0-9]|4020|4062|4090|300[0-9])[ .-](?<c>[0-9]{4}))(?![0-9])",
    )
    .unwrap()
});

/// DDDs em uso pela Anatel. "(20) 3333-4444" ou "(90) 9…" são inválidos (erro, CNPJ, CEP).
const VALID_DDDS: [&str; 67] = [
    "11", "12", "13", "14", "15", "16", "17", "18", "19", "21", "22", "24", "27", "28", "31", "32",
    "33", "34", "35", "37", "38", "41", "42", "43", "44", "45", "46", "47", "48", "49", "51", "53",
    "54", "55", "61", "62", "63", "64", "65", "66", "67", "68", "69", "71", "73", "74", "75", "77",
    "79", "81", "82", "83", "84", "85", "86", "87", "88", "89", "91", "92", "93", "94", "95", "96",
    "97", "98", "99",
];

pub fn is_valid_ddd(ddd: &str) -> bool {
    VALID_DDDS.contains(&ddd)
}

/// DDD + número (10 ou 11 dígitos), ou `None` quando não é um telefone brasileiro plausível.
pub fn normalize(value: &str) -> Option<String> {
    let mut d = digits(value);
    if d.starts_with("55") && (d.len() == 12 || d.len() == 13) {
        d.drain(..2);
    }
    if d.starts_with('0') && (d.len() == 11 || d.len() == 12) {
        d.remove(0);
    }
    let b = d.as_bytes();
    if d.len() != 10 && d.len() != 11 {
        return None;
    }
    if b[0] == b'0' || b[1] == b'0' || (d.len() == 11 && b[2] != b'9') || !is_valid_ddd(&d[..2]) {
        return None;
    }
    (!is_placeholder(&d)).then_some(d)
}

// "(99) 99999-9999", "(11) 99444-4444", "(11) 1234-5678": números de exemplo de formulário.
fn is_placeholder(d: &str) -> bool {
    let number = &d[2..];
    let subscriber = &number[number.len() - 8..];
    let distinct = |s: &str| {
        let mut v: Vec<char> = s.chars().collect();
        v.sort_unstable();
        v.dedup();
        v.len()
    };
    if distinct(subscriber) <= 1 {
        return true;
    }
    if distinct(number) <= 2 {
        let max = number
            .chars()
            .map(|c| number.chars().filter(|x| *x == c).count())
            .max()
            .unwrap_or(0);
        if max >= 7 {
            return true;
        }
    }
    "0123456789".contains(subscriber) || "9876543210".contains(subscriber)
}

/// Celular (11 dígitos com 9 depois do DDD): provável WhatsApp.
pub fn is_mobile(local: &str) -> bool {
    local.len() == 11 && local.as_bytes()[2] == b'9'
}

pub fn to_e164(value: &str) -> Option<String> {
    normalize(value).map(|l| format!("+55{l}"))
}

pub fn whatsapp_url(value: &str) -> Option<String> {
    normalize(value)
        .filter(|l| is_mobile(l))
        .map(|l| format!("https://wa.me/55{l}"))
}

/// Chave para casar o mesmo telefone entre fontes: celular antigo de 8 dígitos (começando com
/// 6–9) ganha o 9 que a Anatel acrescentou.
pub fn match_key(value: &str) -> Option<String> {
    let l = normalize(value)?;
    if l.len() == 10 && (b'6'..=b'9').contains(&l.as_bytes()[2]) {
        return Some(format!("{}9{}", &l[..2], &l[2..]));
    }
    Some(l)
}

/// Formato de exibição: (11) 99999-9999 ou (11) 3333-4444. Sem telefone válido, devolve o texto aparado.
pub fn format(value: &str) -> String {
    match normalize(value) {
        Some(l) => {
            let split = l.len() - 4;
            format!("({}) {}-{}", &l[..2], &l[2..split], &l[split..])
        }
        None => value.trim().to_string(),
    }
}

/// Número de atendimento sem DDD (0800 123 4567, 4004-1234), formatado; ou `None`.
pub fn normalize_service_number(value: &str) -> Option<String> {
    let d = digits(value);
    let b = d.as_bytes();
    if d.len() == 11 && b[0] == b'0' && &d[2..4] == "00" && b"3589".contains(&b[1]) {
        return Some(format!("{} {} {}", &d[..4], &d[4..7], &d[7..]));
    }
    if d.len() == 8
        && ["400", "300", "4020", "4062", "4090"]
            .iter()
            .any(|p| d.starts_with(p))
    {
        return Some(format!("{}-{}", &d[..4], &d[4..]));
    }
    None
}

/// Números 0800/4004 escritos no texto, formatados e sem repetição.
pub fn find_service_numbers_in_text(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for m in SERVICE_NUMBER.find_iter(text).flatten() {
        if let Some(n) = normalize_service_number(m.as_str())
            && !out.contains(&n)
        {
            out.push(n);
        }
    }
    out
}

/// Telefones escritos no texto de uma página, normalizados e sem repetição.
pub fn find_in_text(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for caps in TEXT_PHONE.captures_iter(text).flatten() {
        let ddd = caps
            .name("ddd")
            .or_else(|| caps.name("ddd2"))
            .map_or("", |m| m.as_str());
        let joined = format!("{ddd}{}{}", &caps["a"], &caps["b"]);
        if let Some(l) = normalize(&joined)
            && !out.contains(&l)
        {
            out.push(l);
        }
    }
    out
}

/// Número de um link de WhatsApp (wa.me/55…, api.whatsapp.com/send?phone=…, whatsapp://…),
/// normalizado; ou `None`. Links internacionais (fora do +55) não são normalizados.
pub fn from_whatsapp_link(href: &str) -> Option<String> {
    let raw = href.trim();
    if raw.is_empty() {
        return None;
    }
    let value = percent_encoding::percent_decode_str(raw)
        .decode_utf8_lossy()
        .into_owned();
    let lower = value.to_lowercase();
    let candidate = if (lower.contains("whatsapp.com/send") || lower.starts_with("whatsapp://"))
        && let Some(i) = lower.find("phone=")
    {
        let rest = &value[i + 6..];
        rest.split('&').next().unwrap_or("").to_string()
    } else {
        let i = lower.find("wa.me/")?;
        let rest = &value[i + 6..];
        rest.split(['?', '/', '#']).next().unwrap_or("").to_string()
    };
    let d = digits(&candidate);
    if d.is_empty() || (d.len() > 11 && !d.starts_with("55")) {
        return None;
    }
    normalize(&d)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normaliza_e_formata() {
        assert_eq!(
            normalize("+55 (41) 3000-0001").as_deref(),
            Some("4130000001")
        );
        assert_eq!(normalize("041 99876-1234").as_deref(), Some("41998761234"));
        assert_eq!(format("41998761234"), "(41) 99876-1234");
        assert_eq!(to_e164("(41) 3000-0001").as_deref(), Some("+554130000001"));
        assert_eq!(
            whatsapp_url("(41) 99876-1234").as_deref(),
            Some("https://wa.me/5541998761234")
        );
        assert_eq!(whatsapp_url("(41) 3000-0001"), None);
    }

    #[test]
    fn rejeita_ddd_invalido_e_exemplos() {
        assert_eq!(normalize("(20) 3333-4444"), None);
        assert_eq!(normalize("(11) 99999-9999"), None);
        assert_eq!(normalize("(11) 99444-4444"), None);
        assert_eq!(normalize("(11) 1234-5678"), None);
        assert_eq!(normalize("(41) 83000-0001"), None, "11 dígitos sem 9");
    }

    #[test]
    fn chave_de_casamento_acrescenta_o_nono_digito() {
        assert_eq!(match_key("(41) 9876-1234").as_deref(), Some("41998761234"));
        assert_eq!(match_key("(41) 3000-0001").as_deref(), Some("4130000001"));
    }

    #[test]
    fn acha_no_texto_sem_confundir_com_cnpj() {
        let t = "Fale: (41) 3000-0001 ou 41 99876-1234. CNPJ 12.345.678/0001-95, CEP 80250-210.";
        assert_eq!(find_in_text(t), vec!["4130000001", "41998761234"]);
    }

    #[test]
    fn numeros_de_atendimento() {
        assert_eq!(
            find_service_numbers_in_text("SAC 0800 123 4567 e 4004-1234"),
            vec!["0800 123 4567", "4004-1234"]
        );
        assert_eq!(normalize_service_number("12345678"), None);
    }

    #[test]
    fn links_de_whatsapp() {
        assert_eq!(
            from_whatsapp_link("https://wa.me/5541998761234?text=oi").as_deref(),
            Some("41998761234")
        );
        assert_eq!(
            from_whatsapp_link("https://api.whatsapp.com/send?phone=5541998761234&text=x")
                .as_deref(),
            Some("41998761234")
        );
        assert_eq!(from_whatsapp_link("https://wa.me/14155550123"), None);
    }
}
