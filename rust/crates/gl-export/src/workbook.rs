//! A planilha: abas de dados como tabelas do Excel e a aba Resumo com indicadores.

use std::collections::HashMap;
use std::path::Path;

use rust_xlsxwriter::{
    Color, ConditionalFormat3ColorScale, ConditionalFormatDataBar, ConditionalFormatType,
    DocProperties, ExcelDateTime, Format, FormatAlign, FormatBorder, FormatUnderline, Table,
    TableColumn, TableStyle, Url, Workbook, Worksheet, XlsxError,
};

use crate::values::{
    clean, estimate_wrapped_lines, first_link, normalize_url, parse_decimal, parse_integer,
};

const BRAND: u32 = 0x4F46E5;
const BRAND_DEEP: u32 = 0x3730A3;
const BRAND_SOFT: u32 = 0xEEF2FF;
const INK: u32 = 0x0F172A;
const MUTED: u32 = 0x64748B;
const RULE: u32 = 0xE5E7EF;

/// Limite de hiperlinks por aba: o Excel aceita até 65.530; acima disto os endereços ficam como
/// texto, para o arquivo abrir rápido.
pub const DEFAULT_LINK_BUDGET: usize = 12_000;

/// Teto de linhas quebradas por linha da planilha (o texto inteiro continua na célula).
pub const MAX_WRAPPED_LINES: usize = 6;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("planilha: {0}")]
    Xlsx(#[from] XlsxError),
}

pub type Result<T> = std::result::Result<T, Error>;

/// Como o texto bruto vira célula.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CellKind {
    Text,
    /// Texto com quebra de linha (endereço, avaliação).
    LongText,
    /// Contagem ("6.028" → 6028).
    Integer,
    /// Nota de 0 a 5 com uma casa.
    Rating,
    /// Latitude ou longitude.
    Coordinate,
    Link,
    Email,
    /// Data e hora ISO em UTC.
    DateTimeUtc,
}

#[derive(Debug, Clone)]
pub struct Column {
    pub header: String,
    pub kind: CellKind,
    pub width: f64,
    /// Texto fixo no lugar do endereço ("Abrir no Maps").
    pub link_text: Option<String>,
}

impl Column {
    pub fn new(header: &str, kind: CellKind, width: f64) -> Self {
        Self {
            header: header.into(),
            kind,
            width,
            link_text: None,
        }
    }

    pub fn link_text(mut self, text: &str) -> Self {
        self.link_text = Some(text.into());
        self
    }

    fn is_link(&self) -> bool {
        matches!(self.kind, CellKind::Link | CellKind::Email)
    }
}

/// Uma aba de dados: vira uma tabela do Excel com filtro.
#[derive(Debug, Clone)]
pub struct DataSheet {
    pub name: String,
    pub table_name: String,
    pub columns: Vec<Column>,
    pub rows: Vec<Vec<String>>,
    /// Colunas congeladas à esquerda (o nome fica visível ao rolar).
    pub freeze_columns: u16,
}

impl DataSheet {
    pub fn new(name: &str, table_name: &str, columns: Vec<Column>) -> Self {
        Self {
            name: name.into(),
            table_name: table_name.into(),
            columns,
            rows: Vec::new(),
            freeze_columns: 1,
        }
    }

    pub fn push(&mut self, row: Vec<String>) {
        self.rows.push(row);
    }

    /// Mantém só as colunas cujo cabeçalho passa no filtro (as células acompanham).
    pub fn retain_columns(&mut self, keep: impl Fn(&str) -> bool) {
        let mask: Vec<bool> = self.columns.iter().map(|c| keep(&c.header)).collect();
        let mut i = 0;
        self.columns.retain(|_| {
            i += 1;
            mask[i - 1]
        });
        for row in &mut self.rows {
            let mut j = 0;
            row.retain(|_| {
                j += 1;
                mask.get(j - 1).copied().unwrap_or(true)
            });
        }
    }
}

/// Quantos hiperlinks ainda cabem numa aba.
#[derive(Debug, Clone)]
pub struct LinkBudget {
    remaining: usize,
    pub skipped: usize,
}

impl LinkBudget {
    pub fn new(limit: usize) -> Self {
        Self {
            remaining: limit,
            skipped: 0,
        }
    }

