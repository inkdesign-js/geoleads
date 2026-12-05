//! Negócios, leads, contatos, histórico, decisões e lixeira.

use rusqlite::{OptionalExtension, Row, params};

use crate::{
    Activity, Business, BusinessId, Contact, ContactKind, Db, Decision, Error, LeadId, LeadRow,
    ProjectId, Result, TrashCount, now_ms,
};

const LEAD_COLUMNS: &str = "l.id, l.project_id, l.business_id, l.stage, l.score, l.tier, l.tags, l.notes, l.search_position,
     b.name, b.category, b.address, b.neighborhood, b.city, b.phone, b.website, b.rating, b.reviews,
     b.latitude, b.longitude, b.maps_url,
     (SELECT group_concat(c.value, char(10)) FROM contacts c WHERE c.business_id = b.id AND c.kind = 'email'),
     l.created_at";

fn lead_from(r: &Row) -> rusqlite::Result<LeadRow> {
    let tags: String = r.get(6)?;
    let emails: Option<String> = r.get(21)?;
    Ok(LeadRow {
        id: r.get(0)?,
        project_id: r.get(1)?,
        business_id: r.get(2)?,
        stage: r.get(3)?,
        score: r.get(4)?,
        tier: r.get(5)?,
        tags: serde_json::from_str(&tags).unwrap_or_default(),
        notes: r.get(7)?,
        search_position: r.get(8)?,
        name: r.get(9)?,
        category: r.get(10)?,
        address: r.get(11)?,
        neighborhood: r.get(12)?,
        city: r.get(13)?,
        phone: r.get(14)?,
        website: r.get(15)?,
        rating: r.get(16)?,
        reviews: r.get(17)?,
        latitude: r.get(18)?,
        longitude: r.get(19)?,
        maps_url: r.get(20)?,
        emails: emails
            .map(|e| e.lines().map(str::to_string).collect())
            .unwrap_or_default(),
        created_at: r.get(22)?,
    })
}

/// Busca do usuário → consulta FTS5 segura: cada palavra vira um prefixo entre aspas
/// ("padaria bat" → `"padaria"* "bat"*`), sem deixar operadores do FTS escaparem.
fn fts_query(text: &str) -> Option<String> {
    let terms: Vec<String> = text
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(|w| format!("\"{w}\"*"))
        .collect();
    (!terms.is_empty()).then(|| terms.join(" "))
}

