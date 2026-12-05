//! Horário de funcionamento da empresa, a partir do que o Maps mostra.

use gl_core::maps::OpeningDay;
use jiff::civil::{Time, Weekday};

/// Intervalos abertos por dia da semana (índice 0 = segunda).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OpenHours {
    days: [Vec<(Time, Time)>; 7],
    known: bool,
}

const NAMES: [&str; 7] = [
    "segunda", "terca", "quarta", "quinta", "sexta", "sabado", "domingo",
];

fn index_of(day: &OpeningDay) -> Option<usize> {
    let key = gl_core::text::key(&day.day);
    NAMES.iter().position(|n| key.starts_with(n)).or_else(|| {
        let en = [
            "monday",
            "tuesday",
            "wednesday",
            "thursday",
            "friday",
            "saturday",
            "sunday",
        ];
        en.iter().position(|n| key.starts_with(n))
    })
}

/// "06:30–20:30", "8h às 18h", "8:00-12:00" → (início, fim). Fim 00:00 vira 23:59.
pub fn parse_interval(text: &str) -> Option<(Time, Time)> {
    let t = text
        .to_lowercase()
        .replace(['–', '—'], "-")
        .replace(" às ", "-")
        .replace(" as ", "-")
        .replace(" a ", "-");
    let (a, b) = t.split_once('-')?;
    let parse = |s: &str| -> Option<Time> {
        let s = s.trim().trim_end_matches('h');
        let (h, m) = match s.split_once([':', 'h']) {
            Some((h, m)) => (
                h.trim().parse::<i8>().ok()?,
                if m.trim().is_empty() {
                    0
                } else {
                    m.trim().parse::<i8>().ok()?
                },
            ),
            None => (s.parse::<i8>().ok()?, 0),
        };
        Time::new(h % 24, m, 0, 0).ok()
    };
    let (start, mut end) = (parse(a)?, parse(b)?);
    if end == Time::midnight() {
        end = Time::new(23, 59, 0, 0).ok()?;
    }
    Some((start, end))
}

impl OpenHours {
    /// Sem horário no Maps: considera aberto em todo o expediente.
    pub fn unknown() -> Self {
        Self::default()
    }

    pub fn from_maps(days: &[OpeningDay]) -> Self {
        let mut h = Self::default();
        for d in days {
            let Some(i) = index_of(d) else { continue };
            h.known = true;
            if d.open_24_hours {
                h.days[i] = vec![(Time::midnight(), Time::new(23, 59, 59, 0).unwrap())];
            } else if !d.closed {
                h.days[i] = d
                    .intervals
                    .iter()
                    .filter_map(|t| parse_interval(t))
                    .collect();
            }
        }
        h
    }

    pub fn is_known(&self) -> bool {
        self.known
    }

    /// A empresa está aberta durante todo o intervalo `[start, end)` desse dia?
    pub fn covers(&self, day: Weekday, start: Time, end: Time) -> bool {
        if !self.known {
            return true;
        }
        let i = day.to_monday_zero_offset() as usize;
        self.days[i].iter().any(|(a, b)| *a <= start && end <= *b)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(name: &str, intervals: &[&str]) -> OpeningDay {
        OpeningDay {
            day: name.into(),
            intervals: intervals.iter().map(|s| s.to_string()).collect(),
            closed: intervals.is_empty(),
            ..Default::default()
        }
    }

    #[test]
    fn le_horarios_do_maps() {
        let t = |h, m| Time::new(h, m, 0, 0).unwrap();
        assert_eq!(parse_interval("06:30–20:30"), Some((t(6, 30), t(20, 30))));
        assert_eq!(parse_interval("8h às 18h"), Some((t(8, 0), t(18, 0))));
        assert_eq!(parse_interval("18:00–00:00"), Some((t(18, 0), t(23, 59))));
        assert_eq!(parse_interval("Fechado"), None);

        let h = OpenHours::from_maps(&[
            day("segunda-feira", &["08:00–12:00", "13:30–18:00"]),
            day("terça-feira", &["08:00–18:00"]),
            day("domingo", &[]),
        ]);
        assert!(h.covers(Weekday::Monday, t(9, 0), t(9, 15)));
        assert!(!h.covers(Weekday::Monday, t(12, 0), t(12, 15)), "almoço");
        assert!(h.covers(Weekday::Tuesday, t(12, 0), t(12, 15)));
        assert!(!h.covers(Weekday::Sunday, t(9, 0), t(9, 15)));
        assert!(
            !h.covers(Weekday::Wednesday, t(9, 0), t(9, 15)),
            "dia sem horário quando os outros têm"
        );
        assert!(OpenHours::unknown().covers(Weekday::Sunday, t(3, 0), t(4, 0)));
    }
}
