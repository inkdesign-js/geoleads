//! Agenda: ligações, reuniões e visitas, com resultado.

use rusqlite::{Row, params};

use crate::{Db, Error, Event, EventId, NewEvent, Result, now_ms};

pub(crate) fn event_from(r: &Row) -> rusqlite::Result<Event> {
    Ok(Event {
        id: r.get(0)?,
        lead_id: r.get(1)?,
        kind: r.get(2)?,
        title: r.get(3)?,
        starts_at: r.get(4)?,
        ends_at: r.get(5)?,
        outcome: r.get(6)?,
        notes: r.get(7)?,
    })
}

impl Db {
    /// Agenda um compromisso. Com lead, também entra no histórico dele.
    pub fn schedule(&self, e: &NewEvent) -> Result<EventId> {
        let ends = e.ends_at.max(e.starts_at);
        self.conn.execute(
            "INSERT INTO events (lead_id, kind, title, starts_at, ends_at, notes, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![e.lead_id, e.kind, e.title.trim(), e.starts_at, ends, e.notes, now_ms()],
        )?;
        let id = self.conn.last_insert_rowid();
        if let Some(lead) = e.lead_id {
            self.add_activity(lead, "agendado", &format!("{}: {}", e.kind, e.title.trim()))?;
        }
        Ok(id)
    }

    /// Compromissos que cruzam o intervalo `[from, to)`, em ordem de início.
    pub fn events_between(&self, from: i64, to: i64) -> Result<Vec<Event>> {
        let mut st = self.conn.prepare(
            "SELECT id, lead_id, kind, title, starts_at, ends_at, outcome, notes FROM events
             WHERE deleted_at IS NULL AND starts_at < ?2 AND ends_at >= ?1 ORDER BY starts_at, id",
        )?;
        Ok(st
            .query_map([from, to], event_from)?
            .collect::<rusqlite::Result<_>>()?)
    }

    /// Fecha o compromisso com o resultado ("atendeu", "não atendeu", "reagendar"…).
    pub fn set_outcome(&self, id: EventId, outcome: &str) -> Result<()> {
        let lead: Option<i64> = self
            .conn
            .query_row(
                "UPDATE events SET outcome = ?2 WHERE id = ?1 RETURNING lead_id",
                params![id, outcome],
                |r| r.get(0),
            )
            .map_err(|e| match e {
                rusqlite::Error::QueryReturnedNoRows => Error::NotFound(format!("evento {id}")),
                e => e.into(),
            })?;
        if let Some(lead) = lead {
            self.add_activity(lead, "resultado", outcome)?;
        }
        Ok(())
    }

    pub fn trash_event(&self, id: EventId) -> Result<()> {
        self.set_event_deleted(id, Some(now_ms()))
    }

    pub fn restore_event(&self, id: EventId) -> Result<()> {
        self.set_event_deleted(id, None)
    }

    fn set_event_deleted(&self, id: EventId, at: Option<i64>) -> Result<()> {
        if self.conn.execute(
            "UPDATE events SET deleted_at = ?2 WHERE id = ?1",
            params![id, at],
        )? == 0
        {
            return Err(Error::NotFound(format!("evento {id}")));
        }
        Ok(())
    }
}
