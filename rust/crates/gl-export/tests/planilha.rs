//! Gera planilhas de verdade e confere o XML de dentro do .xlsx.

use std::io::Read;

use gl_export::{
    CellKind, Column, DataSheet, ExportLead, ExportReview, LeadWorkbook, Summary, leads_sheet,
    reviews_sheet,
};

/// Conteúdo de um arquivo dentro do .xlsx.
fn part(xlsx: &[u8], name: &str) -> String {
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(xlsx)).unwrap();
    let mut s = String::new();
    zip.by_name(name)
        .unwrap_or_else(|_| panic!("{name} existe"))
        .read_to_string(&mut s)
        .unwrap();
    s
}

fn leads() -> Vec<ExportLead> {
    vec![
        ExportLead {
            name: "Padaria Batel".into(),
            category: "Padaria".into(),
            rating: Some(4.7),
            reviews: Some(6028),
            phone: "41998761234".into(),
            email: "contato@padariabatel.com.br".into(),
            email_qualified: true,
            website: "padariabatel.com.br".into(),
            instagram: "https://instagram.com/padariabatel".into(),
            address: "R. Tal, 123 - Batel, Curitiba - PR, 80420-090".into(),
            opening_hours:
                r#"{"segunda-feira":"07:00–20:00","terça-feira":"07:00–20:00","domingo":"Fechado"}"#
                    .into(),
            stage: "novo".into(),
            score: Some(82),
            latitude: Some(-25.4411),
            longitude: Some(-49.2918),
            maps_url: "https://www.google.com/maps/place/Padaria+Batel/@-25.44,-49.29,17z".into(),
            ..Default::default()
        },
        ExportLead {
            name: "Café &amp; Cia\u{1}".into(),
            category: "padaria".into(),
            rating: Some(3.9),
            address: "Av. Sete, 10 - Batel, Curitiba - PR".into(),
            ..Default::default()
        },
        ExportLead {
            name: "Sem Nota".into(),
            category: "Confeitaria".into(),
            ..Default::default()
        },
    ]
}

