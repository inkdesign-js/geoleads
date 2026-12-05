//! Leitura de HTML compartilhada: texto visível, decodificação e endereços.

use std::collections::HashSet;

use scraper::node::Element;
use scraper::{ElementRef, Html, Node};

/// Blocos que separam texto ("contato@x.com.br" + "Rua…" não pode virar "contato@x.com.brRua").
/// Elementos inline continuam colados para preservar "contato<b>@</b>x.com.br".
const BLOCK: &[&str] = &[
    "address",
    "article",
    "aside",
    "blockquote",
    "br",
    "dd",
    "div",
    "dl",
    "dt",
    "fieldset",
    "figcaption",
    "figure",
    "footer",
    "form",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "header",
    "hr",
    "li",
    "main",
    "nav",
    "ol",
    "p",
    "pre",
    "section",
    "table",
    "tbody",
    "td",
    "tfoot",
    "th",
    "thead",
    "tr",
    "ul",
    "option",
    "button",
];

/// Elementos que não aparecem para o visitante.
const HIDDEN: &[&str] = &["script", "style", "noscript", "template", "head"];

/// Texto visível do documento, pulando os nós em `skip` (ex.: crédito da agência).
pub fn visible_text(doc: &Html, skip: &HashSet<ego_tree::NodeId>) -> String {
    let mut out = String::new();
    walk(doc.tree.root(), skip, &mut out);
    out
}

fn walk(node: ego_tree::NodeRef<'_, Node>, skip: &HashSet<ego_tree::NodeId>, out: &mut String) {
    if skip.contains(&node.id()) {
        return;
    }
    match node.value() {
        Node::Text(t) => out.push_str(t),
        Node::Element(e) => {
            let name = e.name();
            if HIDDEN.contains(&name) {
                return;
            }
            let block = BLOCK.contains(&name);
            if block {
                out.push(' ');
            }
            for child in node.children() {
                walk(child, skip, out);
            }
            if block {
                out.push(' ');
            }
        }
        Node::Document | Node::Fragment => {
            for child in node.children() {
                walk(child, skip, out);
            }
        }
        _ => {}
    }
}

/// Texto completo de um elemento (inclusive scripts), como `InnerText` do HtmlAgilityPack.
pub fn inner_text(el: ElementRef<'_>) -> String {
    el.text().collect()
}

pub fn attr<'a>(el: &'a Element, name: &str) -> &'a str {
    el.attr(name).unwrap_or("")
}

/// Host sem "www." e em minúsculas.
pub fn host_without_www(url: &url::Url) -> String {
    let host = url.host_str().unwrap_or("").to_lowercase();
    host.strip_prefix("www.")
        .map(str::to_string)
        .unwrap_or(host)
}

/// `href` relativo ou "//host" → URL absoluta http(s).
pub fn to_absolute(base: Option<&url::Url>, href: &str) -> Option<url::Url> {
    let href = href.trim();
    if href.is_empty() {
        return None;
    }
    let href = if let Some(rest) = href.strip_prefix("//") {
        format!("{}://{rest}", base.map_or("https", |b| b.scheme()))
    } else {
        href.to_string()
    };
    let abs = match url::Url::parse(&href) {
        Ok(u) => u,
        Err(url::ParseError::RelativeUrlWithoutBase) => base?.join(&href).ok()?,
        Err(_) => return None,
    };
    matches!(abs.scheme(), "http" | "https").then_some(abs)
}

/// Decodifica entidades HTML (o `scraper` já decodifica texto e atributos; isto serve para
/// conteúdo que vem escapado dentro de scripts e JSON).
pub fn decode_entities(text: &str) -> String {
    if !text.contains('&') {
        return text.to_string();
    }
    let frag = Html::parse_fragment(&format!("<p>{}</p>", text.replace('<', "&lt;")));
    frag.root_element().text().collect()
}
