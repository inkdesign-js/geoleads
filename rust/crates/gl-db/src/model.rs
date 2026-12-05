//! Tipos que entram e saem do banco.

use serde::{Deserialize, Serialize};

pub type ProjectId = i64;
pub type BusinessId = i64;
pub type LeadId = i64;
pub type RunId = i64;
pub type EventId = i64;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct NewProject {
    pub name: String,
    pub keyword: String,
    pub location: String,
    pub niche: Option<String>,
}

impl NewProject {
    pub fn new(name: &str, keyword: &str, location: &str) -> Self {
        Self {
            name: name.into(),
            keyword: keyword.into(),
            location: location.into(),
            niche: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Project {
    pub id: ProjectId,
    pub name: String,
    pub keyword: String,
    pub location: String,
    pub niche: Option<String>,
    pub status: String,
    pub created_at: i64,
    pub updated_at: i64,
    pub deleted_at: Option<i64>,
    /// Leads ativos (fora da lixeira).
    pub leads: i64,
}

/// Contadores de uma coleta, gravados ao terminar.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunTotals {
    pub places_seen: i64,
    pub leads_added: i64,
    pub errors: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Run {
    pub id: RunId,
    pub project_id: ProjectId,
    pub started_at: i64,
    pub finished_at: Option<i64>,
    pub status: String,
    pub totals: RunTotals,
    pub note: Option<String>,
}

/// Dados de um negócio. Campos `None` não apagam o que já está gravado.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Business {
    /// Chave única: `cid:…`, `fid:…` ou `geo:nome@lat,lng` (veja [`Business::key_for`]).
    pub place_key: String,
    pub feature_id: Option<String>,
    pub cid: Option<String>,
    pub name: String,
    pub category: Option<String>,
    pub address: Option<String>,
    pub neighborhood: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub postal_code: Option<String>,
    pub phone: Option<String>,
    pub website: Option<String>,
    pub rating: Option<f64>,
    pub reviews: Option<i64>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub maps_url: Option<String>,
    pub claimed: Option<bool>,
    pub closed: bool,
    /// O lugar completo do Maps em JSON (horários, atributos, fotos…).
    pub data: Option<String>,
}

impl Business {
    /// Chave estável: CID quando há, senão o id do Maps, senão nome e coordenadas (~100 m).
    pub fn key_for(
        cid: &str,
        feature_id: &str,
        name: &str,
        lat: Option<f64>,
        lng: Option<f64>,
    ) -> String {
        if !cid.trim().is_empty() {
            return format!("cid:{}", cid.trim());
        }
        if !feature_id.trim().is_empty() {
            return format!("fid:{}", feature_id.trim().to_lowercase());
        }
        let name = name
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .to_lowercase();
        match (lat, lng) {
            (Some(a), Some(b)) => format!("geo:{name}@{a:.3},{b:.3}"),
            _ => format!("geo:{name}"),
        }
    }

    /// A partir do lugar lido do JSON do Maps.
    pub fn from_place(place: &gl_core::maps::Place, maps_url: Option<&str>) -> Self {
        let address = place.address.clone();
        let parsed = address
            .as_deref()
            .map(gl_core::br::address::parse)
            .unwrap_or_default();
        let opt = |s: &str| (!s.is_empty()).then(|| s.to_string());
        Self {
            place_key: Self::key_for(
                &place.cid,
                &place.feature_id,
                &place.name,
                place.latitude,
                place.longitude,
            ),
            feature_id: opt(&place.feature_id),
            cid: opt(&place.cid),
            name: place.name.clone(),
            category: place.categories.first().cloned(),
            neighborhood: place.district.clone().or(parsed.district),
            city: place.city.clone().or(parsed.city),
            state: place.state.clone().or(parsed.state),
            postal_code: place.postal_code.clone().or(parsed.postal_code),
            address,
            phone: place.phone.clone(),
            website: place.website.clone(),
            rating: place.rating,
            reviews: place.review_count.map(i64::from),
            latitude: place.latitude,
            longitude: place.longitude,
            maps_url: maps_url.map(str::to_string),
            claimed: place.is_claimed,
            closed: place.is_permanently_closed,
            data: serde_json::to_string(place).ok(),
        }
    }
}

/// Etapas do funil, na ordem.
pub const STAGES: [&str; 6] = [
    "novo",
    "contatado",
    "respondeu",
    "reuniao",
    "cliente",
    "descartado",
];

/// Uma linha da Base de dados: o lead com os dados do negócio.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LeadRow {
    pub id: LeadId,
    pub project_id: ProjectId,
    pub business_id: BusinessId,
    pub stage: String,
    pub score: Option<i64>,
    pub tier: Option<String>,
    pub tags: Vec<String>,
    pub notes: Option<String>,
    pub search_position: Option<i64>,
    pub name: String,
    pub category: Option<String>,
    pub address: Option<String>,
    pub neighborhood: Option<String>,
    pub city: Option<String>,
    pub phone: Option<String>,
    pub website: Option<String>,
    pub rating: Option<f64>,
    pub reviews: Option<i64>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub maps_url: Option<String>,
    pub emails: Vec<String>,
    pub created_at: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ContactKind {
    Email,
    Phone,
    Whatsapp,
    Social,
}

impl ContactKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Email => "email",
            Self::Phone => "phone",
            Self::Whatsapp => "whatsapp",
            Self::Social => "social",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Contact {
    pub id: i64,
    pub business_id: BusinessId,
    pub kind: String,
    pub value: String,
    pub source: String,
    pub verification: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Activity {
    pub id: i64,
    pub lead_id: LeadId,
    pub kind: String,
    pub body: String,
    pub created_at: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Decision {
    pub id: i64,
    pub lead_id: LeadId,
    pub question: String,
    pub option: String,
    pub probability: f64,
    pub model: String,
    pub created_at: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct NewEvent {
    pub lead_id: Option<LeadId>,
    /// "ligacao", "reuniao", "video", "visita"…
    pub kind: String,
    pub title: String,
    pub starts_at: i64,
    pub ends_at: i64,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Event {
    pub id: EventId,
    pub lead_id: Option<LeadId>,
    pub kind: String,
    pub title: String,
    pub starts_at: i64,
    pub ends_at: i64,
    pub outcome: Option<String>,
    pub notes: Option<String>,
}

/// Quantos itens a lixeira tem.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrashCount {
    pub projects: i64,
    pub leads: i64,
    pub events: i64,
}

/// Modelo de mensagem com [variáveis].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Template {
    pub id: i64,
    pub name: String,
    /// "whatsapp", "email", "ligacao"…
    pub channel: String,
    pub body: String,
    pub updated_at: i64,
}

/// Automação salva: `rule` e `schedule` em JSON (formato do `gl-automation`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Automation {
    pub id: i64,
    pub project_id: Option<ProjectId>,
    pub name: String,
    pub rule: String,
    pub schedule: Option<String>,
    pub enabled: bool,
    pub last_run_at: Option<i64>,
}
