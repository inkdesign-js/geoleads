//! Enriquece um site de verdade: `cargo run -p gl-enrich --example enriquecer -- padariax.com.br`

use gl_enrich::{CrawlOptions, DnsVerifier, FetchOptions, Fetcher, crawl, verify_all};

#[tokio::main]
async fn main() {
    let site = std::env::args().nth(1).expect("uso: enriquecer <site>");
    let fetcher = Fetcher::new(FetchOptions::default()).expect("cliente HTTP");
    let report = crawl(&fetcher, &site, &CrawlOptions::default()).await;
    println!("{}", serde_json::to_string_pretty(&report).unwrap());
    let dns = DnsVerifier::system().expect("resolvedor DNS");
    for v in verify_all(
        &report.emails,
        report.final_url.as_deref().unwrap_or(&site),
        &dns,
    )
    .await
    {
        println!(
            "{}{}  {:?} / {:?}  {}",
            if v.primary { "★ " } else { "  " },
            v.address,
            v.quality,
            v.deliverability,
            v.risks.labels().join(", ")
        );
    }
}