    pub fn try_take(&mut self) -> bool {
        if self.remaining == 0 {
            self.skipped += 1;
            return false;
        }
        self.remaining -= 1;
        true
    }

    /// Das colunas de link (em ordem de prioridade), quantas cabem inteiras no orçamento para
    /// `rows` linhas; a primeira sempre entra (usa o que houver).
    pub fn columns_that_fit(rows: usize, link_columns: usize, limit: usize) -> usize {
        if link_columns == 0 {
            return 0;
        }
        if rows == 0 {
            return link_columns;
        }
        (limit / rows).clamp(1, link_columns)
    }
}

/// Números da aba Resumo, acumulados lead a lead.
#[derive(Debug, Clone, Default)]
pub struct Summary {
    pub project_name: String,
    pub keyword: String,
    pub location: String,
    /// Já formatado ("03/12/2026 14:30"): o app sabe o fuso do usuário.
    pub exported_at: String,
    pub leads: i64,
    pub with_phone: i64,
    pub with_website: i64,
    pub with_email: i64,
    pub qualified_emails: i64,
    pub with_instagram: i64,
    pub with_facebook: i64,
    pub reviews_collected: i64,
    pub reviews_on_maps: i64,
    pub rating_sum: f64,
    pub rating_count: i64,
    /// 4,5+ · 4,0–4,4 · 3,5–3,9 · abaixo de 3,5 · sem nota.
    pub rating_buckets: [i64; 5],
    categories: HashMap<String, (String, i64)>,
    neighborhoods: HashMap<String, (String, i64)>,
    pub neighborhoods_parsed: i64,
    pub links_limited: bool,
}

/// O que o resumo precisa saber de cada lead.
#[derive(Debug, Clone, Default)]
pub struct SummaryLead<'a> {
    pub category: &'a str,
    pub rating: &'a str,
    pub reviews: &'a str,
    pub address: &'a str,
    pub phone: bool,
    pub website: bool,
    pub email: bool,
    pub qualified_email: bool,
    pub instagram: bool,
    pub facebook: bool,
}

fn bump(map: &mut HashMap<String, (String, i64)>, name: &str) {
    let entry = map
        .entry(name.to_lowercase())
        .or_insert_with(|| (name.to_string(), 0));
    entry.1 += 1;
}

impl Summary {
    /// Resumo vazio de um projeto; `exported_at` já formatado ("03/12/2026 14:30").
    pub fn new(project_name: &str, keyword: &str, location: &str, exported_at: &str) -> Self {
        Self {
            project_name: project_name.into(),
            keyword: keyword.into(),
            location: location.into(),
            exported_at: exported_at.into(),
            ..Self::default()
        }
    }

    pub fn add(&mut self, l: &SummaryLead) {
        self.leads += 1;
        self.with_phone += i64::from(l.phone);
        self.with_website += i64::from(l.website);
        self.with_email += i64::from(l.email);
        self.qualified_emails += i64::from(l.qualified_email);
        self.with_instagram += i64::from(l.instagram);
        self.with_facebook += i64::from(l.facebook);
        let category = clean(l.category);
        if !category.is_empty() {
            bump(&mut self.categories, &category);
        }
        match parse_decimal(l.rating).filter(|s| *s > 0.0 && *s <= 5.0) {
            Some(stars) => {
                self.rating_sum += stars;
                self.rating_count += 1;
                let bucket = if stars >= 4.5 {
                    0
                } else if stars >= 4.0 {
                    1
                } else if stars >= 3.5 {
                    2
                } else {
                    3
                };
                self.rating_buckets[bucket] += 1;
            }
            None => self.rating_buckets[4] += 1,
        }
        if let Some(total) = parse_integer(l.reviews) {
            self.reviews_on_maps += total;
        }
        if let Some(n) = gl_core::br::address::neighborhood(&clean(l.address)) {
            self.neighborhoods_parsed += 1;
            bump(&mut self.neighborhoods, &n);
        }
    }

    /// Os `top` mais frequentes, empate em ordem alfabética.
    fn ranked(map: &HashMap<String, (String, i64)>, top: usize) -> Vec<(String, i64)> {
        let mut v: Vec<(String, i64)> = map.values().cloned().collect();
        v.sort_by(|a, b| {
            b.1.cmp(&a.1)
                .then_with(|| a.0.to_lowercase().cmp(&b.0.to_lowercase()))
        });
        v.truncate(top);
        v
    }

