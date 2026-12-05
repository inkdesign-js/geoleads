//! Exportação para .ics (RFC 5545), que o Google Agenda, o Outlook e a Agenda do macOS importam.

use gl_db::Event;
use jiff::Timestamp;

/// Texto de propriedade: escapa `\ ; , \n`.
fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            ';' => out.push_str("\\;"),
            ',' => out.push_str("\\,"),
            '\n' => out.push_str("\\n"),
            '\r' => {}
            c => out.push(c),
        }
    }
    out
}

/// Linhas com mais de 75 bytes continuam na seguinte, começando com espaço (sem partir UTF-8).
fn fold(line: &str, out: &mut String) {
    let mut width = 0;
    for c in line.chars() {
        let n = c.len_utf8();
        if width + n > 75 {
            out.push_str("\r\n ");
            width = 1;
        }
        out.push(c);
        width += n;
    }
    out.push_str("\r\n");
}

fn utc(ms: i64) -> String {
    Timestamp::from_millisecond(ms)
        .map(|t| t.strftime("%Y%m%dT%H%M%SZ").to_string())
        .unwrap_or_default()
}

/// Um calendário com os compromissos. `now_ms` vai no DTSTAMP.
pub fn calendar(name: &str, events: &[Event], now_ms: i64) -> String {
    let mut out = String::new();
    for l in [
        "BEGIN:VCALENDAR",
        "VERSION:2.0",
        "PRODID:-//GeoLeads Pro//Agenda//PT-BR",
        "CALSCALE:GREGORIAN",
        "METHOD:PUBLISH",
    ] {
        fold(l, &mut out);
    }
    fold(&format!("X-WR-CALNAME:{}", escape(name)), &mut out);
    for e in events {
        fold("BEGIN:VEVENT", &mut out);
        fold(&format!("UID:evento-{}@geoleads.pro", e.id), &mut out);
        fold(&format!("DTSTAMP:{}", utc(now_ms)), &mut out);
        fold(&format!("DTSTART:{}", utc(e.starts_at)), &mut out);
        fold(
            &format!("DTEND:{}", utc(e.ends_at.max(e.starts_at))),
            &mut out,
        );
        fold(&format!("SUMMARY:{}", escape(&e.title)), &mut out);
        let mut desc = String::new();
        if let Some(n) = e.notes.as_deref().filter(|n| !n.trim().is_empty()) {
            desc.push_str(n.trim());
        }
        if let Some(o) = &e.outcome {
            if !desc.is_empty() {
                desc.push('\n');
            }
            desc.push_str(&format!("Resultado: {o}"));
        }
        if !desc.is_empty() {
            fold(&format!("DESCRIPTION:{}", escape(&desc)), &mut out);
        }
        fold(&format!("CATEGORIES:{}", escape(&e.kind)), &mut out);
        if e.outcome.is_none() {
            // Aviso 10 minutos antes.
            for l in ["BEGIN:VALARM", "ACTION:DISPLAY", "TRIGGER:-PT10M"] {
                fold(l, &mut out);
            }
            fold(&format!("DESCRIPTION:{}", escape(&e.title)), &mut out);
            fold("END:VALARM", &mut out);
        }
        fold("END:VEVENT", &mut out);
    }
    fold("END:VCALENDAR", &mut out);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gera_ics_valido() {
        let ev = Event {
            id: 7,
            lead_id: Some(1),
            kind: "ligacao".into(),
            title: "Ligar para Padaria São João, Batel; unidade 2".into(),
            starts_at: 1_796_558_400_000,
            ends_at: 1_796_559_300_000,
            outcome: None,
            notes: Some("Falar com a Ana\nperguntar do site".into()),
        };
        let ics = calendar("Agenda GeoLeads", &[ev], 1_796_500_000_000);
        assert!(ics.starts_with("BEGIN:VCALENDAR\r\n"));
        assert!(ics.ends_with("END:VCALENDAR\r\n"));
        assert!(ics.contains("DTSTART:20261206T120000Z\r\n"), "{ics}");
        assert!(ics.contains("SUMMARY:Ligar para Padaria São João\\, Batel\\; unidade 2"));
        assert!(ics.contains("Falar com a Ana\\nperguntar do site"));
        assert!(ics.contains("TRIGGER:-PT10M"));
        assert!(ics.split("\r\n").all(|l| l.len() <= 75), "linhas dobradas");
        assert!(!ics.replace("\r\n", "").contains('\n'));
    }
}
