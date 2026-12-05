//! Resultado da ligação e o próximo passo (etapa do funil e retorno agendado).

use gl_db::{Db, EventId, NewEvent};
use jiff::civil::Time;
use serde::{Deserialize, Serialize};

use crate::week::WorkWeek;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Outcome {
    /// Falou com o responsável e houve interesse.
    Interested,
    /// Falou, mas pediu para ligar outro dia.
    CallBack,
    NoAnswer,
    NotInterested,
    MeetingBooked,
    WrongNumber,
    /// Fechou negócio.
    Won,
}

impl Outcome {
    pub const ALL: [Outcome; 7] = [
        Self::Interested,
        Self::CallBack,
        Self::NoAnswer,
        Self::NotInterested,
        Self::MeetingBooked,
        Self::WrongNumber,
        Self::Won,
    ];

    /// Como fica gravado no banco e aparece na tela.
    pub fn label(self) -> &'static str {
        match self {
            Self::Interested => "interessado",
            Self::CallBack => "ligar depois",
            Self::NoAnswer => "não atendeu",
            Self::NotInterested => "sem interesse",
            Self::MeetingBooked => "reunião marcada",
            Self::WrongNumber => "número errado",
            Self::Won => "fechou",
        }
    }

    pub fn from_label(label: &str) -> Option<Self> {
        let k = gl_core::text::key(label);
        Self::ALL
            .into_iter()
            .find(|o| gl_core::text::key(o.label()) == k)
    }
}

/// O que fazer depois da ligação.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NextStep {
    /// Nova etapa do funil (nunca volta uma etapa já alcançada, exceto descarte).
    pub stage: Option<String>,
    /// Retorno agendado (ms UTC).
    pub follow_up: Option<i64>,
    pub follow_up_title: Option<String>,
    pub note: String,
}

/// Tentativas sem resposta antes de desistir.
pub const MAX_NO_ANSWER: usize = 3;

const RANK: [&str; 6] = [
    "novo",
    "contatado",
    "respondeu",
    "reuniao",
    "cliente",
    "descartado",
];

fn advance(current: &str, to: &str) -> Option<String> {
    let pos = |s: &str| RANK.iter().position(|r| *r == s);
    match (pos(current), pos(to)) {
        (_, Some(5)) if current != "cliente" && current != "descartado" => Some(to.into()),
        (Some(c), Some(t)) if t > c && t < 5 => Some(to.into()),
        (None, Some(t)) if t < 5 => Some(to.into()),
        _ => None,
    }
}

/// Decide o próximo passo sem tocar no banco. `no_answer_so_far` conta as tentativas sem
/// resposta anteriores a esta.
pub fn next_step(
    outcome: Outcome,
    stage: &str,
    no_answer_so_far: usize,
    call_at: i64,
    week: &WorkWeek,
    call_back_at: Option<i64>,
) -> crate::Result<NextStep> {
    let local = week.local(call_at)?;
    let next_day = week.next_work_day(local.date());
    // Sem resposta de manhã, tenta à tarde (e vice-versa): pega outro turno de quem atende.
    let other_period = if local.hour() < 13 {
        Time::new(15, 0, 0, 0)?
    } else {
        Time::new(10, 0, 0, 0)?
    };
    let in_days = |days: usize| -> crate::Result<i64> {
        let mut d = local.date();
        for _ in 0..days {
            d = week.next_work_day(d);
        }
        week.to_ms(d, Time::new(10, 0, 0, 0)?)
    };
    let mk = |to: Option<&str>, follow: Option<i64>, title: Option<&str>, note: String| NextStep {
        stage: to.and_then(|s| advance(stage, s)),
        follow_up: follow,
        follow_up_title: title.map(str::to_string),
        note,
    };
    Ok(match outcome {
        Outcome::NoAnswer if no_answer_so_far + 1 >= MAX_NO_ANSWER => mk(
            None,
            None,
            None,
            format!(
                "{} tentativas sem resposta: vale tentar WhatsApp ou e-mail",
                no_answer_so_far + 1
            ),
        ),
        Outcome::NoAnswer => mk(
            None,
            Some(week.to_ms(next_day, other_period)?),
            Some("Nova tentativa"),
            format!("tentativa {} de {MAX_NO_ANSWER}", no_answer_so_far + 1),
        ),
        Outcome::CallBack => mk(
            Some("contatado"),
            Some(call_back_at.unwrap_or(in_days(2)?)),
            Some("Retornar ligação"),
            "pediu para ligar depois".into(),
        ),
        Outcome::Interested => mk(
            Some("respondeu"),
            Some(in_days(2)?),
            Some("Acompanhar interesse"),
            "mandar proposta e retomar em 2 dias úteis".into(),
        ),
        Outcome::MeetingBooked => mk(Some("reuniao"), None, None, "reunião marcada".into()),
        Outcome::Won => mk(Some("cliente"), None, None, "virou cliente".into()),
        Outcome::NotInterested => mk(Some("descartado"), None, None, "sem interesse".into()),
        Outcome::WrongNumber => mk(
            None,
            None,
            None,
            "número errado: procurar outro contato".into(),
        ),
    })
}