    pub fn top_categories(&self, top: usize) -> Vec<(String, i64)> {
        Self::ranked(&self.categories, top)
    }

    pub fn top_neighborhoods(&self, top: usize) -> Vec<(String, i64)> {
        Self::ranked(&self.neighborhoods, top)
    }
}

/// O que a gravação informa ao app.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ExportReport {
    pub rows: usize,
    pub links_written: usize,
    pub links_skipped: usize,
}

/// A planilha inteira: abas de dados mais a aba Resumo na frente.
#[derive(Debug, Clone)]
pub struct LeadWorkbook {
    pub summary: Summary,
    pub sheets: Vec<DataSheet>,
    pub link_limit: usize,
}

struct Formats {
    header: Format,
    text: Format,
    wrap: Format,
    integer: Format,
    rating: Format,
    coordinate: Format,
    date: Format,
    link: Format,
}

impl Formats {
    fn new() -> Self {
        let top = Format::new().set_align(FormatAlign::Top);
        Self {
            header: Format::new()
                .set_bold()
                .set_font_color(Color::White)
                .set_background_color(Color::RGB(BRAND))
                .set_align(FormatAlign::VerticalCenter)
                .set_text_wrap(),
            text: top.clone(),
            wrap: top.clone().set_text_wrap(),
            integer: top.clone().set_num_format("#,##0"),
            rating: top.clone().set_num_format("0.0"),
            coordinate: top.clone().set_num_format("0.000000"),
            date: top.clone().set_num_format("dd/mm/yyyy hh:mm"),
            link: top
                .set_font_color(Color::RGB(BRAND))
                .set_underline(FormatUnderline::Single),
        }
    }
}

fn parse_datetime(raw: &str) -> Option<ExcelDateTime> {
    let t = raw.trim();
    let t = t.trim_end_matches('Z');
    let t = t.split(['+', '.']).next().unwrap_or(t);
    let t = if t.len() > 19 { &t[..19] } else { t };
    if t.len() < 10 {
        return None;
    }
    ExcelDateTime::parse_from_str(t).ok()
}

impl LeadWorkbook {
    pub fn new(summary: Summary) -> Self {
        Self {
            summary,
            sheets: Vec::new(),
            link_limit: DEFAULT_LINK_BUDGET,
        }
    }

    pub fn add_sheet(&mut self, sheet: DataSheet) {
        self.sheets.push(sheet);
    }

    pub fn save(&self, path: impl AsRef<Path>) -> Result<ExportReport> {
        let (mut wb, report) = self.build()?;
        wb.save(path)?;
        Ok(report)
    }

    pub fn to_buffer(&self) -> Result<(Vec<u8>, ExportReport)> {
        let (mut wb, report) = self.build()?;
        Ok((wb.save_to_buffer()?, report))
    }

    fn build(&self) -> Result<(Workbook, ExportReport)> {
        let mut wb = Workbook::new();
        let title = if self.summary.project_name.trim().is_empty() {
            "Leads exportados"
        } else {
            &self.summary.project_name
        };
        let subject = [
            self.summary.keyword.as_str(),
            self.summary.location.as_str(),
        ]
        .iter()
        .filter(|p| !p.trim().is_empty())
        .map(|p| clean(p))
        .collect::<Vec<_>>()
        .join(" em ");
        wb.set_properties(
            &DocProperties::new()
                .set_author("GeoLeads Pro")
                .set_title(clean(title))
                .set_subject(subject)
                .set_category("Leads locais")
                .set_comment("Gerado pelo GeoLeads Pro a partir de dados públicos do Google Maps."),
        );

        let fmt = Formats::new();
        let mut report = ExportReport::default();
        let mut data = Vec::new();
        for sheet in &self.sheets {
            let ws = self.data_sheet(sheet, &fmt, &mut report)?;
            data.push(ws);
        }
        let mut summary = self.summary.clone();
        summary.links_limited |= report.links_skipped > 0;
        let names: Vec<&str> = self.sheets.iter().map(|s| s.name.as_str()).collect();
        let resumo = summary_sheet(&summary, &names)?;
        wb.push_worksheet(resumo);
        for ws in data {
            wb.push_worksheet(ws);
        }
        Ok((wb, report))
    }

