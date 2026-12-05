//! Planejamento da semana de ligações.

use jiff::civil::{Date, Time, Weekday};
use jiff::tz::TimeZone;
use jiff::{Span, Timestamp};
use serde::{Deserialize, Serialize};

use crate::hours::OpenHours;

/// Expediente do vendedor.
#[derive(Debug, Clone)]
pub struct WorkWeek {
    pub tz: TimeZone,
    pub days: Vec<Weekday>,
    /// Blocos de trabalho no dia (ex.: 9h–12h e 14h–18h).
    pub blocks: Vec<(Time, Time)>,
    pub call_minutes: i64,
    /// Respiro entre uma ligação e outra.
    pub gap_minutes: i64,
    pub max_calls_per_day: usize,
}

impl Default for WorkWeek {
    fn default() -> Self {
        use Weekday::*;
        let t = |h| Time::new(h, 0, 0, 0).unwrap();
        Self {
            tz: crate::brasilia(),
            days: vec![Monday, Tuesday, Wednesday, Thursday, Friday],
            blocks: vec![(t(9), t(12)), (t(14), t(18))],
            call_minutes: 15,
            gap_minutes: 5,
            max_calls_per_day: 20,
        }
    }
}

impl WorkWeek {
    pub fn works_on(&self, day: Weekday) -> bool {
        self.days.contains(&day)
    }

    /// Próximo dia de trabalho depois de `date`.
    pub fn next_work_day(&self, date: Date) -> Date {
        let mut d = date;
        for _ in 0..14 {
            d = d.tomorrow().unwrap_or(d);
            if self.works_on(d.weekday()) {
                return d;
            }
        }
        d
    }

    pub fn to_ms(&self, date: Date, time: Time) -> crate::Result<i64> {
        Ok(date
            .to_datetime(time)
            .to_zoned_datetime(self.tz.clone())?
            .timestamp()
            .as_millisecond())
    }

    pub fn local(&self, ms: i64) -> crate::Result<jiff::civil::DateTime> {
        Ok(Timestamp::from_millisecond(ms)?
            .to_zoned_datetime(self.tz.clone())
            .datetime())
    }
}

/// Lead para ligar.
#[derive(Debug, Clone)]
pub struct CallCandidate {
    pub lead_id: i64,
    pub name: String,
    /// Maior primeiro.
    pub priority: i64,
    pub hours: OpenHours,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Planned {
    pub lead_id: i64,
    pub title: String,
    pub starts_at: i64,
    pub ends_at: i64,
}

/// Encaixa as ligações nos horários livres a partir de `from` (dia incluído), por prioridade,
/// só quando a empresa está aberta. `busy` são compromissos já marcados (ms UTC).
/// Leads que não couberem nos `days` dias ficam de fora.
pub fn plan_calls(
    week: &WorkWeek,
    candidates: &[CallCandidate],
    from: Date,
    days: usize,
    busy: &[(i64, i64)],
) -> crate::Result<Vec<Planned>> {
    let mut order: Vec<&CallCandidate> = candidates.iter().collect();
    order.sort_by(|a, b| b.priority.cmp(&a.priority).then(a.lead_id.cmp(&b.lead_id)));
    let mut taken: Vec<(i64, i64)> = busy.to_vec();
    let mut per_day: Vec<usize> = vec![0; days];
    let mut out = Vec::new();
    let step = Span::new().minutes(week.call_minutes + week.gap_minutes);
    let call = Span::new().minutes(week.call_minutes);

    'lead: for c in order {
        let mut date = from;
        for (d, count) in per_day.iter_mut().enumerate() {
            if d > 0 {
                date = date.tomorrow()?;
            }
            if !week.works_on(date.weekday()) || *count >= week.max_calls_per_day {
                continue;
            }
            for (block_start, block_end) in &week.blocks {
                let mut t = *block_start;
                loop {
                    let end = t.checked_add(call)?;
                    if end > *block_end || end < t {
                        break;
                    }
                    let (s_ms, e_ms) = (week.to_ms(date, t)?, week.to_ms(date, end)?);
                    let free = !taken.iter().any(|(a, b)| s_ms < *b && *a < e_ms);
                    if free && c.hours.covers(date.weekday(), t, end) {
                        taken.push((s_ms, e_ms));
                        *count += 1;
                        out.push(Planned {
                            lead_id: c.lead_id,
                            title: format!("Ligar para {}", c.name.trim()),
                            starts_at: s_ms,
                            ends_at: e_ms,
                        });
                        continue 'lead;
                    }
                    match t.checked_add(step) {
                        Ok(n) if n > t => t = n,
                        _ => break,
                    }
                }
            }
        }
    }
    out.sort_by_key(|p| p.starts_at);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use gl_core::maps::OpeningDay;
    use jiff::civil::date;

    fn cand(id: i64, priority: i64, hours: OpenHours) -> CallCandidate {
        CallCandidate {
            lead_id: id,
            name: format!("Lead {id}"),
            priority,
            hours,
        }
    }

    #[test]
    fn encaixa_por_prioridade_e_horario() {
        let week = WorkWeek {
            max_calls_per_day: 3,
            ..Default::default()
        };
        // 2026-12-07 é segunda-feira.
        let monday = date(2026, 12, 7);
        let so_tarde = OpenHours::from_maps(&[OpeningDay {
            day: "segunda-feira".into(),
            intervals: vec!["14:00–18:00".into()],
            ..Default::default()
        }]);
        let busy = vec![(
            week.to_ms(monday, Time::new(9, 0, 0, 0).unwrap()).unwrap(),
            week.to_ms(monday, Time::new(9, 30, 0, 0).unwrap()).unwrap(),
        )];
        let plan = plan_calls(
            &week,
            &[
                cand(1, 10, OpenHours::unknown()),
                cand(2, 90, OpenHours::unknown()),
                cand(3, 50, so_tarde),
                cand(4, 5, OpenHours::unknown()),
                cand(5, 1, OpenHours::unknown()),
            ],
            monday,
            5,
            &busy,
        )
        .unwrap();
        let at = |id: i64| {
            week.local(plan.iter().find(|p| p.lead_id == id).unwrap().starts_at)
                .unwrap()
        };
        assert_eq!(
            at(2).time(),
            Time::new(9, 40, 0, 0).unwrap(),
            "maior prioridade no primeiro horário livre"
        );
        assert_eq!(
            at(3).time(),
            Time::new(14, 0, 0, 0).unwrap(),
            "só abre à tarde"
        );
        assert_eq!(at(1).time(), Time::new(10, 0, 0, 0).unwrap());
        assert_eq!(at(4).date(), date(2026, 12, 8), "limite de 3 por dia");
        assert_eq!(plan.len(), 5);
        assert_eq!(plan[0].title, "Ligar para Lead 2");
        assert_eq!(plan[0].ends_at - plan[0].starts_at, 15 * 60_000);
        // Sábado e domingo ficam de fora.
        let sat = plan_calls(
            &week,
            &[cand(9, 1, OpenHours::unknown())],
            date(2026, 12, 12),
            2,
            &[],
        )
        .unwrap();
        assert!(sat.is_empty());
        assert_eq!(week.next_work_day(date(2026, 12, 11)), date(2026, 12, 14));
    }
}
