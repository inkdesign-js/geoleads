//! Varredura em grade para passar do teto de resultados de uma busca do Maps (cerca de 20 sem
//! login, ~120 com): a área vista na primeira busca é coberta por pontos com zoom de bairro, do
//! centro para fora. Os resultados repetidos são descartados pelo CID.

use std::sync::LazyLock;

use regex::Regex;
use serde::{Deserialize, Serialize};

static VIEWPORT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"@(-?[0-9]{1,3}[.][0-9]+),(-?[0-9]{1,3}[.][0-9]+),([0-9]{1,2}(?:[.][0-9]+)?)z")
        .unwrap()
});

/// Um ponto da varredura: centro e zoom da busca ("@lat,lng,zoomz").
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Cell {
    pub latitude: f64,
    pub longitude: f64,
    pub zoom: u8,
}

impl Cell {
    /// Trecho de URL do Maps: "@-15.7942,-47.8822,12z".
    pub fn to_maps_viewport(&self) -> String {
        format!(
            "@{},{},{}z",
            fmt6(self.latitude),
            fmt6(self.longitude),
            self.zoom
        )
    }
}

/// Até 6 casas, sem zeros à direita (equivalente ao "0.######" do .NET).
fn fmt6(v: f64) -> String {
    let s = format!("{v:.6}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" { "0".into() } else { s.into() }
}

/// Centro e zoom de uma URL do Maps ("/@-15.79,-47.88,12z/"), ou `None`.
pub fn parse_viewport(url: &str) -> Option<Cell> {
    let m = VIEWPORT.captures(url)?;
    let lat: f64 = m[1].parse().ok()?;
    let lng: f64 = m[2].parse().ok()?;
    let zoom: f64 = m[3].parse().ok()?;
    if lat.abs() > 90.0 || lng.abs() > 180.0 {
        return None;
    }
    Some(Cell {
        latitude: lat,
        longitude: lng,
        zoom: zoom.round() as u8,
    })
}

/// Pontos que cobrem a área visível no zoom da busca (entre 11 e 14), com células de zoom
/// `cell_zoom`, em espiral a partir do centro. O próprio centro fica de fora (já foi buscado).
pub fn build(center: Cell, max_cells: usize, cell_zoom: u8) -> Vec<Cell> {
    let mut cells = Vec::new();
    if max_cells == 0 {
        return cells;
    }
    let area_zoom = center.zoom.clamp(11, 14) as i32;
    // Largura de 1024 px no zoom z, em graus de longitude; a latitude encolhe com o cosseno.
    let span = |z: i32| 1024.0 * 360.0 / (256.0 * 2f64.powi(z));
    let area_span_lng = span(area_zoom);
    let cell_span_lng = span(cell_zoom as i32);
    let cos_lat = center.latitude.to_radians().cos().max(0.2);
    let step_lng = cell_span_lng * 0.8;
    let step_lat = cell_span_lng * 0.6 * cos_lat;
    let rings = ((area_span_lng / 2.0 / step_lng).ceil() as i32).max(1);
    let round6 = |v: f64| (v * 1e6).round() / 1e6;
    'outer: for ring in 1..=rings {
        for dy in -ring..=ring {
            for dx in -ring..=ring {
                if dx.abs().max(dy.abs()) != ring {
                    continue;
                }
                if cells.len() >= max_cells {
                    break 'outer;
                }
                cells.push(Cell {
                    latitude: round6(center.latitude + dy as f64 * step_lat),
                    longitude: round6(center.longitude + dx as f64 * step_lng),
                    zoom: cell_zoom,
                });
            }
        }
    }
    cells
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn viewport_eh_lido_da_url() {
        let c = parse_viewport(
            "https://www.google.com/maps/search/condominios/@-15.7942,-47.8822,12z/data=!3m1",
        )
        .unwrap();
        assert!((c.latitude + 15.7942).abs() < 1e-4 && (c.longitude + 47.8822).abs() < 1e-4);
        assert_eq!(c.zoom, 12);
        assert!(
            parse_viewport("https://www.google.com/maps/search/condominios?hl=pt-BR").is_none()
        );
    }

    #[test]
    fn grade_cobre_a_area_do_centro_para_fora_sem_repetir() {
        let center = Cell {
            latitude: -15.7942,
            longitude: -47.8822,
            zoom: 12,
        };
        let cells = build(center, 60, 15);
        assert_eq!(cells.len(), 60);
        assert!(cells.iter().all(|c| c.zoom == 15));
        let unique: HashSet<_> = cells.iter().map(Cell::to_maps_viewport).collect();
        assert_eq!(unique.len(), cells.len());
        assert!(
            !cells
                .iter()
                .any(|c| c.latitude == center.latitude && c.longitude == center.longitude)
        );
        let dist = |c: &Cell| {
            ((c.latitude - center.latitude).powi(2) + (c.longitude - center.longitude).powi(2))
                .sqrt()
        };
        assert!(dist(&cells[0]) < dist(cells.last().unwrap()));
        assert!(
            cells
                .iter()
                .map(|c| (c.longitude - center.longitude).abs())
                .fold(0.0, f64::max)
                <= 0.36
        );
        assert_eq!(center.to_maps_viewport(), "@-15.7942,-47.8822,12z");
    }
}
