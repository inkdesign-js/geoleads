//! Exportação para Excel com cara de relatório: valores tipados (nota e avaliações são números,
//! não texto), links clicáveis, tabelas com filtro, cabeçalho na cor da marca e uma aba Resumo.
//! Porte de `Export/LeadWorkbook.cs`, sem ClosedXML.
//!
//! ```no_run
//! use gl_export::{ExportLead, LeadWorkbook, Summary, leads_sheet};
//! let mut summary = Summary::new("Padarias Batel", "padaria", "Batel, Curitiba", "03/12/2026 14:30");
//! let leads = vec![ExportLead { name: "Padaria Batel".into(), rating: Some(4.7), ..Default::default() }];
//! let sheet = leads_sheet(&leads, &mut summary);
//! let mut book = LeadWorkbook::new(summary);
//! book.add_sheet(sheet);
//! book.save("leads.xlsx")?;
//! # Ok::<(), gl_export::Error>(())
//! ```

mod presets;
pub mod values;
mod workbook;

pub use presets::{ExportLead, ExportReview, leads_sheet, reviews_sheet};
pub use workbook::{
    CellKind, Column, DEFAULT_LINK_BUDGET, DataSheet, Error, ExportReport, LeadWorkbook,
    LinkBudget, MAX_WRAPPED_LINES, Result, Summary, SummaryLead,
};
