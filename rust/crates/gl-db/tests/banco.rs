//! Testes do banco local num SQLite real (memória ou arquivo temporário).

use gl_core::maps::Place;
use gl_db::{Business, ContactKind, Db, Error, NewEvent, NewProject, RunTotals};

fn place(cid: &str, name: &str, category: &str, address: &str) -> Place {
    Place {
        cid: cid.into(),
        feature_id: format!("0x1:{cid}"),
        name: name.into(),
        categories: vec![category.into()],
        address: Some(address.into()),
        phone: Some("(41) 99876-1234".into()),
        phone_e164: Some("+5541998761234".into()),
        rating: Some(4.7),
        review_count: Some(321),
        latitude: Some(-25.4411),
        longitude: Some(-49.2918),
        ..Place::default()
    }
}

#[test]
fn cria_o_esquema_e_reabre_sem_migrar_de_novo() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("geoleads.db");
    {
        let db = Db::open(&path).unwrap();
        assert_eq!(db.schema_version().unwrap(), 2);
        db.create_project(&NewProject::new("Padarias", "padaria", "Curitiba - PR"))
            .unwrap();
    }
    let db = Db::open(&path).unwrap();
    assert_eq!(db.schema_version().unwrap(), 2);
    assert_eq!(db.projects().unwrap().len(), 1);
}

#[test]
fn recusa_banco_de_versao_mais_nova() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("novo.db");
    Db::open(&path)
        .unwrap()
        .connection()
        .pragma_update(None, "user_version", 99)
        .unwrap();
    assert!(matches!(
        Db::open(&path),
        Err(Error::NewerSchema { found: 99, .. })
    ));
}

#[test]
fn mesmo_negocio_em_dois_projetos_e_um_so() {
    let db = Db::open_in_memory().unwrap();
    let a = db
        .create_project(&NewProject::new(
            "Padarias Batel",
            "padaria",
            "Batel, Curitiba",
        ))
        .unwrap();
    let b = db
        .create_project(&NewProject::new("Cafés Curitiba", "café", "Curitiba"))
        .unwrap();
    let p = place(
        "123",
        "Padaria Batel",
        "Padaria",
        "R. Tal, 123 - Batel, Curitiba - PR, 80420-090",
    );

    let (l1, novo1) = db
        .save_place(a, &p, Some("https://maps.google.com/?cid=123"), Some(1))
        .unwrap();
    let (l1b, novo1b) = db.save_place(a, &p, None, Some(7)).unwrap();
    let (l2, novo2) = db.save_place(b, &p, None, Some(3)).unwrap();
    assert!(novo1 && !novo1b && novo2);
    assert_eq!(l1, l1b);
    assert_ne!(l1, l2);

    let row = db.lead(l1).unwrap();
    assert_eq!(row.business_id, db.lead(l2).unwrap().business_id);
    assert_eq!(row.neighborhood.as_deref(), Some("Batel"));
    assert_eq!(row.city.as_deref(), Some("Curitiba"));
    assert_eq!(
        row.maps_url.as_deref(),
        Some("https://maps.google.com/?cid=123"),
        "busca pobre não apaga dado"
    );
    assert_eq!(row.stage, "novo");
    let count: i64 = db
        .connection()
        .query_row("SELECT COUNT(*) FROM businesses", [], |r| r.get(0))
        .unwrap();
    assert_eq!(count, 1);
    assert_eq!(
        db.contacts(row.business_id).unwrap().len(),
        1,
        "telefone repetido não duplica"
    );
    assert_eq!(db.project(a).unwrap().leads, 1);
}

