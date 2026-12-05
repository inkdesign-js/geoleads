//! Localizadores curtos, no espírito da sintaxe que a equipe já usa:
//!
//! | Escrita | Significa |
//! | --- | --- |
//! | `css:div > a` ou `c:div > a` | seletor CSS |
//! | `xpath://a` ou `x://a`, ou começando com `/` | XPath |
//! | `#busca` | `id` igual a "busca" |
//! | `.card` | tem a classe "card" |
//! | `text:Ver mais` | texto contém "Ver mais" |
//! | `text=Ver mais` | texto exatamente "Ver mais" |
//! | `@role=article` | atributo igual (`:` contém, `^` começa, `$` termina; sem valor = existe) |
//! | `tag:div@class:card` | tag e um atributo |
//! | `tag:a@@href:wa.me@@text():Fale` | várias condições juntas |
//! | qualquer outro texto | texto contém |
//!
//! A busca atravessa shadow roots abertos e iframes da mesma origem sem trocar de contexto.

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum MatchMode {
    Exact,
    Contains,
    Starts,
    Ends,
    Exists,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Condition {
    /// Nome do atributo; `text()` para o texto visível.
    pub name: String,
    pub mode: MatchMode,
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Locator {
    Css {
        value: String,
    },
    Xpath {
        value: String,
    },
    Match {
        tag: Option<String>,
        conditions: Vec<Condition>,
    },
}

impl Locator {
    pub fn parse(input: &str) -> Locator {
        let s = input.trim();
        for (prefix, xpath) in [
            ("css:", false),
            ("c:", false),
            ("xpath:", true),
            ("x:", true),
        ] {
            if let Some(rest) = strip_prefix_ci(s, prefix) {
                let value = rest.trim().to_string();
                return if xpath {
                    Locator::Xpath { value }
                } else {
                    Locator::Css { value }
                };
            }
        }
        if s.starts_with('/') || s.starts_with("(/") {
            return Locator::Xpath {
                value: s.to_string(),
            };
        }
        if let Some(id) = s.strip_prefix('#')
            && !id.is_empty()
        {
            return matcher(None, vec![cond("id", MatchMode::Exact, id)]);
        }
        if let Some(class) = s.strip_prefix('.')
            && !class.is_empty()
        {
            return matcher(
                None,
                vec![cond("class", MatchMode::Contains, &format!(" {class} "))],
            );
        }
        if let Some(rest) = strip_prefix_ci(s, "tag:") {
            let (tag, conds) = match rest.find('@') {
                Some(i) => (&rest[..i], parse_conditions(&rest[i..])),
                None => (rest, Vec::new()),
            };
            return matcher(Some(tag.trim().to_lowercase()), conds);
        }
        if s.starts_with('@') {
            return matcher(None, parse_conditions(s));
        }
        for (prefix, mode) in [
            ("text=", MatchMode::Exact),
            ("text:", MatchMode::Contains),
            ("text^", MatchMode::Starts),
            ("text$", MatchMode::Ends),
        ] {
            if let Some(rest) = strip_prefix_ci(s, prefix) {
                return matcher(None, vec![cond("text()", mode, rest)]);
            }
        }
        matcher(None, vec![cond("text()", MatchMode::Contains, s)])
    }
}

fn matcher(tag: Option<String>, conditions: Vec<Condition>) -> Locator {
    Locator::Match { tag, conditions }
}

fn cond(name: &str, mode: MatchMode, value: &str) -> Condition {
    Condition {
        name: name.to_string(),
        mode,
        value: value.to_string(),
    }
}

fn strip_prefix_ci<'a>(s: &'a str, prefix: &str) -> Option<&'a str> {
    (s.len() >= prefix.len()
        && s.is_char_boundary(prefix.len())
        && s[..prefix.len()].eq_ignore_ascii_case(prefix))
    .then(|| &s[prefix.len()..])
}

/// "@a=1" ou "@@a=1@@b:2" → condições. Um "@" simples aceita uma só condição (o valor pode ter "@").
fn parse_conditions(s: &str) -> Vec<Condition> {
    let parts: Vec<&str> = if let Some(rest) = s.strip_prefix("@@") {
        rest.split("@@").collect()
    } else {
        vec![s.strip_prefix('@').unwrap_or(s)]
    };
    parts
        .into_iter()
        .filter(|p| !p.is_empty())
        .map(|p| {
            let pos = p.find(['=', ':', '^', '$']);
            match pos {
                None => cond(p.trim(), MatchMode::Exists, ""),
                Some(i) => {
                    let mode = match &p[i..i + 1] {
                        "=" => MatchMode::Exact,
                        ":" => MatchMode::Contains,
                        "^" => MatchMode::Starts,
                        _ => MatchMode::Ends,
                    };
                    let name = p[..i].trim();
                    let name = if name.eq_ignore_ascii_case("text") {
                        "text()"
                    } else {
                        name
                    };
                    cond(name, mode, &p[i + 1..])
                }
            }
        })
        .collect()
}