impl Db {
    /// Grava ou atualiza o negócio pela chave do lugar. Campos vazios na entrada mantêm o valor
    /// que já estava gravado (uma busca pobre não apaga dados de uma rica).
    pub fn upsert_business(&self, b: &Business) -> Result<BusinessId> {
        let now = now_ms();
        let id = self.conn.query_row(
            "INSERT INTO businesses (place_key, feature_id, cid, name, category, address, neighborhood, city, state,
                 postal_code, phone, website, rating, reviews, latitude, longitude, maps_url, claimed, closed, data,
                 created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20, ?21, ?21)
             ON CONFLICT (place_key) DO UPDATE SET
                 feature_id = COALESCE(excluded.feature_id, feature_id),
                 cid = COALESCE(excluded.cid, cid),
                 name = CASE WHEN excluded.name <> '' THEN excluded.name ELSE name END,
                 category = COALESCE(excluded.category, category),
                 address = COALESCE(excluded.address, address),
                 neighborhood = COALESCE(excluded.neighborhood, neighborhood),
                 city = COALESCE(excluded.city, city),
                 state = COALESCE(excluded.state, state),
                 postal_code = COALESCE(excluded.postal_code, postal_code),
                 phone = COALESCE(excluded.phone, phone),
                 website = COALESCE(excluded.website, website),
                 rating = COALESCE(excluded.rating, rating),
                 reviews = COALESCE(excluded.reviews, reviews),
                 latitude = COALESCE(excluded.latitude, latitude),
                 longitude = COALESCE(excluded.longitude, longitude),
                 maps_url = COALESCE(excluded.maps_url, maps_url),
                 claimed = COALESCE(excluded.claimed, claimed),
                 closed = excluded.closed,
                 data = COALESCE(excluded.data, data),
                 updated_at = excluded.updated_at
             RETURNING id",
            params![
                b.place_key,
                b.feature_id,
                b.cid,
                b.name.trim(),
                b.category,
                b.address,
                b.neighborhood,
                b.city,
                b.state,
                b.postal_code,
                b.phone,
                b.website,
                b.rating,
                b.reviews,
                b.latitude,
                b.longitude,
                b.maps_url,
                b.claimed,
                b.closed,
                b.data,
                now
            ],
            |r| r.get(0),
        )?;
        Ok(id)
    }

    /// Põe o negócio no projeto. Devolve o lead e `true` se ele é novo no projeto
    /// (um duplicado devolve o lead que já existia, e o tira da lixeira).
    pub fn add_lead(
        &self,
        project: ProjectId,
        business: BusinessId,
        position: Option<i64>,
    ) -> Result<(LeadId, bool)> {
        let existing: Option<LeadId> = self
            .conn
            .query_row(
                "SELECT id FROM leads WHERE project_id = ?1 AND business_id = ?2",
                [project, business],
                |r| r.get(0),
            )
            .optional()?;
        if let Some(id) = existing {
            self.conn
                .execute("UPDATE leads SET deleted_at = NULL WHERE id = ?1", [id])?;
            return Ok((id, false));
        }
        let now = now_ms();
        self.conn.execute(
            "INSERT INTO leads (project_id, business_id, search_position, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?4)",
            params![project, business, position, now],
        )?;
        Ok((self.conn.last_insert_rowid(), true))
    }

    /// Atalho da coleta: grava o lugar do Maps como negócio, põe no projeto e guarda o telefone
    /// como contato. Tudo numa transação.
    pub fn save_place(
        &self,
        project: ProjectId,
        place: &gl_core::maps::Place,
        maps_url: Option<&str>,
        position: Option<i64>,
    ) -> Result<(LeadId, bool)> {
        // A transação vive na mesma conexão: os métodos abaixo gravam dentro dela.
        let tx = self.conn.unchecked_transaction()?;
        let business = Business::from_place(place, maps_url);
        let id = self.upsert_business(&business)?;
        if let Some(phone) = place.phone_e164.as_deref().or(place.phone.as_deref()) {
            self.add_contact(id, ContactKind::Phone, phone, "maps")?;
        }
        let out = self.add_lead(project, id, position)?;
        tx.commit()?;
        Ok(out)
    }

    pub fn lead(&self, id: LeadId) -> Result<LeadRow> {
        self.conn
            .query_row(
                &format!("SELECT {LEAD_COLUMNS} FROM leads l JOIN businesses b ON b.id = l.business_id WHERE l.id = ?1"),
                [id],
                lead_from,
            )
            .optional()?
            .ok_or_else(|| Error::NotFound(format!("lead {id}")))
    }

    /// Leads do projeto (fora da lixeira), na ordem em que o Maps os mostrou.
    pub fn leads(&self, project: ProjectId) -> Result<Vec<LeadRow>> {
        let mut st = self.conn.prepare(&format!(
            "SELECT {LEAD_COLUMNS} FROM leads l JOIN businesses b ON b.id = l.business_id
             WHERE l.project_id = ?1 AND l.deleted_at IS NULL
             ORDER BY l.search_position IS NULL, l.search_position, l.id"
        ))?;
        Ok(st
            .query_map([project], lead_from)?
            .collect::<rusqlite::Result<_>>()?)
    }

    /// Busca por texto em nome, categoria, endereço e cidade, sem acento e por prefixo.
    /// Sem projeto, procura na base inteira.
    pub fn search(&self, text: &str, project: Option<ProjectId>) -> Result<Vec<LeadRow>> {
        let Some(q) = fts_query(text) else {
            return Ok(Vec::new());
        };
        let mut st = self.conn.prepare(&format!(
            "SELECT {LEAD_COLUMNS} FROM leads_fts f
             JOIN businesses b ON b.id = f.rowid
             JOIN leads l ON l.business_id = b.id
             WHERE leads_fts MATCH ?1 AND l.deleted_at IS NULL AND (?2 IS NULL OR l.project_id = ?2)
             ORDER BY f.rank, l.id LIMIT 500"
        ))?;
        Ok(st
            .query_map(params![q, project], lead_from)?
            .collect::<rusqlite::Result<_>>()?)
    }

    /// Muda a etapa do funil e registra no histórico.
    pub fn set_stage(&self, lead: LeadId, stage: &str) -> Result<()> {
        let old: String = self
            .conn
            .query_row("SELECT stage FROM leads WHERE id = ?1", [lead], |r| {
                r.get(0)
            })
            .optional()?
            .ok_or_else(|| Error::NotFound(format!("lead {lead}")))?;
        if old == stage {
            return Ok(());
        }
        self.touch("leads", lead, "stage = ?2", stage)?;
        self.add_activity(lead, "etapa", &format!("{old} → {stage}"))?;
        Ok(())
    }

    pub fn set_score(&self, lead: LeadId, score: i64, tier: Option<&str>) -> Result<()> {
        self.touch("leads", lead, "score = ?2", score.clamp(0, 100))?;
        self.touch("leads", lead, "tier = ?2", tier)
    }

    pub fn set_notes(&self, lead: LeadId, notes: &str) -> Result<()> {
        self.touch(
            "leads",
            lead,
            "notes = ?2",
            Some(notes.trim()).filter(|n| !n.is_empty()),
        )
    }

    pub fn set_tags(&self, lead: LeadId, tags: &[String]) -> Result<()> {
        let mut clean: Vec<&str> = tags
            .iter()
            .map(|t| t.trim())
            .filter(|t| !t.is_empty())
            .collect();
        clean.sort_unstable();
        clean.dedup();
        self.touch(
            "leads",
            lead,
            "tags = ?2",
            serde_json::to_string(&clean).unwrap_or_else(|_| "[]".into()),
        )
    }

    /// Grava um contato (repetido é ignorado). Devolve `true` se é novo.
    pub fn add_contact(
        &self,
        business: BusinessId,
        kind: ContactKind,
        value: &str,
        source: &str,
    ) -> Result<bool> {
        let value = value.trim();
        let value = if kind == ContactKind::Email {
            value.to_lowercase()
        } else {
            value.to_string()
        };
        let n = self.conn.execute(
            "INSERT OR IGNORE INTO contacts (business_id, kind, value, source, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![business, kind.as_str(), value, source, now_ms()],
        )?;
        Ok(n > 0)
    }

    /// Resultado da verificação de um contato (JSON livre do verificador).
    pub fn set_contact_verification(&self, contact: i64, verification: &str) -> Result<()> {
        let n = self.conn.execute(
            "UPDATE contacts SET verification = ?2, verified_at = ?3 WHERE id = ?1",
            params![contact, verification, now_ms()],
        )?;
        if n == 0 {
            return Err(Error::NotFound(format!("contato {contact}")));
        }
        Ok(())
    }

    pub fn contacts(&self, business: BusinessId) -> Result<Vec<Contact>> {
        let mut st = self.conn.prepare(
            "SELECT id, business_id, kind, value, source, verification FROM contacts WHERE business_id = ?1 ORDER BY kind, id",
        )?;
        let rows = st.query_map([business], |r| {
            Ok(Contact {
                id: r.get(0)?,
                business_id: r.get(1)?,
                kind: r.get(2)?,
                value: r.get(3)?,
                source: r.get(4)?,
                verification: r.get(5)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn add_activity(&self, lead: LeadId, kind: &str, body: &str) -> Result<i64> {
        self.conn.execute(
            "INSERT INTO activities (lead_id, kind, body, created_at) VALUES (?1, ?2, ?3, ?4)",
            params![lead, kind, body, now_ms()],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    /// Histórico do lead, do mais recente ao mais antigo.
    pub fn activities(&self, lead: LeadId) -> Result<Vec<Activity>> {
        let mut st = self.conn.prepare(
            "SELECT id, lead_id, kind, body, created_at FROM activities WHERE lead_id = ?1 ORDER BY created_at DESC, id DESC",
        )?;
        let rows = st.query_map([lead], |r| {
            Ok(Activity {
                id: r.get(0)?,
                lead_id: r.get(1)?,
                kind: r.get(2)?,
                body: r.get(3)?,
                created_at: r.get(4)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Guarda a resposta do modelo de decisão (pergunta, opção escolhida, probabilidade, versão).
    pub fn record_decision(
        &self,
        lead: LeadId,
        question: &str,
        option: &str,
        probability: f64,
        model: &str,
    ) -> Result<i64> {
        self.conn.execute(
            "INSERT INTO decisions (lead_id, question, option, probability, model, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![lead, question, option, probability.clamp(0.0, 1.0), model, now_ms()],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn decisions(&self, lead: LeadId) -> Result<Vec<Decision>> {
        let mut st = self.conn.prepare(
            "SELECT id, lead_id, question, option, probability, model, created_at FROM decisions
             WHERE lead_id = ?1 ORDER BY created_at DESC, id DESC",
        )?;
        let rows = st.query_map([lead], |r| {
            Ok(Decision {
                id: r.get(0)?,
                lead_id: r.get(1)?,
                question: r.get(2)?,
                option: r.get(3)?,
                probability: r.get(4)?,
                model: r.get(5)?,
                created_at: r.get(6)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn trash_lead(&self, lead: LeadId) -> Result<()> {
        self.touch("leads", lead, "deleted_at = ?2", now_ms())
    }

    pub fn restore_lead(&self, lead: LeadId) -> Result<()> {
        self.touch("leads", lead, "deleted_at = ?2", None::<i64>)
    }

    pub fn trash_count(&self) -> Result<TrashCount> {
        Ok(self.conn.query_row(
            "SELECT (SELECT COUNT(*) FROM projects WHERE deleted_at IS NOT NULL),
                    (SELECT COUNT(*) FROM leads WHERE deleted_at IS NOT NULL),
                    (SELECT COUNT(*) FROM events WHERE deleted_at IS NOT NULL)",
            [],
            |r| {
                Ok(TrashCount {
                    projects: r.get(0)?,
                    leads: r.get(1)?,
                    events: r.get(2)?,
                })
            },
        )?)
    }

    /// Esvazia a lixeira de vez: projetos e leads apagados, com histórico, decisões e eventos
    /// deles, e os negócios que ficaram sem lead nenhum.
    pub fn empty_trash(&self) -> Result<TrashCount> {
        let count = self.trash_count()?;
        let tx = self.conn.unchecked_transaction()?;
        tx.execute_batch(
            "CREATE TEMP TABLE gone AS
                 SELECT id FROM leads WHERE deleted_at IS NOT NULL
                     OR project_id IN (SELECT id FROM projects WHERE deleted_at IS NOT NULL);
             DELETE FROM activities WHERE lead_id IN (SELECT id FROM gone);
             DELETE FROM decisions WHERE lead_id IN (SELECT id FROM gone);
             DELETE FROM events WHERE deleted_at IS NOT NULL OR lead_id IN (SELECT id FROM gone);
             DELETE FROM leads WHERE id IN (SELECT id FROM gone);
             DELETE FROM runs WHERE project_id IN (SELECT id FROM projects WHERE deleted_at IS NOT NULL);
             DELETE FROM automations WHERE project_id IN (SELECT id FROM projects WHERE deleted_at IS NOT NULL);
             DELETE FROM projects WHERE deleted_at IS NOT NULL;
             DELETE FROM contacts WHERE business_id NOT IN (SELECT business_id FROM leads);
             DELETE FROM businesses WHERE id NOT IN (SELECT business_id FROM leads);
             DROP TABLE gone;",
        )?;
        tx.commit()?;
        Ok(count)
    }
}

impl Db {
    /// Id do contato já gravado (para anexar a verificação).
    pub fn contact_id(
        &self,
        business: BusinessId,
        kind: ContactKind,
        value: &str,
    ) -> Result<Option<i64>> {
        let value = value.trim();
        let value = if kind == ContactKind::Email {
            value.to_lowercase()
        } else {
            value.to_string()
        };
        Ok(self
            .conn
            .query_row(
                "SELECT id FROM contacts WHERE business_id = ?1 AND kind = ?2 AND value = ?3",
                params![business, kind.as_str(), value],
                |r| r.get(0),
            )
            .optional()?)
    }
}

#[cfg(test)]
mod tests {
    use super::fts_query;

    #[test]
    fn busca_vira_prefixos_entre_aspas() {
        assert_eq!(
            fts_query("padaria bat").as_deref(),
            Some("\"padaria\"* \"bat\"*")
        );
        assert_eq!(
            fts_query("\"OR\" NEAR(a b) -x").as_deref(),
            Some("\"OR\"* \"NEAR\"* \"a\"* \"b\"* \"x\"*")
        );
        assert_eq!(fts_query("  -- "), None);
    }
}
