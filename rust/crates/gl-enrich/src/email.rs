//! E-mails: extração das páginas do site e classificação para prospecção.
//! Porte de `StructuredEmailExtractor` e `StandardEmailVerificationService`.

use std::collections::{BTreeMap, HashSet};
use std::sync::LazyLock;

use regex::Regex;
use scraper::{Html, Selector};
use serde::{Deserialize, Serialize};

use crate::html::{attr, host_without_www, inner_text, visible_text};

/// De onde o e-mail saiu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SourceKind {
    Mailto,
    JsonLd,
    Microdata,
    VisibleText,
    Obfuscated,
    Legacy,
    ScriptData,
    Registry,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Evidence {
    pub source_url: String,
    pub kind: SourceKind,
    pub contact_page: bool,
    pub occurrences: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Candidate {
    pub original: String,
    pub address: String,
    pub evidence: Vec<Evidence>,
}

/// Uma página para extrair e-mails.
#[derive(Debug, Clone, Default)]
pub struct Document<'a> {
    pub url: &'a str,
    pub html: &'a str,
    pub contact_page: bool,
}

static EMAIL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)(?:^|[^\w.+/-])([\w.!#$%&'*+=?^`{|}~-]+@(?:[\p{L}\p{N}-]+\.)+[\p{L}\p{N}-]{2,63})",
    )
    .unwrap()
});
static OBFUSCATED: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)([\w.+-]{1,64})\s*(?:\[|\()?at(?:\]|\))?\s*([\w-]+(?:\s*(?:\[|\()?dot(?:\]|\))?\s*[\w-]+)+)").unwrap()
});
static DOT_WORD: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\s*(?:\[|\()?dot(?:\]|\))?\s*").unwrap());
static AT_BRACKET: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\s*(?:\[|\(|\{)\s*(?:at|arroba|em)\s*(?:\]|\)|\})\s*").unwrap()
});
static DOT_BRACKET: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\s*(?:\[|\(|\{)\s*(?:dot|ponto)\s*(?:\]|\)|\})\s*").unwrap());
static AT_WORD: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)([A-Za-z0-9._-])\s+arroba\s+([A-Za-z0-9-])").unwrap());
static PONTO_WORD: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)(@[A-Za-z0-9.-]*[A-Za-z0-9])\s+ponto\s+([A-Za-z])").unwrap());
static FILE_LIKE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(@\d+x\.)|\.(png|jpe?g|gif|webp|svg|bmp|ico|avif|css|js|json|pdf|mp4|webm|woff2?|ttf)$").unwrap()
});
static HEX: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^[0-9a-f]+$").unwrap());

fn sel(s: &str) -> Selector {
    Selector::parse(s).unwrap()
}

static S_MAILTO: LazyLock<Selector> = LazyLock::new(|| sel("a[href]"));
static S_MICRODATA: LazyLock<Selector> =
    LazyLock::new(|| sel("[itemprop='email'], [property='email']"));
static S_CFEMAIL: LazyLock<Selector> = LazyLock::new(|| sel("[data-cfemail]"));
static S_LDJSON: LazyLock<Selector> = LazyLock::new(|| sel("script[type='application/ld+json']"));
static S_SCRIPT: LazyLock<Selector> = LazyLock::new(|| sel("script"));

/// Exemplos de temas ("seuemail@dominio.com") e serviços embutidos nunca são contato da empresa.
const PLACEHOLDER_DOMAINS: &[&str] = &[
    "example.com",
    "example.org",
    "example.net",
    "exemplo.com",
    "exemplo.com.br",
    "dominio.com",
    "dominio.com.br",
    "domain.com",
    "seudominio.com",
    "seudominio.com.br",
    "suaempresa.com",
    "suaempresa.com.br",
    "sentry.io",
    "ingest.sentry.io",
    "sentry-next.wixpress.com",
    "wixpress.com",
    "sentry.wixpress.com",
];

