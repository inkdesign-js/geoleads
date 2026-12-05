//! Importa uma pasta no formato do app anterior, com as variações que o Newtonsoft gravava.

use std::path::Path;

use gl_db::Db;
use gl_import::{find_projects, import_all, import_project, legacy::path_lead_id};

fn write(path: &Path, body: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, body).unwrap();
}

/// Uma raiz com dois projetos: um completo (manifesto v2, anotações, e-mail verificado) e um
/// antigo, anterior à v1.34, com enums em texto e um lead quebrado.
fn fixture(root: &Path) {
    let p = root.join("2026-11-30-aaaa");
    write(
        &p.join("project.json"),
        "\u{feff}{\"ProjectId\":\"6F1C2D3E-0000-4000-8000-000000000001\",\"ProjectDate\":\"2026-11-30T14:00:00\",\"ProjectLaunchState\":1,\"ProjectScraperProperties\":{\"SearchKeyword\":\"padaria\",\"SearchGEO\":\"Curitiba, PR\"}}",
    );
    write(
        &p.join("project-manifest.v2.json"),
        r#"{"ProjectId":"6f1c2d3e-0000-4000-8000-000000000001","DisplayName":"Padarias de Curitiba","State":4,"CreatedAtUtc":"2026-11-30T17:00:00Z","SearchRequest":{"Keyword":"padaria","Geo":"Curitiba, PR"}}"#,
    );
    write(
        &p.join("batel/organization-data.json"),
        r#"{
          "OrganizationName": "Padaria Exemplo Batel",
          "OrganizationGUID": "guid-batel",
          "OrganizationGMapsId": "0x94dce40000a1b2c3:0x9000000000a1b2c3",
          "GMapsLink": "https://www.google.com/maps/place/Padaria+Exemplo+Batel/data=!3d-25.44!4d-49.27",
          "RateStars": "4,7",
          "ReviewsTotalCount": "1.234",
          "OrganizationCategory": "Confeitaria",
          "OrganizationAddress": "R. Bispo Dom José, 2347 - Batel, Curitiba - PR, 80440-080",
          "OrganizationWebsite": "https://batel.com.br/",
          "OrganizationPhoneNr": "(41) 3342-1234",
          "OrganizationPhoneNr_FromTheWebsite": "(41) 99812-3076",
          "OrganizationWorkTime": "{\"segunda-feira\":\"08:00–19:00\",\"domingo\":\"Fechado\"}",
          "CoordinatesLatitude": "-25,4422",
          "CoordinatesLongitude": "-49,2791",
          "OrganizationEmail": "contato@batel.com.br; vendas@batel.com.br",
          "EmailVerification": {"Emails": [{"NormalizedAddress": "contato@batel.com.br", "IsPrimary": true, "Deliverability": 2, "LeadQuality": "Preferred"}]},
          "OrganizationInstagram": "https://instagram.com/batel",
          "SearchPositionNumberOverall": 3,
          "OrganizationScrapedReviews": [{"ReviewId": "r1", "ReviewerName": "Ana", "ReviewRateStars": "5", "ReviewText": "Ótimo"}]
        }"#,
    );
    write(
        &p.join("sem-id/organization-data.json"),
        r#"{"OrganizationName": "Pão da Esquina", "RateStars": 4.2, "ReviewsTotalCount": 18, "SearchPositionNumberOverall": "7"}"#,
    );
    // Anotações: uma pelo GUID, outra pelo id de caminho (lead sem GUID nem id do Maps).
    write(
        &p.join("lead-annotations/a.json"),
        r#"{"SchemaVersion":1,"LeadId":"guid-batel","CommercialStatus":"Negotiating","Notes":"Ligar de manhã","Tags":["vip"]}"#,
    );
    let path_id = path_lead_id("sem-id/organization-data.json");
    write(
        &p.join("lead-annotations/b.json"),
        &format!(r#"{{"LeadId":"{path_id}","CommercialStatus":6}}"#),
    );

    let old = root.join("2025-01-10-bbbb");
    write(
        &old.join("project.json"),
        r#"{"ProjectId":"","ProjectDate":"/Date(1736510400000-0300)/","ProjectLaunchState":"Running","ProjectScraperProperties":{"SearchKeyword":"pet shop","SearchGEO":"Londrina"}}"#,
    );
    write(&old.join("l1/organization-data.json"), "{ quebrado");
    // A mesma empresa do primeiro projeto: o negócio é um só, o lead é outro.
    write(
        &old.join("l2/organization-data.json"),
        r#"{"OrganizationName":"Padaria Exemplo Batel","GMapsLink":"https://maps.google.com/?cid=10376293541472219843"}"#,
    );
    // Lixeira e pastas sem project.json não são projetos.
    write(&root.join("project-trash/x/organization-data.json"), "{}");
}

