//! Utilidades de texto compartilhadas.

/// Troca espaços especiais (NBSP, NNBSP) e sequências de brancos por um espaço só e apara;
/// `None` quando sobra texto vazio.
pub fn clean(value: Option<&str>) -> Option<String> {
    let v = value?;
    let mut out = String::with_capacity(v.len());
    let mut space = false;
    for c in v.chars() {
        let c = if c == '\u{A0}' || c == '\u{202F}' {
            ' '
        } else {
            c
        };
        if c.is_whitespace() {
            space = true;
        } else {
            if space && !out.is_empty() {
                out.push(' ');
            }
            space = false;
            out.push(c);
        }
    }
    (!out.is_empty()).then_some(out)
}

/// Apenas os dígitos ASCII do texto.
pub fn digits(value: &str) -> String {
    value.chars().filter(char::is_ascii_digit).collect()
}

/// Letra sem acento ("ç" → "c", "Ã" → "A"). Cobre o Latin-1 e o Latin Extended-A, que é o que
/// aparece em nomes brasileiros; o resto passa igual.
fn strip_accent(c: char) -> char {
    match c {
        'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' | 'ā' | 'ă' | 'ą' => 'a',
        'À' | 'Á' | 'Â' | 'Ã' | 'Ä' | 'Å' | 'Ā' | 'Ă' | 'Ą' => 'A',
        'è' | 'é' | 'ê' | 'ë' | 'ē' | 'ĕ' | 'ė' | 'ę' | 'ě' => 'e',
        'È' | 'É' | 'Ê' | 'Ë' | 'Ē' | 'Ĕ' | 'Ė' | 'Ę' | 'Ě' => 'E',
        'ì' | 'í' | 'î' | 'ï' | 'ĩ' | 'ī' | 'ĭ' | 'į' => 'i',
        'Ì' | 'Í' | 'Î' | 'Ï' | 'Ĩ' | 'Ī' | 'Ĭ' | 'Į' | 'İ' => 'I',
        'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' | 'ō' | 'ŏ' | 'ő' => 'o',
        'Ò' | 'Ó' | 'Ô' | 'Õ' | 'Ö' | 'Ø' | 'Ō' | 'Ŏ' | 'Ő' => 'O',
        'ù' | 'ú' | 'û' | 'ü' | 'ũ' | 'ū' | 'ŭ' | 'ů' | 'ű' | 'ų' => 'u',
        'Ù' | 'Ú' | 'Û' | 'Ü' | 'Ũ' | 'Ū' | 'Ŭ' | 'Ů' | 'Ű' | 'Ų' => 'U',
        'ç' | 'ć' | 'ĉ' | 'ċ' | 'č' => 'c',
        'Ç' | 'Ć' | 'Ĉ' | 'Ċ' | 'Č' => 'C',
        'ñ' | 'ń' | 'ņ' | 'ň' => 'n',
        'Ñ' | 'Ń' | 'Ņ' | 'Ň' => 'N',
        'ý' | 'ÿ' => 'y',
        'Ý' | 'Ÿ' => 'Y',
        _ => c,
    }
}

/// Chave de texto: minúsculas, sem acentos e com um espaço só entre palavras
/// (porte de `TextKey.Normalize`).
pub fn key(value: &str) -> String {
    let folded: String = value
        .chars()
        .map(strip_accent)
        .collect::<String>()
        .to_lowercase();
    folded.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// "São Paulo" → "sao-paulo".
pub fn slug(value: &str, separator: char) -> String {
    let k = key(&value.replace('&', "e"));
    let mut out = String::with_capacity(k.len());
    for word in k
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| !w.is_empty())
    {
        if !out.is_empty() {
            out.push(separator);
        }
        out.push_str(word);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limpa_espacos_especiais() {
        assert_eq!(clean(Some("  a\u{A0} b\n\tc ")), Some("a b c".into()));
        assert_eq!(clean(Some(" \u{202F} ")), None);
        assert_eq!(clean(None), None);
    }

    #[test]
    fn chave_sem_acento() {
        assert_eq!(key("  Padaria  SÃO José\t"), "padaria sao jose");
        assert_eq!(key("Açougue Ótica Ñandú"), "acougue otica nandu");
        assert_eq!(slug("São Paulo & Cia.", '-'), "sao-paulo-e-cia");
    }
}