/// Em `<script>` de sites Wix/React só valem e-mails do próprio site ou destes provedores.
const SCRIPT_FREE_DOMAINS: &[&str] = &[
    "gmail.com",
    "hotmail.com",
    "outlook.com",
    "live.com",
    "yahoo.com",
    "yahoo.com.br",
    "bol.com.br",
    "uol.com.br",
    "terra.com.br",
    "ig.com.br",
    "hotmail.com.br",
    "outlook.com.br",
    "icloud.com",
];

/// Normaliza: tira pontuação das pontas, domínio em minúsculas e em ASCII (IDN).
pub fn normalize(value: &str) -> String {
    let decoded = crate::html::decode_entities(value);
    let decoded = decoded
        .trim()
        .trim_matches(['<', '>', '"', '\'', '.', ',', ';', ':']);
    let Some(at) = decoded
        .rfind('@')
        .filter(|&a| a > 0 && a < decoded.len() - 1)
    else {
        return decoded.to_string();
    };
    let local = &decoded[..at];
    let domain = decoded[at + 1..].trim_end_matches('.');
    let domain = idna::domain_to_ascii(domain).unwrap_or_else(|_| domain.to_string());
    format!("{local}@{}", domain.to_lowercase())
}

pub fn domain_of(address: &str) -> &str {
    address.rfind('@').map_or("", |a| &address[a + 1..])
}

/// Sintaxe de e-mail aceitável para prospecção (RFC 5321 na prática: sem aspas nem IP).
pub fn is_valid_syntax(address: &str) -> bool {
    if address.contains(['\r', '\n', ' ']) || address.len() > 254 {
        return false;
    }
    let Some(at) = address.rfind('@') else {
        return false;
    };
    let (local, domain) = (&address[..at], &address[at + 1..]);
    let local_ok = !local.is_empty()
        && local.len() <= 64
        && !local.starts_with('.')
        && !local.ends_with('.')
        && !local.contains("..")
        && local.chars().all(|c| {
            c.is_ascii_alphanumeric() || "!#$%&'*+/=?^_`{|}~.-".contains(c) || !c.is_ascii()
        });
    let labels: Vec<&str> = domain.split('.').collect();
    let domain_ok = labels.len() >= 2
        && labels.iter().all(|l| {
            !l.is_empty()
                && l.len() <= 63
                && !l.starts_with('-')
                && !l.ends_with('-')
                && l.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
        })
        && labels
            .last()
            .is_some_and(|tld| tld.len() >= 2 && !tld.chars().all(|c| c.is_ascii_digit()));
    local_ok && domain_ok
}

pub fn looks_like_file_name(address: &str) -> bool {
    FILE_LIKE.is_match(address)
}

pub fn looks_like_placeholder(address: &str) -> bool {
    let Some(at) = address.rfind('@').filter(|&a| a > 0) else {
        return false;
    };
    let domain = &address[at + 1..];
    if PLACEHOLDER_DOMAINS.contains(&domain) || domain.ends_with(".sentry.io") {
        return true;
    }
    let local = &address[..at];
    local.len() >= 24 && HEX.is_match(local)
}

/// E-mail protegido pelo Cloudflare (`data-cfemail` ou `/cdn-cgi/l/email-protection#…`).
pub fn decode_cloudflare(hex: &str) -> String {
    if hex.len() < 4 || !hex.len().is_multiple_of(2) || !hex.is_ascii() {
        return String::new();
    }
    let byte = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).ok();
    let Some(key) = byte(0) else {
        return String::new();
    };
    (2..hex.len())
        .step_by(2)
        .map(|i| byte(i).map(|b| (b ^ key) as char))
        .collect::<Option<String>>()
        .unwrap_or_default()
}

#[derive(Default)]
struct Bag(BTreeMap<String, Candidate>);

