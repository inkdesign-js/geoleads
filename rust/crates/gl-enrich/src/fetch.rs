//! Busca HTTP educada: navegador comum no User-Agent, limite de corpo, intervalo por site
//! e respeito ao robots.txt.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use tokio::sync::Mutex;
use url::Url;

use crate::Error;

/// Chrome 131 saiu em 12/11/2024 (segundos Unix); depois, uma versão a cada 4 semanas.
const CHROME_131_RELEASE: u64 = 1_731_369_600;
const CHROME_CYCLE: u64 = 28 * 24 * 3600;

/// Versão principal do Chrome estável na data informada (segundos Unix), por estimativa.
fn chrome_major_at(unix_secs: u64) -> u64 {
    131 + unix_secs.saturating_sub(CHROME_131_RELEASE) / CHROME_CYCLE
}

/// User-Agent de um Chrome atual no Windows. A versão é calculada pela data porque um número
/// fixo envelhece: no teste do Windows (12/2026), o Cloudflare de um site recusava o
/// "Chrome/131" com HTTP 520 e aceitava qualquer versão a partir da 140.
pub fn user_agent() -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    format!(
        "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/{}.0.0.0 Safari/537.36",
        chrome_major_at(now)
    )
}

#[derive(Debug, Clone)]
pub struct FetchOptions {
    pub timeout: Duration,
    pub max_body: usize,
    /// Espera mínima entre duas requisições ao mesmo host.
    pub host_interval: Duration,
    pub respect_robots: bool,
    /// Usa o proxy do sistema (desligue nos testes locais).
    pub system_proxy: bool,
    pub retries: u32,
}

