//! Projetos e coletas.

use rusqlite::{OptionalExtension, Row, params};

use crate::{Db, Error, NewProject, Project, ProjectId, Result, Run, RunId, RunTotals, now_ms};

const PROJECT_COLUMNS: &str = "p.id, p.name, p.keyword, p.location, p.niche, p.status, p.created_at, p.updated_at, p.deleted_at,
     (SELECT COUNT(*) FROM leads l WHERE l.project_id = p.id AND l.deleted_at IS NULL)";

fn project_from(r: &Row) -> rusqlite::Result<Project> {
    Ok(Project {
        id: r.get(0)?,
        name: r.get(1)?,
        keyword: r.get(2)?,
        location: r.get(3)?,
        niche: r.get(4)?,
        status: r.get(5)?,
        created_at: r.get(6)?,
        updated_at: r.get(7)?,
        deleted_at: r.get(8)?,
        leads: r.get(9)?,
    })
}

impl Db {
    pub fn create_project(&self, p: &NewProject) -> Result<ProjectId> {
        let now = now_ms();
        self.conn.execute(
            "INSERT INTO projects (name, keyword, location, niche, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?5)",
            params![p.name.trim(), p.keyword.trim(), p.location.trim(), p.niche, now],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn project(&self, id: ProjectId) -> Result<Project> {
        self.conn
            .query_row(
                &format!("SELECT {PROJECT_COLUMNS} FROM projects p WHERE p.id = ?1"),
                [id],
                project_from,
            )
            .optional()?
            .ok_or_else(|| Error::NotFound(format!("projeto {id}")))
    }

    /// Projetos fora da lixeira, do mais recente ao mais antigo.
    pub fn projects(&self) -> Result<Vec<Project>> {
        let mut st = self.conn.prepare(&format!(
            "SELECT {PROJECT_COLUMNS} FROM projects p WHERE p.deleted_at IS NULL ORDER BY p.updated_at DESC, p.id DESC"
        ))?;
        Ok(st
            .query_map([], project_from)?
            .collect::<rusqlite::Result<_>>()?)
    }

    pub fn set_project_status(&self, id: ProjectId, status: &str) -> Result<()> {
        self.touch("projects", id, "status = ?2", status)
    }

    pub fn rename_project(&self, id: ProjectId, name: &str) -> Result<()> {
        self.touch("projects", id, "name = ?2", name.trim())
    }

    pub fn trash_project(&self, id: ProjectId) -> Result<()> {
        self.touch("projects", id, "deleted_at = ?2", now_ms())
    }

    pub fn restore_project(&self, id: ProjectId) -> Result<()> {
        self.touch("projects", id, "deleted_at = ?2", None::<i64>)
    }

    /// `UPDATE` de uma coluna com `updated_at`; erro se o id não existe.
    pub(crate) fn touch(
        &self,
        table: &str,
        id: i64,
        set: &str,
        value: impl rusqlite::ToSql,
    ) -> Result<()> {
        let n = self.conn.execute(
            &format!("UPDATE {table} SET {set}, updated_at = ?3 WHERE id = ?1"),
            params![id, value, now_ms()],
        )?;
        if n == 0 {
            return Err(Error::NotFound(format!("{table} {id}")));
        }
        Ok(())
    }

    /// Marca o início de uma coleta.
    pub fn start_run(&self, project: ProjectId) -> Result<RunId> {
        self.conn.execute(
            "INSERT INTO runs (project_id, started_at) VALUES (?1, ?2)",
            params![project, now_ms()],
        )?;
        let id = self.conn.last_insert_rowid();
        self.touch("projects", project, "status = ?2", "coletando")?;
        Ok(id)
    }

    /// Fecha a coleta com o status final ("concluida", "interrompida", "falhou") e os contadores.
    pub fn finish_run(
        &self,
        id: RunId,
        status: &str,
        totals: RunTotals,
        note: Option<&str>,
    ) -> Result<()> {
        let n = self.conn.execute(
            "UPDATE runs SET finished_at = ?2, status = ?3, places_seen = ?4, leads_added = ?5, errors = ?6, note = ?7 WHERE id = ?1",
            params![id, now_ms(), status, totals.places_seen, totals.leads_added, totals.errors, note],
        )?;
        if n == 0 {
            return Err(Error::NotFound(format!("coleta {id}")));
        }
        let project: ProjectId =
            self.conn
                .query_row("SELECT project_id FROM runs WHERE id = ?1", [id], |r| {
                    r.get(0)
                })?;
        self.touch("projects", project, "status = ?2", status)
    }

    pub fn runs(&self, project: ProjectId) -> Result<Vec<Run>> {
        let mut st = self.conn.prepare(
            "SELECT id, project_id, started_at, finished_at, status, places_seen, leads_added, errors, note
             FROM runs WHERE project_id = ?1 ORDER BY started_at DESC, id DESC",
        )?;
        let rows = st.query_map([project], |r| {
            Ok(Run {
                id: r.get(0)?,
                project_id: r.get(1)?,
                started_at: r.get(2)?,
                finished_at: r.get(3)?,
                status: r.get(4)?,
                totals: RunTotals {
                    places_seen: r.get(5)?,
                    leads_added: r.get(6)?,
                    errors: r.get(7)?,
                },
                note: r.get(8)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }
}

impl Db {
    /// Projeto já importado do app anterior com esse id.
    pub fn project_by_legacy_id(&self, legacy_id: &str) -> Result<Option<ProjectId>> {
        Ok(self
            .conn
            .query_row(
                "SELECT id FROM projects WHERE legacy_id = ?1",
                [legacy_id],
                |r| r.get(0),
            )
            .optional()?)
    }

    /// Marca a origem do projeto importado e mantém a data e o estado originais.
    pub fn set_project_origin(
        &self,
        id: ProjectId,
        legacy_id: &str,
        created_at: i64,
        status: &str,
    ) -> Result<()> {
        let n = self.conn.execute(
            "UPDATE projects SET legacy_id = ?2, created_at = ?3, status = ?4 WHERE id = ?1",
            params![id, legacy_id, created_at, status],
        )?;
        if n == 0 {
            return Err(Error::NotFound(format!("projeto {id}")));
        }
        Ok(())
    }
}