impl Bag {
    fn add(&mut self, raw: &str, doc: &Document, kind: SourceKind) {
        let normalized = normalize(raw);
        if normalized.trim().is_empty()
            || normalized.len() > 320
            || !normalized.contains('@')
            || looks_like_file_name(&normalized)
            || looks_like_placeholder(&normalized)
        {
            return;
        }
        let key = normalized.to_lowercase();
        let c = self.0.entry(key).or_insert_with(|| Candidate {
            original: raw.trim().to_string(),
            address: normalized,
            evidence: Vec::new(),
        });
        match c
            .evidence
            .iter_mut()
            .find(|e| e.kind == kind && e.source_url.eq_ignore_ascii_case(doc.url))
        {
            Some(e) => e.occurrences += 1,
            None => c.evidence.push(Evidence {
                source_url: doc.url.to_string(),
                kind,
                contact_page: doc.contact_page,
                occurrences: 1,
            }),
        }
    }

    fn add_matches(&mut self, text: &str, doc: &Document, kind: SourceKind) {
        for m in EMAIL.captures_iter(text) {
            self.add(&m[1], doc, kind);
        }
    }
}

/// E-mails de todas as páginas, sem repetição, em ordem alfabética.
pub fn extract(docs: &[Document]) -> Vec<Candidate> {
    let mut bag = Bag::default();
    for doc in docs.iter().filter(|d| !d.html.trim().is_empty()) {
        extract_one(&mut bag, doc);
    }
    bag.0.into_values().collect()
}

fn extract_one(bag: &mut Bag, doc: &Document) {
    let html = Html::parse_document(doc.html);
    for a in html.select(&S_MAILTO) {
        let href = attr(a.value(), "href").trim();
        if href.len() > 7 && href[..7].eq_ignore_ascii_case("mailto:") {
            // "mailto:contato%40empresa.com" e "mailto:a@x.com,b@x.com" são comuns em construtores de site.
            let list = href[7..].split('?').next().unwrap_or("");
            let list = percent_encoding::percent_decode_str(list).decode_utf8_lossy();
            for address in list.split([',', ';']).filter(|s| !s.trim().is_empty()) {
                bag.add(address, doc, SourceKind::Mailto);
            }
        } else if let Some(i) = href.find("/cdn-cgi/l/email-protection#") {
            bag.add(
                &decode_cloudflare(&href[i + 28..]),
                doc,
                SourceKind::Obfuscated,
            );
        }
    }
    for el in html.select(&S_MICRODATA) {
        let value = el
            .value()
            .attr("content")
            .map_or_else(|| inner_text(el), str::to_string);
        bag.add(&value, doc, SourceKind::Microdata);
    }
    for el in html.select(&S_CFEMAIL) {
        bag.add(
            &decode_cloudflare(attr(el.value(), "data-cfemail")),
            doc,
            SourceKind::Obfuscated,
        );
    }
    let site = url::Url::parse(doc.url)
        .ok()
        .map(|u| host_without_www(&u))
        .unwrap_or_default();
    for el in html.select(&S_SCRIPT) {
        let text = inner_text(el);
        if el
            .value()
            .attr("type")
            .is_some_and(|t| t.eq_ignore_ascii_case("application/ld+json"))
        {
            bag.add_matches(
                &crate::html::decode_entities(&text),
                doc,
                SourceKind::JsonLd,
            );
            continue;
        }
        if !text.contains('@') && !text.contains("\\u0040") {
            continue;
        }
        // JSON de sites Wix/React traz e-mails de terceiros: só o domínio do site e provedores gratuitos.
        let text = text.replace("\\u0040", "@").replace("\\u002F", "/");
        for m in EMAIL.captures_iter(&text) {
            let normalized = normalize(&m[1]);
            let domain = domain_of(&normalized);
            let same_site = !site.is_empty()
                && (domain == site
                    || site.ends_with(&format!(".{domain}"))
                    || domain.ends_with(&format!(".{site}")));
            if same_site || SCRIPT_FREE_DOMAINS.contains(&domain) {
                bag.add(&m[1], doc, SourceKind::ScriptData);
            }
        }
    }
    let _ = &*S_LDJSON;

    let visible = visible_text(&html, &HashSet::new());
    bag.add_matches(&visible, doc, SourceKind::VisibleText);
    let mut deobf = AT_BRACKET.replace_all(&visible, "@").into_owned();
    deobf = DOT_BRACKET.replace_all(&deobf, ".").into_owned();
    // Sem colchetes: "contato arroba empresa ponto com ponto br".
    deobf = AT_WORD.replace_all(&deobf, "$1@$2").into_owned();
    for _ in 0..4 {
        let next = PONTO_WORD.replace_all(&deobf, "$1.$2").into_owned();
        if next == deobf {
            break;
        }
        deobf = next;
    }
    bag.add_matches(&deobf, doc, SourceKind::Obfuscated);
    for m in OBFUSCATED.captures_iter(&visible) {
        let domain = DOT_WORD.replace_all(&m[2], ".");
        bag.add(&format!("{}@{domain}", &m[1]), doc, SourceKind::Obfuscated);
    }
}

