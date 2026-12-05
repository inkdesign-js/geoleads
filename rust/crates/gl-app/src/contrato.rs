//! Teste de contrato: roda os comandos de verdade num banco semeado e confere o formato do JSON
//! que a interface recebe. Com `CONTRATO_DIR` definido, grava cada resposta num arquivo
//! (usado para renderizar as telas com dados reais nas capturas).

use std::path::Path;

use gl_db::{ContactKind, NewProject};
use serde::Serialize;
use serde_json::{Value, json};
use tauri::Manager;

use crate::state::AppState;
use crate::{agenda, base, dados};

fn gravar(dir: Option<&Path>, nome: &str, v: &impl Serialize) -> Value {
    let v = serde_json::to_value(v).unwrap();
    if let Some(d) = dir {
        std::fs::write(
            d.join(format!("{nome}.json")),
            serde_json::to_string_pretty(&v).unwrap(),
        )
        .unwrap();
    }
    v
}

fn semear(state: &AppState) -> (i64, Vec<i64>) {
    let db = state.db();
    let p = db
        .create_project(&NewProject::new(
            "Barbearias · Curitiba",
            "barbearia",
            "Batel, Curitiba",
        ))
        .unwrap();
    let _vazio = db
        .create_project(&NewProject::new("Padarias", "padaria", "Londrina"))
        .unwrap();
    let bairros = ["Batel", "Água Verde", "Centro"];
    let mut leads = Vec::new();
    for i in 0..12 {
        let place = gl_core::maps::Place {
            name: format!("Barbearia {i}"),
            cid: format!("{}", 1000 + i),
            categories: vec!["Barbearia".into()],
            address: Some(format!("R. Teste, {i} - {}, Curitiba - PR", bairros[i % 3])),
            district: Some(bairros[i % 3].into()),
            city: Some("Curitiba".into()),
            phone: Some(format!("(41) 9{:04}-{:04}", 8000 + i, 1000 + i)),
            website: (i % 2 == 0).then(|| format!("https://barbearia{i}.com.br")),
            latitude: Some(-25.43 + i as f64 * 0.002),
            longitude: Some(-49.28 - i as f64 * 0.002),
            rating: Some(4.0 + (i % 10) as f64 / 10.0),
            review_count: Some(10 + i as u32 * 7),
            ..Default::default()
        };
        let (lead, _) = db
            .save_place(
                p,
                &place,
                Some("https://maps.google.com/?cid=1"),
                Some(i as i64 + 1),
            )
            .unwrap();
        let row = db.lead(lead).unwrap();
        if i % 3 != 2 {
            db.add_contact(
                row.business_id,
                ContactKind::Email,
                &format!("contato@barbearia{i}.com.br"),
                "site",
            )
            .unwrap();
            if i % 3 == 0 {
                let id = db
                    .contact_id(
                        row.business_id,
                        ContactKind::Email,
                        &format!("contato@barbearia{i}.com.br"),
                    )
                    .unwrap()
                    .unwrap();
                let v = json!({
                    "address": format!("contato@barbearia{i}.com.br"), "primary": true,
                    "deliverability": "DomainAcceptsMail", "quality": "Preferred", "risks": gl_enrich::email::Risks::default(),
                    "reasons": ["MX"], "suggested": null, "provider": "Google", "evidence": []
                });
                db.set_contact_verification(id, &v.to_string()).unwrap();
            }
        }
        leads.push(lead);
    }
    (p, leads)
}