#[test]
fn atualiza_negocio_sem_perder_campos() {
    let db = Db::open_in_memory().unwrap();
    let mut b = Business {
        place_key: "cid:9".into(),
        name: "Pet Shop".into(),
        website: Some("https://pet.com.br".into()),
        ..Default::default()
    };
    let id = db.upsert_business(&b).unwrap();
    b.website = None;
    b.rating = Some(4.2);
    assert_eq!(db.upsert_business(&b).unwrap(), id);
    let (site, nota): (Option<String>, Option<f64>) = db
        .connection()
        .query_row(
            "SELECT website, rating FROM businesses WHERE id = ?1",
            [id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    assert_eq!(site.as_deref(), Some("https://pet.com.br"));
    assert_eq!(nota, Some(4.2));
    assert_eq!(
        Business::key_for("", "", "  Pet   Shop ", Some(-25.44112), Some(-49.29)),
        "geo:pet shop@-25.441,-49.290"
    );
}

#[test]
fn busca_sem_acento_e_por_prefixo() {
    let db = Db::open_in_memory().unwrap();
    let p = db
        .create_project(&NewProject::new("Curitiba", "padaria", "Curitiba"))
        .unwrap();
    db.save_place(
        p,
        &place(
            "1",
            "Padaria São José",
            "Padaria",
            "R. A, 1 - Água Verde, Curitiba - PR",
        ),
        None,
        Some(1),
    )
    .unwrap();
    db.save_place(
        p,
        &place(
            "2",
            "Café do Batel",
            "Cafeteria",
            "R. B, 2 - Batel, Curitiba - PR",
        ),
        None,
        Some(2),
    )
    .unwrap();
    db.save_place(
        p,
        &place(
            "3",
            "Açougue Central",
            "Açougue",
            "R. C, 3 - Centro, Curitiba - PR",
        ),
        None,
        Some(3),
    )
    .unwrap();

    let nomes = |q: &str| {
        db.search(q, Some(p))
            .unwrap()
            .into_iter()
            .map(|l| l.name)
            .collect::<Vec<_>>()
    };
    assert_eq!(nomes("sao jose"), ["Padaria São José"]);
    assert_eq!(nomes("acoug"), ["Açougue Central"]);
    assert_eq!(nomes("agua verde"), ["Padaria São José"]);
    assert_eq!(nomes("cafe bat"), ["Café do Batel"]);
    assert!(
        nomes("NEAR(\"x\"").is_empty(),
        "operadores do FTS não quebram a busca"
    );
    assert_eq!(db.search("curitiba", None).unwrap().len(), 3);

    // Renomear reindexa.
    let id = db.leads(p).unwrap()[0].business_id;
    db.connection()
        .execute(
            "UPDATE businesses SET name = 'Panificadora Nova' WHERE id = ?1",
            [id],
        )
        .unwrap();
    assert!(nomes("sao jose").is_empty());
    assert_eq!(nomes("panificadora"), ["Panificadora Nova"]);
}

#[test]
fn funil_historico_e_decisoes() {
    let db = Db::open_in_memory().unwrap();
    let p = db
        .create_project(&NewProject::new("Pets", "pet shop", "Curitiba"))
        .unwrap();
    let (lead, _) = db
        .save_place(
            p,
            &place(
                "5",
                "Pet Feliz",
                "Pet shop",
                "R. D, 5 - Batel, Curitiba - PR",
            ),
            None,
            None,
        )
        .unwrap();

    db.set_stage(lead, "contatado").unwrap();
    db.set_stage(lead, "contatado").unwrap();
    db.set_score(lead, 140, Some("A")).unwrap();
    db.set_tags(
        lead,
        &["vip".into(), " vip ".into(), "banho".into(), "".into()],
    )
    .unwrap();
    db.set_notes(lead, "  Ligar depois das 14h ").unwrap();
    db.record_decision(
        lead,
        "O negócio é do nicho pedido?",
        "sim",
        0.93,
        "d1-2b-q4",
    )
    .unwrap();

    let row = db.lead(lead).unwrap();
    assert_eq!(row.stage, "contatado");
    assert_eq!(row.score, Some(100));
    assert_eq!(row.tier.as_deref(), Some("A"));
    assert_eq!(row.tags, ["banho", "vip"]);
    assert_eq!(row.notes.as_deref(), Some("Ligar depois das 14h"));
    let hist = db.activities(lead).unwrap();
    assert_eq!(hist.len(), 1, "mudar para a mesma etapa não gera histórico");
    assert_eq!(hist[0].body, "novo → contatado");
    let d = &db.decisions(lead).unwrap()[0];
    assert_eq!(
        (d.option.as_str(), d.probability, d.model.as_str()),
        ("sim", 0.93, "d1-2b-q4")
    );

    assert!(
        db.add_contact(
            row.business_id,
            ContactKind::Email,
            " Contato@PetFeliz.com.br ",
            "site"
        )
        .unwrap()
    );
    assert!(
        !db.add_contact(
            row.business_id,
            ContactKind::Email,
            "contato@petfeliz.com.br",
            "site"
        )
        .unwrap()
    );
    assert_eq!(db.lead(lead).unwrap().emails, ["contato@petfeliz.com.br"]);
    assert!(matches!(
        db.set_stage(999, "cliente"),
        Err(Error::NotFound(_))
    ));
}

#[test]
fn coletas_registram_contadores() {
    let db = Db::open_in_memory().unwrap();
    let p = db
        .create_project(&NewProject::new("Coleta", "dentista", "Curitiba"))
        .unwrap();
    let run = db.start_run(p).unwrap();
    assert_eq!(db.project(p).unwrap().status, "coletando");
    let totals = RunTotals {
        places_seen: 120,
        leads_added: 98,
        errors: 2,
    };
    db.finish_run(run, "concluida", totals, Some("grade 4x4"))
        .unwrap();
    let r = &db.runs(p).unwrap()[0];
    assert_eq!(r.totals, totals);
    assert_eq!(r.status, "concluida");
    assert!(r.finished_at.is_some());
    assert_eq!(db.project(p).unwrap().status, "concluida");
}

#[test]
fn agenda_com_resultado() {
    let db = Db::open_in_memory().unwrap();
    let p = db
        .create_project(&NewProject::new("Agenda", "x", "y"))
        .unwrap();
    let (lead, _) = db
        .save_place(
            p,
            &place("7", "Ótica Sol", "Ótica", "R. E, 7 - Centro, Curitiba - PR"),
            None,
            None,
        )
        .unwrap();
    let hora = 3_600_000;
    let ev = db
        .schedule(&NewEvent {
            lead_id: Some(lead),
            kind: "ligacao".into(),
            title: "Apresentar proposta".into(),
            starts_at: 10 * hora,
            ends_at: 10 * hora + 900_000,
            notes: None,
        })
        .unwrap();
    db.schedule(&NewEvent {
        kind: "reuniao".into(),
        title: "Equipe".into(),
        starts_at: 30 * hora,
        ends_at: 31 * hora,
        ..Default::default()
    })
    .unwrap();

    assert_eq!(db.events_between(0, 24 * hora).unwrap().len(), 1);
    assert_eq!(db.events_between(0, 48 * hora).unwrap().len(), 2);
    db.set_outcome(ev, "atendeu").unwrap();
    assert_eq!(
        db.events_between(0, 24 * hora).unwrap()[0]
            .outcome
            .as_deref(),
        Some("atendeu")
    );
    let hist: Vec<String> = db
        .activities(lead)
        .unwrap()
        .into_iter()
        .map(|a| a.kind)
        .collect();
    assert_eq!(hist, ["resultado", "agendado"]);
    db.trash_event(ev).unwrap();
    assert!(db.events_between(0, 24 * hora).unwrap().is_empty());
    db.restore_event(ev).unwrap();
    assert_eq!(db.events_between(0, 24 * hora).unwrap().len(), 1);
}

#[test]
fn lixeira_recupera_e_esvazia() {
    let db = Db::open_in_memory().unwrap();
    let a = db.create_project(&NewProject::new("A", "x", "y")).unwrap();
    let b = db.create_project(&NewProject::new("B", "x", "y")).unwrap();
    let compartilhado = place(
        "10",
        "Loja Comum",
        "Loja",
        "R. F, 10 - Centro, Curitiba - PR",
    );
    let (la, _) = db.save_place(a, &compartilhado, None, None).unwrap();
    let (lb, _) = db.save_place(b, &compartilhado, None, None).unwrap();
    let (so_a, _) = db
        .save_place(
            a,
            &place("11", "Só no A", "Loja", "R. G, 11 - Centro, Curitiba - PR"),
            None,
            None,
        )
        .unwrap();
    db.add_activity(so_a, "nota", "x").unwrap();

    db.trash_lead(lb).unwrap();
    assert!(db.leads(b).unwrap().is_empty());
    db.restore_lead(lb).unwrap();
    assert_eq!(db.leads(b).unwrap().len(), 1);

    db.trash_project(a).unwrap();
    assert_eq!(db.projects().unwrap().len(), 1);
    assert_eq!(db.trash_count().unwrap().projects, 1);
    db.empty_trash().unwrap();

    assert!(matches!(db.project(a), Err(Error::NotFound(_))));
    assert!(matches!(db.lead(la), Err(Error::NotFound(_))));
    assert_eq!(
        db.lead(lb).unwrap().name,
        "Loja Comum",
        "o negócio de B continua"
    );
    let negocios: i64 = db
        .connection()
        .query_row("SELECT COUNT(*) FROM businesses", [], |r| r.get(0))
        .unwrap();
    assert_eq!(negocios, 1, "negócio só do projeto apagado sai junto");
    assert_eq!(db.trash_count().unwrap(), Default::default());
    assert!(db.search("so no a", None).unwrap().is_empty());
}

#[test]
fn backup_mantem_as_ultimas_copias() {
    let dir = tempfile::tempdir().unwrap();
    let db = Db::open(dir.path().join("geoleads.db")).unwrap();
    db.create_project(&NewProject::new("Backup", "x", "y"))
        .unwrap();
    let pasta = dir.path().join("backups");
    for dia in ["2026-12-01", "2026-12-02", "2026-12-03", "2026-12-03"] {
        db.backup(&pasta, dia, 2).unwrap();
    }
    let mut nomes: Vec<String> = std::fs::read_dir(&pasta)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    nomes.sort();
    assert_eq!(nomes, ["geoleads-2026-12-02.db", "geoleads-2026-12-03.db"]);
    let copia = Db::open(pasta.join("geoleads-2026-12-03.db")).unwrap();
    assert_eq!(copia.projects().unwrap()[0].name, "Backup");
}

#[test]
fn modelos_automacoes_e_reagendamento() {
    let db = Db::open_in_memory().unwrap();
    let id = db
        .save_template("Abertura", "whatsapp", "Oi [nome]!")
        .unwrap();
    assert_eq!(
        db.save_template("Abertura", "whatsapp", "Olá [nome]!")
            .unwrap(),
        id,
        "mesmo nome substitui"
    );
    assert_eq!(db.template("Abertura").unwrap().body, "Olá [nome]!");
    assert_eq!(db.templates().unwrap().len(), 1);
    db.delete_template("Abertura").unwrap();
    assert!(matches!(db.template("Abertura"), Err(Error::NotFound(_))));

    let a = db
        .create_automation(
            None,
            "Ligar para novos",
            "{}",
            Some("{\"daily\":\"09:00\"}"),
        )
        .unwrap();
    db.set_automation_enabled(a, false).unwrap();
    db.mark_automation_run(a, 123).unwrap();
    let saved = &db.automations().unwrap()[0];
    assert!(!saved.enabled);
    assert_eq!(saved.last_run_at, Some(123));
    assert!(matches!(
        db.set_automation_enabled(99, true),
        Err(Error::NotFound(_))
    ));

    let ev = db
        .schedule(&NewEvent {
            lead_id: None,
            kind: "ligacao".into(),
            title: "x".into(),
            starts_at: 1000,
            ends_at: 1900,
            notes: None,
        })
        .unwrap();
    db.reschedule_event(ev, 5000).unwrap();
    let e = db.event(ev).unwrap();
    assert_eq!((e.starts_at, e.ends_at), (5000, 5900));
}