// ===== Classificação =====

/// Quanto o endereço serve para prospecção.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Quality {
    Preferred,
    Usable,
    Risky,
    Unusable,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Deliverability {
    NotChecked,
    Invalid,
    DomainAcceptsMail,
    MailboxLikelyValid,
    Unknown,
}

/// Sinais de risco (vários podem valer ao mesmo tempo).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Risks {
    pub disposable: bool,
    pub privacy_relay: bool,
    pub free_provider: bool,
    pub contact_role: bool,
    pub technical_role: bool,
    pub no_reply: bool,
    pub domain_mismatch: bool,
    pub typo_suggested: bool,
    /// Endereço de uma pessoa (nome.sobrenome@), não de um setor.
    pub personal_name: bool,
}

impl Risks {
    /// Rótulos em português para a planilha e a interface.
    pub fn labels(&self) -> Vec<&'static str> {
        let all = [
            (self.disposable, "descartável"),
            (self.privacy_relay, "retransmissor de privacidade"),
            (self.free_provider, "provedor gratuito"),
            (self.contact_role, "endereço de contato"),
            (self.technical_role, "endereço técnico"),
            (self.no_reply, "não responder"),
            (self.domain_mismatch, "domínio diferente do site"),
            (self.typo_suggested, "possível erro de digitação"),
            (self.personal_name, "nome de pessoa"),
        ];
        all.into_iter()
            .filter(|(on, _)| *on)
            .map(|(_, l)| l)
            .collect()
    }
}

/// Resultado da checagem do domínio (MX).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct DomainCheck {
    pub accepts_mail: bool,
    pub definitive_invalid: bool,
    /// Falha passageira (DNS fora do ar): não decide nada e não vai para o cache.
    pub operational_failure: bool,
    pub reason: String,
    pub provider: String,
    pub mx_hosts: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Verified {
    pub address: String,
    pub primary: bool,
    pub deliverability: Deliverability,
    pub quality: Quality,
    pub risks: Risks,
    pub reasons: Vec<String>,
    pub suggested: Option<String>,
    pub provider: Option<String>,
    pub evidence: Vec<Evidence>,
}