    fn data_sheet(
        &self,
        sheet: &DataSheet,
        fmt: &Formats,
        report: &mut ExportReport,
    ) -> Result<Worksheet> {
        let mut ws = Worksheet::new();
        ws.set_name(&sheet.name)?;
        let cols = sheet.columns.len();
        if cols == 0 {
            return Ok(ws);
        }
        // Orçamento de links: as primeiras colunas de link (em ordem) dividem o limite; as que
        // não cabem inteiras ficam só com o texto do endereço.
        let link_cols: Vec<usize> = (0..cols).filter(|&c| sheet.columns[c].is_link()).collect();
        let fit = LinkBudget::columns_that_fit(sheet.rows.len(), link_cols.len(), self.link_limit);
        let linked: Vec<bool> = (0..cols)
            .map(|c| {
                link_cols
                    .iter()
                    .position(|&l| l == c)
                    .is_some_and(|i| i < fit)
            })
            .collect();
        let mut budget = LinkBudget::new(self.link_limit);
        let mut skipped_columns = 0;

        for (r, row) in sheet.rows.iter().enumerate() {
            let excel_row = (r + 1) as u32;
            let mut lines = 1;
            for (c, column) in sheet.columns.iter().enumerate() {
                let raw = row.get(c).map(String::as_str).unwrap_or("");
                let col = c as u16;
                if linked[c] {
                    if write_link_cell(&mut ws, excel_row, col, column, raw, fmt, &mut budget)? {
                        report.links_written += 1;
                    }
                    continue;
                }
                if column.is_link() && !raw.trim().is_empty() {
                    skipped_columns += 1;
                }
                match column.kind {
                    CellKind::Integer => match parse_integer(raw) {
                        Some(v) => {
                            ws.write_number_with_format(excel_row, col, v as f64, &fmt.integer)?
                        }
                        None => {
                            ws.write_string_with_format(excel_row, col, clean(raw), &fmt.text)?
                        }
                    },
                    CellKind::Rating => {
                        match parse_decimal(raw).filter(|v| (0.0..=5.0).contains(v)) {
                            Some(v) => {
                                ws.write_number_with_format(excel_row, col, v, &fmt.rating)?
                            }
                            None => {
                                ws.write_string_with_format(excel_row, col, clean(raw), &fmt.text)?
                            }
                        }
                    }
                    CellKind::Coordinate => match parse_decimal(raw).filter(|v| v.abs() <= 180.0) {
                        Some(v) => {
                            ws.write_number_with_format(excel_row, col, v, &fmt.coordinate)?
                        }
                        None => {
                            ws.write_string_with_format(excel_row, col, clean(raw), &fmt.text)?
                        }
                    },
                    CellKind::DateTimeUtc => match parse_datetime(raw) {
                        Some(d) => ws.write_datetime_with_format(excel_row, col, &d, &fmt.date)?,
                        None => {
                            ws.write_string_with_format(excel_row, col, clean(raw), &fmt.text)?
                        }
                    },
                    CellKind::LongText => {
                        let text = clean(raw);
                        lines = lines.max(estimate_wrapped_lines(&text, column.width));
                        ws.write_string_with_format(excel_row, col, text, &fmt.wrap)?
                    }
                    _ => ws.write_string_with_format(excel_row, col, clean(raw), &fmt.text)?,
                };
            }
            if lines > MAX_WRAPPED_LINES {
                ws.set_row_height(excel_row, (MAX_WRAPPED_LINES * 15) as f64)?;
            }
        }
        report.rows += sheet.rows.len();
        report.links_skipped += budget.skipped + skipped_columns;

        let columns: Vec<TableColumn> = sheet
            .columns
            .iter()
            .map(|c| {
                TableColumn::new()
                    .set_header(clean(&c.header))
                    .set_header_format(&fmt.header)
            })
            .collect();
        let table = Table::new()
            .set_name(&sheet.table_name)
            .set_style(TableStyle::Light1)
            .set_autofilter(true)
            .set_columns(&columns);
        let last_row = sheet.rows.len().max(1) as u32;
        ws.add_table(0, 0, last_row, (cols - 1) as u16, &table)?;
        ws.set_row_height(0, 30)?;
        for (c, column) in sheet.columns.iter().enumerate() {
            ws.set_column_width(c as u16, column.width)?;
        }
        ws.set_freeze_panes(1, sheet.freeze_columns.min(cols as u16))?;
        ws.set_landscape();
        if cols <= 12 {
            ws.set_print_fit_to_pages(1, 0);
        }
        ws.set_repeat_rows(0, 0)?;
        if let Some(rating) = sheet
            .columns
            .iter()
            .position(|c| c.kind == CellKind::Rating)
            && !sheet.rows.is_empty()
        {
            let scale = ConditionalFormat3ColorScale::new()
                .set_minimum(ConditionalFormatType::Lowest, 0)
                .set_midpoint(ConditionalFormatType::Number, 4)
                .set_maximum(ConditionalFormatType::Highest, 0)
                .set_minimum_color(Color::RGB(0xFECACA))
                .set_midpoint_color(Color::RGB(0xFEF3C7))
                .set_maximum_color(Color::RGB(0xBBF7D0));
            ws.add_conditional_format(
                1,
                rating as u16,
                sheet.rows.len() as u32,
                rating as u16,
                &scale,
            )?;
        }
        Ok(ws)
    }
}