/// Script instalado na página. Guarda os elementos achados num registro (`window.__gl.reg`)
/// para que a aba aja sobre eles depois, sem ids de nó do DevTools. Uma navegação limpa tudo.
pub(crate) const FINDER_JS: &str = r#"(() => {
  if (window.__gl) return;
  const reg = [];
  const roots = (start) => {
    const out = [];
    const walk = (root) => {
      out.push(root);
      const all = root.querySelectorAll ? root.querySelectorAll('*') : [];
      for (const el of all) {
        if (el.shadowRoot) walk(el.shadowRoot);
        if (el.tagName === 'IFRAME' || el.tagName === 'FRAME') {
          try { if (el.contentDocument) walk(el.contentDocument); } catch (e) {}
        }
      }
    };
    walk(start);
    return out;
  };
  const text = (el) => ((el.innerText !== undefined ? el.innerText : el.textContent) || '').replace(/\s+/g, ' ').trim();
  const test = (have, mode, want) => {
    if (have === null || have === undefined) return false;
    if (mode === 'exists') return true;
    if (mode === 'exact') return have === want;
    if (mode === 'starts') return have.startsWith(want);
    if (mode === 'ends') return have.endsWith(want);
    return have.includes(want);
  };
  const ok = (el, c) => {
    if (c.name === 'text()') {
      if (!test(text(el), c.mode, c.value)) return false;
      // Texto: fica com o elemento mais interno que ainda bate, não com todos os ancestrais.
      for (const child of el.children) if (test(text(child), c.mode, c.value)) return false;
      return true;
    }
    if (c.name === 'class' && c.mode === 'contains' && c.value.startsWith(' ')) {
      return el.classList && el.classList.contains(c.value.trim());
    }
    return test(el.getAttribute(c.name), c.mode, c.value);
  };
  const find = (spec, base) => {
    const found = [];
    const starts = base ? [base] : [document];
    for (const start of starts) {
      for (const root of roots(start)) {
        if (spec.kind === 'css') {
          found.push(...root.querySelectorAll(spec.value));
        } else if (spec.kind === 'xpath') {
          const doc = root.ownerDocument || root;
          if (root.nodeType === 11 && root !== doc) continue;
          const r = doc.evaluate(spec.value, root, null, XPathResult.ORDERED_NODE_SNAPSHOT_TYPE, null);
          for (let i = 0; i < r.snapshotLength; i++) {
            const n = r.snapshotItem(i);
            if (n.nodeType === 1) found.push(n);
          }
        } else {
          const all = root.querySelectorAll(spec.tag || '*');
          for (const el of all) if (spec.conditions.every((c) => ok(el, c))) found.push(el);
        }
      }
    }
    return [...new Set(found)];
  };
  const keep = (el) => { reg.push(el); return reg.length - 1; };
  const info = (el) => {
    const r = el.getBoundingClientRect();
    return { x: r.x, y: r.y, w: r.width, h: r.height };
  };
  window.__gl = { reg, find, keep, info, text };
})()"#;

#[cfg(test)]
mod tests {
    use super::*;

    fn m(tag: Option<&str>, conds: &[(&str, MatchMode, &str)]) -> Locator {
        Locator::Match {
            tag: tag.map(str::to_string),
            conditions: conds.iter().map(|(n, mo, v)| cond(n, *mo, v)).collect(),
        }
    }

    #[test]
    fn interpreta_a_sintaxe() {
        use MatchMode::*;
        assert_eq!(
            Locator::parse("css:div > a"),
            Locator::Css {
                value: "div > a".into()
            }
        );
        assert_eq!(
            Locator::parse("x://a[@href]"),
            Locator::Xpath {
                value: "//a[@href]".into()
            }
        );
        assert_eq!(
            Locator::parse("//div"),
            Locator::Xpath {
                value: "//div".into()
            }
        );
        assert_eq!(Locator::parse("#busca"), m(None, &[("id", Exact, "busca")]));
        assert_eq!(
            Locator::parse(".card"),
            m(None, &[("class", Contains, " card ")])
        );
        assert_eq!(
            Locator::parse("text=Ver mais"),
            m(None, &[("text()", Exact, "Ver mais")])
        );
        assert_eq!(
            Locator::parse("Ver mais"),
            m(None, &[("text()", Contains, "Ver mais")])
        );
        assert_eq!(
            Locator::parse("@role=article"),
            m(None, &[("role", Exact, "article")])
        );
        assert_eq!(
            Locator::parse("@href:mailto@x.com"),
            m(None, &[("href", Contains, "mailto@x.com")])
        );
        assert_eq!(
            Locator::parse("@data-id"),
            m(None, &[("data-id", Exists, "")])
        );
        assert_eq!(
            Locator::parse("tag:a@@href:wa.me@@text():Fale"),
            m(
                Some("a"),
                &[("href", Contains, "wa.me"), ("text()", Contains, "Fale")]
            )
        );
        assert_eq!(Locator::parse("tag:DIV"), m(Some("div"), &[]));
    }
}
