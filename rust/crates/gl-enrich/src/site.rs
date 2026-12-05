//! Contatos a partir das páginas do site: telefones, WhatsApp, redes sociais e CNPJ.
//! Porte de `WebsiteContactCrawler` (a parte que lê o HTML).

use std::collections::HashSet;
use std::sync::LazyLock;

use gl_core::br::{cnpj, phone};
use gl_core::social::{self, SocialNetwork};
use scraper::{ElementRef, Html, Selector};
use serde::{Deserialize, Serialize};
use url::Url;

use crate::html::{host_without_www, to_absolute, visible_text};

fn sel(s: &str) -> Selector {
    Selector::parse(s).unwrap()
}

static S_LINK: LazyLock<Selector> = LazyLock::new(|| sel("a[href], area[href]"));
static S_LDJSON: LazyLock<Selector> = LazyLock::new(|| sel("script[type='application/ld+json']"));
static S_CREDIT: LazyLock<Selector> = LazyLock::new(|| {
    sel("footer, footer *, [class*='credit'], [class*='copyright'], [id*='credit']")
});
static S_ROOT_APP: LazyLock<Selector> =
    LazyLock::new(|| sel("#root, #app, #__next, #__nuxt, [data-reactroot]"));

/// O que uma página revelou.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Findings {
    /// Telefones normalizados (DDD + número).
    pub phones: Vec<String>,
    pub whatsapp: Vec<String>,
    pub socials: Vec<(SocialNetwork, String)>,
    pub cnpjs: Vec<String>,
    /// 0800, 4004, 3003…
    pub service_numbers: Vec<String>,
}

impl Findings {
    pub fn merge(&mut self, other: Findings) {
        push_all(&mut self.phones, other.phones);
        push_all(&mut self.whatsapp, other.whatsapp);
        push_all(&mut self.socials, other.socials);
        push_all(&mut self.cnpjs, other.cnpjs);
        push_all(&mut self.service_numbers, other.service_numbers);
    }

    pub fn is_empty(&self) -> bool {
        self.phones.is_empty()
            && self.whatsapp.is_empty()
            && self.socials.is_empty()
            && self.cnpjs.is_empty()
            && self.service_numbers.is_empty()
    }

    pub fn social(&self, network: SocialNetwork) -> Option<&str> {
        self.socials
            .iter()
            .find(|(n, _)| *n == network)
            .map(|(_, u)| u.as_str())
    }

    fn add_phone(&mut self, value: &str) {
        if let Some(p) = phone::normalize(value) {
            push(&mut self.phones, p);
        } else if let Some(s) = phone::normalize_service_number(value) {
            push(&mut self.service_numbers, s);
        }
    }

    fn add_link(&mut self, href: &str) {
        match social::classify(href) {
            SocialNetwork::None => {}
            SocialNetwork::WhatsApp => {
                if let Some(p) = phone::from_whatsapp_link(href) {
                    push(&mut self.whatsapp, p);
                }
            }
            n if social::is_business_profile(href) => {
                let canon = social::canonicalize(href);
                if !self.socials.iter().any(|(k, _)| *k == n) {
                    self.socials.push((n, canon));
                }
            }
            _ => {}
        }
    }
}

fn push<T: PartialEq>(v: &mut Vec<T>, item: T) {
    if !v.contains(&item) {
        v.push(item);
    }
}

fn push_all<T: PartialEq>(v: &mut Vec<T>, items: Vec<T>) {
    for i in items {
        push(v, i);
    }
}

/// Blocos "Desenvolvido por Agência X (41) 3333-0000" não são contato da empresa.
fn credit_nodes(doc: &Html) -> HashSet<ego_tree::NodeId> {
    const MARKS: &[&str] = &[
        "desenvolvido por",
        "criado por",
        "site por",
        "feito por",
        "developed by",
        "agência",
        "agencia",
    ];
    doc.select(&S_CREDIT)
        .filter(|el| {
            let t: String = el.text().collect::<String>().to_lowercase();
            t.len() < 300 && MARKS.iter().any(|m| t.contains(m))
        })
        .map(|el| el.id())
        .collect()
}

/// Extrai contatos de uma página já baixada.
pub fn extract_page(html: &str) -> Findings {
    let doc = Html::parse_document(html);
    let mut f = Findings::default();
    let credits = credit_nodes(&doc);
    let in_credit = |el: &ElementRef| {
        el.ancestors().any(|a| credits.contains(&a.id())) || credits.contains(&el.id())
    };
    for a in doc.select(&S_LINK) {
        if in_credit(&a) {
            continue;
        }
        let href = a.value().attr("href").unwrap_or("").trim();
        let lower = href.to_lowercase();
        if let Some(tel) = lower.strip_prefix("tel:") {
            f.add_phone(&percent_encoding::percent_decode_str(tel).decode_utf8_lossy());
        } else {
            f.add_link(href);
        }
    }
    for s in doc.select(&S_LDJSON) {
        let text: String = s.text().collect();
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(text.trim()) {
            walk_json(&v, &mut f, 0);
        }
    }
    let text = visible_text(&doc, &credits);
    for c in cnpj::find_in_text(&text) {
        push(&mut f.cnpjs, c);
    }
    for p in phone::find_in_text(&text) {
        push(&mut f.phones, p);
    }
    for s in phone::find_service_numbers_in_text(&text) {
        push(&mut f.service_numbers, s);
    }
    // Celular da página que também é WhatsApp não precisa aparecer duas vezes como "outro".
    f
}

