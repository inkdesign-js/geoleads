//! Leitura das respostas internas do Maps (`/maps/preview/place`, `/search?tbm=map`) sem depender
//! de seletores CSS. O JSON é um array posicional sem nomes: cada campo tem um caminho conhecido e é
//! conferido pela forma (feature id "0x…:0x…", place_id "ChIJ…", coordenadas, URL). O que não bate
//! fica vazio. Um lugar é qualquer array com feature id na posição 10 e nome na 11.

use std::collections::HashSet;
use std::sync::LazyLock;

use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::identity;
use crate::text::clean;

static FEATURE_ID_SHAPE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new("(?i)^0x[0-9a-f]{1,16}:0x[0-9a-f]{1,16}$").unwrap());
static CEP_SHAPE: LazyLock<Regex> = LazyLock::new(|| Regex::new("^[0-9]{5}-?[0-9]{3}$").unwrap());
static CITY_STATE_SHAPE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(.+?)\s*-\s*([A-Z]{2})$").unwrap());

/// Um dia de funcionamento: "segunda-feira" 06:30–20:30 (vários intervalos quando fecha para almoço).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct OpeningDay {
    pub day: String,
    /// 1 = segunda … 7 = domingo (numeração do Maps); 0 quando não veio.
    pub day_number: u8,
    pub text: String,
    pub intervals: Vec<String>,
    pub closed: bool,
    pub open_24_hours: bool,
}

/// Avaliação lida do JSON interno do Maps (`/maps/preview/place` ou `listugcposts`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Review {
    pub review_id: String,
    pub reviewer_name: String,
    pub reviewer_profile_link: String,
    pub reviewer_avatar_url: String,
    pub reviewer_reviews_count: Option<u32>,
    pub reviewer_short_stats: String,
    pub relative_date: String,
    pub rating_stars: u8,
    pub text: String,
    pub photo_urls: Vec<String>,
}

/// Dados estruturados de um lugar lidos do JSON interno do Google Maps.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Place {
    pub feature_id: String,
    pub cid: String,
    pub place_id: Option<String>,
    pub knowledge_graph_id: Option<String>,
    pub name: String,
    pub categories: Vec<String>,
    pub address: Option<String>,
    pub district: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub postal_code: Option<String>,
    pub phone: Option<String>,
    pub phone_e164: Option<String>,
    pub website: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub rating: Option<f64>,
    pub review_count: Option<u32>,
    /// Avaliações de 1 a 5 estrelas (índice 0 = 1 estrela).
    pub rating_histogram: Option<[u32; 5]>,
    pub price_range: Option<String>,
    pub photos_total: Option<u32>,
    pub heading_image_url: Option<String>,
    pub photo_urls: Vec<String>,
    pub reviews: Vec<Review>,
    pub time_zone: Option<String>,
    pub description: Option<String>,
    /// `Some(true)` = tem proprietário; `Some(false)` = oferece "Reivindicar esta empresa".
    pub is_claimed: Option<bool>,
    pub is_permanently_closed: bool,
    pub is_temporarily_closed: bool,
    /// Status do momento ("Aberto · Fecha às 20:30").
    pub current_status: Option<String>,
    pub opening_hours: Vec<OpeningDay>,
    /// Atributos marcados ("Refeição no local", "Wi-Fi"…).
    pub attributes: Vec<String>,
    /// Links de pedido on-line, reserva e cardápio que não são do Google.
    pub booking_links: Vec<String>,
    /// Campos preenchidos a partir do JSON (mede a saúde da extração).
    pub filled_fields: u8,
}

/// Remove o prefixo anti-XSSI `)]}'` e interpreta o JSON; `None` quando não é JSON.
pub fn parse_body(body: &str) -> Option<Value> {
    let text = body.trim_start();
    if text.is_empty() {
        return None;
    }
    let text = match text.strip_prefix(")]}'") {
        Some(rest) => match rest.find('\n') {
            Some(i) => &rest[i + 1..],
            None => rest,
        },
        None => text,
    };
    serde_json::from_str(text).ok()
}

/// Todos os lugares da resposta (lista de busca ou página do lugar), sem repetir feature id.
pub fn parse_all(body: &str) -> Vec<Place> {
    let Some(root) = parse_body(body) else {
        return Vec::new();
    };
    let mut seen = HashSet::new();
    find_place_arrays(&root)
        .into_iter()
        .filter_map(parse_place)
        .filter(|p| seen.insert(p.feature_id.clone()))
        .collect()
}

