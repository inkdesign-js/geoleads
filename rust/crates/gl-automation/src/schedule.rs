//! Horários recorrentes, guardados em JSON legível (`{"weekly":{"days":["seg","qua"],"at":"09:00"}}`).

use jiff::civil::{Date, Time, Weekday};
use jiff::tz::TimeZone;
use jiff::{Span, Timestamp};
use serde::{Deserialize, Serialize};

/// Hora do dia "HH:MM".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Clock {
    pub hour: i8,
    pub minute: i8,
}

impl Clock {
    pub fn new(hour: i8, minute: i8) -> Self {
        Self { hour, minute }
    }

    fn time(self) -> Time {
        Time::new(self.hour, self.minute, 0, 0).unwrap_or(Time::midnight())
    }
}

impl TryFrom<String> for Clock {
    type Error = String;
    fn try_from(s: String) -> Result<Self, String> {
        let (h, m) = s
            .trim()
            .split_once(':')
            .ok_or_else(|| format!("hora inválida: {s}"))?;
        let (h, m): (i8, i8) = (
            h.parse().map_err(|_| s.clone())?,
            m.parse().map_err(|_| s.clone())?,
        );
        if !(0..24).contains(&h) || !(0..60).contains(&m) {
            return Err(format!("hora inválida: {s}"));
        }
        Ok(Self { hour: h, minute: m })
    }
}

