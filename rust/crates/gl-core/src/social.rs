//! Classifica links de redes sociais e descarta os que não são da empresa.

use serde::{Deserialize, Serialize};
use url::Url;

use crate::br::phone;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SocialNetwork {
    None,
    Instagram,
    Facebook,
    LinkedIn,
    TikTok,
    YouTube,
    Twitter,
    Telegram,
    WhatsApp,
    Yelp,
    TripAdvisor,
    LinkAggregator,
}

// Links de compartilhar/pixel e contas das plataformas de criação de sites (rodapé "feito com
// Wix") não são da empresa: o Facebook de uma padaria saía como facebook.com/WixStudio.
const NON_BUSINESS_PATHS: &[&str] = &[
    "wix",
    "wixstudio",
    "wixbrasil",
    "wixcom",
    "squarespace",
    "wordpress",
    "wordpressdotcom",
    "shopify",
    "shopifybrasil",
    "godaddy",
    "godaddybrasil",
    "hostinger",
    "hostingerbrasil",
    "webflow",
    "elementor",
    "weebly",
    "jimdo",
    "lojaintegrada",
    "nuvemshop",
    "traycommerce",
    "yampi",
    "vtex",
    "locaweb",
    "sharer",
    "sharer.php",
    "share",
    "share.php",
    "sharearticle",
    "intent",
    "plugins",
    "dialog",
    "tr",
    "embed",
    "home.php",
    "p",
    "reel",
    "reels",
    "stories",
    "explore",
    "watch",
    "hashtag",
    "events",
    "groups",
    "login",
    "accounts",
    "privacy",
    "legal",
];

// Agregadores de "link na bio": a página traz os links reais (WhatsApp, Instagram, site).
const AGGREGATOR_HOSTS: &[&str] = &[
    "linktr.ee",
    "beacons.ai",
    "bio.link",
    "linkbio.co",
    "campsite.bio",
    "lnk.bio",
    "taplink.cc",
    "linkme.bio",
    "linkin.bio",
    "msha.ke",
];

fn to_url(url: &str) -> Option<Url> {
    let v = url.trim();
    if v.is_empty() {
        return None;
    }
    let v = if v.starts_with("//") {
        format!("https:{v}")
    } else if !v.contains("://") {
        format!("https://{v}")
    } else {
        v.to_string()
    };
    Url::parse(&v)
        .ok()
        .filter(|u| u.scheme() == "http" || u.scheme() == "https")
}

fn host_of(u: &Url) -> String {
    let h = u.host_str().unwrap_or("").to_lowercase();
    let h = h.strip_prefix("www.").map(str::to_string).unwrap_or(h);
    h.strip_prefix("m.").map(str::to_string).unwrap_or(h)
}

pub fn classify(url: &str) -> SocialNetwork {
    use SocialNetwork::*;
    let Some(u) = to_url(url) else {
        return if url.trim().to_lowercase().starts_with("whatsapp://") {
            WhatsApp
        } else {
            None
        };
    };
    let h = host_of(&u);
    let h = h.as_str();
    let ends = |s: &str| h.ends_with(s);
    match h {
        "wa.me" | "api.whatsapp.com" | "web.whatsapp.com" | "chat.whatsapp.com"
        | "whatsapp.com" => WhatsApp,
        "instagram.com" | "instagr.am" => Instagram,
        "facebook.com" | "fb.com" | "fb.me" => Facebook,
        "linkedin.com" => LinkedIn,
        "tiktok.com" => TikTok,
        "youtube.com" | "youtu.be" => YouTube,
        "twitter.com" | "x.com" => Twitter,
        "t.me" | "telegram.me" => Telegram,
        "yelp.com" => Yelp,
        _ if ends(".facebook.com") => Facebook,
        _ if ends(".linkedin.com") => LinkedIn,
        _ if ends(".tiktok.com") => TikTok,
        _ if ends(".youtube.com") => YouTube,
        _ if h.starts_with("yelp.") || ends(".yelp.com") => Yelp,
        _ if h.starts_with("tripadvisor.") || h.contains(".tripadvisor.") => TripAdvisor,
        _ if AGGREGATOR_HOSTS.contains(&h) => LinkAggregator,
        _ => None,
    }
}