/// JSON-LD (LocalBusiness/Organization): telephone, sameAs, url, taxID.
fn walk_json(v: &serde_json::Value, f: &mut Findings, depth: usize) {
    if depth > 8 {
        return;
    }
    match v {
        serde_json::Value::Array(a) => a.iter().for_each(|x| walk_json(x, f, depth + 1)),
        serde_json::Value::Object(o) => {
            for (k, val) in o {
                match (k.as_str(), val) {
                    ("telephone" | "faxNumber", serde_json::Value::String(s)) => f.add_phone(s),
                    ("sameAs" | "url", serde_json::Value::String(s)) => f.add_link(s),
                    ("sameAs", serde_json::Value::Array(list)) => {
                        list.iter()
                            .filter_map(|x| x.as_str())
                            .for_each(|s| f.add_link(s));
                    }
                    ("taxID" | "vatID", serde_json::Value::String(s)) => {
                        if let Some(c) = cnpj::normalize(s).filter(|c| cnpj::is_valid(c)) {
                            push(&mut f.cnpjs, c);
                        }
                    }
                    _ => walk_json(val, f, depth + 1),
                }
            }
        }
        _ => {}
    }
}

/// Link interno com a nota de quanto parece levar a contatos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RankedLink {
    pub url: Url,
    pub score: u32,
}

impl RankedLink {
    pub fn is_contact(&self) -> bool {
        self.score >= 60
    }
}

const KEYWORDS: &[(&str, u32)] = &[
    ("contato", 100),
    ("contatos", 100),
    ("fale-conosco", 100),
    ("faleconosco", 100),
    ("contact", 95),
    ("contact-us", 95),
    ("atendimento", 70),
    ("localizacao", 65),
    ("onde-estamos", 65),
    ("endereco", 60),
    ("orcamento", 60),
    ("agendamento", 55),
    ("sobre", 45),
    ("quem-somos", 45),
    ("about", 40),
    ("empresa", 35),
    ("institucional", 30),
    ("unidades", 30),
];

const SKIP_EXT: &[&str] = &[
    ".pdf", ".jpg", ".jpeg", ".png", ".gif", ".webp", ".svg", ".zip", ".rar", ".mp4", ".mp3",
    ".doc", ".docx", ".xls", ".xlsx", ".css", ".js", ".xml",
];

fn score(url: &Url, text: &str) -> u32 {
    let path =
        gl_core::text::key(&percent_encoding::percent_decode_str(url.path()).decode_utf8_lossy())
            .replace(' ', "-");
    let text = gl_core::text::key(text).replace(' ', "-");
    let mut best = 0;
    for (k, s) in KEYWORDS {
        if path.split(['/', '.', '_']).any(|seg| {
            seg == *k || seg.starts_with(&format!("{k}-")) || seg.ends_with(&format!("-{k}"))
        }) {
            best = best.max(*s);
        } else if path.contains(k) {
            best = best.max(s * 3 / 4);
        }
        if text == *k || text.contains(k) {
            best = best.max(s.saturating_sub(5));
        }
    }
    best
}

/// Links do mesmo site, sem repetição, ordenados pela chance de terem contatos.
pub fn rank_internal_links(page_url: &Url, html: &str) -> Vec<RankedLink> {
    let doc = Html::parse_document(html);
    let site = host_without_www(page_url);
    let mut seen = HashSet::new();
    seen.insert(strip(page_url));
    let mut out: Vec<RankedLink> = Vec::new();
    for a in doc.select(&S_LINK) {
        let Some(url) = to_absolute(Some(page_url), a.value().attr("href").unwrap_or("")) else {
            continue;
        };
        if host_without_www(&url) != site {
            continue;
        }
        let p = url.path().to_lowercase();
        if SKIP_EXT.iter().any(|e| p.ends_with(e))
            || p.contains("/wp-admin")
            || p.contains("/wp-login")
        {
            continue;
        }
        let key = strip(&url);
        if !seen.insert(key) {
            continue;
        }
        let text: String = a.text().collect();
        let mut url = url;
        url.set_fragment(None);
        out.push(RankedLink {
            score: score(&url, &text),
            url,
        });
    }
    out.sort_by(|a, b| {
        b.score
            .cmp(&a.score)
            .then_with(|| a.url.as_str().len().cmp(&b.url.as_str().len()))
    });
    out
}

fn strip(u: &Url) -> String {
    let mut s = format!("{}{}", host_without_www(u), u.path().trim_end_matches('/'));
    if let Some(q) = u.query() {
        s.push('?');
        s.push_str(q);
    }
    s
}

