//! Leitura tolerante dos arquivos do app anterior. O Newtonsoft gravava enums como número ou
//! texto, notas como "4,7" ou "4.7", contagens como "1.234" e datas com ou sem fuso; tudo isso
//! é aceito aqui. Nada é escrito na pasta antiga.

use std::path::{Path, PathBuf};

use gl_core::maps::{OpeningDay, Place, Review, identity};
use gl_db::{Business, ContactKind};
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};

/// Um contato do lead: tipo, valor e a verificação (JSON) quando o app anterior a fez.
pub type LegacyContact = (ContactKind, String, Option<String>);

/// Um lead lido de `organization-data.json`.
#[derive(Debug, Clone, PartialEq)]
pub struct LegacyLead {
    pub business: Business,
    pub position: Option<i64>,
    pub contacts: Vec<LegacyContact>,
    /// Ids que as anotações antigas podem usar para apontar para este lead.
    pub legacy_ids: Vec<String>,
}

/// Um projeto lido da pasta antiga.
#[derive(Debug, Clone, PartialEq)]
pub struct LegacyProject {
    pub legacy_id: String,
    pub name: String,
    pub keyword: String,
    pub location: String,
    /// Criação em milissegundos UTC.
    pub created_at: i64,
    /// Estado no vocabulário novo (rascunho, pausado, concluido, cancelado, erro, arquivado).
    pub status: String,
    /// Cada lead, ou o arquivo que não pôde ser lido e o motivo.
    pub leads: Vec<Result<LegacyLead, (PathBuf, String)>>,
    pub annotations: Vec<(PathBuf, Value)>,
}

/// Lê um JSON do disco (aceita BOM, comum em arquivos gravados pelo .NET).
fn read_json(path: &Path) -> Result<Value, String> {
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    let text = String::from_utf8_lossy(&bytes);
    let text = text.trim_start_matches('\u{feff}');
    serde_json::from_str(text).map_err(|e| format!("JSON inválido: {e}"))
}

/// Campo sem diferenciar maiúsculas (o Newtonsoft lia assim).
fn get<'a>(obj: &'a Map<String, Value>, name: &str) -> Option<&'a Value> {
    obj.get(name).or_else(|| {
        obj.iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v)
    })
}

/// Texto do campo (números viram texto), aparado; vazio quando não há.
fn text(obj: &Map<String, Value>, name: &str) -> String {
    match get(obj, name) {
        Some(Value::String(s)) => s.trim().to_string(),
        Some(Value::Number(n)) => n.to_string(),
        Some(Value::Bool(b)) => b.to_string(),
        _ => String::new(),
    }
}

fn opt_text(obj: &Map<String, Value>, name: &str) -> Option<String> {
    Some(text(obj, name)).filter(|s| !s.is_empty())
}

/// Número decimal escrito de qualquer jeito: 4.7, "4,7", " -25,44 ".
pub fn decimal(v: Option<&Value>) -> Option<f64> {
    match v? {
        Value::Number(n) => n.as_f64(),
        Value::String(s) => {
            let s = s.trim();
            let s = if s.contains(',') && !s.contains('.') {
                s.replace(',', ".")
            } else {
                s.replace(',', "")
            };
            s.parse::<f64>().ok().filter(|x| x.is_finite())
        }
        _ => None,
    }
}

/// Contagem escrita de qualquer jeito: 1234, "1.234", "(1,234)", "1 234 avaliações".
pub fn count(v: Option<&Value>) -> Option<i64> {
    match v? {
        Value::Number(n) => n.as_i64().or_else(|| n.as_f64().map(|f| f as i64)),
        Value::String(s) => {
            let digits: String = s.chars().filter(char::is_ascii_digit).collect();
            digits.parse().ok()
        }
        _ => None,
    }
}

fn boolean(v: Option<&Value>) -> bool {
    match v {
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_i64().unwrap_or(0) != 0,
        Some(Value::String(s)) => {
            matches!(gl_core::text::key(s).as_str(), "true" | "1" | "sim" | "yes")
        }
        _ => false,
    }
}