#[test]
fn importa_projetos_leads_contatos_e_anotacoes() {
    let dir = tempfile::tempdir().unwrap();
    fixture(dir.path());
    assert_eq!(find_projects(dir.path()).len(), 2);
    let db = Db::open_in_memory().unwrap();

    let report = import_all(&db, &[dir.path().to_path_buf()], |_| {});
    assert_eq!(report.imported(), 2);
    assert_eq!(report.leads(), 3);
    assert_eq!(report.problems(), 1, "{:?}", report.projects);

    let projects = db.projects().unwrap();
    let curitiba = projects
        .iter()
        .find(|p| p.name == "Padarias de Curitiba")
        .unwrap();
    assert_eq!(curitiba.status, "concluido");
    assert_eq!(curitiba.keyword, "padaria");
    assert_eq!(curitiba.created_at, 1_796_058_000_000);
    let londrina = projects
        .iter()
        .find(|p| p.name == "pet shop — Londrina")
        .unwrap();
    assert_eq!(londrina.status, "pausado");
    assert_eq!(londrina.created_at, 1_736_510_400_000);

    let leads = db.leads(curitiba.id).unwrap();
    assert_eq!(leads.len(), 2);
    let batel = leads
        .iter()
        .find(|l| l.name == "Padaria Exemplo Batel")
        .unwrap();
    assert_eq!(batel.stage, "respondeu");
    assert_eq!(batel.rating, Some(4.7));
    assert_eq!(batel.reviews, Some(1234));
    assert_eq!(batel.city.as_deref(), Some("Curitiba"));
    assert!(
        batel.tags.contains(&"vip".to_string()) && batel.tags.contains(&"negociando".to_string())
    );
    assert_eq!(batel.notes.as_deref(), Some("Ligar de manhã"));
    let esquina = leads.iter().find(|l| l.name == "Pão da Esquina").unwrap();
    assert_eq!(esquina.stage, "descartado");
    assert!(esquina.tags.contains(&"não contatar".to_string()));

    let contacts = db.contacts(batel.business_id).unwrap();
    let emails: Vec<_> = contacts.iter().filter(|c| c.kind == "email").collect();
    assert_eq!(emails.len(), 2);
    assert!(
        emails
            .iter()
            .any(|c| c.value == "contato@batel.com.br" && c.verification.is_some())
    );
    assert!(contacts.iter().any(|c| c.value == "(41) 99812-3076"));
    assert!(contacts.iter().any(|c| c.value.contains("instagram.com")));

    // Mesma empresa pelo CID: o negócio é reaproveitado no projeto antigo.
    let old = db.leads(londrina.id).unwrap();
    assert_eq!(old.len(), 1);
    assert_eq!(old[0].business_id, batel.business_id);
}

#[test]
fn importar_de_novo_nao_duplica() {
    let dir = tempfile::tempdir().unwrap();
    fixture(dir.path());
    let db = Db::open_in_memory().unwrap();
    import_all(&db, &[dir.path().to_path_buf()], |_| {});
    let again = import_all(&db, &[dir.path().to_path_buf()], |_| {});
    assert_eq!(again.imported(), 0);
    assert!(again.projects.iter().all(|p| p.already_imported));
    assert_eq!(db.projects().unwrap().len(), 2);
}

#[test]
fn pasta_sem_project_json_valido_vai_para_o_relatorio() {
    let dir = tempfile::tempdir().unwrap();
    write(&dir.path().join("x/project.json"), "[1,2]");
    let db = Db::open_in_memory().unwrap();
    let r = import_project(&db, &dir.path().join("x"));
    assert!(r.project_id.is_none());
    assert_eq!(r.problems.len(), 1);
    assert!(db.projects().unwrap().is_empty());
}