#[test]
fn planilha_completa_com_resumo_tabelas_e_links() {
    let mut summary = Summary::new(
        "Padarias Batel",
        "padaria",
        "Batel, Curitiba",
        "03/12/2026 14:30",
    );
    let empresas = leads_sheet(&leads(), &mut summary);
    let reviews = vec![ExportReview {
        business: "Padaria Batel".into(),
        author: "Ana".into(),
        date: "2026-11-30T14:05:00Z".into(),
        rating: Some(5.0),
        text: "(Tradução do Google) Pão ótimo (Original) Great bread".into(),
        likes: Some(3),
    }];
    let avaliacoes = reviews_sheet(&reviews, &mut summary);

    assert_eq!(summary.leads, 3);
    assert_eq!(summary.with_phone, 1);
    assert_eq!(summary.qualified_emails, 1);
    assert_eq!(summary.rating_buckets, [1, 0, 1, 0, 1]);
    assert_eq!(summary.reviews_on_maps, 6028);
    assert_eq!(summary.reviews_collected, 1);
    assert_eq!(
        summary.top_categories(10),
        [("Padaria".to_string(), 2), ("Confeitaria".to_string(), 1)]
    );
    assert_eq!(summary.top_neighborhoods(10), [("Batel".to_string(), 2)]);

    let mut book = LeadWorkbook::new(summary);
    book.add_sheet(empresas);
    book.add_sheet(avaliacoes);
    let (xlsx, report) = book.to_buffer().unwrap();
    assert_eq!(report.rows, 4);
    assert_eq!(report.links_skipped, 0);
    // Mapa, WhatsApp, e-mail, site e Instagram do primeiro lead.
    assert_eq!(report.links_written, 5);

    let wb = part(&xlsx, "xl/workbook.xml");
    let order: Vec<&str> = wb
        .match_indices("<sheet name=\"")
        .map(|(i, _)| &wb[i + 13..i + 13 + wb[i + 13..].find('"').unwrap()])
        .collect();
    assert_eq!(
        order,
        ["Resumo", "Empresas", "Avaliações"],
        "Resumo vem primeiro"
    );

    let strings = part(&xlsx, "xl/sharedStrings.xml");
    for esperado in [
        "Padarias Batel",
        "Busca: padaria em Batel, Curitiba  ·  exportado em 03/12/2026 14:30",
        "Abrir no Maps",
        "Abrir conversa",
        "Café &amp; Cia",
        "seg a ter 07:00–20:00 · dom Fechado",
        "(41) 99876-1234",
        "Great bread",
        "Pão ótimo",
        "Bairros com mais leads",
        "•  As abas Empresas e Avaliações são tabelas do Excel: use as setas do cabeçalho para filtrar e ordenar.",
    ] {
        assert!(strings.contains(esperado), "falta {esperado:?}");
    }
    assert!(!strings.contains('\u{1}'), "caractere de controle removido");

    let empresas_xml = part(&xlsx, "xl/worksheets/sheet2.xml");
    assert!(empresas_xml.contains("<v>4.7</v>"), "nota é número");
    assert!(
        empresas_xml.contains("<v>6028</v>"),
        "avaliações são número"
    );
    assert!(
        empresas_xml.contains("<v>-25.4411</v>"),
        "coordenada é número"
    );
    assert!(
        empresas_xml.contains("<pane xSplit=\"1\" ySplit=\"1\""),
        "nome e cabeçalho congelados"
    );
    assert!(empresas_xml.contains("colorScale"), "escala de cor na nota");
    assert_eq!(empresas_xml.matches("<hyperlink ").count(), 5);
    let rels = part(&xlsx, "xl/worksheets/_rels/sheet2.xml.rels");
    for alvo in [
        "https://padariabatel.com.br",
        "mailto:contato@padariabatel.com.br",
        "https://wa.me/5541998761234",
    ] {
        assert!(rels.contains(alvo), "link {alvo}");
    }
    let tabela = part(&xlsx, "xl/tables/table1.xml");
    assert!(
        tabela.contains("name=\"Empresas\"")
            && tabela.contains("ref=\"A1:S4\"")
            && tabela.contains("TableStyleLight1")
    );
    assert!(tabela.contains("autoFilter"));

    let avaliacoes_xml = part(&xlsx, "xl/worksheets/sheet3.xml");
    assert!(
        avaliacoes_xml.contains("<v>46356.586805555"),
        "data virou data do Excel: {avaliacoes_xml}"
    );
}

#[test]
fn orcamento_de_links_vira_texto_e_avisa_no_resumo() {
    let columns = vec![
        Column::new("Nome", CellKind::Text, 20.0),
        Column::new("Site", CellKind::Link, 30.0),
        Column::new("Instagram", CellKind::Link, 30.0),
    ];
    let mut sheet = DataSheet::new("Empresas", "Empresas", columns);
    for i in 0..10 {
        sheet.push(vec![
            format!("Loja {i}"),
            format!("loja{i}.com.br"),
            format!("https://instagram.com/loja{i}"),
        ]);
    }
    let mut book = LeadWorkbook::new(Summary::default());
    book.link_limit = 15;
    book.add_sheet(sheet);
    let (xlsx, report) = book.to_buffer().unwrap();
    // Só a coluna Site cabe inteira (15 / 10 linhas = 1 coluna); o Instagram fica como texto.
    assert_eq!(report.links_written, 10);
    assert_eq!(report.links_skipped, 10);
    let strings = part(&xlsx, "xl/sharedStrings.xml");
    assert!(strings.contains("https://instagram.com/loja3"));
    assert!(strings.contains("parte dos links ficou como texto"));
    assert!(strings.contains("A aba Empresas é uma tabela do Excel"));
}

#[test]
fn planilha_vazia_ainda_abre() {
    let mut summary = Summary::default();
    let sheet = leads_sheet(&[], &mut summary);
    let mut book = LeadWorkbook::new(summary);
    book.add_sheet(sheet);
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("vazia.xlsx");
    let report = book.save(&path).unwrap();
    assert_eq!(report.rows, 0);
    let xlsx = std::fs::read(&path).unwrap();
    assert!(part(&xlsx, "xl/sharedStrings.xml").contains("Leads exportados"));
    assert!(part(&xlsx, "xl/tables/table1.xml").contains("ref=\"A1:S2\""));
}