/// Data do Newtonsoft em milissegundos UTC: ISO com fuso, ISO sem fuso (hora de Brasília, que
/// era a hora local do PC) ou "/Date(ms)/".
pub fn date_ms(v: Option<&Value>) -> Option<i64> {
    let s = match v? {
        Value::String(s) => s.trim(),
        Value::Number(n) => return n.as_i64(),
        _ => return None,
    };
    if let Some(inner) = s.strip_prefix("/Date(").and_then(|r| r.strip_suffix(")/")) {
        let end = inner[1..].find(['+', '-']).map_or(inner.len(), |i| i + 1);
        return inner[..end].parse().ok();
    }
    if let Ok(ts) = s.parse::<jiff::Timestamp>() {
        return Some(ts.as_millisecond());
    }
    let civil = s.replace(' ', "T").parse::<jiff::civil::DateTime>().ok()?;
    let tz = jiff::tz::TimeZone::get("America/Sao_Paulo")
        .unwrap_or_else(|_| jiff::tz::TimeZone::fixed(jiff::tz::offset(-3)));
    Some(
        civil
            .to_zoned_datetime(tz)
            .ok()?
            .timestamp()
            .as_millisecond(),
    )
}

/// Código numérico de um enum gravado como número ou como nome.
fn enum_code(v: Option<&Value>, names: &[(&str, i64)]) -> Option<i64> {
    match v? {
        Value::Number(n) => n.as_i64(),
        Value::String(s) => {
            let k = gl_core::text::key(s).replace([' ', '_'], "");
            names
                .iter()
                .find(|(n, _)| *n == k)
                .map(|(_, c)| *c)
                .or_else(|| k.parse().ok())
        }
        _ => None,
    }
}

/// Estado do manifesto v2 (ProjectState) no vocabulário novo.
fn status_from_manifest(v: Option<&Value>) -> Option<&'static str> {
    let names = [
        ("draft", 0),
        ("created", 0),
        ("initializing", 1),
        ("running", 2),
        ("paused", 3),
        ("completed", 4),
        ("canceled", 5),
        ("cancelled", 5),
        ("failed", 6),
        ("archived", 7),
    ];
    Some(match enum_code(v, &names)? {
        0 => "rascunho",
        // Rodando quando o app antigo fechou: fica pausado para retomar no app novo.
        1..=3 => "pausado",
        4 => "concluido",
        5 => "cancelado",
        6 => "erro",
        7 => "arquivado",
        _ => return None,
    })
}

/// Estado do `project.json` antigo (ProjectActualState), que tem outra numeração.
fn status_from_launch_state(v: Option<&Value>) -> Option<&'static str> {
    let names = [
        ("started", 0),
        ("running", 0),
        ("stopped", 1),
        ("completed", 1),
        ("draft", 2),
        ("initializing", 3),
        ("paused", 4),
        ("canceled", 5),
        ("cancelled", 5),
        ("failed", 6),
    ];
    Some(match enum_code(v, &names)? {
        0 | 3 | 4 => "pausado",
        1 => "concluido",
        2 => "rascunho",
        5 => "cancelado",
        6 => "erro",
        _ => return None,
    })
}

