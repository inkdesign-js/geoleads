//! Grava a coleta no banco local enquanto ela acontece.

use gl_db::{Db, ProjectId, RunId, RunTotals};

use crate::{Found, Totals};

/// Liga a coleta ao [`gl_db::Db`]: abre a coleta no projeto, grava cada lugar e fecha com os contadores.
pub struct DbSink<'a> {
    db: &'a Db,
    project: ProjectId,
    run: RunId,
    pub leads_added: i64,
    pub errors: i64,
}

impl<'a> DbSink<'a> {
    pub fn start(db: &'a Db, project: ProjectId) -> gl_db::Result<Self> {
        let run = db.start_run(project)?;
        Ok(Self {
            db,
            project,
            run,
            leads_added: 0,
            errors: 0,
        })
    }

    /// Grava o lugar como negócio e lead do projeto; erro de gravação conta, mas não para a coleta.
    /// Devolve o lead e se ele é novo neste projeto (com várias janelas, o mesmo lugar pode
    /// aparecer em duas áreas vizinhas).
    pub fn save(&mut self, found: &Found) -> Option<(gl_db::LeadId, bool)> {
        match self.db.save_place(
            self.project,
            &found.place,
            Some(&found.maps_url),
            Some(found.position as i64),
        ) {
            Ok((lead, novo)) => {
                if novo {
                    self.leads_added += 1;
                }
                Some((lead, novo))
            }
            Err(e) => {
                tracing::warn!("não gravou {}: {e}", found.place.name);
                self.errors += 1;
                None
            }
        }
    }

    /// Fecha a coleta: "concluida" ou "interrompida".
    pub fn finish(self, totals: &Totals, note: Option<&str>) -> gl_db::Result<RunId> {
        let status = if totals.stopped {
            "interrompida"
        } else {
            "concluida"
        };
        let counters = RunTotals {
            places_seen: (totals.places + totals.skipped) as i64,
            leads_added: self.leads_added,
            errors: self.errors,
        };
        self.db.finish_run(self.run, status, counters, note)?;
        Ok(self.run)
    }
}