/// Link (ou e-mail) clicável; sem orçamento ou sem endereço válido, fica o texto.
fn write_link_cell(
    ws: &mut Worksheet,
    row: u32,
    col: u16,
    column: &Column,
    raw: &str,
    fmt: &Formats,
    budget: &mut LinkBudget,
) -> Result<bool> {
    let cleaned = clean(raw);
    let target = match column.kind {
        CellKind::Email => cleaned
            .split([',', ';', ' '])
            .find(|p| !p.is_empty())
            .filter(|f| f.contains('@') && f.len() < 250)
            .map(|f| format!("mailto:{f}")),
        _ => first_link(&cleaned).and_then(|l| normalize_url(&l)),
    };
    let linked = target.is_some() && budget.try_take();
    match target.filter(|_| linked) {
        Some(url) => {
            let text = match (&column.link_text, column.kind) {
                (Some(t), CellKind::Link) => t.clone(),
                _ => cleaned,
            };
            ws.write_url_with_options(row, col, Url::new(url), text, "", Some(&fmt.link))?;
            Ok(true)
        }
        None => {
            ws.write_string_with_format(row, col, cleaned, &fmt.text)?;
            Ok(false)
        }
    }
}

// ===== Resumo =====

/// Rótulo, valor (com o formato) e total para a porcentagem.
type KpiLine<'a> = (&'a str, Option<(f64, K)>, Option<i64>);

#[derive(Clone, Copy)]
enum K {
    Label,
    Int,
    Pct,
    Dec2,
}

fn block_fmt(kind: K, band: bool) -> Format {
    let mut f = Format::new()
        .set_border_bottom(FormatBorder::Thin)
        .set_border_bottom_color(Color::RGB(RULE));
    if band {
        f = f.set_background_color(Color::RGB(BRAND_SOFT));
    }
    match kind {
        K::Label => f,
        K::Int => f.set_num_format("#,##0"),
        K::Pct => f.set_num_format("0%").set_font_color(Color::RGB(MUTED)),
        K::Dec2 => f.set_num_format("0.00"),
    }
}

fn header3(ws: &mut Worksheet, row: u32, col: u16, labels: [&str; 3]) -> Result<()> {
    let f = Format::new()
        .set_bold()
        .set_font_color(Color::White)
        .set_background_color(Color::RGB(BRAND));
    for (i, label) in labels.iter().enumerate() {
        ws.write_string_with_format(row, col + i as u16, *label, &f)?;
    }
    Ok(())
}

fn section(ws: &mut Worksheet, row: u32, col: u16, title: &str) -> Result<u32> {
    let f = Format::new()
        .set_bold()
        .set_font_size(12)
        .set_font_color(Color::RGB(BRAND_DEEP));
    ws.write_string_with_format(row, col, title, &f)?;
    Ok(row + 1)
}

/// Uma linha de bloco: rótulo, valor e porcentagem do total (faixas alternadas).
fn block_row(
    ws: &mut Worksheet,
    row: u32,
    col: u16,
    band: bool,
    label: &str,
    value: Option<(f64, K)>,
    total: Option<i64>,
) -> Result<()> {
    ws.write_string_with_format(row, col, clean(label), &block_fmt(K::Label, band))?;
    match value {
        Some((v, k)) => ws.write_number_with_format(row, col + 1, v, &block_fmt(k, band))?,
        None => ws.write_string_with_format(row, col + 1, "—", &block_fmt(K::Label, band))?,
    };
    match (value, total) {
        (Some((v, _)), Some(t)) if t > 0 => {
            ws.write_number_with_format(row, col + 2, v / t as f64, &block_fmt(K::Pct, band))?
        }
        _ => ws.write_blank(row, col + 2, &block_fmt(K::Label, band))?,
    };
    Ok(())
}