impl From<Clock> for String {
    fn from(c: Clock) -> String {
        format!("{:02}:{:02}", c.hour, c.minute)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Schedule {
    Daily {
        at: Clock,
    },
    /// Dias com as abreviações "seg", "ter", "qua", "qui", "sex", "sab", "dom".
    Weekly {
        days: Vec<String>,
        at: Clock,
    },
    /// Dia do mês (1–31; meses curtos usam o último dia).
    Monthly {
        day: i8,
        at: Clock,
    },
    /// A cada N horas (1–168).
    Every {
        hours: u32,
    },
}

const DAYS: [(&str, Weekday, &str); 7] = [
    ("seg", Weekday::Monday, "segunda"),
    ("ter", Weekday::Tuesday, "terça"),
    ("qua", Weekday::Wednesday, "quarta"),
    ("qui", Weekday::Thursday, "quinta"),
    ("sex", Weekday::Friday, "sexta"),
    ("sab", Weekday::Saturday, "sábado"),
    ("dom", Weekday::Sunday, "domingo"),
];

fn weekday(abbr: &str) -> Option<Weekday> {
    let k = gl_core::text::key(abbr);
    DAYS.iter()
        .find(|(a, _, _)| k.starts_with(a))
        .map(|(_, w, _)| *w)
}

impl Schedule {
    pub fn validate(&self) -> Result<(), String> {
        match self {
            Self::Weekly { days, .. }
                if days.is_empty() || days.iter().any(|d| weekday(d).is_none()) =>
            {
                Err("escolha ao menos um dia válido".into())
            }
            Self::Monthly { day, .. } if !(1..=31).contains(day) => {
                Err("dia do mês entre 1 e 31".into())
            }
            Self::Every { hours } if !(1..=168).contains(hours) => {
                Err("intervalo entre 1 e 168 horas".into())
            }
            _ => Ok(()),
        }
    }

    /// Frase para a tela: "Toda segunda e quarta às 09:00".
    pub fn describe(&self) -> String {
        match self {
            Self::Daily { at } => format!("Todo dia às {}", String::from(*at)),
            Self::Weekly { days, at } => {
                let names: Vec<&str> = DAYS
                    .iter()
                    .filter(|(_, w, _)| days.iter().any(|d| weekday(d) == Some(*w)))
                    .map(|(_, _, n)| *n)
                    .collect();
                let list = match names.as_slice() {
                    [] => String::new(),
                    [one] => one.to_string(),
                    [init @ .., last] => format!("{} e {last}", init.join(", ")),
                };
                let toda = if names
                    .first()
                    .is_some_and(|n| *n == "sábado" || *n == "domingo")
                {
                    "Todo"
                } else {
                    "Toda"
                };
                format!("{toda} {list} às {}", String::from(*at))
            }
            Self::Monthly { day, at } => format!("Todo dia {day} do mês às {}", String::from(*at)),
            Self::Every { hours: 1 } => "A cada hora".into(),
            Self::Every { hours } => format!("A cada {hours} horas"),
        }
    }

    /// Próxima execução estritamente depois de `after_ms`, no fuso `tz`.
    pub fn next_after(&self, after_ms: i64, tz: &TimeZone) -> crate::Result<i64> {
        let after = Timestamp::from_millisecond(after_ms)?;
        if let Self::Every { hours } = self {
            return Ok(after_ms + i64::from(*hours) * 3_600_000);
        }
        let local = after.to_zoned_datetime(tz.clone());
        let mut day = local.date();
        for _ in 0..800 {
            if let Some(t) = self.time_on(day) {
                let ms = day
                    .to_datetime(t)
                    .to_zoned_datetime(tz.clone())?
                    .timestamp()
                    .as_millisecond();
                if ms > after_ms {
                    return Ok(ms);
                }
            }
            day = day.tomorrow()?;
        }
        Err(crate::Error::Invalid(format!(
            "sem próxima execução para {}",
            self.describe()
        )))
    }

    fn time_on(&self, day: Date) -> Option<Time> {
        match self {
            Self::Daily { at } => Some(at.time()),
            Self::Weekly { days, at } => days
                .iter()
                .any(|d| weekday(d) == Some(day.weekday()))
                .then(|| at.time()),
            Self::Monthly { day: d, at } => {
                let last = day.last_of_month().day();
                (day.day() == (*d).min(last)).then(|| at.time())
            }
            Self::Every { .. } => None,
        }
    }

    /// Deve rodar agora? `since_ms` é a última execução (ou a criação, se nunca rodou).
    /// Execuções perdidas com o app fechado viram uma só.
    pub fn is_due(&self, since_ms: i64, now_ms: i64, tz: &TimeZone) -> crate::Result<bool> {
        Ok(self.next_after(since_ms, tz)? <= now_ms)
    }
}

/// Atalho para os testes e a interface: soma dias de calendário.
pub fn add_days(ms: i64, days: i64) -> i64 {
    Timestamp::from_millisecond(ms)
        .and_then(|t| t.checked_add(Span::new().hours(24 * days)))
        .map_or(ms, |t| t.as_millisecond())
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::date;

    fn tz() -> TimeZone {
        gl_agenda::brasilia()
    }

    fn ms(d: Date, h: i8, m: i8) -> i64 {
        d.to_datetime(Time::new(h, m, 0, 0).unwrap())
            .to_zoned_datetime(tz())
            .unwrap()
            .timestamp()
            .as_millisecond()
    }

    #[test]
    fn proximas_execucoes() {
        let mon_10 = ms(date(2026, 12, 7), 10, 0);
        let weekly: Schedule =
            serde_json::from_str(r#"{"weekly":{"days":["seg","Quarta"],"at":"09:00"}}"#).unwrap();
        assert_eq!(
            weekly.next_after(mon_10, &tz()).unwrap(),
            ms(date(2026, 12, 9), 9, 0)
        );
        assert_eq!(weekly.describe(), "Toda segunda e quarta às 09:00");
        let daily = Schedule::Daily {
            at: Clock::new(8, 30),
        };
        assert_eq!(
            daily.next_after(mon_10, &tz()).unwrap(),
            ms(date(2026, 12, 8), 8, 30)
        );
        let monthly = Schedule::Monthly {
            day: 31,
            at: Clock::new(7, 0),
        };
        assert_eq!(
            monthly
                .next_after(ms(date(2027, 2, 1), 0, 0), &tz())
                .unwrap(),
            ms(date(2027, 2, 28), 7, 0)
        );
        assert_eq!(
            Schedule::Every { hours: 6 }
                .next_after(mon_10, &tz())
                .unwrap(),
            mon_10 + 6 * 3_600_000
        );
        assert!(
            daily
                .is_due(ms(date(2026, 12, 1), 9, 0), mon_10, &tz())
                .unwrap(),
            "perdida conta uma vez"
        );
        assert!(
            !daily
                .is_due(ms(date(2026, 12, 7), 8, 30), mon_10, &tz())
                .unwrap()
        );
        assert_eq!(
            serde_json::to_string(&daily).unwrap(),
            r#"{"daily":{"at":"08:30"}}"#
        );
        assert!(serde_json::from_str::<Schedule>(r#"{"daily":{"at":"25:00"}}"#).is_err());
        assert!(
            Schedule::Weekly {
                days: vec!["xyz".into()],
                at: Clock::new(9, 0)
            }
            .validate()
            .is_err()
        );
    }
}