/// O lugar com o feature id pedido (aceita o prefixo "1s"), ou o primeiro quando o id é vazio.
pub fn parse_for(body: &str, feature_id: &str) -> Option<Place> {
    let all = parse_all(body);
    let wanted = feature_id.trim();
    if wanted.is_empty() {
        return all.into_iter().next();
    }
    let wanted = if wanted.len() > 2 && wanted[..2].eq_ignore_ascii_case("1s") {
        &wanted[2..]
    } else {
        wanted
    };
    all.into_iter()
        .find(|p| p.feature_id.eq_ignore_ascii_case(wanted))
}

fn find_place_arrays(root: &Value) -> Vec<&[Value]> {
    let mut found = Vec::new();
    let mut stack = vec![root];
    while let Some(token) = stack.pop() {
        let Value::Array(array) = token else { continue };
        if is_place_array(array) {
            found.push(array.as_slice());
            continue;
        }
        for child in array.iter().rev() {
            if child.is_array() {
                stack.push(child);
            }
        }
    }
    found
}

fn is_place_array(a: &[Value]) -> bool {
    a.len() > 40
        && a[10].as_str().is_some_and(|s| FEATURE_ID_SHAPE.is_match(s))
        && a[11].as_str().is_some_and(|s| !s.trim().is_empty())
}

/// Interpreta um array de lugar; `None` quando ele não tem a forma de lugar.
pub fn parse_place(p: &[Value]) -> Option<Place> {
    if !is_place_array(p) {
        return None;
    }
    let pv = p;
    let mut d = Place {
        feature_id: pv[10].as_str()?.to_lowercase(),
        name: clean(pv[11].as_str()).unwrap_or_default(),
        ..Place::default()
    };
    d.cid = identity::cid(&d.feature_id);
    d.place_id = first_valid(
        |s| s.starts_with("ChIJ") || s.starts_with("Gh"),
        &[s(pv, &[78]), s(pv, &[227, 0, 4])],
    );
    d.knowledge_graph_id = first_valid(
        |s| s.starts_with("/g/") || s.starts_with("/m/"),
        &[s(pv, &[89]), s(pv, &[227, 0, 3])],
    );
    let mut cats: Vec<String> = Vec::new();
    for c in strings(at(pv, &[13]))
        .into_iter()
        .filter_map(|c| clean(Some(c)))
    {
        if !cats.contains(&c) {
            cats.push(c);
        }
    }
    d.categories = cats;

    d.address = clean(s(pv, &[39])).or_else(|| strip_name(clean(s(pv, &[18])), &d.name));
    d.district = clean(s(pv, &[14]));
    if let Some(cs) = clean(s(pv, &[166])).or_else(|| clean(s(pv, &[2, 1])))
        && let Some(m) = CITY_STATE_SHAPE.captures(&cs)
    {
        d.city = Some(m[1].trim().to_string());
        d.state = Some(m[2].to_string());
    }
    if let Some(cep) = clean(s(pv, &[2, 2]))
        && CEP_SHAPE.is_match(&cep)
    {
        d.postal_code = Some(if cep.len() == 8 {
            format!("{}-{}", &cep[..5], &cep[5..])
        } else {
            cep
        });
    }

    d.phone = clean(s(pv, &[178, 0, 0]));
    if let Some(Value::Array(formats)) = at(pv, &[178, 0, 1]) {
        for f in formats {
            if let Some(v) = at_v(f, &[0]).and_then(Value::as_str)
                && v.starts_with('+')
            {
                d.phone_e164 = Some(format!(
                    "+{}",
                    v.chars().filter(char::is_ascii_digit).collect::<String>()
                ));
                break;
            }
        }
    }

    if let Some(w) = s(pv, &[7, 0])
        && is_external_url(w)
    {
        d.website = Some(w.trim().to_string());
    }

    if let (Some(lat), Some(lng)) = (n(pv, &[9, 2]), n(pv, &[9, 3]))
        && lat.abs() <= 90.0
        && lng.abs() <= 180.0
        && !(lat == 0.0 && lng == 0.0)
    {
        d.latitude = Some(lat);
        d.longitude = Some(lng);
    }

    d.rating = n(pv, &[4, 7]).filter(|r| (1.0..=5.0).contains(r));
    d.review_count = n(pv, &[4, 8]).filter(|r| *r >= 0.0).map(|r| r as u32);
    d.price_range = clean(s(pv, &[4, 2])).filter(|p| p.chars().count() <= 20);
    if let Some(Value::Array(h)) = at(pv, &[175, 3])
        && h.len() == 5
        && h.iter().all(|v| v.is_u64())
    {
        let mut hist = [0u32; 5];
        for (i, v) in h.iter().enumerate() {
            hist[i] = v.as_u64().unwrap_or(0) as u32;
        }
        d.rating_histogram = Some(hist);
        if d.review_count.is_none() {
            d.review_count = Some(hist.iter().sum());
        }
    }
    d.photos_total = n(pv, &[37, 1]).filter(|v| *v >= 0.0).map(|v| v as u32);
    d.time_zone = clean(s(pv, &[30]));
    d.description = clean(s(pv, &[32, 1, 1]))
        .or_else(|| clean(s(pv, &[32, 0, 1])))
        .or_else(|| clean(s(pv, &[154, 0, 0])));

    read_opening_hours(pv, &mut d);
    read_attributes(pv, &mut d);
    read_links(pv, &mut d);
    read_status(pv, &mut d);
    read_media(pv, &mut d);
    read_reviews(pv, &mut d);

    d.filled_fields = [
        d.place_id.is_some(),
        d.knowledge_graph_id.is_some(),
        d.address.is_some(),
        d.city.is_some(),
        d.postal_code.is_some(),
        d.phone.is_some(),
        d.website.is_some(),
        d.latitude.is_some(),
        d.rating.is_some(),
        d.review_count.is_some(),
        d.photos_total.is_some(),
        d.description.is_some(),
        d.is_claimed.is_some(),
        d.price_range.is_some(),
        !d.categories.is_empty(),
        !d.opening_hours.is_empty(),
        !d.attributes.is_empty(),
    ]
    .iter()
    .filter(|f| **f)
    .count() as u8;
    Some(d)
}