/// Perfil da empresa (não link de compartilhar, post avulso ou conta da plataforma do site).
pub fn is_business_profile(url: &str) -> bool {
    let network = classify(url);
    match network {
        SocialNetwork::None => return false,
        SocialNetwork::WhatsApp => {
            return phone::from_whatsapp_link(url).is_some()
                || url.to_lowercase().contains("chat.whatsapp.com");
        }
        _ => {}
    }
    let Some(u) = to_url(url) else { return false };
    let path = u.path().trim_matches('/');
    if path.is_empty() {
        return false;
    }
    let first = path.split('/').next().unwrap_or("").to_lowercase();
    if NON_BUSINESS_PATHS.contains(&first.as_str()) {
        return false;
    }
    match network {
        SocialNetwork::LinkedIn => matches!(first.as_str(), "company" | "in" | "school"),
        SocialNetwork::Facebook if first == "profile.php" => {
            u.query().is_some_and(|q| q.to_lowercase().contains("id="))
        }
        _ => true,
    }
}

/// Versão canônica para guardar: https, sem parâmetros de rastreio e sem barra final.
pub fn canonicalize(url: &str) -> String {
    let Some(u) = to_url(url) else {
        return url.trim().to_string();
    };
    let network = classify(url);
    let left = format!(
        "https://{}{}",
        u.host_str().unwrap_or("").to_lowercase(),
        u.path().trim_end_matches('/')
    );
    if network == SocialNetwork::WhatsApp {
        return match phone::from_whatsapp_link(url) {
            Some(p) => format!("https://wa.me/55{p}"),
            None => format!(
                "{}://{}{}",
                u.scheme(),
                u.host_str().unwrap_or(""),
                u.path().trim_end_matches('/')
            ),
        };
    }
    if network == SocialNetwork::Facebook
        && u.path().to_lowercase().ends_with("profile.php")
        && let Some(q) = u.query()
    {
        return format!("{left}?{q}");
    }
    left
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifica_redes() {
        assert_eq!(
            classify("https://www.instagram.com/padariax/"),
            SocialNetwork::Instagram
        );
        assert_eq!(classify("m.facebook.com/padariax"), SocialNetwork::Facebook);
        assert_eq!(
            classify("https://linktr.ee/padariax"),
            SocialNetwork::LinkAggregator
        );
        assert_eq!(
            classify("whatsapp://send?phone=5541998761234"),
            SocialNetwork::WhatsApp
        );
        assert_eq!(
            classify("https://www.tripadvisor.com.br/Restaurant"),
            SocialNetwork::TripAdvisor
        );
        assert_eq!(classify("https://padariax.com.br"), SocialNetwork::None);
    }

    #[test]
    fn descarta_o_que_nao_e_da_empresa() {
        assert!(is_business_profile("https://instagram.com/padariax"));
        assert!(!is_business_profile("https://facebook.com/WixStudio"));
        assert!(!is_business_profile("https://facebook.com/sharer.php?u=x"));
        assert!(!is_business_profile("https://instagram.com/p/abc123"));
        assert!(is_business_profile("https://linkedin.com/company/padariax"));
        assert!(!is_business_profile("https://linkedin.com/feed"));
        assert!(is_business_profile(
            "https://facebook.com/profile.php?id=123"
        ));
        assert!(is_business_profile("https://wa.me/5541998761234"));
    }

    #[test]
    fn canonicaliza() {
        assert_eq!(
            canonicalize("http://www.Instagram.com/padariax/?utm_source=x"),
            "https://www.instagram.com/padariax"
        );
        assert_eq!(
            canonicalize("https://api.whatsapp.com/send?phone=5541998761234"),
            "https://wa.me/5541998761234"
        );
        assert_eq!(
            canonicalize("https://facebook.com/profile.php?id=123"),
            "https://facebook.com/profile.php?id=123"
        );
    }
}
