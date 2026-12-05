//! Testa a IA local de verdade no seu PC.
//!
//! 1. Baixa os modelos (≈1,1 GB cada) para `modelos/`, se ainda não estiverem lá.
//! 2. Sobe o llama-server do d1 e do LFM3.
//! 3. Faz a triagem de um lead de exemplo e escreve a abertura de WhatsApp.
//!
//! `cargo run -p gl-ai --example ia -- C:\caminho\llama-server.exe`
//! (llama.cpp v0.8.0 / b11960 ou mais novo)

use std::path::PathBuf;

use gl_ai::chat::Chat;
use gl_ai::drafts::{self, Author, Kind};
use gl_ai::questions::{Brain, Context, LeadState, Local};
use gl_ai::sidecar::{ServerConfig, Sidecar};
use gl_ai::{SystemOne, models};

#[tokio::main]
async fn main() {
    let server = PathBuf::from(
        std::env::args()
            .nth(1)
            .expect("uso: ia <caminho do llama-server>"),
    );
    let dir = PathBuf::from("modelos");
    let mut paths = Vec::new();
    for m in models::CATALOG {
        println!("{} ({}):", m.name, m.role);
        let p = models::ensure(&m, &dir, |p| {
            if p.total > 0 && p.done % (64 << 20) < 1 << 16 {
                println!("  {:.0}%", p.done as f64 * 100.0 / p.total as f64);
            }
        })
        .await
        .expect("download");
        paths.push(p);
    }
    let d1 = Sidecar::new(ServerConfig::decisions(&server, &paths[0]));
    let lfm = Sidecar::new(ServerConfig::drafts(&server, &paths[1]));
    let lead = LeadState {
        name: "Sorriso Batel - Odontologia".into(),
        categories: vec!["Dentista".into()],
        city: Some("Curitiba".into()),
        phone: Some("4130224567".into()),
        rating: Some(4.8),
        reviews: Some(120),
        ..Default::default()
    };
    let ctx = Context {
        keyword: "dentista".into(),
        offer: "criação de sites".into(),
    };
    let brain = Local::new(SystemOne::new(d1.base_url().await.expect("d1")));
    for d in brain.screen(&lead, &ctx).await {
        println!(
            "{} → {} ({:.0}%){}",
            d.question,
            d.option,
            d.probability * 100.0,
            if d.needs_review { " revisar" } else { "" }
        );
    }
    let chat = Chat::new(lfm.base_url().await.expect("LFM3"));
    let author = Author {
        name: "Seu nome".into(),
        company: "Sua empresa".into(),
    };
    let draft = drafts::write(Some(&chat), Kind::WhatsappOpening, &lead, &ctx, &author).await;
    println!("\n{}\n", draft.text);
    d1.stop().await;
    lfm.stop().await;
}
