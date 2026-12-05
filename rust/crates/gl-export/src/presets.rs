//! Abas prontas: Empresas e Avaliações, a partir de leads já tipados.

use crate::values::{format_opening_hours, split_review_text};
use crate::workbook::{CellKind, Column, DataSheet, Summary, SummaryLead};

/// Um lead pronto para exportar. Campos vazios ficam em branco na planilha.
#[derive(Debug, Clone, Default)]
pub struct ExportLead {
    pub name: String,
    pub category: String,
    pub rating: Option<f64>,
    pub reviews: Option<i64>,
    pub phone: String,
    pub email: String,
    /// E-mail verificado, aproveitável e aceito pelo domínio.
    pub email_qualified: bool,
    pub website: String,
    pub instagram: String,
    pub facebook: String,
    pub address: String,
    /// JSON do Maps (`{"segunda-feira":"07:00–22:00"}`) ou texto livre.
    pub opening_hours: String,
    pub stage: String,
    pub score: Option<i64>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub maps_url: String,
}

/// Uma avaliação coletada.
#[derive(Debug, Clone, Default)]
pub struct ExportReview {
    pub business: String,
    pub author: String,
    /// ISO em UTC ("2026-11-30T14:05:00Z").
    pub date: String,
    pub rating: Option<f64>,
    pub text: String,
    pub likes: Option<i64>,
}

fn num<T: ToString>(v: Option<T>) -> String {
    v.map(|v| v.to_string()).unwrap_or_default()
}

/// Aba "Empresas" com as colunas essenciais; também alimenta o resumo.
pub fn leads_sheet(leads: &[ExportLead], summary: &mut Summary) -> DataSheet {
    let columns = vec![
        Column::new("Nome", CellKind::Text, 32.0),
        Column::new("Mapa", CellKind::Link, 15.0).link_text("Abrir no Maps"),
        Column::new("Categoria", CellKind::Text, 22.0),
        Column::new("Nota", CellKind::Rating, 8.0),
        Column::new("Avaliações", CellKind::Integer, 12.0),
        Column::new("Telefone", CellKind::Text, 17.0),
        Column::new("WhatsApp", CellKind::Link, 15.0).link_text("Abrir conversa"),
        Column::new("E-mail", CellKind::Email, 30.0),
        Column::new("Site", CellKind::Link, 30.0),
        Column::new("Instagram", CellKind::Link, 26.0),
        Column::new("Facebook", CellKind::Link, 26.0),
        Column::new("Endereço", CellKind::LongText, 44.0),
        Column::new("Bairro", CellKind::Text, 20.0),
        Column::new("Cidade", CellKind::Text, 18.0),
        Column::new("Horário", CellKind::LongText, 40.0),
        Column::new("Etapa", CellKind::Text, 12.0),
        Column::new("Score", CellKind::Integer, 8.0),
        Column::new("Latitude", CellKind::Coordinate, 12.0),
        Column::new("Longitude", CellKind::Coordinate, 12.0),
    ];
    let mut sheet = DataSheet::new("Empresas", "Empresas", columns);
    for l in leads {
        let parts = gl_core::br::address::parse(&l.address);
        let whatsapp = gl_core::br::phone::whatsapp_url(&l.phone).unwrap_or_default();
        let rating = num(l.rating);
        let reviews = num(l.reviews);
        summary.add(&SummaryLead {
            category: &l.category,
            rating: &rating,
            reviews: &reviews,
            address: &l.address,
            phone: !l.phone.trim().is_empty(),
            website: !l.website.trim().is_empty(),
            email: !l.email.trim().is_empty(),
            qualified_email: l.email_qualified,
            instagram: !l.instagram.trim().is_empty(),
            facebook: !l.facebook.trim().is_empty(),
        });
        sheet.push(vec![
            l.name.clone(),
            l.maps_url.clone(),
            l.category.clone(),
            rating,
            reviews,
            gl_core::br::phone::format(&l.phone),
            whatsapp,
            l.email.clone(),
            l.website.clone(),
            l.instagram.clone(),
            l.facebook.clone(),
            l.address.clone(),
            parts.district.unwrap_or_default(),
            parts.city.unwrap_or_default(),
            format_opening_hours(&l.opening_hours),
            l.stage.clone(),
            num(l.score),
            num(l.latitude),
            num(l.longitude),
        ]);
    }
    sheet
}

/// Aba "Avaliações": texto original e tradução separados.
pub fn reviews_sheet(reviews: &[ExportReview], summary: &mut Summary) -> DataSheet {
    let columns = vec![
        Column::new("Empresa", CellKind::Text, 28.0),
        Column::new("Autor", CellKind::Text, 22.0),
        Column::new("Data", CellKind::DateTimeUtc, 16.0),
        Column::new("Nota", CellKind::Rating, 8.0),
        Column::new("Texto (original)", CellKind::LongText, 60.0),
        Column::new("Texto (traduzido)", CellKind::LongText, 60.0),
        Column::new("Curtidas", CellKind::Integer, 10.0),
    ];
    let mut sheet = DataSheet::new("Avaliações", "Avaliacoes", columns);
    for r in reviews {
        let (original, translated) = split_review_text(&r.text);
        sheet.push(vec![
            r.business.clone(),
            r.author.clone(),
            r.date.clone(),
            num(r.rating),
            original,
            translated,
            num(r.likes),
        ]);
    }
    summary.reviews_collected += reviews.len() as i64;
    sheet
}