/// Lê a pasta de um projeto antigo.
pub fn read_project(folder: &Path) -> Result<LegacyProject, String> {
    let legacy = read_json(&folder.join("project.json"))?;
    let legacy = legacy
        .as_object()
        .ok_or("project.json não é um objeto JSON")?;
    let manifest = read_json(&folder.join("project-manifest.v2.json")).ok();
    let manifest = manifest.as_ref().and_then(Value::as_object);
    let props = get(legacy, "ProjectScraperProperties").and_then(Value::as_object);
    let request = manifest
        .and_then(|m| get(m, "SearchRequest"))
        .and_then(Value::as_object);

    let pick = |a: Option<String>, b: Option<String>| a.or(b).unwrap_or_default();
    let keyword = pick(
        request.and_then(|r| opt_text(r, "Keyword")),
        props.and_then(|p| opt_text(p, "SearchKeyword")),
    );
    let location = pick(
        request.and_then(|r| opt_text(r, "Geo")),
        props.and_then(|p| opt_text(p, "SearchGEO")),
    );
    let folder_name = folder
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let name = manifest
        .and_then(|m| opt_text(m, "DisplayName"))
        .or_else(|| opt_text(legacy, "DisplayName"))
        .unwrap_or_else(|| {
            let joined = [keyword.as_str(), location.as_str()]
                .iter()
                .filter(|s| !s.is_empty())
                .copied()
                .collect::<Vec<_>>()
                .join(" — ");
            if joined.is_empty() {
                folder_name.clone()
            } else {
                joined
            }
        });
    let legacy_id = opt_text(legacy, "ProjectId")
        .or_else(|| manifest.and_then(|m| opt_text(m, "ProjectId")))
        .map(|id| id.to_lowercase())
        .unwrap_or_else(|| format!("pasta:{}", folder_name.to_lowercase()));
    let created_at = manifest
        .and_then(|m| date_ms(get(m, "CreatedAtUtc")))
        .or_else(|| date_ms(get(legacy, "ProjectDate")))
        .unwrap_or_else(gl_db::now_ms);
    let status = manifest
        .and_then(|m| status_from_manifest(get(m, "State")))
        .or_else(|| status_from_launch_state(get(legacy, "ProjectLaunchState")))
        .unwrap_or("concluido")
        .to_string();

    let mut lead_files = Vec::new();
    collect_lead_files(folder, 0, &mut lead_files);
    lead_files.sort();
    let leads = lead_files
        .into_iter()
        .map(|path| {
            let relative = relative_path(folder, &path);
            read_lead(&path, &relative).map_err(|why| (path, why))
        })
        .collect();

    let mut annotations = Vec::new();
    if let Ok(entries) = std::fs::read_dir(folder.join("lead-annotations")) {
        let mut files: Vec<PathBuf> = entries
            .flatten()
            .map(|e| e.path())
            .filter(|p| {
                p.extension()
                    .is_some_and(|x| x.eq_ignore_ascii_case("json"))
            })
            .collect();
        files.sort();
        for path in files {
            match read_json(&path) {
                Ok(v) if v.is_object() => annotations.push((path, v)),
                _ => tracing::warn!("anotação ilegível: {}", path.display()),
            }
        }
    }

    Ok(LegacyProject {
        legacy_id,
        name,
        keyword,
        location,
        created_at,
        status,
        leads,
        annotations,
    })
}

/// Procura `organization-data.json` nas subpastas (até 4 níveis), pulando as pastas internas.
fn collect_lead_files(dir: &Path, depth: usize, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_lowercase();
        if path.is_dir() {
            if depth < 4 && !name.starts_with('.') && name != "lead-annotations" {
                collect_lead_files(&path, depth + 1, out);
            }
        } else if depth > 0 && name == "organization-data.json" {
            out.push(path);
        }
    }
}

