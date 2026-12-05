//! Rastreio do site da empresa: home, páginas de contato, sitemap e página de links (Linktree).

use serde::{Deserialize, Serialize};
use tracing::debug;
use url::Url;

use crate::email::{self, Candidate, Document};
use crate::fetch::{Fetcher, Page};
use crate::site::{self, Findings};
use crate::{Error, html};
use gl_core::social::SocialNetwork;

#[derive(Debug, Clone)]
pub struct CrawlOptions {
    /// Páginas no total, contando a home.
    pub max_pages: usize,
    pub follow_link_pages: bool,
}

impl Default for CrawlOptions {
    fn default() -> Self {
        Self {
            max_pages: 5,
            follow_link_pages: true,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SiteReport {
    /// Endereço que respondeu (depois de https→http e redirecionamentos).
    pub final_url: Option<String>,
    pub pages: Vec<String>,
    pub findings: Findings,
    pub emails: Vec<Candidate>,
    /// O conteúdo depende de JavaScript: vale abrir no navegador.
    pub needs_browser: bool,
    pub error: Option<String>,
}

struct Visited {
    url: Url,
    html: String,
    contact: bool,
}

fn normalize_site(website: &str) -> Option<Url> {
    let w = website.trim();
    if w.is_empty() {
        return None;
    }
    let with_scheme = if w.contains("://") {
        w.to_string()
    } else {
        format!("https://{w}")
    };
    html::to_absolute(None, &with_scheme)
}

async fn get_html(fetcher: &Fetcher, url: &Url) -> Result<Page, Error> {
    let page = fetcher.get(url).await?;
    if !(200..300).contains(&page.status) {
        return Err(Error::Status(page.status, url.to_string()));
    }
    if !page.is_html() {
        return Err(Error::NotHtml(url.to_string()));
    }
    Ok(page)
}

/// Home pelo https; se falhar a conexão, tenta http (muito site pequeno não tem certificado).
async fn get_home(fetcher: &Fetcher, url: &Url) -> Result<Page, Error> {
    match get_html(fetcher, url).await {
        Err(Error::Http(e)) if url.scheme() == "https" => {
            let mut http = url.clone();
            let _ = http.set_scheme("http");
            debug!("https falhou ({e}); tentando {http}");
            get_html(fetcher, &http).await
        }
        other => other,
    }
}

/// Visita o site e junta contatos e e-mails de até `max_pages` páginas.
pub async fn crawl(fetcher: &Fetcher, website: &str, options: &CrawlOptions) -> SiteReport {
    let mut report = SiteReport::default();
    let Some(start) = normalize_site(website) else {
        report.error = Some("site inválido".into());
        return report;
    };
    let home = match get_home(fetcher, &start).await {
        Ok(p) => p,
        Err(e) => {
            report.error = Some(e.to_string());
            return report;
        }
    };
    report.final_url = Some(home.url.to_string());
    report.needs_browser = site::needs_browser(&home.body);
    let mut visited = vec![Visited {
        url: home.url.clone(),
        html: home.body.clone(),
        contact: false,
    }];

    let ranked = site::rank_internal_links(&home.url, &home.body);
    let mut queue: Vec<Url> = ranked
        .iter()
        .filter(|l| l.score > 0)
        .map(|l| l.url.clone())
        .collect();
    if !ranked.iter().any(|l| l.is_contact())
        && let Ok(sm) = home.url.join("/sitemap.xml")
        && let Ok(p) = fetcher.get(&sm).await
        && p.status == 200
    {
        for u in site::contact_urls_from_sitemap(&home.url, &p.body)
            .into_iter()
            .rev()
        {
            queue.insert(0, u);
        }
    }
    for url in queue {
        if visited.len() >= options.max_pages {
            break;
        }
        if visited.iter().any(|v| v.url == url) {
            continue;
        }
        match get_html(fetcher, &url).await {
            Ok(p) => {
                let contact =
                    site::rank_internal_links(&home.url, &format!("<a href=\"{}\"></a>", p.url))
                        .first()
                        .is_some_and(|l| l.is_contact());
                visited.push(Visited {
                    url: p.url,
                    html: p.body,
                    contact,
                });
            }
            Err(e) => debug!("ignorando {url}: {e}"),
        }
    }

    for v in &visited {
        report.findings.merge(site::extract_page(&v.html));
    }
    // Página de links (Linktree e afins) costuma ter o WhatsApp e o Instagram de verdade.
    if options.follow_link_pages
        && let Some(lt) = report
            .findings
            .social(SocialNetwork::LinkAggregator)
            .map(str::to_string)
        && let Ok(u) = Url::parse(&lt)
        && let Ok(p) = get_html(fetcher, &u).await
    {
        report.findings.merge(site::extract_page(&p.body));
        visited.push(Visited {
            url: p.url,
            html: p.body,
            contact: true,
        });
    }
    let docs: Vec<Document> = visited
        .iter()
        .map(|v| Document {
            url: v.url.as_str(),
            html: &v.html,
            contact_page: v.contact,
        })
        .collect();
    report.emails = email::extract(&docs);
    report.pages = visited.iter().map(|v| v.url.to_string()).collect();
    report
}
