//! Navegador da coleta: usa o Chrome ou o Edge do PC e, se não houver nenhum, baixa uma vez
//! um Chromium aberto (licença BSD), de versão fixa, para a pasta do app.

use std::fs;
use std::path::{Path, PathBuf};

use gl_ai::models::{self, Progress};

/// Pacote do Chromium embarcado.
pub struct Build {
    pub revision: u32,
    pub url: &'static str,
    pub size: u64,
    pub sha256: &'static str,
}

/// Snapshot oficial do projeto Chromium para Windows x64 (159.0.8154.0), na posição do estável
/// 159. No teste
/// do Windows (12/2026) passou nos testes do motor e da coleta, e a coleta real trouxe 40 de 40.
/// O MD5 publicado pelo Google para o arquivo bate com o SHA-256 abaixo.
pub const CHROMIUM: Build = Build {
    revision: 1_739_871,
    url: "https://storage.googleapis.com/chromium-browser-snapshots/Win_x64/1739871/chrome-win.zip",
    size: 377_704_615,
    sha256: "1f64ba54679753406996d4f67de232fe9eb0f9ded142a172ed66791cdb37895e",
};

/// Arquivos do pacote que o app não usa. Só o executável de testes tem 366 MB.
const SKIP: &[&str] = &["interactive_ui_tests.exe"];

fn install_dir(dir: &Path) -> PathBuf {
    dir.join(format!("chromium-{}", CHROMIUM.revision))
}

/// Onde fica o `chrome.exe` do Chromium embarcado, baixado ou não.
pub fn bundled_exe(dir: &Path) -> PathBuf {
    install_dir(dir).join("chrome-win").join("chrome.exe")
}

/// O navegador a usar: o do PC (ou `GL_BROWSER_PATH`) e, na falta dele, o já baixado.
pub fn find(dir: &Path) -> Option<PathBuf> {
    gl_browser::find_browser().or_else(|| Some(bundled_exe(dir)).filter(|p| p.is_file()))
}

/// Etapa da preparação, para o cartão "Inicialização".
pub enum Step {
    Download(Progress),
    Extract,
}

/// Devolve o navegador, baixando e extraindo o Chromium antes se o PC não tiver nenhum.
pub async fn ensure(dir: &Path, mut on: impl FnMut(Step)) -> Result<PathBuf, String> {
    if let Some(p) = find(dir) {
        return Ok(p);
    }
    install(&CHROMIUM, &install_dir(dir), SKIP, "o navegador", &mut on).await?;
    let exe = bundled_exe(dir);
    if exe.is_file() {
        Ok(exe)
    } else {
        Err("o pacote do navegador veio sem o chrome.exe".into())
    }
}

/// Baixa o pacote (retomando e conferindo o SHA-256 fixo) e extrai em `target`. Serve para o
/// Chromium e para o llama.cpp. `nome` entra nas mensagens de erro ("o navegador").
pub async fn install(
    build: &Build,
    target: &Path,
    skip: &'static [&'static str],
    nome: &str,
    on: &mut impl FnMut(Step),
) -> Result<(), String> {
    let zip = target.with_extension("zip");
    // O pacote completo do instalador já deixa o .zip aqui: com o SHA-256 certo, nada é baixado.
    let local_ok = fs::metadata(&zip).is_ok_and(|m| m.len() == build.size)
        && models::sha256_file(&zip)
            .await
            .is_ok_and(|s| s.eq_ignore_ascii_case(build.sha256));
    if !local_ok {
        models::download_verified(build.url, &zip, Some(build.size), Some(build.sha256), |p| {
            on(Step::Download(p))
        })
        .await
        .map_err(|e| format!("não deu para baixar {nome}: {e}"))?;
    }
    on(Step::Extract);
    let (from, to) = (zip.clone(), target.to_path_buf());
    tokio::task::spawn_blocking(move || extract(&from, &to, skip))
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| format!("não deu para extrair {nome}: {e}"))?;
    let _ = fs::remove_file(&zip);
    Ok(())
}

