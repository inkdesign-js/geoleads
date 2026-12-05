//! Servidor da IA local (llama.cpp). Antes, o app só subia os modelos com o caminho do
//! `llama-server.exe` preenchido em Configurações; com o campo vazio (o padrão), tudo caía
//! nas regras fixas mesmo com os dois modelos baixados (teste no Windows, 12/2026).
//!
//! Agora o app procura o servidor sozinho e, se não houver nenhum, baixa uma vez o llama.cpp
//! de versão fixa (licença MIT), conferido pelo SHA-256 publicado no GitHub.

use std::path::{Path, PathBuf};

use crate::navegador::{Build, Step, install};

/// llama.cpp b12938 para Windows x64 com Vulkan: usa a placa de vídeo (NVIDIA, AMD ou Intel)
/// e cai para a CPU sozinho quando não há placa compatível. No teste: 5,4 s pela GPU (depois
/// da primeira vez, que compila os shaders) e 15,4 s só com a CPU, para a triagem e o
/// rascunho do exemplo. Tem a API `/v1/systemone` que o d1 usa.
pub const LLAMA: Build = Build {
    revision: 12_938,
    url: "https://github.com/ggml-org/llama.cpp/releases/download/b12938/llama-b12938-bin-win-vulkan-x64.zip",
    size: 38_116_113,
    sha256: "81ccef75ae8360da599ab110920739e4eb8155b276825f6e377d87e0e481f94b",
};

fn install_dir(dir: &Path) -> PathBuf {
    dir.join(format!("llama-b{}", LLAMA.revision))
}

/// Onde fica o `llama-server.exe` baixado pelo app.
pub fn bundled_exe(dir: &Path) -> PathBuf {
    install_dir(dir).join("llama-server.exe")
}

/// O servidor a usar, nesta ordem: o caminho de Configurações, o baixado pelo app,
/// `C:\llama.cpp\llama-server.exe` e o PATH.
pub fn find(configured: &str, dir: &Path) -> Option<PathBuf> {
    let configured = PathBuf::from(configured.trim());
    let mut candidates = Vec::new();
    if !configured.as_os_str().is_empty() {
        candidates.push(configured);
    }
    candidates.push(bundled_exe(dir));
    if cfg!(windows) {
        candidates.push(PathBuf::from(r"C:\llama.cpp\llama-server.exe"));
    }
    let exe = if cfg!(windows) {
        "llama-server.exe"
    } else {
        "llama-server"
    };
    if let Some(path) = std::env::var_os("PATH") {
        candidates.extend(std::env::split_paths(&path).map(|p| p.join(exe)));
    }
    candidates.into_iter().find(|p| p.is_file())
}

/// Devolve o servidor, baixando o llama.cpp antes se não houver nenhum (só no Windows).
pub async fn ensure(
    configured: &str,
    dir: &Path,
    mut on: impl FnMut(Step),
) -> Result<PathBuf, String> {
    if let Some(p) = find(configured, dir) {
        return Ok(p);
    }
    if !cfg!(windows) {
        return Err("instale o llama.cpp e informe o llama-server em Configurações".into());
    }
    install(&LLAMA, &install_dir(dir), &[], "o llama.cpp", &mut on).await?;
    let exe = bundled_exe(dir);
    if exe.is_file() {
        Ok(exe)
    } else {
        Err("o pacote do llama.cpp veio sem o llama-server.exe".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn acha_o_servidor_sem_configuracao() {
        let dir = tempfile::tempdir().unwrap();
        // Nada instalado (e um caminho de Configurações que não existe): nada achado aqui.
        let none = find(r"Z:\nao\existe\llama-server.exe", dir.path());
        assert!(none.is_none_or(|p| !p.starts_with(dir.path())));

        // Baixado pelo app: achado com o campo de Configurações vazio.
        let exe = bundled_exe(dir.path());
        std::fs::create_dir_all(exe.parent().unwrap()).unwrap();
        std::fs::write(&exe, b"").unwrap();
        assert_eq!(find("", dir.path()).as_deref(), Some(exe.as_path()));

        // O caminho de Configurações vem antes do baixado.
        let outro = dir.path().join("meu-llama.exe");
        std::fs::write(&outro, b"").unwrap();
        assert_eq!(
            find(outro.to_str().unwrap(), dir.path()).as_deref(),
            Some(outro.as_path())
        );
    }
}
