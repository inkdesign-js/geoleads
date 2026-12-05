//! Páginas de bloqueio do Google (CAPTCHA, consentimento, acesso negado), reconhecidas pela URL e
//! por elementos próprios delas. Porte de `MapsChallengeDetector.cs`.

use std::sync::LazyLock;

use regex::Regex;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Challenge {
    None,
    Captcha,
    ConsentRequired,
    AccessBlocked,
}

/// Páginas de bloqueio são pequenas; uma ficha do Maps tem centenas de KB. Texto só vale em página curta.
const CHALLENGE_PAGE_MAX_LEN: usize = 40_000;

static CAPTCHA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?i)<form[^>]+id\s*=\s*["']?captcha-form|<iframe[^>]+src\s*=\s*["'][^"']*recaptcha|class\s*=\s*["'][^"']*g-recaptcha|id\s*=\s*["']?recaptcha"#).unwrap()
});
static CONSENT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?i)<form[^>]+action\s*=\s*["'][^"']*consent\.google\.com"#).unwrap()
});
static TITLE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)<title[^>]*>([^<]*)</title>").unwrap());

pub fn detect(html: &str, url: &str) -> Challenge {
    let address = url.to_lowercase();
    if address.contains("/sorry/") || address.contains("google.com/sorry") {
        return Challenge::Captcha;
    }
    if address.contains("consent.google.com") {
        return Challenge::ConsentRequired;
    }
    if html.trim().is_empty() {
        return Challenge::None;
    }
    if CAPTCHA.is_match(html) {
        return Challenge::Captcha;
    }
    if CONSENT.is_match(html) {
        return Challenge::ConsentRequired;
    }
    let title = TITLE
        .captures(html)
        .map(|c| c[1].to_lowercase())
        .unwrap_or_default();
    if title.contains("access denied")
        || title.contains("acesso negado")
        || title.contains("403 forbidden")
    {
        return Challenge::AccessBlocked;
    }
    if html.len() > CHALLENGE_PAGE_MAX_LEN {
        return Challenge::None;
    }
    let text = html.to_lowercase();
    if text.contains("unusual traffic")
        || text.contains("tráfego incomum")
        || text.contains("captcha")
    {
        return Challenge::Captcha;
    }
    if text.contains("consent.google.com")
        || text.contains("before you continue")
        || text.contains("antes de continuar")
    {
        return Challenge::ConsentRequired;
    }
    if text.contains("access denied") || text.contains("acesso negado") {
        return Challenge::AccessBlocked;
    }
    Challenge::None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reconhece_bloqueios() {
        assert_eq!(
            detect("", "https://www.google.com/sorry/index?continue=x"),
            Challenge::Captcha
        );
        assert_eq!(
            detect("", "https://consent.google.com/m?x"),
            Challenge::ConsentRequired
        );
        assert_eq!(detect("<form id=\"captcha-form\">", ""), Challenge::Captcha);
        assert_eq!(
            detect("<title>403 Forbidden</title>", ""),
            Challenge::AccessBlocked
        );
        assert_eq!(
            detect("<p>Our systems have detected unusual traffic</p>", ""),
            Challenge::Captcha
        );
    }

    #[test]
    fn avaliacao_que_cita_captcha_nao_pausa_a_coleta() {
        let ficha = format!(
            "<title>Padaria - Google Maps</title>{}<p>o site pede captcha</p>",
            "x".repeat(50_000)
        );
        assert_eq!(
            detect(&ficha, "https://www.google.com/maps/place/x"),
            Challenge::None
        );
    }
}