/// Grava o resultado da ligação, move o lead no funil e agenda o retorno.
pub fn record_outcome(
    db: &Db,
    event: EventId,
    outcome: Outcome,
    week: &WorkWeek,
    call_back_at: Option<i64>,
) -> crate::Result<NextStep> {
    let ev = db.event(event)?;
    db.set_outcome(event, outcome.label())?;
    let Some(lead) = ev.lead_id else {
        return next_step(outcome, "novo", 0, ev.starts_at, week, call_back_at);
    };
    let no_answer = db
        .events_for_lead(lead)?
        .iter()
        .filter(|e| e.id != event && e.outcome.as_deref() == Some(Outcome::NoAnswer.label()))
        .count();
    let stage = db.lead(lead)?.stage;
    // A primeira ligação feita já conta como contato.
    let mut step = next_step(outcome, &stage, no_answer, ev.starts_at, week, call_back_at)?;
    if step.stage.is_none() && outcome != Outcome::WrongNumber {
        step.stage = advance(&stage, "contatado");
    }
    if let Some(to) = &step.stage {
        db.set_stage(lead, to)?;
    }
    if let (Some(at), Some(title)) = (step.follow_up, &step.follow_up_title) {
        let duration = (ev.ends_at - ev.starts_at).max(week.call_minutes * 60_000);
        let name = ev.title.strip_prefix("Ligar para ").unwrap_or(&ev.title);
        db.schedule(&NewEvent {
            lead_id: Some(lead),
            kind: ev.kind.clone(),
            title: format!("{title}: {name}"),
            starts_at: at,
            ends_at: at + duration,
            notes: Some(step.note.clone()),
        })?;
    }
    Ok(step)
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::date;

    #[test]
    fn funil_so_avanca() {
        assert_eq!(advance("novo", "respondeu").as_deref(), Some("respondeu"));
        assert_eq!(advance("reuniao", "contatado"), None);
        assert_eq!(advance("cliente", "descartado"), None);
        assert_eq!(
            advance("respondeu", "descartado").as_deref(),
            Some("descartado")
        );
        assert_eq!(Outcome::from_label("Nao Atendeu"), Some(Outcome::NoAnswer));
    }

    #[test]
    fn sem_resposta_tenta_no_outro_turno() {
        let week = WorkWeek::default();
        // Sexta de manhã: tenta segunda às 15h.
        let call = week
            .to_ms(date(2026, 12, 11), Time::new(9, 40, 0, 0).unwrap())
            .unwrap();
        let s = next_step(Outcome::NoAnswer, "novo", 0, call, &week, None).unwrap();
        let when = week.local(s.follow_up.unwrap()).unwrap();
        assert_eq!((when.date(), when.hour()), (date(2026, 12, 14), 15));
        let s = next_step(Outcome::NoAnswer, "novo", 2, call, &week, None).unwrap();
        assert!(s.follow_up.is_none(), "terceira tentativa encerra");
    }
}