#[test]
fn comandos_devolvem_o_formato_da_interface() {
    let dir = tempfile::tempdir().unwrap();
    let saida = std::env::var_os("CONTRATO_DIR").map(std::path::PathBuf::from);
    if let Some(d) = &saida {
        std::fs::create_dir_all(d).unwrap();
    }
    let out = saida.as_deref();
    let app = tauri::test::mock_app();
    app.manage(AppState::open(dir.path().join("dados")).unwrap());
    let st = || app.state::<AppState>();
    let (p, leads) = semear(&st());

    // Ações que a interface faz.
    dados::mudar_etapa(st(), leads[0], "contatado".into()).unwrap();
    dados::anotar(st(), leads[0], "Pediu proposta.".into()).unwrap();
    let agora = gl_db::now_ms();
    agenda::agendar(
        st(),
        leads[1],
        "reuniao".into(),
        "Reunião".into(),
        agora + 3_600_000,
        Some(60),
    )
    .unwrap();
    agenda::criar_automacao(
        st(), "Quentes".into(), None,
        json!({ "trigger": "lead_collected", "conditions": [{ "score_at_least": 80 }], "actions": [{ "set_stage": "contatado" }] }),
        None,
    ).unwrap();

    // Ligação feita ontem com resultado: muda a etapa e entra nos Resultados.
    let ligacao = agenda::agendar(
        st(),
        leads[2],
        "ligacao".into(),
        "Ligar".into(),
        agora - 86_400_000,
        Some(15),
    )
    .unwrap();
    agenda::registrar_resultado(st(), ligacao, "reunião marcada".into(), None).unwrap();

    let v = gravar(out, "config", &crate::state::config(st()));
    assert!(v["metas"]["leads"].is_number() && v["janelas"].is_number());
    let v = gravar(out, "painel", &dados::painel(st()).unwrap());
    assert!(v["por_etapa"].is_object() && v["leads"].as_i64() == Some(12));
    let v = gravar(out, "projetos", &dados::projetos(st()).unwrap());
    assert!(v[0]["leads"].is_number() && v[0]["keyword"].is_string() && v[0]["status"].is_string());
    let v = gravar(
        out,
        "leads",
        &dados::leads(st(), None, Some(String::new())).unwrap(),
    );
    let l = &v[0];
    for k in [
        "id",
        "project_id",
        "name",
        "stage",
        "emails",
        "latitude",
        "neighborhood",
        "rating",
        "reviews",
        "created_at",
    ] {
        assert!(l.get(k).is_some(), "lead sem {k}");
    }
    let v = gravar(out, "lead", &dados::lead(st(), leads[0]).unwrap());
    assert!(
        v["contatos"].is_array()
            && v["atividades"].as_array().unwrap().len() >= 2
            && v["horario"].is_array()
    );
    let v = gravar(
        out,
        "emails_situacao",
        &base::emails_situacao(st(), Some(p)).unwrap(),
    );
    assert_eq!(v[leads[0].to_string()], "qualificado");
    assert_eq!(v[leads[1].to_string()], "sem_verificar");
    let v = gravar(out, "base_info", &base::base_info(st()).unwrap());
    assert!(v["tabelas"][0].is_array() && v["bytes"].is_number());
    let v = gravar(
        out,
        "consultar",
        &base::consultar(st(), "SELECT id, stage FROM leads LIMIT 3".into()).unwrap(),
    );
    assert!(v["colunas"].is_array() && v["linhas"].as_array().unwrap().len() == 3);
    assert!(base::consultar(st(), "DELETE FROM leads".into()).is_err());
    // As visões prontas da tela Base de dados (mesmo texto de app/src/telas/Base.tsx).
    let tela = include_str!("../../../app/src/telas/Base.tsx");
    let inicio = tela.find("const BASE = `").unwrap() + 14;
    let base_sql = &tela[inicio..inicio + tela[inicio..].find('`').unwrap()];
    let email = "EXISTS (SELECT 1 FROM contacts c WHERE c.business_id = b.id AND c.kind = 'email')";
    for extra in [
        format!(
            "  AND b.phone IS NOT NULL AND {email}\n  AND l.stage = 'novo'\nORDER BY l.score DESC, b.rating DESC"
        ),
        "ORDER BY l.created_at DESC".into(),
        format!("  AND NOT {email}\nORDER BY b.rating DESC"),
        "  AND (b.website IS NULL OR b.website = '')\nORDER BY b.reviews DESC".into(),
        "  AND b.rating >= 4.5\nORDER BY b.reviews DESC".into(),
    ] {
        let q = format!("{base_sql}\n{extra}");
        base::consultar(st(), q.clone()).unwrap_or_else(|e| panic!("visão quebrada: {e}\n{q}"));
    }
    // Consultas da tela Resultados (mesmo texto de app/src/telas/Resultados.tsx).
    let tela = include_str!("../../../app/src/telas/Resultados.tsx");
    let trecho = |marca: &str, fim: char| {
        let i = tela.find(marca).unwrap() + marca.len();
        tela[i..i + tela[i..].find(fim).unwrap()].to_string()
    };
    let etapas = trecho("`SELECT substr", '`').replace("${ini}", "0");
    let r = base::consultar(st(), format!("SELECT substr{etapas}")).unwrap();
    let conta = |e: &str| {
        r.linhas
            .iter()
            .find(|l| l[0] == e)
            .map(|l| l[1].as_i64().unwrap())
            .unwrap_or(0)
    };
    assert_eq!(conta("contatado"), 1, "{:?}", r.linhas);
    assert_eq!(conta("reuniao"), 1, "{:?}", r.linhas);
    let ligs = trecho("SQL_LIGACOES = \"", '"');
    let r = base::consultar(st(), ligs).unwrap();
    assert_eq!(r.linhas.len(), 1);
    assert_eq!(r.linhas[0][1], "reunião marcada");
    // Mudar a etapa grava uma linha só no histórico.
    let hist = dados::lead(st(), leads[0]).unwrap();
    assert_eq!(
        hist.atividades.iter().filter(|a| a.kind == "etapa").count(),
        1
    );

    gravar(out, "duplicados", &base::duplicados(st()).unwrap());
    gravar(out, "coletas", &base::coletas(st(), p).unwrap());
    let v = gravar(
        out,
        "agenda",
        &agenda::agenda(st(), agora - 86_400_000, agora + 7 * 86_400_000).unwrap(),
    );
    assert!(
        v.as_array()
            .unwrap()
            .iter()
            .any(|e| e["kind"] == "reuniao" && e["starts_at"].is_number())
    );
    gravar(out, "modelos", &agenda::modelos(st()).unwrap());
    let v = gravar(out, "automacoes", &agenda::automacoes(st()).unwrap());
    assert!(v[0]["nome"].is_string() && v[0]["regra"].is_object() && v[0]["ativa"].is_boolean());

    // Exportação com filtro de colunas, nos três formatos.
    for f in ["xlsx", "csv", "json"] {
        let r = dados::exportar_planilha(
            st(),
            p,
            dir.path().join(format!("x.{f}")).to_string_lossy().into(),
            Some(f.into()),
            Some(true),
            Some(false),
            Some(vec!["Telefone".into()]),
        )
        .unwrap();
        assert_eq!(r.linhas, 4, "{f}: só os qualificados");
    }
    let json: Value =
        serde_json::from_str(&std::fs::read_to_string(dir.path().join("x.json")).unwrap()).unwrap();
    let chaves: Vec<_> = json[0].as_object().unwrap().keys().cloned().collect();
    assert_eq!(chaves, ["nome", "telefone"]);
}
