//! Endereços de busca do Maps. Porte de `MapsQueryUrlBuilder`.

use gl_core::maps::grid::Cell;
use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, utf8_percent_encode};

/// Como o `Uri.EscapeDataString` do .NET: só letras, dígitos e `-._~` passam.
const DATA: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'.')
    .remove(b'_')
    .remove(b'~');

pub const GOOGLE: &str = "https://www.google.com";

/// "padaria" + "Batel, Curitiba" → "Batel, Curitiba padaria" (local antes, como o app atual).
pub fn search_text(keyword: &str, location: &str) -> String {
    [location.trim(), keyword.trim()]
        .iter()
        .filter(|p| !p.is_empty())
        .copied()
        .collect::<Vec<_>>()
        .join(" ")
}

/// `{base}/maps/search/{texto}[/@lat,lng,zoomz]?hl={idioma}`.
pub fn search_url(base: &str, text: &str, cell: Option<&Cell>, language: &str) -> String {
    let language = if language.trim().is_empty() {
        "pt-BR"
    } else {
        language.trim()
    };
    let viewport = cell
        .map(|c| format!("/{}", c.to_maps_viewport()))
        .unwrap_or_default();
    format!(
        "{}/maps/search/{}{viewport}?hl={}",
        base.trim_end_matches('/'),
        utf8_percent_encode(text, DATA),
        utf8_percent_encode(language, DATA)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn monta_a_busca() {
        assert_eq!(
            search_text("padaria", " Batel, Curitiba "),
            "Batel, Curitiba padaria"
        );
        assert_eq!(search_text("padaria", ""), "padaria");
        assert_eq!(
            search_url(GOOGLE, "Batel, Curitiba padaria", None, ""),
            "https://www.google.com/maps/search/Batel%2C%20Curitiba%20padaria?hl=pt-BR"
        );
        let cell = Cell {
            latitude: -25.44,
            longitude: -49.29,
            zoom: 15,
        };
        assert_eq!(
            search_url("http://127.0.0.1:9/", "pão", Some(&cell), "pt-BR"),
            "http://127.0.0.1:9/maps/search/p%C3%A3o/@-25.44,-49.29,15z?hl=pt-BR"
        );
    }
}