/// URLs de contato listadas no sitemap.xml (quando a home não tem menu legível).
pub fn contact_urls_from_sitemap(site: &Url, xml: &str) -> Vec<Url> {
    static LOC: LazyLock<regex::Regex> =
        LazyLock::new(|| regex::Regex::new(r"(?i)<loc>\s*([^<\s]+)\s*</loc>").unwrap());
    let host = host_without_www(site);
    let mut out: Vec<(u32, Url)> = LOC
        .captures_iter(xml)
        .filter_map(|c| Url::parse(&c[1]).ok())
        .filter(|u| host_without_www(u) == host)
        .map(|u| (score(&u, ""), u))
        .filter(|(s, _)| *s >= 60)
        .collect();
    out.sort_by_key(|(s, _)| std::cmp::Reverse(*s));
    out.into_iter().map(|(_, u)| u).collect()
}

/// Página montada só por JavaScript (Wix, React, Angular): o HTML não traz o conteúdo
/// e é preciso abrir no navegador.
pub fn needs_browser(html: &str) -> bool {
    let doc = Html::parse_document(html);
    let text = visible_text(&doc, &HashSet::new());
    let words = text.split_whitespace().count();
    let lower = html.to_lowercase();
    let js_shell = doc.select(&S_ROOT_APP).next().is_some()
        || lower.contains("static.parastorage.com")
        || lower.contains("window.__nuxt__")
        || lower.contains("ng-version");
    (js_shell && words < 60)
        || lower.contains("enable javascript to run this app")
        || lower.contains("you need to enable javascript")
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOME: &str = r##"<html><head><script type="application/ld+json">
        {"@type":"Bakery","telephone":"+55 41 3333-4444","sameAs":["https://www.instagram.com/padariax/","https://facebook.com/padariax"],"taxID":"11.222.333/0001-81"}
        </script></head><body>
        <nav><a href="/">Início</a><a href="/sobre-nos">Quem somos</a><a href="/fale-conosco">Fale conosco</a>
        <a href="https://padariax.com.br/produtos/paes">Pães</a><a href="/cardapio.pdf">Cardápio</a><a href="#topo">Topo</a>
        <a href="https://outro.com/contato">Outro</a></nav>
        <p>Ligue (41) 99812-3076 ou 0800 123 4567</p>
        <a href="https://wa.me/5541998123076?text=Oi">WhatsApp</a>
        <a href="tel:+554133335555">Ligar</a>
        <a href="https://www.facebook.com/sharer/sharer.php?u=x">Compartilhar</a>
        <footer><p>Site desenvolvido por Agência Y (41) 3000-9999 <a href="https://instagram.com/agenciay">@agenciay</a></p></footer>
        </body></html>"##;

    #[test]
    fn extrai_contatos_da_pagina() {
        let f = extract_page(HOME);
        assert!(
            f.phones.contains(&"4133334444".to_string()),
            "{:?}",
            f.phones
        );
        assert!(f.phones.contains(&"41998123076".to_string()), "{f:?}");
        assert!(f.phones.contains(&"4133335555".to_string()));
        assert!(
            !f.phones.contains(&"4130009999".to_string()),
            "telefone da agência"
        );
        assert_eq!(f.whatsapp, ["41998123076"]);
        assert_eq!(
            f.social(SocialNetwork::Instagram),
            Some("https://www.instagram.com/padariax")
        );
        assert_eq!(
            f.social(SocialNetwork::Facebook),
            Some("https://facebook.com/padariax")
        );
        assert_eq!(f.cnpjs, ["11222333000181"]);
        assert_eq!(f.service_numbers.len(), 1);
    }

    #[test]
    fn ordena_links_de_contato_primeiro() {
        let base = Url::parse("https://www.padariax.com.br/").unwrap();
        let links = rank_internal_links(&base, HOME);
        let urls: Vec<&str> = links.iter().map(|l| l.url.as_str()).collect();
        assert_eq!(urls[0], "https://www.padariax.com.br/fale-conosco");
        assert!(links[0].is_contact());
        assert!(urls.contains(&"https://padariax.com.br/produtos/paes"));
        assert!(
            !urls
                .iter()
                .any(|u| u.contains("outro.com") || u.ends_with(".pdf"))
        );
        assert_eq!(urls.len(), 3, "{urls:?}");
    }

    #[test]
    fn sitemap_e_paginas_em_javascript() {
        let site = Url::parse("https://padariax.com.br").unwrap();
        let xml = "<urlset><url><loc>https://padariax.com.br/</loc></url><url><loc>https://www.padariax.com.br/contato</loc></url><url><loc>https://x.com/contato</loc></url></urlset>";
        let got = contact_urls_from_sitemap(&site, xml);
        assert_eq!(got.len(), 1);
        assert!(needs_browser(
            "<html><body><div id=\"root\"></div><script src=app.js></script></body></html>"
        ));
        assert!(!needs_browser(HOME));
    }
}
