//! Validação e busca de CNPJ (14 dígitos com dígitos verificadores).

use std::sync::LazyLock;

use fancy_regex::Regex;

use crate::text::digits;

static CNPJ: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?<![\d./-])\d{2}\.?\d{3}\.?\d{3}\s?/?\s?\d{4}\s?-?\s?\d{2}(?![\d/-])").unwrap()
});

/// Os 14 dígitos quando o CNPJ é válido.
pub fn normalize(value: &str) -> Option<String> {
    let d = digits(value);
    (d.len() == 14 && valid_digits(d.as_bytes())).then_some(d)
}

pub fn is_valid(value: &str) -> bool {
    normalize(value).is_some()
}

/// 12.345.678/0001-95; sem CNPJ válido, devolve o texto aparado.
pub fn format(value: &str) -> String {
    match normalize(value) {
        Some(d) => format!(
            "{}.{}.{}/{}-{}",
            &d[..2],
            &d[2..5],
            &d[5..8],
            &d[8..12],
            &d[12..]
        ),
        None => value.trim().to_string(),
    }
}

/// CNPJs válidos no texto (rodapés costumam trazer "CNPJ: 12.345.678/0001-90").
pub fn find_in_text(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for m in CNPJ.find_iter(text).flatten() {
        if let Some(d) = normalize(m.as_str())
            && !out.contains(&d)
        {
            out.push(d);
        }
    }
    out
}

fn valid_digits(d: &[u8]) -> bool {
    if d.iter().all(|c| *c == d[0]) {
        return false;
    }
    const FIRST: [u32; 12] = [5, 4, 3, 2, 9, 8, 7, 6, 5, 4, 3, 2];
    const SECOND: [u32; 13] = [6, 5, 4, 3, 2, 9, 8, 7, 6, 5, 4, 3, 2];
    let check = |w: &[u32]| {
        let sum: u32 = w
            .iter()
            .enumerate()
            .map(|(i, k)| (d[i] - b'0') as u32 * k)
            .sum();
        let rest = sum % 11;
        if rest < 2 { 0 } else { 11 - rest }
    };
    check(&FIRST) == (d[12] - b'0') as u32 && check(&SECOND) == (d[13] - b'0') as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valida_e_formata() {
        assert!(is_valid("11.222.333/0001-81"));
        assert!(!is_valid("11.222.333/0001-82"));
        assert!(!is_valid("11111111111111"));
        assert_eq!(format("11222333000181"), "11.222.333/0001-81");
    }

    #[test]
    fn acha_no_rodape() {
        let t = "Padaria X LTDA - CNPJ: 11.222.333/0001-81 - Tel (41) 3000-0001";
        assert_eq!(find_in_text(t), vec!["11222333000181"]);
    }
}
