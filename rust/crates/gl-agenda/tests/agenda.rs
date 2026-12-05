//! Ciclo completo no banco: planejar, ligar, registrar resultado, exportar.

use gl_agenda::{CallCandidate, OpenHours, Outcome, WorkWeek, ics, plan_calls, record_outcome};
use gl_core::maps::Place;
use gl_db::{Db, NewEvent, NewProject};
use jiff::civil::{Time, date};

fn lead(db: &Db, project: i64, cid: &str, name: &str) -> i64 {
    let place = Place {
        cid: cid.into(),
        feature_id: format!("0x1:{cid}"),
        name: name.into(),
        ..Default::default()
    };
    db.save_place(project, &place, None, None).unwrap().0
}

#[test]
fn planeja_liga_e_reagenda() {
    let db = Db::open_in_memory().unwrap();
    let p = db
        .create_project(&NewProject::new("Padarias", "padaria", "Curitiba - PR"))
        .unwrap();
    let a = lead(&db, p, "1", "Padaria A");
    let b = lead(&db, p, "2", "Padaria B");
    let week = WorkWeek::default();
    let monday = date(2026, 12, 7);

    let cands: Vec<CallCandidate> = [(a, 80), (b, 40)]
        .iter()
        .map(|(id, prio)| CallCandidate {
            lead_id: *id,
            name: db.lead(*id).unwrap().name,
            priority: *prio,
            hours: OpenHours::unknown(),
        })
        .collect();
    let plan = plan_calls(&week, &cands, monday, 5, &[]).unwrap();
    let mut ids = Vec::new();
    for p in &plan {
        ids.push(
            db.schedule(&NewEvent {
                lead_id: Some(p.lead_id),
                kind: "ligacao".into(),
                title: p.title.clone(),
                starts_at: p.starts_at,
                ends_at: p.ends_at,
                notes: None,
            })
            .unwrap(),
        );
    }

    // A não atende: volta no dia seguinte à tarde e já conta como contatado.
    let step = record_outcome(&db, ids[0], Outcome::NoAnswer, &week, None).unwrap();
    assert_eq!(step.stage.as_deref(), Some("contatado"));
    let retry = db.events_for_lead(a).unwrap();
    assert_eq!(retry.len(), 2);
    let when = week.local(retry[1].starts_at).unwrap();
    assert_eq!(
        (when.date(), when.time()),
        (date(2026, 12, 8), Time::new(15, 0, 0, 0).unwrap())
    );
    assert_eq!(retry[1].title, "Nova tentativa: Padaria A");

    // Na segunda tentativa marca reunião.
    let step = record_outcome(&db, retry[1].id, Outcome::MeetingBooked, &week, None).unwrap();
    assert_eq!(step.stage.as_deref(), Some("reuniao"));
    assert_eq!(db.lead(a).unwrap().stage, "reuniao");

    // B sem interesse: descartado, sem retorno.
    record_outcome(&db, ids[1], Outcome::NotInterested, &week, None).unwrap();
    assert_eq!(db.lead(b).unwrap().stage, "descartado");
    assert_eq!(db.events_for_lead(b).unwrap().len(), 1);

    let hist: Vec<String> = db
        .activities(a)
        .unwrap()
        .iter()
        .map(|x| x.body.clone())
        .collect();
    assert!(hist.iter().any(|h| h == "não atendeu"), "{hist:?}");

    let all = db.events_between(0, i64::MAX).unwrap();
    let cal = ics::calendar("Semana", &all, 0);
    assert_eq!(cal.matches("BEGIN:VEVENT").count(), 3);
    assert!(cal.contains("Resultado: reunião marcada"));
}