fn ranking(
    ws: &mut Worksheet,
    mut row: u32,
    col: u16,
    label: &str,
    items: &[(String, i64)],
    total: i64,
) -> Result<u32> {
    header3(ws, row, col, [label, "Leads", "%"])?;
    row += 1;
    let start = row;
    if items.is_empty() {
        block_row(ws, row, col, true, "—", None, None)?;
        row += 1;
    }
    for (i, (name, n)) in items.iter().enumerate() {
        block_row(
            ws,
            row,
            col,
            i % 2 == 0,
            name,
            Some((*n as f64, K::Label)),
            Some(total),
        )?;
        row += 1;
    }
    if items.len() > 1 {
        let bar = ConditionalFormatDataBar::new().set_fill_color(Color::RGB(0xA5B4FC));
        ws.add_conditional_format(start, col + 1, row - 1, col + 1, &bar)?;
    }
    Ok(row)
}

/// "Empresas, Avaliações e E-mails".
fn join_with_and(items: &[&str]) -> String {
    match items {
        [] => String::new(),
        [one] => (*one).to_string(),
        [rest @ .., last] => format!("{} e {last}", rest.join(", ")),
    }
}

fn summary_sheet(s: &Summary, sheets: &[&str]) -> Result<Worksheet> {
    let mut ws = Worksheet::new();
    ws.set_name("Resumo")?;
    ws.set_tab_color(Color::RGB(BRAND));
    ws.set_screen_gridlines(false);
    for (c, w) in [3.0, 34.0, 16.0, 12.0, 4.0, 34.0, 12.0, 12.0]
        .into_iter()
        .enumerate()
    {
        ws.set_column_width(c as u16, w)?;
    }
    let has_reviews = sheets.contains(&"Avaliações");

    ws.write_string_with_format(
        1,
        1,
        "GEOLEADS PRO · LEADS LOCAIS",
        &Format::new()
            .set_font_size(9)
            .set_bold()
            .set_font_color(Color::RGB(BRAND)),
    )?;
    let title = if s.project_name.trim().is_empty() {
        "Leads exportados".to_string()
    } else {
        clean(&s.project_name)
    };
    ws.merge_range(
        2,
        1,
        2,
        7,
        &title,
        &Format::new()
            .set_font_size(20)
            .set_bold()
            .set_font_color(Color::RGB(INK)),
    )?;
    let search = [s.keyword.as_str(), s.location.as_str()]
        .iter()
        .filter(|p| !p.trim().is_empty())
        .map(|p| clean(p))
        .collect::<Vec<_>>()
        .join(" em ");
    let mut line = if search.is_empty() {
        String::new()
    } else {
        format!("Busca: {search}  ·  ")
    };
    if !s.exported_at.is_empty() {
        line.push_str(&format!("exportado em {}", s.exported_at));
    }
    ws.merge_range(
        3,
        1,
        3,
        7,
        &line,
        &Format::new().set_font_color(Color::RGB(MUTED)),
    )?;

    // Indicadores (coluna da esquerda).
    let mut row = section(&mut ws, 5, 1, "Indicadores")?;
    header3(&mut ws, row, 1, ["Indicador", "Valor", "% dos leads"])?;
    row += 1;
    let total = s.leads;
    let rating = (s.rating_count > 0).then(|| {
        (
            (s.rating_sum / s.rating_count as f64 * 100.0).round() / 100.0,
            K::Dec2,
        )
    });
    let kpis: Vec<KpiLine> = vec![
        ("Leads exportados", Some((total as f64, K::Int)), None),
        (
            "Com telefone",
            Some((s.with_phone as f64, K::Int)),
            Some(total),
        ),
        (
            "Com site",
            Some((s.with_website as f64, K::Int)),
            Some(total),
        ),
        (
            "Com e-mail",
            Some((s.with_email as f64, K::Int)),
            Some(total),
        ),
        (
            "E-mails verificados e aproveitáveis",
            Some((s.qualified_emails as f64, K::Int)),
            Some(total),
        ),
        (
            "Com Instagram",
            Some((s.with_instagram as f64, K::Int)),
            Some(total),
        ),
        (
            "Com Facebook",
            Some((s.with_facebook as f64, K::Int)),
            Some(total),
        ),
        ("Nota média no Maps", rating, None),
        (
            "Avaliações no Maps (soma)",
            Some((s.reviews_on_maps as f64, K::Int)),
            None,
        ),
        (
            if has_reviews {
                "Avaliações coletadas (aba Avaliações)"
            } else {
                "Avaliações coletadas"
            },
            Some((s.reviews_collected as f64, K::Int)),
            None,
        ),
    ];
    for (i, (label, value, of)) in kpis.into_iter().enumerate() {
        block_row(&mut ws, row, 1, i % 2 == 0, label, value, of)?;
        row += 1;
    }

    // Coluna da direita: categorias, notas e bairros.
    let right = 5;
    let mut r = section(&mut ws, 5, right, "Principais categorias")?;
    r = ranking(&mut ws, r, right, "Categoria", &s.top_categories(10), total)?;
    r = section(&mut ws, r + 1, right, "Notas no Maps")?;
    header3(&mut ws, r, right, ["Faixa", "Leads", "%"])?;
    r += 1;
    let buckets = [
        "4,5 ou mais",
        "4,0 a 4,4",
        "3,5 a 3,9",
        "abaixo de 3,5",
        "sem nota",
    ];
    for (i, label) in buckets.iter().enumerate() {
        block_row(
            &mut ws,
            r,
            right,
            i % 2 == 0,
            label,
            Some((s.rating_buckets[i] as f64, K::Label)),
            Some(total),
        )?;
        r += 1;
    }
    let neighborhoods = s.top_neighborhoods(10);
    if !neighborhoods.is_empty() && s.neighborhoods_parsed * 2 >= total.max(1) {
        r = section(&mut ws, r + 1, right, "Bairros com mais leads")?;
        r = ranking(&mut ws, r, right, "Bairro", &neighborhoods, total)?;
    }

    let notes = row.max(r) + 2;
    ws.write_string_with_format(
        notes,
        1,
        "Como usar",
        &Format::new().set_bold().set_font_color(Color::RGB(INK)),
    )?;
    let mut lines = vec![
        format!(
            "{}: use as setas do cabeçalho para filtrar e ordenar.",
            if sheets.len() == 1 {
                format!("A aba {} é uma tabela do Excel", sheets[0])
            } else {
                format!("As abas {} são tabelas do Excel", join_with_and(sheets))
            }
        ),
        "Nota, avaliações e coordenadas são números (dá para somar, filtrar por faixa e fazer gráficos).".to_string(),
        "Links de mapa, site, redes sociais e e-mail são clicáveis.".to_string(),
    ];
    if has_reviews {
        lines.push("Avaliações longas aparecem resumidas na linha; clique na célula para ler o texto inteiro na barra de fórmulas.".into());
    }
    if s.links_limited {
        lines.push("Para o arquivo abrir rápido, parte dos links ficou como texto (o Excel limita a quantidade de links por planilha).".into());
    }
    lines.push("Dados públicos do Google Maps; confira a LGPD antes de contatar empresas.".into());
    let muted = Format::new().set_font_color(Color::RGB(MUTED));
    for (i, text) in lines.iter().enumerate() {
        ws.write_string_with_format(notes + 1 + i as u32, 1, format!("•  {text}"), &muted)?;
    }
    ws.set_landscape();
    ws.set_print_fit_to_pages(1, 1);
    ws.set_active(true);
    Ok(ws)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remove_colunas_com_as_celulas() {
        let mut s = DataSheet::new(
            "A",
            "A",
            vec![
                Column::new("Nome", CellKind::Text, 10.0),
                Column::new("Latitude", CellKind::Coordinate, 10.0),
                Column::new("Telefone", CellKind::Text, 10.0),
            ],
        );
        s.push(vec!["Padaria".into(), "-25.4".into(), "41 9999".into()]);
        s.retain_columns(|h| h != "Latitude");
        assert_eq!(s.columns.len(), 2);
        assert_eq!(
            s.rows[0],
            vec!["Padaria".to_string(), "41 9999".to_string()]
        );
    }
}