/// Avaliações de respostas de rede (`listugcposts`, `listentitiesreviews` ou `/maps/preview/place`).
pub fn parse_reviews(body: &str) -> Vec<Review> {
    let mut out = Vec::new();
    if let Some(root) = parse_body(body) {
        collect_reviews(&root, &mut out, &mut HashSet::new());
    }
    out
}

/// URLs de fotos de respostas de rede (`listentitiesphotos` ou `/maps/preview/place`).
pub fn parse_photo_urls(body: &str) -> Vec<String> {
    let Some(root) = parse_body(body) else {
        return Vec::new();
    };
    let mut seen = HashSet::new();
    strings(Some(&root))
        .into_iter()
        .filter_map(normalize_place_photo_url)
        .filter(|u| seen.insert(u.to_lowercase()))
        .collect()
}

/// Foto do lugar no tamanho padrão (800×600), ou `None` para avatares, ícones e URLs de fora.
pub fn normalize_place_photo_url(url: &str) -> Option<String> {
    let t = url.trim();
    if t.is_empty() {
        return None;
    }
    let t = if t.starts_with("//") {
        format!("https:{t}")
    } else {
        t.to_string()
    };
    let lower = t.to_lowercase();
    if !(lower.starts_with("https://") || lower.starts_with("http://"))
        || !lower.contains("googleusercontent.com/")
    {
        return None;
    }
    if lower.contains("/a-/") || lower.contains("/a/") {
        return None;
    }
    let base = match t.find('=') {
        Some(i) if i > 0 => &t[..i],
        _ => &t,
    };
    Some(format!("{base}=w800-h600-k-no"))
}

// p[37][0][0][6][0] = foto de capa; p[37], p[51] e p[72] = fotos do lugar no JSON inicial.
fn read_media(p: &[Value], d: &mut Place) {
    let mut seen = HashSet::new();
    if let Some(hero) = s(p, &[37, 0, 0, 6, 0]).and_then(normalize_place_photo_url) {
        seen.insert(hero.to_lowercase());
        d.photo_urls.push(hero.clone());
        d.heading_image_url = Some(hero);
    }
    for idx in [37, 51, 72] {
        for url in strings(at(p, &[idx]))
            .into_iter()
            .filter_map(normalize_place_photo_url)
        {
            if seen.insert(url.to_lowercase()) {
                if d.heading_image_url.is_none() {
                    d.heading_image_url = Some(url.clone());
                }
                d.photo_urls.push(url);
            }
        }
    }
}

// p[175][9][0] = avaliações iniciais no /maps/preview/place (mesmo formato de listugcposts).
fn read_reviews(p: &[Value], d: &mut Place) {
    if let Some(container) = at(p, &[175, 9, 0]) {
        collect_reviews(container, &mut d.reviews, &mut HashSet::new());
    }
}