/// Extrai numa pasta temporária e só depois troca o nome. Uma extração interrompida nunca
/// deixa um pacote pela metade no lugar.
fn extract(zip: &Path, target: &Path, skip: &[&str]) -> Result<(), String> {
    let err = |e: &dyn std::fmt::Display| e.to_string();
    let tmp = target.with_extension("tmp");
    let _ = fs::remove_dir_all(&tmp);
    let file = fs::File::open(zip).map_err(|e| err(&e))?;
    let mut archive = zip::ZipArchive::new(file).map_err(|e| err(&e))?;
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|e| err(&e))?;
        // Nome que sairia da pasta (`..`, caminho absoluto): ignora.
        let Some(rel) = entry.enclosed_name() else {
            continue;
        };
        if rel
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| skip.contains(&n))
        {
            continue;
        }
        let out = tmp.join(rel);
        if entry.is_dir() {
            fs::create_dir_all(&out).map_err(|e| err(&e))?;
            continue;
        }
        if let Some(parent) = out.parent() {
            fs::create_dir_all(parent).map_err(|e| err(&e))?;
        }
        let mut f = fs::File::create(&out).map_err(|e| err(&e))?;
        std::io::copy(&mut entry, &mut f).map_err(|e| err(&e))?;
    }
    let _ = fs::remove_dir_all(target);
    fs::rename(&tmp, target).map_err(|e| err(&e))
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use super::*;

    #[test]
    fn extrai_sem_o_executavel_de_testes_e_sem_sair_da_pasta() {
        let dir = tempfile::tempdir().unwrap();
        let zip_path = dir.path().join("pacote.zip");
        {
            let mut w = zip::ZipWriter::new(fs::File::create(&zip_path).unwrap());
            let opts = zip::write::SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Stored);
            for (name, body) in [
                ("chrome-win/chrome.exe", "exe"),
                ("chrome-win/locales/pt-BR.pak", "pak"),
                ("chrome-win/interactive_ui_tests.exe", "teste"),
                ("../fora.txt", "fora"),
            ] {
                w.start_file(name, opts).unwrap();
                w.write_all(body.as_bytes()).unwrap();
            }
            w.finish().unwrap();
        }
        let target = dir.path().join("navegador").join("chromium-1");
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        extract(&zip_path, &target, SKIP).unwrap();
        let win = target.join("chrome-win");
        assert_eq!(fs::read_to_string(win.join("chrome.exe")).unwrap(), "exe");
        assert!(win.join("locales").join("pt-BR.pak").is_file());
        assert!(!win.join("interactive_ui_tests.exe").exists());
        assert!(!dir.path().join("navegador").join("fora.txt").exists());
        assert!(!dir.path().join("fora.txt").exists());
        assert!(!target.with_extension("tmp").exists());
    }

    /// O pacote completo do instalador deixa o .zip na pasta; com o SHA-256 certo, `install`
    /// extrai sem tocar na internet (a URL aqui nem existe).
    #[tokio::test]
    async fn usa_o_pacote_do_instalador_sem_baixar() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("pacote-1");
        let zip_path = target.with_extension("zip");
        {
            let mut w = zip::ZipWriter::new(fs::File::create(&zip_path).unwrap());
            let opts = zip::write::SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Stored);
            w.start_file("app.exe", opts).unwrap();
            w.write_all(b"exe").unwrap();
            w.finish().unwrap();
        }
        let bytes = fs::read(&zip_path).unwrap();
        let sha = models::sha256_file(&zip_path).await.unwrap();
        let build = Build {
            revision: 1,
            url: "http://127.0.0.1:9/nao-existe.zip",
            size: bytes.len() as u64,
            sha256: Box::leak(sha.into_boxed_str()),
        };
        let mut baixou = false;
        install(&build, &target, &[], "o pacote", &mut |s| {
            if matches!(s, Step::Download(_)) {
                baixou = true;
            }
        })
        .await
        .unwrap();
        assert!(!baixou, "não tentou baixar");
        assert_eq!(fs::read_to_string(target.join("app.exe")).unwrap(), "exe");
        assert!(!zip_path.exists(), "o .zip sai depois de extraído");
    }

    #[test]
    fn caminho_do_chromium_embarcado() {
        let p = bundled_exe(Path::new("dados"));
        assert!(p.ends_with("chromium-1739871/chrome-win/chrome.exe"));
    }
}