impl Default for FetchOptions {
    fn default() -> Self {
        Self {
            timeout: Duration::from_secs(15),
            max_body: 1_500_000,
            host_interval: Duration::from_millis(800),
            respect_robots: true,
            system_proxy: true,
            retries: 1,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Page {
    /// Endereço final, depois dos redirecionamentos.
    pub url: Url,
    pub status: u16,
    pub content_type: String,
    pub body: String,
    pub truncated: bool,
}

impl Page {
    pub fn is_html(&self) -> bool {
        let t = self.content_type.to_lowercase();
        t.is_empty() || t.contains("html") || t.contains("xml")
    }
}

/// (permite?, padrão) de um grupo do robots.txt.
type Rules = Vec<(bool, String)>;

/// Regras do robots.txt para "*" (ou para o nosso agente, se houver grupo próprio).
#[derive(Debug, Clone, Default)]
pub struct Robots {
    rules: Rules,
}

impl Robots {
    pub fn parse(text: &str) -> Self {
        let mut groups: Vec<(Vec<String>, Rules)> = Vec::new();
        let mut last_was_agent = false;
        for line in text.lines() {
            let line = line.split('#').next().unwrap_or("").trim();
            let Some((key, value)) = line.split_once(':') else {
                continue;
            };
            let (key, value) = (key.trim().to_lowercase(), value.trim().to_string());
            match key.as_str() {
                "user-agent" => {
                    if !last_was_agent || groups.is_empty() {
                        groups.push((Vec::new(), Vec::new()));
                    }
                    groups.last_mut().unwrap().0.push(value.to_lowercase());
                    last_was_agent = true;
                }
                "allow" | "disallow" => {
                    last_was_agent = false;
                    if let Some(g) = groups.last_mut()
                        && !value.is_empty()
                    {
                        g.1.push((key == "allow", value));
                    }
                }
                _ => last_was_agent = false,
            }
        }
        let pick = |name: &str| {
            groups
                .iter()
                .find(|g| g.0.iter().any(|a| a == name))
                .map(|g| g.1.clone())
        };
        Self {
            rules: pick("geoleads").or_else(|| pick("*")).unwrap_or_default(),
        }
    }

    /// A regra mais longa que casa decide; empate favorece `Allow`.
    pub fn allows(&self, path_and_query: &str) -> bool {
        let mut best: Option<(usize, bool)> = None;
        for (allow, pattern) in &self.rules {
            if let Some(len) = robots_match(pattern, path_and_query) {
                let better = match best {
                    None => true,
                    Some((l, a)) => len > l || (len == l && *allow && !a),
                };
                if better {
                    best = Some((len, *allow));
                }
            }
        }
        best.is_none_or(|(_, allow)| allow)
    }
}

/// Casa um padrão do robots.txt (com `*` e `$`) no começo do caminho; devolve o tamanho do padrão.
fn robots_match(pattern: &str, path: &str) -> Option<usize> {
    let anchored = pattern.ends_with('$');
    let pat = pattern.trim_end_matches('$');
    let parts: Vec<&str> = pat.split('*').collect();
    let mut pos = 0;
    for (i, part) in parts.iter().enumerate() {
        if i == 0 {
            if !path.starts_with(part) {
                return None;
            }
            pos = part.len();
        } else {
            let found = path[pos..].find(part)?;
            pos += found + part.len();
        }
    }
    if anchored && pos != path.len() && !(parts.len() > 1 && path.ends_with(parts.last().unwrap()))
    {
        return None;
    }
    Some(pattern.len())
}

/// Cliente HTTP compartilhado entre as tarefas de enriquecimento.
#[derive(Clone)]
pub struct Fetcher {
    client: reqwest::Client,
    options: FetchOptions,
    last_hit: Arc<Mutex<HashMap<String, Instant>>>,
    robots: Arc<Mutex<HashMap<String, Robots>>>,
}

impl Fetcher {
    pub fn new(options: FetchOptions) -> Result<Self, Error> {
        let mut b = reqwest::Client::builder()
            .user_agent(user_agent())
            .timeout(options.timeout)
            .connect_timeout(Duration::from_secs(8))
            .redirect(reqwest::redirect::Policy::limited(6))
            .gzip(true)
            .brotli(true)
            .deflate(true);
        if !options.system_proxy {
            b = b.no_proxy();
        }
        let client = b.build().map_err(|e| Error::Http(e.to_string()))?;
        Ok(Self {
            client,
            options,
            last_hit: Arc::default(),
            robots: Arc::default(),
        })
    }

    async fn wait_turn(&self, host: &str) {
        let wait = {
            let mut map = self.last_hit.lock().await;
            let now = Instant::now();
            let next = map
                .get(host)
                .map_or(now, |t| (*t + self.options.host_interval).max(now));
            map.insert(host.to_string(), next);
            next - now
        };
        if !wait.is_zero() {
            tokio::time::sleep(wait).await;
        }
    }

    async fn robots_for(&self, url: &Url) -> Robots {
        let key = url.origin().ascii_serialization();
        if let Some(r) = self.robots.lock().await.get(&key) {
            return r.clone();
        }
        let robots = match url.join("/robots.txt") {
            Ok(r) => match self.raw(&r).await {
                Ok(p) if p.status == 200 => Robots::parse(&p.body),
                _ => Robots::default(),
            },
            Err(_) => Robots::default(),
        };
        self.robots.lock().await.insert(key, robots.clone());
        robots
    }

    pub async fn allowed(&self, url: &Url) -> bool {
        if !self.options.respect_robots {
            return true;
        }
        let path = match url.query() {
            Some(q) => format!("{}?{q}", url.path()),
            None => url.path().to_string(),
        };
        self.robots_for(url).await.allows(&path)
    }

    /// Busca a página respeitando robots.txt, intervalo por host e limite de tamanho.
    pub async fn get(&self, url: &Url) -> Result<Page, Error> {
        if !self.allowed(url).await {
            return Err(Error::Robots(url.to_string()));
        }
        let mut last = None;
        for attempt in 0..=self.options.retries {
            match self.raw(url).await {
                Ok(p) if p.status >= 500 && attempt < self.options.retries => last = Some(Ok(p)),
                Ok(p) => return Ok(p),
                Err(e) => last = Some(Err(e)),
            }
            tokio::time::sleep(Duration::from_millis(400 * (attempt as u64 + 1))).await;
        }
        last.unwrap_or_else(|| Err(Error::Http("sem resposta".into())))
    }

    async fn raw(&self, url: &Url) -> Result<Page, Error> {
        self.wait_turn(url.host_str().unwrap_or("")).await;
        let mut resp = self
            .client
            .get(url.clone())
            .header(
                "Accept",
                "text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8",
            )
            .header("Accept-Language", "pt-BR,pt;q=0.9,en;q=0.6")
            .send()
            .await
            .map_err(|e| Error::Http(e.to_string()))?;
        let status = resp.status().as_u16();
        let final_url = resp.url().clone();
        let content_type = resp
            .headers()
            .get("content-type")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_string();
        let mut bytes = Vec::new();
        let mut truncated = false;
        while let Some(chunk) = resp.chunk().await.map_err(|e| Error::Http(e.to_string()))? {
            let room = self.options.max_body.saturating_sub(bytes.len());
            if chunk.len() > room {
                bytes.extend_from_slice(&chunk[..room]);
                truncated = true;
                break;
            }
            bytes.extend_from_slice(&chunk);
        }
        Ok(Page {
            url: final_url,
            status,
            content_type,
            body: decode_body(&bytes),
            truncated,
        })
    }
}

/// UTF-8 na grande maioria; sites antigos em Latin-1 viram texto legível mesmo assim.
fn decode_body(bytes: &[u8]) -> String {
    match std::str::from_utf8(bytes) {
        Ok(s) => s.to_string(),
        Err(e) if e.error_len().is_none() => String::from_utf8_lossy(bytes).into_owned(),
        Err(_) => bytes.iter().map(|&b| b as char).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn user_agent_acompanha_a_versao_atual_do_chrome() {
        // 12/11/2024: Chrome 131. 03/12/2026: o estável era o 158; a estimativa fica a uma
        // versão dele, e qualquer coisa a partir da 140 passou no site que recusava a 131.
        assert_eq!(chrome_major_at(CHROME_131_RELEASE), 131);
        assert_eq!(chrome_major_at(1_796_256_000), 157);
        assert_eq!(
            chrome_major_at(0),
            131,
            "relógio errado não volta para trás"
        );
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        assert!(
            user_agent().contains(&format!("Chrome/{}.0.0.0", chrome_major_at(now))),
            "{}",
            user_agent()
        );
        assert!(chrome_major_at(now) >= 157);
    }

    #[test]
    fn robots_txt() {
        let r = Robots::parse(
            "User-agent: Googlebot\nDisallow: /\n\nUser-agent: *\nDisallow: /admin\nDisallow: /*.pdf$\nAllow: /admin/contato\n",
        );
        assert!(r.allows("/contato"));
        assert!(!r.allows("/admin/painel"));
        assert!(r.allows("/admin/contato"));
        assert!(!r.allows("/docs/tabela.pdf"));
        assert!(r.allows("/docs/tabela.pdf?x=1"));
        assert!(Robots::parse("").allows("/qualquer"));
        assert!(!Robots::parse("User-agent: *\nDisallow: /").allows("/"));
    }

    #[test]
    fn latin1_vira_texto() {
        assert_eq!(decode_body(b"Padaria S\xe3o Jo\xe3o"), "Padaria São João");
        assert_eq!(
            decode_body("Padaria São João".as_bytes()),
            "Padaria São João"
        );
    }
}