/// Caminho relativo com "/", como o app anterior calculava.
fn relative_path(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .components()
        .map(|c| c.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
}

/// Id que o app anterior dava a um lead sem GUID nem id do Maps.
pub fn path_lead_id(relative: &str) -> String {
    let hash = Sha256::digest(relative.to_lowercase().as_bytes());
    let mut out = String::from("path-");
    for b in &hash[..16] {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

/// Horário antigo: JSON {"segunda-feira": "08:00–18:00", …} gravado como texto.
fn opening_hours(raw: &str) -> Vec<OpeningDay> {
    let Ok(Value::Object(days)) = serde_json::from_str::<Value>(raw) else {
        return Vec::new();
    };
    const DAYS: [&str; 7] = [
        "segunda", "terca", "quarta", "quinta", "sexta", "sabado", "domingo",
    ];
    let mut out: Vec<OpeningDay> = days
        .iter()
        .filter_map(|(day, v)| {
            let text = v.as_str()?.trim().to_string();
            let key = gl_core::text::key(&text);
            let day_key = gl_core::text::key(day);
            let day_number = DAYS
                .iter()
                .position(|d| day_key.starts_with(d))
                .map_or(0, |i| i as u8 + 1);
            let closed = key.starts_with("fechado") || key.starts_with("closed");
            let open_24_hours = key.contains("24 horas") || key.contains("24 hours");
            let intervals = if closed || open_24_hours {
                Vec::new()
            } else {
                text.split([',', ';'])
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect()
            };
            Some(OpeningDay {
                day: day.clone(),
                day_number,
                text,
                intervals,
                closed,
                open_24_hours,
            })
        })
        .collect();
    // O mapa JSON vem em ordem alfabética: volta para segunda … domingo.
    out.sort_by_key(|d| if d.day_number == 0 { 8 } else { d.day_number });
    out
}

fn reviews(v: Option<&Value>) -> Vec<Review> {
    let Some(Value::Array(items)) = v else {
        return Vec::new();
    };
    items
        .iter()
        .filter_map(Value::as_object)
        .map(|r| Review {
            review_id: text(r, "ReviewId"),
            reviewer_name: text(r, "ReviewerName"),
            reviewer_profile_link: text(r, "ReviewerProfileLink"),
            reviewer_avatar_url: text(r, "ReviewerAvatarURL"),
            reviewer_reviews_count: count(get(r, "ReviewerReviewsCount")).map(|c| c as u32),
            reviewer_short_stats: text(r, "ReviewerShortStats"),
            relative_date: text(r, "ReviewDate"),
            rating_stars: decimal(get(r, "ReviewRateStars"))
                .map_or(0, |x| x.round().clamp(0.0, 5.0) as u8),
            text: text(r, "ReviewText"),
            photo_urls: Vec::new(),
        })
        .collect()
}

/// Lê um `organization-data.json`.
pub fn read_lead(path: &Path, relative: &str) -> Result<LegacyLead, String> {
    let doc = read_json(path)?;
    let o = doc.as_object().ok_or("não é um objeto JSON")?;
    let name = text(o, "OrganizationName");
    if name.is_empty() {
        return Err("lead sem nome".into());
    }
    let maps_id = text(o, "OrganizationGMapsId");
    let link = text(o, "GMapsLink");
    let first = |a: String, b: String| if a.is_empty() { b } else { a };
    let feature_id = first(identity::feature_id(&maps_id), identity::feature_id(&link));
    let cid = first(identity::cid(&maps_id), identity::cid(&link));
    let website = text(o, "OrganizationWebsite");
    let phone = text(o, "OrganizationPhoneNr");
    let address = opt_text(o, "OrganizationAddress");
    let parsed = address
        .as_deref()
        .map(gl_core::br::address::parse)
        .unwrap_or_default();
    let place = Place {
        feature_id,
        cid,
        name: name.clone(),
        categories: opt_text(o, "OrganizationCategory").into_iter().collect(),
        address,
        district: parsed.district,
        city: parsed.city,
        state: parsed.state,
        postal_code: parsed.postal_code,
        phone_e164: gl_core::br::phone::to_e164(&phone),
        phone: Some(phone).filter(|s| !s.is_empty()),
        website: Some(website).filter(|s| !s.is_empty()),
        latitude: decimal(get(o, "CoordinatesLatitude")),
        longitude: decimal(get(o, "CoordinatesLongitude")),
        rating: decimal(get(o, "RateStars")).filter(|r| (0.0..=5.0).contains(r) && *r > 0.0),
        review_count: count(get(o, "ReviewsTotalCount")).map(|c| c as u32),
        description: opt_text(o, "OrganizationShortDescription"),
        is_temporarily_closed: boolean(get(o, "IsTemporarilyClosed")),
        opening_hours: opening_hours(&text(o, "OrganizationWorkTime")),
        reviews: reviews(get(o, "OrganizationScrapedReviews")),
        ..Default::default()
    };
    let business = Business::from_place(
        &place,
        Some(&link).filter(|l| !l.is_empty()).map(String::as_str),
    );

    let mut contacts: Vec<LegacyContact> = Vec::new();
    let mut push = |kind: ContactKind, value: &str, verification: Option<String>| {
        let value = value.trim();
        if !value.is_empty()
            && !contacts
                .iter()
                .any(|(k, v, _)| *k == kind && v.eq_ignore_ascii_case(value))
        {
            contacts.push((kind, value.to_string(), verification));
        }
    };
    // E-mails verificados primeiro (com o resultado), depois os soltos do campo antigo.
    if let Some(Value::Array(emails)) = get(o, "EmailVerification")
        .and_then(Value::as_object)
        .and_then(|v| get(v, "Emails"))
    {
        for e in emails.iter().filter_map(Value::as_object) {
            let address = text(e, "NormalizedAddress");
            push(
                ContactKind::Email,
                &address,
                Some(Value::Object(e.clone()).to_string()),
            );
        }
    }
    for email in text(o, "OrganizationEmail").split([',', ';', ' ', '\n']) {
        if email.contains('@') {
            push(ContactKind::Email, email, None);
        }
    }
    for p in text(o, "OrganizationPhoneNr_FromTheWebsite").split([',', ';', '\n']) {
        if p.trim() != phone_trimmed(&business) {
            push(ContactKind::Phone, p, None);
        }
    }
    for field in [
        "OrganizationFacebook",
        "OrganizationInstagram",
        "OrganizationTwitter",
        "OrganizationLinkedIn",
        "OrganizationYoutube",
        "OrganizationTikTok",
        "WebsiteTelegram",
    ] {
        let v = text(o, field);
        if v.starts_with("http") || v.contains('.') {
            push(ContactKind::Social, &v, None);
        }
    }

    let mut legacy_ids = Vec::new();
    for id in [
        text(o, "OrganizationGUID"),
        text(o, "GUID"),
        maps_id,
        path_lead_id(relative),
    ] {
        if !id.is_empty() && !legacy_ids.contains(&id) {
            legacy_ids.push(id);
        }
    }

    Ok(LegacyLead {
        business,
        position: count(get(o, "SearchPositionNumberOverall")).filter(|p| *p > 0),
        contacts,
        legacy_ids,
    })
}

fn phone_trimmed(b: &Business) -> &str {
    b.phone.as_deref().unwrap_or("").trim()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn numeros_em_qualquer_formato() {
        assert_eq!(decimal(Some(&json!("4,7"))), Some(4.7));
        assert_eq!(decimal(Some(&json!(" -25.4421 "))), Some(-25.4421));
        assert_eq!(decimal(Some(&json!(4.5))), Some(4.5));
        assert_eq!(count(Some(&json!("(1.234)"))), Some(1234));
        assert_eq!(count(Some(&json!("87 avaliações"))), Some(87));
        assert_eq!(count(Some(&json!(""))), None);
    }

    #[test]
    fn datas_do_newtonsoft() {
        let utc = date_ms(Some(&json!("2026-11-30T17:00:00Z"))).unwrap();
        assert_eq!(
            date_ms(Some(&json!("2026-11-30T14:00:00.1234567-03:00"))),
            Some(utc + 123)
        );
        // Sem fuso: hora de Brasília.
        assert_eq!(date_ms(Some(&json!("2026-11-30T14:00:00"))), Some(utc));
        assert_eq!(
            date_ms(Some(&json!("/Date(1700000000000-0300)/"))),
            Some(1_700_000_000_000)
        );
    }

    #[test]
    fn estados_antigos() {
        assert_eq!(status_from_manifest(Some(&json!(4))), Some("concluido"));
        assert_eq!(
            status_from_manifest(Some(&json!("Archived"))),
            Some("arquivado")
        );
        assert_eq!(status_from_launch_state(Some(&json!(1))), Some("concluido"));
        assert_eq!(
            status_from_launch_state(Some(&json!("Running"))),
            Some("pausado")
        );
    }

    #[test]
    fn id_por_caminho_igual_ao_do_app_anterior() {
        // SHA-256("lead 1/organization-data.json") = fe1d7c…; o app usava os 16 primeiros bytes.
        let id = path_lead_id("Lead 1/organization-data.json");
        assert!(id.starts_with("path-") && id.len() == 5 + 32);
        assert_eq!(id, path_lead_id("lead 1/organization-data.json"));
    }

    #[test]
    fn horario_vira_dias_do_maps() {
        let days =
            opening_hours(r#"{"segunda-feira":"08:00–12:00, 14:00–18:00","domingo":"Fechado"}"#);
        assert_eq!(days.len(), 2);
        assert_eq!(days[0].day_number, 1);
        assert_eq!(days[0].intervals, ["08:00–12:00", "14:00–18:00"]);
        assert!(days[1].closed && days[1].day_number == 7);
    }
}
