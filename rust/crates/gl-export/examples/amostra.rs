//! Gera uma planilha de amostra: `cargo run -p gl-export --example amostra -- saida.xlsx`.

use gl_export::{ExportLead, ExportReview, LeadWorkbook, Summary, leads_sheet, reviews_sheet};

fn main() -> Result<(), gl_export::Error> {
    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "amostra.xlsx".into());
    let lugares = [
        (
            "Padaria Batel",
            "Padaria",
            4.7,
            6028,
            "R. Bispo Dom José, 2100 - Batel, Curitiba - PR, 80440-080",
        ),
        (
            "Panificadora Água Verde",
            "Padaria",
            4.5,
            812,
            "Av. Água Verde, 1500 - Água Verde, Curitiba - PR, 80620-200",
        ),
        (
            "Café do Bigorrilho",
            "Cafeteria",
            4.8,
            1290,
            "R. Padre Anchieta, 1800 - Bigorrilho, Curitiba - PR, 80730-000",
        ),
        (
            "Confeitaria Mercês",
            "Confeitaria",
            4.2,
            344,
            "R. Martim Afonso, 900 - Mercês, Curitiba - PR, 80410-050",
        ),
        (
            "Pão da Vila",
            "Padaria",
            3.8,
            97,
            "R. Chile, 400 - Rebouças, Curitiba - PR, 80220-180",
        ),
        (
            "Doce Batel",
            "Confeitaria",
            4.6,
            503,
            "Av. do Batel, 1200 - Batel, Curitiba - PR, 80420-090",
        ),
    ];
    let leads: Vec<ExportLead> = lugares
        .iter()
        .enumerate()
        .map(|(i, (nome, cat, nota, aval, end))| ExportLead {
            name: (*nome).into(),
            category: (*cat).into(),
            rating: Some(*nota),
            reviews: Some(*aval),
            phone: format!("4199876{:04}", 1200 + i),
            email: if i % 2 == 0 { format!("contato@loja{i}.com.br") } else { String::new() },
            email_qualified: i % 2 == 0,
            website: if i != 4 { format!("loja{i}.com.br") } else { String::new() },
            instagram: format!("https://instagram.com/loja{i}"),
            address: (*end).into(),
            opening_hours: r#"{"segunda-feira":"07:00–20:00","terça-feira":"07:00–20:00","quarta-feira":"07:00–20:00","quinta-feira":"07:00–20:00","sexta-feira":"07:00–20:00","sábado":"07:00–14:00","domingo":"Fechado"}"#.into(),
            stage: ["novo", "contatado", "respondeu"][i % 3].into(),
            score: Some(90 - i as i64 * 7),
            latitude: Some(-25.44 + i as f64 * 0.004),
            longitude: Some(-49.29 + i as f64 * 0.003),
            maps_url: format!("https://www.google.com/maps/place/{}", nome.replace(' ', "+")),
            ..Default::default()
        })
        .collect();
    let reviews = vec![ExportReview {
        business: "Padaria Batel".into(),
        author: "Ana".into(),
        date: "2026-11-30T14:05:00Z".into(),
        rating: Some(5.0),
        text: "Pão de fermentação natural excelente e atendimento rápido.".into(),
        likes: Some(4),
    }];
    let mut summary = Summary::new(
        "Padarias em Curitiba",
        "padaria",
        "Curitiba - PR",
        "03/12/2026 14:30",
    );
    let empresas = leads_sheet(&leads, &mut summary);
    let avaliacoes = reviews_sheet(&reviews, &mut summary);
    let mut book = LeadWorkbook::new(summary);
    book.add_sheet(empresas);
    book.add_sheet(avaliacoes);
    let report = book.save(&path)?;
    println!(
        "{path}: {} linhas, {} links",
        report.rows, report.links_written
    );
    Ok(())
}