fn collect_reviews(root: &Value, out: &mut Vec<Review>, seen: &mut HashSet<String>) {
    let mut stack = vec![root];
    while let Some(token) = stack.pop() {
        let Value::Array(arr) = token else { continue };
        if let Some(r) = try_parse_ugc_review(arr) {
            let key = if r.review_id.is_empty() {
                format!("{}|{}|{}", r.reviewer_name, r.relative_date, r.text)
            } else {
                r.review_id.clone()
            };
            if seen.insert(key) {
                out.push(r);
            }
            continue;
        }
        for child in arr.iter().rev() {
            if child.is_array() {
                stack.push(child);
            }
        }
    }
}

// Formato UGC 2025/2026: [reviewId, [placeId, _, ts1, ts2, [_, _, [contrib], _, _, [nome, avatar,
// [perfil], id, _, qtd, …, [resumo]]], _, dataRelativa], [[estrelas], _, [fotos…], …, [[texto…]]]]
fn try_parse_ugc_review(arr: &[Value]) -> Option<Review> {
    if arr.len() < 3 {
        return None;
    }
    let id = arr[0].as_str()?.trim();
    if id.len() < 16 || id.len() > 128 || id.contains(' ') || id.to_lowercase().starts_with("http")
    {
        return None;
    }
    let (Value::Array(meta), Value::Array(content)) = (&arr[1], &arr[2]) else {
        return None;
    };
    let author = clean(s(meta, &[4, 5, 0]))?;
    let stars = n(content, &[0, 0]).filter(|v| (1.0..=5.0).contains(v))?;
    let mut seen = HashSet::new();
    let photo_urls = strings(at(content, &[2]))
        .into_iter()
        .filter_map(normalize_place_photo_url)
        .filter(|u| seen.insert(u.to_lowercase()))
        .collect();
    Some(Review {
        review_id: id.to_string(),
        reviewer_name: author,
        reviewer_avatar_url: clean(s(meta, &[4, 5, 1])).unwrap_or_default(),
        reviewer_profile_link: clean(s(meta, &[4, 5, 2, 0]))
            .or_else(|| clean(s(meta, &[4, 2, 0])))
            .unwrap_or_default(),
        reviewer_short_stats: clean(s(meta, &[4, 5, 10, 0])).unwrap_or_default(),
        reviewer_reviews_count: n(meta, &[4, 5, 5]).filter(|v| *v >= 0.0).map(|v| v as u32),
        relative_date: clean(s(meta, &[6])).unwrap_or_default(),
        rating_stars: stars.round() as u8,
        text: clean(s(content, &[15, 0, 0]))
            .or_else(|| clean(s(content, &[15, 1, 0])))
            .unwrap_or_default(),
        photo_urls,
    })
}

// [203][0] = dias: ["quarta-feira", 3, [2026, 9, 23], [["06:30–20:30", [[6, 30], [20, 30]]]], …]
fn read_opening_hours(p: &[Value], d: &mut Place) {
    let Some(Value::Array(days)) = at(p, &[203, 0]) else {
        return;
    };
    for day in days {
        let Some(name) = clean(at_v(day, &[0]).and_then(Value::as_str)) else {
            continue;
        };
        let mut item = OpeningDay {
            day: name.clone(),
            ..OpeningDay::default()
        };
        if let Some(num) = at_v(day, &[1]).and_then(Value::as_f64) {
            item.day_number = num as u8;
        }
        if let Some(Value::Array(intervals)) = at_v(day, &[3]) {
            for iv in intervals {
                if let Some(t) = clean(at_v(iv, &[0]).and_then(Value::as_str)) {
                    item.intervals.push(t);
                }
            }
        }
        let joined = item.intervals.join(", ");
        let lower = joined.to_lowercase();
        item.closed =
            item.intervals.is_empty() || lower.contains("fechado") || lower.contains("closed");
        item.open_24_hours = lower.contains("24 horas") || lower.contains("24 hours");
        item.text = format!(
            "{name}: {}",
            if item.intervals.is_empty() {
                "Fechado"
            } else {
                &joined
            }
        );
        if d.opening_hours.iter().all(|e| e.day != item.day) {
            d.opening_hours.push(item);
        }
    }
    d.opening_hours.sort_by_key(|day| {
        if day.day_number == 0 {
            99
        } else {
            day.day_number
        }
    });
}

// [100][1] = grupos: ["accessibility", "Acessibilidade", [[id, "Banheiro…", [1, …]], …]]
fn read_attributes(p: &[Value], d: &mut Place) {
    let Some(Value::Array(groups)) = at(p, &[100, 1]) else {
        return;
    };
    for group in groups {
        let Some(Value::Array(attrs)) = at_v(group, &[2]) else {
            continue;
        };
        for attr in attrs {
            let label = clean(at_v(attr, &[1]).and_then(Value::as_str));
            let flag = at_v(attr, &[2, 0]).and_then(Value::as_f64);
            if let Some(label) = label
                && flag == Some(1.0)
                && !d.attributes.contains(&label)
            {
                d.attributes.push(label);
            }
        }
    }
}

