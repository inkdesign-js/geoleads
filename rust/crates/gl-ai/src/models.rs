//! Modelos da IA local: catálogo, download na primeira ativação (com retomada e progresso)
//! e conferência do arquivo pelo SHA-256 que o Hugging Face informa.

use std::path::{Path, PathBuf};
use std::time::Duration;

use sha2::{Digest, Sha256};
use tokio::fs::{self, OpenOptions};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModelFile {
    pub name: &'static str,
    pub repo: &'static str,
    pub file: &'static str,
    pub size: u64,
    pub role: &'static str,
}

impl ModelFile {
    pub fn url(&self) -> String {
        format!(
            "https://huggingface.co/{}/resolve/main/{}",
            self.repo, self.file
        )
    }

    pub fn path_in(&self, dir: &Path) -> PathBuf {
        dir.join(self.file)
    }
}

/// d1-2B: decisões calibradas (licença LFM 1.0, ver o arquivo LICENSE do repositório).
pub const D1_2B: ModelFile = ModelFile {
    name: "d1-2B",
    repo: "LiquidAI/d1-2B-GGUF",
    file: "d1-2B-Q4_K_M.gguf",
    size: 1_099_629_888,
    role: "decisões",
};

/// LFM3-1.7B: rascunhos de mensagem e roteiro.
pub const LFM3_1_7B: ModelFile = ModelFile {
    name: "LFM3-1.7B",
    repo: "LiquidAI/LFM3-1.7B-GGUF",
    file: "LFM3-1.7B-Q4_K_M.gguf",
    size: 1_099_627_808,
    role: "rascunhos",
};

pub const CATALOG: [ModelFile; 2] = [D1_2B, LFM3_1_7B];

/// Progresso do download.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Progress {
    pub done: u64,
    pub total: u64,
}

/// O modelo já está baixado e com o tamanho certo?
pub async fn is_installed(model: &ModelFile, dir: &Path) -> bool {
    fs::metadata(model.path_in(dir))
        .await
        .is_ok_and(|m| m.len() == model.size)
}

/// SHA-256 de um arquivo, em hexadecimal.
pub async fn sha256_file(path: &Path) -> crate::Result<String> {
    let mut f = fs::File::open(path).await?;
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 1 << 20];
    loop {
        let n = f.read(&mut buf).await?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(h.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

/// SHA-256 informado pelo Hugging Face no cabeçalho `x-linked-etag`, se houver.
fn linked_sha(headers: &reqwest::header::HeaderMap) -> Option<String> {
    let v = headers.get("x-linked-etag")?.to_str().ok()?;
    let v = v
        .trim_matches('"')
        .trim_start_matches("W/")
        .trim_matches('"')
        .to_lowercase();
    (v.len() == 64 && v.chars().all(|c| c.is_ascii_hexdigit())).then_some(v)
}

/// Baixa `url` para `dest`, retomando um `.part` interrompido. Se o servidor informar o
/// SHA-256 (`x-linked-etag` do Hugging Face), confere antes de aceitar o arquivo.
///
/// Os redirecionamentos são seguidos à mão. O Hugging Face manda o SHA-256 só no 302, e a
/// CDN de destino responde com o hash Xet no `etag`, que também tem 64 dígitos mas é outra
/// coisa. Por isso o `etag` comum nunca é usado na conferência.
pub async fn download(
    url: &str,
    dest: &Path,
    expected_size: Option<u64>,
    on_progress: impl FnMut(Progress),
) -> crate::Result<()> {
    download_verified(url, dest, expected_size, None, on_progress).await
}

/// Como [`download`], mas com o SHA-256 conhecido de antemão (arquivo de versão fixa, como o
/// Chromium embarcado). O SHA informado aqui vale mais que o do servidor.
pub async fn download_verified(
    url: &str,
    dest: &Path,
    expected_size: Option<u64>,
    pinned_sha: Option<&str>,
    mut on_progress: impl FnMut(Progress),
) -> crate::Result<()> {
    let part = dest.with_extension("part");
    if let Some(dir) = dest.parent() {
        fs::create_dir_all(dir).await?;
    }
    let have = fs::metadata(&part).await.map(|m| m.len()).unwrap_or(0);
    let client = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(20))
        .read_timeout(Duration::from_secs(60))
        .redirect(reqwest::redirect::Policy::none())
        .build()?;
    let mut current =
        reqwest::Url::parse(url).map_err(|e| crate::Error::Protocol(e.to_string()))?;
    let mut expected_sha = None;
    let mut hops = 0;
    let mut resp = loop {
        let mut req = client.get(current.clone());
        if have > 0 {
            req = req.header("Range", format!("bytes={have}-"));
        }
        let resp = req.send().await?;
        if let Some(sha) = linked_sha(resp.headers()) {
            expected_sha = Some(sha);
        }
        if !resp.status().is_redirection() {
            break resp;
        }
        hops += 1;
        let next = resp
            .headers()
            .get(reqwest::header::LOCATION)
            .and_then(|v| v.to_str().ok())
            .and_then(|loc| current.join(loc).ok());
        match next {
            Some(next) if hops <= 10 => current = next,
            _ => {
                return Err(crate::Error::Status {
                    status: resp.status().as_u16(),
                    body: format!("redirecionamento inválido em {current}"),
                });
            }
        }
    };
    let status = resp.status().as_u16();
    if status != 200 && status != 206 {
        return Err(crate::Error::Status {
            status,
            body: url.to_string(),
        });
    }
    // 200 numa retomada: o servidor ignorou o Range, recomeça do zero.
    let resume = status == 206 && have > 0;
    let mut file = OpenOptions::new()
        .create(true)
        .write(true)
        .append(resume)
        .truncate(!resume)
        .open(&part)
        .await?;
    let mut done = if resume { have } else { 0 };
    let total = expected_size
        .or(resp.content_length().map(|l| l + done))
        .unwrap_or(0);
    on_progress(Progress { done, total });
    while let Some(chunk) = resp.chunk().await? {
        file.write_all(&chunk).await?;
        done += chunk.len() as u64;
        on_progress(Progress { done, total });
    }
    file.flush().await?;
    drop(file);
    if let Some(size) = expected_size
        && done != size
    {
        return Err(crate::Error::Checksum {
            expected: format!("{size} bytes"),
            actual: format!("{done} bytes"),
        });
    }
    if let Some(sha) = pinned_sha.map(str::to_lowercase).or(expected_sha) {
        let actual = sha256_file(&part).await?;
        if actual != sha {
            let _ = fs::remove_file(&part).await;
            return Err(crate::Error::Checksum {
                expected: sha,
                actual,
            });
        }
    }
    fs::rename(&part, dest).await?;
    Ok(())
}

/// Baixa o modelo do catálogo para `dir`, se ainda não estiver lá.
pub async fn ensure(
    model: &ModelFile,
    dir: &Path,
    on_progress: impl FnMut(Progress),
) -> crate::Result<PathBuf> {
    let path = model.path_in(dir);
    if !is_installed(model, dir).await {
        download(&model.url(), &path, Some(model.size), on_progress).await?;
    }
    Ok(path)
}
