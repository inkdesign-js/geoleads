//! Modelos de mensagem e automações (a regra e o horário ficam em JSON, definidos no
//! `gl-automation`; o banco só guarda).

use rusqlite::{OptionalExtension, Row, params};

use crate::{Automation, Db, Error, Event, EventId, LeadId, ProjectId, Result, Template, now_ms};

fn template_from(r: &Row) -> rusqlite::Result<Template> {
    Ok(Template {
        id: r.get(0)?,
        name: r.get(1)?,
        channel: r.get(2)?,
        body: r.get(3)?,
        updated_at: r.get(4)?,
    })
}

fn automation_from(r: &Row) -> rusqlite::Result<Automation> {
    Ok(Automation {
        id: r.get(0)?,
        project_id: r.get(1)?,
        name: r.get(2)?,
        rule: r.get(3)?,
        schedule: r.get(4)?,
        enabled: r.get(5)?,
        last_run_at: r.get(6)?,
    })
}

const TEMPLATE_COLUMNS: &str = "id, name, channel, body, updated_at";
const AUTOMATION_COLUMNS: &str = "id, project_id, name, rule, schedule, enabled, last_run_at";

impl Db {
    /// Cria ou substitui o modelo com esse nome.
    pub fn save_template(&self, name: &str, channel: &str, body: &str) -> Result<i64> {
        let now = now_ms();
        Ok(self.conn.query_row(
            "INSERT INTO templates (name, channel, body, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?4)
             ON CONFLICT(name) DO UPDATE SET channel = excluded.channel, body = excluded.body, updated_at = excluded.updated_at
             RETURNING id",
            params![name.trim(), channel, body, now],
            |r| r.get(0),
        )?)
    }

    pub fn templates(&self) -> Result<Vec<Template>> {
        let mut st = self.conn.prepare(&format!(
            "SELECT {TEMPLATE_COLUMNS} FROM templates ORDER BY name"
        ))?;
        Ok(st
            .query_map([], template_from)?
            .collect::<rusqlite::Result<_>>()?)
    }

    pub fn template(&self, name: &str) -> Result<Template> {
        self.conn
            .query_row(
                &format!("SELECT {TEMPLATE_COLUMNS} FROM templates WHERE name = ?1"),
                [name.trim()],
                template_from,
            )
            .optional()?
            .ok_or_else(|| Error::NotFound(format!("modelo {name}")))
    }

    pub fn delete_template(&self, name: &str) -> Result<()> {
        if self
            .conn
            .execute("DELETE FROM templates WHERE name = ?1", [name.trim()])?
            == 0
        {
            return Err(Error::NotFound(format!("modelo {name}")));
        }
        Ok(())
    }

    pub fn create_automation(
        &self,
        project: Option<ProjectId>,
        name: &str,
        rule_json: &str,
        schedule_json: Option<&str>,
    ) -> Result<i64> {
        self.conn.execute(
            "INSERT INTO automations (project_id, name, rule, schedule, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![project, name.trim(), rule_json, schedule_json, now_ms()],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn automations(&self) -> Result<Vec<Automation>> {
        let mut st = self.conn.prepare(&format!(
            "SELECT {AUTOMATION_COLUMNS} FROM automations ORDER BY id"
        ))?;
        Ok(st
            .query_map([], automation_from)?
            .collect::<rusqlite::Result<_>>()?)
    }

    pub fn set_automation_enabled(&self, id: i64, enabled: bool) -> Result<()> {
        self.touch_automation(
            "UPDATE automations SET enabled = ?2 WHERE id = ?1",
            id,
            enabled as i64,
        )
    }

    pub fn mark_automation_run(&self, id: i64, at: i64) -> Result<()> {
        self.touch_automation(
            "UPDATE automations SET last_run_at = ?2 WHERE id = ?1",
            id,
            at,
        )
    }

    pub fn delete_automation(&self, id: i64) -> Result<()> {
        if self
            .conn
            .execute("DELETE FROM automations WHERE id = ?1", [id])?
            == 0
        {
            return Err(Error::NotFound(format!("automação {id}")));
        }
        Ok(())
    }

    fn touch_automation(&self, sql: &str, id: i64, value: i64) -> Result<()> {
        if self.conn.execute(sql, params![id, value])? == 0 {
            return Err(Error::NotFound(format!("automação {id}")));
        }
        Ok(())
    }

    /// Compromissos de um lead (fora da lixeira), do mais antigo ao mais novo.
    pub fn events_for_lead(&self, lead: LeadId) -> Result<Vec<Event>> {
        let mut st = self.conn.prepare(
            "SELECT id, lead_id, kind, title, starts_at, ends_at, outcome, notes FROM events
             WHERE lead_id = ?1 AND deleted_at IS NULL ORDER BY starts_at, id",
        )?;
        Ok(st
            .query_map([lead], crate::agenda::event_from)?
            .collect::<rusqlite::Result<_>>()?)
    }

    pub fn event(&self, id: EventId) -> Result<Event> {
        self.conn
            .query_row(
                "SELECT id, lead_id, kind, title, starts_at, ends_at, outcome, notes FROM events WHERE id = ?1",
                [id],
                crate::agenda::event_from,
            )
            .optional()?
            .ok_or_else(|| Error::NotFound(format!("evento {id}")))
    }

    /// Muda o horário mantendo a duração.
    pub fn reschedule_event(&self, id: EventId, starts_at: i64) -> Result<()> {
        if self.conn.execute(
            "UPDATE events SET ends_at = ?2 + (ends_at - starts_at), starts_at = ?2 WHERE id = ?1",
            params![id, starts_at],
        )? == 0
        {
            return Err(Error::NotFound(format!("evento {id}")));
        }
        Ok(())
    }
}