const CONTACT_ROLES: &[&str] = &[
    "info",
    "contato",
    "contact",
    "sales",
    "comercial",
    "atendimento",
    "hello",
    "office",
    "vendas",
    "sac",
    "faleconosco",
    "fale-conosco",
    "orcamento",
    "orcamentos",
    "financeiro",
    "adm",
    "administrativo",
    "recepcao",
    "agendamento",
    "loja",
    "pedidos",
    "suporte",
    "marketing",
    "rh",
];
const NO_REPLY_ROLES: &[&str] = &[
    "noreply",
    "no-reply",
    "donotreply",
    "bounce",
    "abuse",
    "postmaster",
    "mailer-daemon",
];
const TECHNICAL_ROLES: &[&str] = &[
    "admin",
    "administrator",
    "webmaster",
    "hostmaster",
    "security",
];
const FREE_PROVIDERS: &[&str] = &[
    "gmail.com",
    "outlook.com",
    "hotmail.com",
    "live.com",
    "yahoo.com",
    "icloud.com",
    "proton.me",
    "yahoo.com.br",
    "hotmail.com.br",
    "outlook.com.br",
    "live.com.br",
    "bol.com.br",
    "uol.com.br",
    "terra.com.br",
    "ig.com.br",
    "globo.com",
    "globomail.com",
    "r7.com",
    "zipmail.com.br",
    "msn.com",
    "me.com",
    "protonmail.com",
];
const PRIVACY_RELAYS: &[&str] = &[
    "privaterelay.appleid.com",
    "duck.com",
    "mozmail.com",
    "simplelogin.com",
    "simplelogin.co",
];
const TYPOS: &[(&str, &str)] = &[
    ("gmial.com", "gmail.com"),
    ("gmai.com", "gmail.com"),
    ("gmail.con", "gmail.com"),
    ("hotmial.com", "hotmail.com"),
    ("hotmai.com", "hotmail.com"),
    ("outlok.com", "outlook.com"),
    ("outllook.com", "outlook.com"),
    ("yahooo.com", "yahoo.com"),
    ("yaho.com", "yahoo.com"),
    ("gmail.com.br", "gmail.com"),
    ("hotmal.com", "hotmail.com"),
    ("outlook.com.com", "outlook.com"),
    ("gamil.com", "gmail.com"),
    ("uol.com", "uol.com.br"),
    ("bol.com", "bol.com.br"),
    ("terra.com", "terra.com.br"),
    ("yahoo.com.b", "yahoo.com.br"),
];
const PUBLIC_SUFFIXES: &[&str] = &[
    ".com.br", ".net.br", ".org.br", ".ind.br", ".adv.br", ".eng.br", ".med.br", ".art.br",
    ".tur.br", ".com", ".net", ".org", ".br", ".io", ".co",
];

static DISPOSABLE: LazyLock<HashSet<&'static str>> = LazyLock::new(|| {
    include_str!("disposable-domains.txt")
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .collect()
});

pub fn is_disposable(domain: &str) -> bool {
    DISPOSABLE.contains(domain.to_lowercase().as_str())
}

/// "joao.silva", "maria_souza": duas palavras só de letras.
fn looks_like_personal_name(local: &str) -> bool {
    let parts: Vec<&str> = local.split(['.', '_', '-']).collect();
    parts.len() == 2
        && parts
            .iter()
            .all(|p| p.len() >= 2 && p.chars().all(|c| c.is_ascii_lowercase()))
}

fn brand_label(domain: &str) -> String {
    let mut v = domain.to_lowercase();
    if let Some(s) = PUBLIC_SUFFIXES.iter().find(|s| v.ends_with(*s)) {
        v.truncate(v.len() - s.len());
    }
    v.rsplit('.').next().unwrap_or("").to_string()
}

/// "padariax.com.br" e "padariax.com": mesma marca.
fn same_brand(a: &str, b: &str) -> bool {
    let (l, r) = (brand_label(a), brand_label(b));
    l.len() >= 3 && l == r
}

fn domain_matches(email_domain: &str, site_domain: &str) -> bool {
    !email_domain.is_empty()
        && !site_domain.is_empty()
        && (email_domain == site_domain
            || email_domain.ends_with(&format!(".{site_domain}"))
            || site_domain.ends_with(&format!(".{email_domain}")))
}

/// Domínio do site da empresa ("https://www.padaria.com.br/x" → "padaria.com.br").
pub fn website_domain(website: &str) -> String {
    let w = website.trim();
    if w.is_empty() {
        return String::new();
    }
    let parsed = url::Url::parse(w).or_else(|_| url::Url::parse(&format!("https://{w}")));
    parsed
        .ok()
        .and_then(|u| {
            u.host_str()
                .map(|h| h.trim_start_matches('.').to_lowercase().replace("www.", ""))
        })
        .unwrap_or_default()
}