// Pedido on-line [75], reservas [46] e cardápio [38]: só links para fora do Google.
fn read_links(p: &[Value], d: &mut Place) {
    let site = d
        .website
        .as_deref()
        .unwrap_or("")
        .trim_end_matches('/')
        .to_lowercase();
    for idx in [75, 46, 38] {
        for url in strings(at(p, &[idx])) {
            if !is_external_url(url) {
                continue;
            }
            let v = url.trim().to_string();
            if v.trim_end_matches('/').to_lowercase() == site {
                continue;
            }
            if !d.booking_links.iter().any(|b| b.eq_ignore_ascii_case(&v)) {
                d.booking_links.push(v);
            }
        }
    }
}

// Textos do próprio lugar (sem avaliações, fotos e vizinhos): status, fechamentos e "Reivindicar".
fn read_status(p: &[Value], d: &mut Place) {
    d.current_status = clean(s(p, &[203, 1, 4, 0]));
    if s(p, &[57, 1]).is_some() || s(p, &[57, 2]).is_some() {
        d.is_claimed = Some(true);
    }
    const SKIP: [usize; 8] = [25, 37, 72, 171, 175, 229, 241, 245];
    for (i, v) in p.iter().enumerate() {
        if SKIP.contains(&i) {
            continue;
        }
        for text in strings(Some(v)) {
            let lower = text.to_lowercase();
            if lower.contains("fechado permanentemente")
                || lower.contains("permanentemente fechado")
                || lower.contains("permanently closed")
            {
                d.is_permanently_closed = true;
            } else if lower.contains("fechado temporariamente")
                || lower.contains("temporariamente fechado")
                || lower.contains("temporarily closed")
            {
                d.is_temporarily_closed = true;
            }
            if d.is_claimed.is_none()
                && (lower.contains("reivindicar esta empresa")
                    || lower.contains("claim this business"))
            {
                d.is_claimed = Some(false);
            }
        }
    }
}

/// URL http(s) que não é do Google (site, reserva, pedido on-line).
pub fn is_external_url(url: &str) -> bool {
    let Ok(u) = url::Url::parse(url.trim()) else {
        return false;
    };
    if u.scheme() != "http" && u.scheme() != "https" {
        return false;
    }
    let host = u.host_str().unwrap_or("").to_lowercase();
    !(host.ends_with("google.com")
        || host.contains(".google.")
        || host.ends_with("googleusercontent.com")
        || host.ends_with("gstatic.com")
        || host.ends_with("googleapis.com")
        || host.ends_with("ggpht.com"))
}

fn strip_name(address: Option<String>, name: &str) -> Option<String> {
    let a = address?;
    if name.is_empty() {
        return Some(a);
    }
    let prefix = format!("{name} - ");
    Some(a.strip_prefix(&prefix).map(str::to_string).unwrap_or(a))
}

fn first_valid(valid: impl Fn(&str) -> bool, values: &[Option<&str>]) -> Option<String> {
    values
        .iter()
        .flatten()
        .find(|v| !v.trim().is_empty() && valid(v))
        .map(|v| v.to_string())
}

// --- Navegação posicional ---------------------------------------------------------------------

fn at<'a>(root: &'a [Value], path: &[usize]) -> Option<&'a Value> {
    let (first, rest) = path.split_first()?;
    let v = root.get(*first)?;
    if v.is_null() {
        return None;
    }
    at_v(v, rest)
}

fn at_v<'a>(root: &'a Value, path: &[usize]) -> Option<&'a Value> {
    let mut cur = root;
    for i in path {
        cur = cur.as_array()?.get(*i)?;
        if cur.is_null() {
            return None;
        }
    }
    Some(cur)
}

fn s<'a>(root: &'a [Value], path: &[usize]) -> Option<&'a str> {
    at(root, path).and_then(Value::as_str)
}

fn n(root: &[Value], path: &[usize]) -> Option<f64> {
    at(root, path).and_then(Value::as_f64)
}

/// Todas as strings dentro de um valor, em profundidade, na ordem em que aparecem.
fn strings(v: Option<&Value>) -> Vec<&str> {
    let mut out = Vec::new();
    fn walk<'a>(v: &'a Value, out: &mut Vec<&'a str>) {
        match v {
            Value::String(s) => out.push(s),
            Value::Array(a) => a.iter().for_each(|c| walk(c, out)),
            _ => {}
        }
    }
    if let Some(v) = v {
        walk(v, &mut out);
    }
    out
}
