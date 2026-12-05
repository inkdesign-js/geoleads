//! Regras rodando num banco real (em memória).

use gl_agenda::WorkWeek;
use gl_automation::rule::{Context, Effect, Rule, Trigger, run_for_lead, run_scheduled};
use gl_automation::{Schedule, Sender};
use gl_core::maps::Place;
use gl_db::{Db, NewProject};
use jiff::civil::{Time, date};

fn place(cid: &str, name: &str, website: Option<&str>, rating: f64, phone: &str) -> Place {
    Place {
        cid: cid.into(),
        feature_id: format!("0x1:{cid}"),
        name: name.into(),
        categories: vec!["Clínica odontológica".into()],
        city: Some("Curitiba".into()),
        district: Some("Batel".into()),
        website: website.map(str::to_string),
        rating: Some(rating),
        review_count: Some(120),
        phone: Some(phone.into()),
        ..Default::default()
    }
}

#[test]
fn lead_novo_sem_site_ganha_etiqueta_ligacao_e_mensagem() {
    let db = Db::open_in_memory().unwrap();
    let p = db
        .create_project(&NewProject::new("Dentistas", "dentista", "Curitiba - PR"))
        .unwrap();
    let (sem_site, _) = db
        .save_place(
            p,
            &place(
                "1",
                "Sorriso Batel - Odontologia",
                None,
                4.8,
                "(41) 99812-3076",
            ),
            None,
            None,
        )
        .unwrap();
    let (com_site, _) = db
        .save_place(
            p,
            &place(
                "2",
                "Dente Feliz",
                Some("https://dentefeliz.com.br"),
                4.9,
                "(41) 3022-4567",
            ),
            None,
            None,
        )
        .unwrap();
    db.save_template("Abertura", "whatsapp", "[saudacao]! Aqui é [meu_nome], da [minha_empresa]. Vi a [nome] no Maps com nota [nota]. Vocês têm site?").unwrap();

    let rule = Rule::from_json(
        r#"{"trigger":"lead_collected",
            "conditions":[{"has_website":false},{"min_rating":4.5},{"category_contains":"odonto"}],
            "actions":[{"add_tag":"sem site"},{"schedule_call":{"after_work_days":1}},{"prepare_message":{"template":"Abertura"}}]}"#,
    )
    .unwrap();
    assert!(rule.fires_on(&Trigger::LeadCollected));

    let week = WorkWeek::default();
    let now = week
        .to_ms(date(2026, 12, 7), Time::new(16, 0, 0, 0).unwrap())
        .unwrap();
    let sender = Sender {
        name: "Ana".into(),
        company: "Studio Exemplo".into(),
    };
    let ctx = Context {
        db: &db,
        week: &week,
        sender: &sender,
        now_ms: now,
        name: "Sem site",
    };

    let fx = run_for_lead(&rule, sem_site, &ctx).unwrap();
    assert_eq!(fx.len(), 3, "{fx:?}");
    assert!(matches!(&fx[0], Effect::Tagged { tag, .. } if tag == "sem site"));
    let Effect::CallScheduled { starts_at, .. } = &fx[1] else {
        panic!("{fx:?}")
    };
    let when = week.local(*starts_at).unwrap();
    assert_eq!(
        (when.date(), when.time()),
        (date(2026, 12, 8), Time::new(9, 0, 0, 0).unwrap())
    );
    let Effect::MessageReady {
        text,
        link,
        missing,
        ..
    } = &fx[2]
    else {
        panic!("{fx:?}")
    };
    assert_eq!(
        text,
        "Boa tarde! Aqui é Ana, da Studio Exemplo. Vi a Sorriso Batel no Maps com nota 4,8. Vocês têm site?"
    );
    assert!(
        link.as_deref()
            .unwrap()
            .starts_with("https://wa.me/5541998123076?text=Boa%20tarde")
    );
    assert!(missing.is_empty());
    assert_eq!(db.lead(sem_site).unwrap().tags, ["sem site"]);
    assert!(
        db.activities(sem_site)
            .unwrap()
            .iter()
            .any(|a| a.kind == "automacao")
    );

    // Rodar de novo não duplica etiqueta nem ligação.
    let again = run_for_lead(&rule, sem_site, &ctx).unwrap();
    assert!(
        again
            .iter()
            .all(|e| matches!(e, Effect::Skipped { .. } | Effect::MessageReady { .. })),
        "{again:?}"
    );
    assert_eq!(db.events_for_lead(sem_site).unwrap().len(), 1);

    // Com site: a regra não se aplica.
    assert!(run_for_lead(&rule, com_site, &ctx).unwrap().is_empty());
}

#[test]
fn rotina_agendada_coleta_e_move_funil() {
    let db = Db::open_in_memory().unwrap();
    let p = db
        .create_project(&NewProject::new("Dentistas", "dentista", "Curitiba - PR"))
        .unwrap();
    for i in 0..5 {
        db.save_place(
            p,
            &place(
                &i.to_string(),
                &format!("Clínica {i}"),
                None,
                4.0 + i as f64 * 0.2,
                "(41) 3022-4567",
            ),
            None,
            None,
        )
        .unwrap();
    }
    let rule = Rule::from_json(
        r#"{"trigger":"scheduled","limit":2,"conditions":[{"stage_is":"novo"},{"min_rating":4.3}],
            "actions":[{"collect":{"keyword":"dentista","location":"Batel, Curitiba - PR","max_places":50}},{"set_stage":"contatado"}]}"#,
    )
    .unwrap();
    let week = WorkWeek::default();
    let sender = Sender::default();
    let ctx = Context {
        db: &db,
        week: &week,
        sender: &sender,
        now_ms: 0,
        name: "Segunda cedo",
    };
    let fx = run_scheduled(&rule, Some(p), &ctx).unwrap();
    assert!(matches!(
        &fx[0],
        Effect::CollectRequested { max_places: 50, .. }
    ));
    assert_eq!(
        fx.iter()
            .filter(|e| matches!(e, Effect::StageChanged { .. }))
            .count(),
        2,
        "respeita o limite"
    );

    let sched: Schedule =
        serde_json::from_str(r#"{"weekly":{"days":["seg"],"at":"07:30"}}"#).unwrap();
    let id = db
        .create_automation(
            Some(p),
            "Segunda cedo",
            &rule.to_json(),
            Some(&serde_json::to_string(&sched).unwrap()),
        )
        .unwrap();
    let saved = &db.automations().unwrap()[0];
    assert_eq!(saved.id, id);
    assert_eq!(Rule::from_json(&saved.rule).unwrap(), rule);
}