/// Sinais comerciais do endereço (sem rede): papel, provedor, domínio do site, descartável.
pub fn classify(address: &str, site_domain: &str) -> (Quality, Risks, Vec<String>, Option<String>) {
    let domain = domain_of(address).to_lowercase();
    let local = address
        .rfind('@')
        .map_or(address, |a| &address[..a])
        .to_lowercase();
    let mut q = Quality::Unknown;
    let mut r = Risks::default();
    let mut reasons = Vec::new();
    let mut suggested = None;
    if NO_REPLY_ROLES.contains(&local.as_str()) {
        r.no_reply = true;
        q = Quality::Unusable;
        reasons.push("NoReplyRole".into());
    } else if CONTACT_ROLES.contains(&local.as_str()) {
        r.contact_role = true;
        q = Quality::Usable;
        reasons.push("ContactRole".into());
    } else if TECHNICAL_ROLES.contains(&local.as_str()) {
        r.technical_role = true;
        q = Quality::Risky;
        reasons.push("TechnicalRole".into());
    }
    let risky = |q: &mut Quality| {
        if *q != Quality::Unusable {
            *q = Quality::Risky;
        }
    };
    if is_disposable(&domain) {
        r.disposable = true;
        risky(&mut q);
        reasons.push("Disposable".into());
    }
    if PRIVACY_RELAYS.contains(&domain.as_str()) {
        r.privacy_relay = true;
        risky(&mut q);
        reasons.push("PrivacyRelay".into());
    }
    if let Some((_, fix)) = TYPOS.iter().find(|(t, _)| *t == domain) {
        r.typo_suggested = true;
        suggested = Some(format!("{local}@{fix}"));
        risky(&mut q);
        reasons.push("TypoSuggested".into());
    }
    let free = FREE_PROVIDERS.contains(&domain.as_str());
    r.free_provider = free;
    if !site_domain.is_empty() && !domain_matches(&domain, site_domain) {
        r.domain_mismatch = true;
        reasons.push("DomainMismatch".into());
        // Domínio próprio de outra marca costuma ser da agência ou do contador.
        if !free && !same_brand(&domain, site_domain) && q != Quality::Unusable {
            q = Quality::Risky;
            reasons.push("ForeignDomain".into());
        }
    }
    if !r.contact_role && !r.technical_role && !r.no_reply && looks_like_personal_name(&local) {
        r.personal_name = true;
        reasons.push("PersonalName".into());
    }
    (q, r, reasons, suggested)
}

/// Quem confere se o domínio recebe e-mail (DNS de verdade em [`crate::dns::DnsVerifier`]).
pub trait DomainVerifier {
    fn verify(&self, domain: &str) -> impl std::future::Future<Output = DomainCheck> + Send;
}

/// Verifica todos os candidatos e escolhe o principal.
pub async fn verify_all<V: DomainVerifier>(
    candidates: &[Candidate],
    website: &str,
    verifier: &V,
) -> Vec<Verified> {
    let site = website_domain(website);
    let mut cache: BTreeMap<String, DomainCheck> = BTreeMap::new();
    let mut out = Vec::new();
    for c in candidates {
        let (mut quality, risks, mut reasons, suggested) = classify(&c.address, &site);
        let mut v = Verified {
            address: c.address.clone(),
            primary: false,
            deliverability: Deliverability::NotChecked,
            quality,
            risks,
            reasons: Vec::new(),
            suggested,
            provider: None,
            evidence: c.evidence.clone(),
        };
        if !is_valid_syntax(&c.address) {
            v.deliverability = Deliverability::Invalid;
            v.quality = Quality::Unusable;
            reasons.push("BadSyntax".into());
            v.reasons = reasons;
            out.push(v);
            continue;
        }
        let domain = domain_of(&c.address).to_lowercase();
        let check = match cache.get(&domain) {
            Some(c) => c.clone(),
            None => {
                let c = verifier.verify(&domain).await;
                if !c.operational_failure {
                    cache.insert(domain.clone(), c.clone());
                }
                c
            }
        };
        v.provider = Some(check.provider.clone()).filter(|p| !p.is_empty());
        reasons.push(if check.reason.is_empty() {
            "DNS".into()
        } else {
            check.reason.clone()
        });
        if check.operational_failure {
            v.deliverability = Deliverability::Unknown;
        } else if check.reason == "ImplicitMX" {
            v.deliverability = Deliverability::Unknown;
            if quality == Quality::Unknown {
                quality = Quality::Risky;
            }
            v.quality = quality;
        } else if check.definitive_invalid {
            v.deliverability = Deliverability::Invalid;
            v.quality = Quality::Unusable;
        } else {
            v.deliverability = Deliverability::DomainAcceptsMail;
            if quality == Quality::Unknown {
                quality = Quality::Usable;
            }
            if quality == Quality::Usable && domain_matches(&domain, &site) {
                quality = Quality::Preferred;
            }
            v.quality = quality;
        }
        v.reasons = reasons;
        out.push(v);
    }
    let eligible = |v: &Verified| {
        matches!(
            v.deliverability,
            Deliverability::DomainAcceptsMail | Deliverability::MailboxLikelyValid
        ) && !matches!(v.quality, Quality::Unusable | Quality::Unknown)
    };
    let best = out
        .iter()
        .enumerate()
        .filter(|(_, v)| eligible(v))
        .min_by_key(|(_, v)| {
            (
                v.quality,
                !v.evidence.iter().any(|e| e.contact_page),
                !v.evidence.iter().any(|e| e.kind == SourceKind::Mailto),
                v.address.to_lowercase(),
            )
        })
        .map(|(i, _)| i);
    if let Some(i) = best {
        out[i].primary = true;
    }
    out
}

