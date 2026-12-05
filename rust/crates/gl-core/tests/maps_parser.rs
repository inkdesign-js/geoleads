//! Respostas reais do Maps (set/2026, sem login), reduzidas: fotos, avaliações e blocos de
//! rastreamento saíram; a estrutura posicional ficou intacta. Mesmos casos dos testes em C#.

use gl_core::maps::parser::{
    parse_all, parse_body, parse_for, parse_photo_urls, parse_place, parse_reviews,
};
use serde_json::{Value, json};

fn fixture(name: &str) -> String {
    std::fs::read_to_string(format!(
        "{}/tests/fixtures/maps/{name}",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap()
}

fn place_array() -> (Value, Vec<Value>) {
    let root = parse_body(&fixture("place-preview.json")).unwrap();
    let place = root[6].as_array().unwrap().clone();
    (root, place)
}

fn grow(place: &mut Vec<Value>, len: usize) {
    while place.len() <= len {
        place.push(Value::Null);
    }
}

#[test]
fn pagina_do_lugar_traz_os_campos_estruturados() {
    let p = parse_for(
        &fixture("place-preview.json"),
        "1s0x94dce40000a1b2c3:0x9000000000a1b2c3",
    )
    .unwrap();
    assert_eq!(p.name, "Padaria Exemplo Batel - Pães e Doces");
    assert_eq!(p.feature_id, "0x94dce40000a1b2c3:0x9000000000a1b2c3");
    assert_eq!(p.cid, "10376293541472219843");
    assert_eq!(p.place_id.as_deref(), Some("ChIJExemploPadaria0001AAA"));
    assert_eq!(p.knowledge_graph_id.as_deref(), Some("/g/11ex0001"));
    assert_eq!(
        p.categories,
        [
            "Padaria",
            "Restaurante de café da manhã",
            "Confeitaria",
            "Patisserie"
        ]
    );
    assert_eq!(
        p.address.as_deref(),
        Some("Rua Exemplo, 100 - Batel, Curitiba - PR, 80250-210")
    );
    assert_eq!(p.district.as_deref(), Some("Batel"));
    assert_eq!(p.city.as_deref(), Some("Curitiba"));
    assert_eq!(p.state.as_deref(), Some("PR"));
    assert_eq!(p.postal_code.as_deref(), Some("80250-210"));
    assert_eq!(p.phone.as_deref(), Some("(41) 3000-0001"));
    assert_eq!(p.phone_e164.as_deref(), Some("+554130000001"));
    assert_eq!(p.website.as_deref(), Some("http://padariaexemplo.com.br/"));
    assert!((p.latitude.unwrap() + 25.441).abs() < 1e-5);
    assert!((p.longitude.unwrap() + 49.278).abs() < 1e-5);
    assert_eq!(p.rating, Some(4.5));
    assert_eq!(p.time_zone.as_deref(), Some("America/Sao_Paulo"));
    assert_eq!(p.is_claimed, Some(true), "tem proprietário no perfil");
    assert!(!p.is_permanently_closed);
    assert!(
        !p.is_temporarily_closed,
        "\"Fechado · Abre às 06:30\" é status do momento"
    );
    assert!(
        p.attributes
            .iter()
            .any(|a| a == "Banheiro com acessibilidade para pessoas em cadeira de rodas")
    );
    assert!(!p.opening_hours.is_empty());
    assert_eq!(p.opening_hours[0].text, "quarta-feira: 06:30–20:30");
    assert!(!p.booking_links.iter().any(|l| l.contains("google.com")));
    assert!(p.filled_fields >= 10);
}

#[test]
fn lista_da_busca_traz_cada_lugar_uma_vez() {
    let places = parse_all(&fixture("search-list.json"));
    assert_eq!(places.len(), 3);
    let mut cids: Vec<_> = places.iter().map(|p| p.cid.clone()).collect();
    cids.dedup();
    assert_eq!(cids.len(), 3);
    assert!(
        places
            .iter()
            .all(|p| p.latitude.is_some() && p.rating.is_some() && p.place_id.is_some())
    );
    assert_eq!(places[1].name, "Panificadora Modelo Batel");
    assert_eq!(places[1].photos_total, Some(734));
}

#[test]
fn campos_da_sessao_com_login_avaliacoes_e_histograma() {
    let (_, mut place) = place_array();
    place[4][2] = json!("R$ 20–40");
    place[4][8] = json!(1703);
    grow(&mut place, 175);
    place[175] = json!([null, [null, 1], 0, [63, 42, 88, 293, 1217]]);
    let d = parse_place(&place).unwrap();
    assert_eq!(d.review_count, Some(1703));
    assert_eq!(d.price_range.as_deref(), Some("R$ 20–40"));
    assert_eq!(d.rating_histogram, Some([63, 42, 88, 293, 1217]));
}

#[test]
fn fechado_e_nao_reivindicado_sao_reconhecidos() {
    let (_, mut place) = place_array();
    place[57] = Value::Null;
    place[96] = json!([["Reivindicar esta empresa"]]);
    place[88] = json!(["Fechado permanentemente"]);
    let d = parse_place(&place).unwrap();
    assert_eq!(d.is_claimed, Some(false));
    assert!(d.is_permanently_closed);
}

#[test]
fn resposta_invalida_nao_quebra() {
    assert!(parse_all(")]}'\n<html>erro</html>").is_empty());
    assert!(parse_all("").is_empty());
    assert!(parse_for(&fixture("place-preview.json"), "0x1:0x2").is_none());
}

#[test]
fn fotos_e_avaliacoes_vem_do_json_do_lugar() {
    let (mut root, mut place) = place_array();
    grow(&mut place, 72);
    let hero = "https://lh5.googleusercontent.com/p/AF1QipHeroCover";
    let extra = "https://lh5.googleusercontent.com/p/AF1QipExtraPhoto";
    place[37] = json!([[[[null, null, null, null, null, null, [hero]]]]]);
    place[51] = json!([extra]);
    place[72] = json!([extra]);
    let d = parse_place(&place).unwrap();
    let h = d.heading_image_url.clone().unwrap();
    assert!(h.contains("googleusercontent.com") && h.ends_with("=w800-h600-k-no"));
    assert!(!d.photo_urls.is_empty());

    root[6] = Value::Array(place);
    let body = format!(")]}}'\n{root}");
    let photos = parse_photo_urls(&body);
    assert!(!photos.is_empty() && photos.iter().all(|u| u.contains("googleusercontent.com")));
}

#[test]
fn avaliacoes_ugc_sao_lidas_do_bloco_175() {
    let (mut root, mut place) = place_array();
    grow(&mut place, 175);
    let review_id = "ChdDSUhNMG9nS0VJQ0FnSUNXd2JfYjhRRRAB";
    let ugc = json!([
        review_id,
        [
            "ChIJExemploPadaria0001AAA",
            null,
            1,
            2,
            [
                null,
                null,
                ["https://www.google.com/maps/contrib/1"],
                null,
                null,
                [
                    "Maria Silva",
                    "https://lh3.googleusercontent.com/a-/avatar",
                    ["https://www.google.com/maps/contrib/1"],
                    "contrib-1",
                    null,
                    42,
                    null,
                    null,
                    null,
                    null,
                    ["Local Guide"]
                ]
            ],
            null,
            "2 weeks ago"
        ],
        [
            [5],
            null,
            ["https://lh5.googleusercontent.com/p/AF1QipPhoto"],
            null,
            null,
            null,
            null,
            null,
            null,
            null,
            null,
            null,
            null,
            null,
            null,
            [["Excelente atendimento e paes frescos."]]
        ]
    ]);
    let mut block = vec![Value::Null; 9];
    block.push(json!([ugc]));
    place[175] = Value::Array(block);
    let d = parse_place(&place).unwrap();
    assert_eq!(d.reviews.len(), 1);
    let r = &d.reviews[0];
    assert_eq!(r.reviewer_name, "Maria Silva");
    assert_eq!(r.rating_stars, 5);
    assert_eq!(r.reviewer_reviews_count, Some(42));
    assert_eq!(r.reviewer_short_stats, "Local Guide");
    assert!(r.text.contains("Excelente"));
    assert_eq!(r.review_id, review_id);
    assert_eq!(r.photo_urls.len(), 1);

    root[6] = Value::Array(place);
    let parsed = parse_reviews(&format!(")]}}'\n{root}"));
    assert_eq!(parsed[0].reviewer_name, "Maria Silva");
}
