//! Rastreio de um site de mentira servido localmente (sem internet).

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use gl_core::social::SocialNetwork;
use gl_enrich::email::{Deliverability, DomainCheck, DomainVerifier, Quality};
use gl_enrich::{CrawlOptions, FetchOptions, Fetcher, crawl, verify_all};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

const HOME: &str = r##"<!doctype html><html><head><meta charset="utf-8"><title>Padaria X</title></head><body>
<nav><a href="/">Início</a><a href="/quem-somos">Quem somos</a><a href="/fale-conosco">Fale conosco</a>
<a href="/privado/contato-interno">Interno</a><a href="/produtos">Produtos</a></nav>
<h1>Padaria X — pães artesanais no Batel</h1>
<p>Rua Bispo Dom José, 2000 · Curitiba</p>
<a href="https://www.instagram.com/padariax/">Instagram</a>
<footer>Site desenvolvido por Agência Y — contato@agenciay.com.br (41) 3000-9999</footer>
</body></html>"##;

const CONTATO: &str = r##"<!doctype html><html><body>
<h1>Fale conosco</h1>
<p>Telefone: (41) 3022-4567 · WhatsApp <a href="https://api.whatsapp.com/send?phone=5541991237788">clique</a></p>
<p>E-mail: <a href="mailto:contato@padariax.com.br">contato@padariax.com.br</a></p>
<p>Encomendas: encomendas [arroba] padariax [ponto] com [ponto] br</p>
<p>CNPJ 11.222.333/0001-81</p>
<a href="https://linktr.ee/padariax">Todos os links</a>
</body></html>"##;

const SOBRE: &str = "<html><body><p>Fundada em 1998. Dono: joao.silva@gmail.com</p></body></html>";
const PRIVADO: &str = "<html><body><p>segredo@padariax.com.br</p></body></html>";
const ROBOTS: &str = "User-agent: *\nDisallow: /privado\n";

async fn serve(hits: Arc<AtomicUsize>) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        loop {
            let Ok((mut sock, _)) = listener.accept().await else {
                break;
            };
            let hits = hits.clone();
            tokio::spawn(async move {
                let mut buf = vec![0u8; 8192];
                let n = sock.read(&mut buf).await.unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..n]);
                let path = req.split_whitespace().nth(1).unwrap_or("/").to_string();
                hits.fetch_add(1, Ordering::SeqCst);
                let (status, ctype, body) = match path.as_str() {
                    "/" => ("200 OK", "text/html; charset=utf-8", HOME),
                    "/fale-conosco" => ("200 OK", "text/html; charset=utf-8", CONTATO),
                    "/quem-somos" => ("200 OK", "text/html; charset=utf-8", SOBRE),
                    "/privado/contato-interno" => ("200 OK", "text/html", PRIVADO),
                    "/robots.txt" => ("200 OK", "text/plain", ROBOTS),
                    _ => ("404 Not Found", "text/html", "<h1>404</h1>"),
                };
                let resp = format!(
                    "HTTP/1.1 {status}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = sock.write_all(resp.as_bytes()).await;
            });
        }
    });
    format!("http://{addr}")
}

fn fetcher() -> Fetcher {
    Fetcher::new(FetchOptions {
        system_proxy: false,
        host_interval: Duration::from_millis(20),
        timeout: Duration::from_secs(5),
        ..Default::default()
    })
    .unwrap()
}

struct Dns;
impl DomainVerifier for Dns {
    async fn verify(&self, domain: &str) -> DomainCheck {
        match domain {
            "padariax.com.br" | "gmail.com" => DomainCheck {
                accepts_mail: true,
                reason: "MX".into(),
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
async fn rastreia_site_e_junta_contatos() {
    let hits = Arc::new(AtomicUsize::new(0));
    let base = serve(hits.clone()).await;
    let report = crawl(
        &fetcher(),
        &base,
        &CrawlOptions {
            follow_link_pages: false,
            ..Default::default()
        },
    )
    .await;
    assert!(report.error.is_none(), "{:?}", report.error);
    assert!(!report.needs_browser);
    assert!(report.pages.iter().any(|p| p.ends_with("/fale-conosco")));
    assert!(
        !report.pages.iter().any(|p| p.contains("/privado")),
        "robots.txt respeitado"
    );

    let f = &report.findings;
    assert_eq!(f.phones, ["4130224567"]);
    assert_eq!(f.whatsapp, ["41991237788"]);
    assert_eq!(f.cnpjs, ["11222333000181"]);
    assert_eq!(
        f.social(SocialNetwork::Instagram),
        Some("https://www.instagram.com/padariax")
    );
    assert_eq!(
        f.social(SocialNetwork::LinkAggregator),
        Some("https://linktr.ee/padariax")
    );

    let emails: Vec<&str> = report.emails.iter().map(|c| c.address.as_str()).collect();
    assert!(emails.contains(&"contato@padariax.com.br"), "{emails:?}");
    assert!(emails.contains(&"encomendas@padariax.com.br"), "{emails:?}");
    assert!(emails.contains(&"joao.silva@gmail.com"), "{emails:?}");
    assert!(!emails.iter().any(|e| e.contains("segredo")));

    let verified = verify_all(
        &report.emails,
        &base.replace("127.0.0.1", "padariax.com.br"),
        &Dns,
    )
    .await;
    let primary = verified.iter().find(|v| v.primary).expect("principal");
    assert_eq!(primary.address, "contato@padariax.com.br");
    assert_eq!(primary.quality, Quality::Preferred);
    assert_eq!(primary.deliverability, Deliverability::DomainAcceptsMail);
    let agencia = verified.iter().find(|v| v.address.contains("agenciay"));
    assert!(agencia.is_none_or(|v| !v.primary));
}

#[tokio::test]
async fn site_fora_do_ar_vira_erro_sem_panico() {
    let report = crawl(&fetcher(), "http://127.0.0.1:9/", &CrawlOptions::default()).await;
    assert!(report.error.is_some());
    assert!(report.pages.is_empty());
    let report = crawl(&fetcher(), "   ", &CrawlOptions::default()).await;
    assert_eq!(report.error.as_deref(), Some("site inválido"));
}