/// E-mail verificado, aproveitável e aceito pelo domínio (o critério de "qualificado" do app).
pub fn is_qualified(v: &Verified) -> bool {
    v.primary
        && matches!(v.quality, Quality::Preferred | Quality::Usable)
        && matches!(
            v.deliverability,
            Deliverability::DomainAcceptsMail | Deliverability::MailboxLikelyValid
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn doc(html: &str) -> Vec<Candidate> {
        extract(&[Document {
            url: "https://www.padaria.com.br/contato",
            html,
            contact_page: true,
        }])
    }

    fn addrs(c: &[Candidate]) -> Vec<&str> {
        c.iter().map(|c| c.address.as_str()).collect()
    }

    #[test]
    fn extrai_de_todas_as_fontes() {
        let html = r#"<html><head><script type="application/ld+json">{"email":"ld@padaria.com.br"}</script>
            <script>window.x = {"mail":"site@padaria.com.br","sentry":"abc@o1.ingest.sentry.io","outro":"x@agencia.com"}</script></head>
            <body><a href="mailto:Contato%40Padaria.com.br?subject=Oi">Fale</a>
            <a href="mailto:a@padaria.com.br,b@padaria.com.br">dois</a>
            <span itemprop="email">micro@padaria.com.br</span>
            <a data-cfemail="543c3d1424353035263d357a373b39">[protegido]</a>
            <p>Escreva para vendas@padaria.com.br</p><div>pedidos [arroba] padaria [ponto] com [ponto] br</div>
            <p>sac arroba padaria ponto com ponto br</p>
            <img src="logo@2x.png"><p>seuemail@dominio.com</p></body></html>"#;
        let got = doc(html);
        let list = addrs(&got);
        for e in [
            "Contato@padaria.com.br",
            "a@padaria.com.br",
            "b@padaria.com.br",
            "micro@padaria.com.br",
            "hi@padaria.com",
            "ld@padaria.com.br",
            "site@padaria.com.br",
            "vendas@padaria.com.br",
            "pedidos@padaria.com.br",
            "sac@padaria.com.br",
        ] {
            assert!(
                list.iter().any(|a| a.eq_ignore_ascii_case(e)),
                "faltou {e}: {list:?}"
            );
        }
        assert!(
            !list.iter().any(|a| a.contains("sentry")
                || a.contains("agencia")
                || a.contains("dominio")
                || a.contains("2x")),
            "{list:?}"
        );
        let contato = got
            .iter()
            .find(|c| c.address == "Contato@padaria.com.br")
            .unwrap();
        assert_eq!(contato.evidence[0].kind, SourceKind::Mailto);
        assert!(contato.evidence[0].contact_page);
    }

    #[test]
    fn blocos_nao_colam_texto() {
        let got = doc("<div>contato@padaria.com.br</div><div>Rua X</div>");
        assert_eq!(addrs(&got), ["contato@padaria.com.br"]);
        let got = doc("<p>contato<b>@</b>padaria.com.br</p>");
        assert_eq!(addrs(&got), ["contato@padaria.com.br"]);
    }

    #[test]
    fn normaliza_e_valida() {
        assert_eq!(normalize(" <Joao@Exemplo.COM.BR>. "), "Joao@exemplo.com.br");
        assert_eq!(normalize("x@açaí.com.br"), "x@xn--aa-4iaz.com.br");
        assert!(is_valid_syntax("contato@padaria.com.br"));
        assert!(!is_valid_syntax("a..b@x.com"));
        assert!(!is_valid_syntax("a@x"));
        assert!(!is_valid_syntax("a@-x.com"));
        assert_eq!(
            decode_cloudflare("543c3d1424353035263d357a373b39"),
            "hi@padaria.com"
        );
    }

    #[test]
    fn sinais_comerciais() {
        let (q, r, _, _) = classify("contato@padaria.com.br", "padaria.com.br");
        assert_eq!(q, Quality::Usable);
        assert!(r.contact_role && !r.domain_mismatch);
        let (q, r, _, _) = classify("noreply@padaria.com.br", "padaria.com.br");
        assert_eq!(q, Quality::Unusable);
        assert!(r.no_reply);
        let (q, r, _, _) = classify("joao@agenciax.com.br", "padaria.com.br");
        assert_eq!(q, Quality::Risky, "domínio de outra marca");
        assert!(r.domain_mismatch);
        let (q, _, _, _) = classify("joao@padaria.com", "padaria.com.br");
        assert_eq!(q, Quality::Unknown, "mesma marca não é risco");
        let (_, r, _, s) = classify("ana@gmial.com", "");
        assert!(r.typo_suggested);
        assert_eq!(s.as_deref(), Some("ana@gmail.com"));
        let (_, r, _, _) = classify("maria.souza@padaria.com.br", "padaria.com.br");
        assert!(r.personal_name);
        assert!(is_disposable("mailinator.com"));
        assert!(!is_disposable("gmail.com"));
    }

    struct Fake;
    impl DomainVerifier for Fake {
        async fn verify(&self, domain: &str) -> DomainCheck {
            match domain {
                "padaria.com.br" | "gmail.com" => DomainCheck {
                    accepts_mail: true,
                    reason: "MX".into(),
                    provider: "GoogleWorkspace".into(),
                    ..Default::default()
                },
                "fora.com.br" => DomainCheck {
                    operational_failure: true,
                    reason: "DnsTimeout".into(),
                    ..Default::default()
                },
                _ => DomainCheck {
                    definitive_invalid: true,
                    reason: "NXDomain".into(),
                    ..Default::default()
                },
            }
        }
    }

    #[tokio::test]
    async fn verifica_e_escolhe_o_principal() {
        let cands: Vec<Candidate> = [
            "dono@gmail.com",
            "contato@padaria.com.br",
            "x@naoexiste.com.br",
            "y@fora.com.br",
            "a..b@padaria.com.br",
        ]
        .iter()
        .map(|a| Candidate {
            original: a.to_string(),
            address: a.to_string(),
            evidence: vec![],
        })
        .collect();
        let v = verify_all(&cands, "https://www.padaria.com.br", &Fake).await;
        let get = |a: &str| v.iter().find(|x| x.address == a).unwrap();
        assert_eq!(get("contato@padaria.com.br").quality, Quality::Preferred);
        assert!(get("contato@padaria.com.br").primary);
        assert!(is_qualified(get("contato@padaria.com.br")));
        assert_eq!(get("dono@gmail.com").quality, Quality::Usable);
        assert_eq!(
            get("x@naoexiste.com.br").deliverability,
            Deliverability::Invalid
        );
        assert_eq!(get("y@fora.com.br").deliverability, Deliverability::Unknown);
        assert!(
            get("a..b@padaria.com.br")
                .reasons
                .contains(&"BadSyntax".to_string())
        );
        assert_eq!(v.iter().filter(|x| x.primary).count(), 1);
    }
}
