//! IA local contra um llama-server falso (sem modelo, sem internet).

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use gl_ai::chat::Chat;
use gl_ai::drafts::{self, Author, Kind};
use gl_ai::questions::{self, Brain, Context, Fallback, LeadState, Local};
use gl_ai::sidecar::{ServerConfig, Sidecar};
use gl_ai::{SystemOne, models};
use serde_json::{Value, json};
use sha2::Digest;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

const BLOB: &[u8] = b"GGUF modelo de mentira para testar o download com retomada";

async fn read_request(sock: &mut TcpStream) -> (String, String, String) {
    let mut buf = Vec::new();
    let mut tmp = [0u8; 4096];
    loop {
        let n = sock.read(&mut tmp).await.unwrap_or(0);
        if n == 0 {
            break;
        }
        buf.extend_from_slice(&tmp[..n]);
        if let Some(end) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            let head = String::from_utf8_lossy(&buf[..end]).to_string();
            let len = head
                .lines()
                .find_map(|l| {
                    l.to_lowercase()
                        .strip_prefix("content-length:")
                        .map(|v| v.trim().parse::<usize>().unwrap_or(0))
                })
                .unwrap_or(0);
            while buf.len() < end + 4 + len {
                let n = sock.read(&mut tmp).await.unwrap_or(0);
                if n == 0 {
                    break;
                }
                buf.extend_from_slice(&tmp[..n]);
            }
            let body = String::from_utf8_lossy(&buf[end + 4..]).to_string();
            let path = head.split_whitespace().nth(1).unwrap_or("/").to_string();
            return (path, head, body);
        }
    }
    (String::new(), String::new(), String::new())
}

fn answer_for(q: &Value) -> Value {
    match q["type"].as_str().unwrap() {
        "noul" => json!({"type":"noul","noul":0.93}),
        "score" => {
            json!({"type":"score","score":3.2,"legend":{},"probabilities":{"3":0.7},"confidence":0.7})
        }
        _ => {
            let first = q["criteria"]
                .as_object()
                .unwrap()
                .keys()
                .next()
                .unwrap()
                .clone();
            // Escolhe "reuniao" quando existir, para testar o funil.
            let pick = if q["criteria"].get("reuniao").is_some() {
                "reuniao".to_string()
            } else {
                first
            };
            json!({"type":"choice","choice":pick,"probabilities":{pick.clone():0.88},"confidence":0.88})
        }
    }
}

fn sha256_hex(data: &[u8]) -> String {
    sha2::Sha256::digest(data)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

async fn handle(mut sock: TcpStream, calls: Arc<AtomicUsize>, broken: bool) {
    let (path, head, body) = read_request(&mut sock).await;
    calls.fetch_add(1, Ordering::SeqCst);
    let (status, ctype, extra, payload): (&str, &str, String, Vec<u8>) = if broken
        && path.starts_with("/v1/")
    {
        (
            "500 Internal Server Error",
            "text/plain",
            String::new(),
            b"falhou".to_vec(),
        )
    } else if path == "/health" {
        (
            "200 OK",
            "application/json",
            String::new(),
            br#"{"status":"ok"}"#.to_vec(),
        )
    } else if path == "/v1/systemone" {
        let req: Value = serde_json::from_str(&body).unwrap();
        let answers: serde_json::Map<String, Value> = req["questions"]
            .as_object()
            .unwrap()
            .iter()
            .map(|(k, q)| (k.clone(), answer_for(q)))
            .collect();
        (
            "200 OK",
            "application/json",
            String::new(),
            json!({"model":"d1-2B-Q4_K_M","answers":answers})
                .to_string()
                .into_bytes(),
        )
    } else if path == "/v1/chat/completions" {
        let req: Value = serde_json::from_str(&body).unwrap();
        assert_eq!(req["messages"][0]["role"], "system");
        let text = "```\nOlá! Aqui é Ana, da Studio Exemplo. Vi a Sorriso Batel no Google. Posso mandar uma ideia?\n```";
        (
            "200 OK",
            "application/json",
            String::new(),
            json!({"choices":[{"message":{"role":"assistant","content":text}}]})
                .to_string()
                .into_bytes(),
        )
    } else if path == "/hf/modelo.gguf" || path == "/hf-errado/modelo.gguf" {
        // Como o Hugging Face de hoje: o SHA-256 vem só no 302, e a CDN responde com o hash
        // Xet no `etag`, que também tem 64 dígitos mas não é SHA-256.
        let sha = if path.starts_with("/hf-errado") {
            "0".repeat(64)
        } else {
            sha256_hex(BLOB)
        };
        (
            "302 Found",
            "text/plain",
            format!("Location: /cdn/modelo.gguf\r\nx-linked-etag: \"{sha}\"\r\n"),
            Vec::new(),
        )
    } else if path == "/modelo.gguf" || path == "/cdn/modelo.gguf" {
        let tag = if path == "/cdn/modelo.gguf" {
            format!("etag: \"{}\"\r\n", "ab".repeat(32))
        } else {
            format!("x-linked-etag: \"{}\"\r\n", sha256_hex(BLOB))
        };
        let from = head.lines().find_map(|l| {
            l.to_lowercase()
                .strip_prefix("range: bytes=")
                .map(|v| v.trim_end_matches('-').parse::<usize>().unwrap())
        });
        match from {
            Some(f) => (
                "206 Partial Content",
                "application/octet-stream",
                tag,
                BLOB[f..].to_vec(),
            ),
            None => ("200 OK", "application/octet-stream", tag, BLOB.to_vec()),
        }
    } else {
        ("404 Not Found", "text/plain", String::new(), b"".to_vec())
    };
    let head = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\n{extra}Connection: close\r\n\r\n",
        payload.len()
    );
    let _ = sock.write_all(head.as_bytes()).await;
    let _ = sock.write_all(&payload).await;
}

async fn serve_on(listener: TcpListener, broken: bool) -> Arc<AtomicUsize> {
    let calls = Arc::new(AtomicUsize::new(0));
    let c = calls.clone();
    tokio::spawn(async move {
        loop {
            let Ok((sock, _)) = listener.accept().await else {
                break;
            };
            tokio::spawn(handle(sock, c.clone(), broken));
        }
    });
    calls
}

async fn serve(broken: bool) -> (String, Arc<AtomicUsize>) {
    let l = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", l.local_addr().unwrap());
    (base, serve_on(l, broken).await)
}

fn dentista() -> LeadState {
    LeadState {
        name: "Sorriso Batel - Odontologia".into(),
        categories: vec!["Dentista".into()],
        city: Some("Curitiba".into()),
        phone: Some("4130224567".into()),
        rating: Some(4.8),
        reviews: Some(120),
        ..Default::default()
    }
}

/// Entrada do servidor falso quando este binário de teste é iniciado como sidecar.
#[tokio::test]
async fn servidor_falso() {
    let Ok(port) = std::env::var("GL_FAKE_LLAMA_PORT") else {
        return;
    };
    let l = TcpListener::bind(format!("127.0.0.1:{port}"))
        .await
        .unwrap();
    serve_on(l, false).await;
    tokio::time::sleep(Duration::from_secs(600)).await;
}

#[tokio::test]
async fn triagem_pelo_d1() {
    let (base, _) = serve(false).await;
    let brain = Local::new(SystemOne::new(&base));
    let ctx = Context {
        keyword: "dentista".into(),
        offer: "criação de sites".into(),
    };
    let d = brain.screen(&dentista(), &ctx).await;
    assert_eq!(d.len(), 3);
    assert_eq!(
        (
            d[0].question.as_str(),
            d[0].option.as_str(),
            d[0].model.as_str()
        ),
        ("nicho@1", "sim", "d1-2B-Q4_K_M")
    );
    assert_eq!(d[1].question, "tipo_cadastro@2");
    assert_eq!(d[2].level(), Some(4));
    assert!(d.iter().all(|x| !x.needs_review));

    let stage = brain
        .stage_from_reply(&dentista(), "Pode me ligar amanhã")
        .await;
    assert_eq!(stage.option, "reuniao");

    let db = gl_db::Db::open_in_memory().unwrap();
    let p = db
        .create_project(&gl_db::NewProject::new("D", "dentista", "Curitiba"))
        .unwrap();
    let place = gl_core::maps::Place {
        cid: "1".into(),
        feature_id: "0x1:1".into(),
        name: "Sorriso".into(),
        ..Default::default()
    };
    let (lead, _) = db.save_place(p, &place, None, None).unwrap();
    questions::save(&db, lead, &d).unwrap();
    assert_eq!(db.decisions(lead).unwrap().len(), 3);
    let row = db.lead(lead).unwrap();
    assert_eq!((row.score, row.tier.as_deref()), (Some(80), Some("B")));
}

#[tokio::test]
async fn ia_fora_do_ar_cai_para_regras() {
    let (base, calls) = serve(true).await;
    let brain = Local::new(SystemOne::new(&base));
    let ctx = Context {
        keyword: "dentista".into(),
        offer: String::new(),
    };
    let d = brain.screen(&dentista(), &ctx).await;
    assert!(calls.load(Ordering::SeqCst) >= 1, "tentou a IA");
    assert!(d.iter().all(|x| x.model == "regras"));
    assert_eq!(d, Fallback.screen(&dentista(), &ctx).await);
    // Servidor inexistente: também cai para regras.
    let none = Local::new(SystemOne::new("http://127.0.0.1:9"));
    assert_eq!(
        none.outcome_from_note("caixa postal").await.option,
        "não atendeu"
    );

    let draft = drafts::write(
        Some(&Chat::new(&base)),
        Kind::WhatsappOpening,
        &dentista(),
        &ctx,
        &Author::default(),
    )
    .await;
    assert_eq!(draft.model, "modelo-base");
}

#[tokio::test]
async fn rascunho_pelo_lfm3() {
    let (base, _) = serve(false).await;
    let author = Author {
        name: "Ana".into(),
        company: "Studio Exemplo".into(),
    };
    let ctx = Context {
        keyword: "dentista".into(),
        offer: "criação de sites".into(),
    };
    let d = drafts::write(
        Some(&Chat::new(&base)),
        Kind::WhatsappOpening,
        &dentista(),
        &ctx,
        &author,
    )
    .await;
    assert_eq!(d.model, "LFM3-1.7B");
    assert_eq!(
        d.text,
        "Olá! Aqui é Ana, da Studio Exemplo. Vi a Sorriso Batel no Google. Posso mandar uma ideia?"
    );
}

#[tokio::test]
async fn baixa_modelo_com_retomada_e_conferencia() {
    let (base, _) = serve(false).await;
    let dir = tempfile::tempdir().unwrap();
    let dest = dir.path().join("modelo.gguf");
    // Simula um download interrompido no meio.
    tokio::fs::write(dest.with_extension("part"), &BLOB[..20])
        .await
        .unwrap();
    let mut seen = Vec::new();
    models::download(
        &format!("{base}/modelo.gguf"),
        &dest,
        Some(BLOB.len() as u64),
        |p| seen.push(p.done),
    )
    .await
    .unwrap();
    assert_eq!(tokio::fs::read(&dest).await.unwrap(), BLOB);
    assert_eq!(seen.first(), Some(&20), "retomou do byte 20");
    assert_eq!(seen.last(), Some(&(BLOB.len() as u64)));
    assert!(!dest.with_extension("part").exists());

    let err = models::download(
        &format!("{base}/modelo.gguf"),
        &dir.path().join("b.gguf"),
        Some(5),
        |_| {},
    )
    .await;
    assert!(
        matches!(err, Err(gl_ai::Error::Checksum { .. })),
        "tamanho errado é recusado"
    );
}

/// Teste no Windows (12/2026): o download real do d1-2B foi recusado com o arquivo certo,
/// porque a conferência usou o `etag` da CDN em vez do `x-linked-etag` do redirecionamento.
#[tokio::test]
async fn confere_pelo_sha_do_redirecionamento_e_nao_pelo_etag_da_cdn() {
    let (base, _) = serve(false).await;
    let dir = tempfile::tempdir().unwrap();
    let dest = dir.path().join("modelo.gguf");
    tokio::fs::write(dest.with_extension("part"), &BLOB[..10])
        .await
        .unwrap();
    models::download(
        &format!("{base}/hf/modelo.gguf"),
        &dest,
        Some(BLOB.len() as u64),
        |_| {},
    )
    .await
    .expect("aceita o arquivo certo, retomando depois do redirecionamento");
    assert_eq!(tokio::fs::read(&dest).await.unwrap(), BLOB);

    let err = models::download(
        &format!("{base}/hf-errado/modelo.gguf"),
        &dir.path().join("b.gguf"),
        Some(BLOB.len() as u64),
        |_| {},
    )
    .await;
    assert!(
        matches!(err, Err(gl_ai::Error::Checksum { .. })),
        "SHA-256 diferente do informado no redirecionamento é recusado: {err:?}"
    );
}

/// Arquivo de versão fixa (Chromium embarcado): o SHA-256 conhecido vale mais que o do servidor.
#[tokio::test]
async fn sha_fixo_vale_mais_que_o_do_servidor() {
    let (base, _) = serve(false).await;
    let dir = tempfile::tempdir().unwrap();
    let url = format!("{base}/cdn/modelo.gguf");
    let size = Some(BLOB.len() as u64);
    let ok = dir.path().join("ok.zip");
    models::download_verified(&url, &ok, size, Some(&sha256_hex(BLOB)), |_| {})
        .await
        .unwrap();
    assert_eq!(tokio::fs::read(&ok).await.unwrap(), BLOB);

    let ruim = dir.path().join("ruim.zip");
    let err = models::download_verified(&url, &ruim, size, Some(&"1".repeat(64)), |_| {}).await;
    assert!(matches!(err, Err(gl_ai::Error::Checksum { .. })), "{err:?}");
    assert!(!ruim.exists() && !ruim.with_extension("part").exists());
}

/// Teste no Windows (12/2026): no app instalado o llama-server falhou ao iniciar e cada lead
/// caiu nas regras sem deixar motivo. Agora a saída vai para o log e o erro traz o final dela.
#[tokio::test]
async fn servidor_que_cai_ao_iniciar_deixa_o_motivo_no_erro() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("llama-d1.log");
    // O próprio binário de teste com `--list` escreve a lista de testes e sai na hora.
    let config = ServerConfig {
        program: std::env::current_exe().unwrap(),
        args: vec!["--list".into()],
        env: Vec::new(),
        idle: Duration::from_secs(60),
        startup: Duration::from_secs(30),
        log: None,
    }
    .with_log(&log);
    let err = Sidecar::new(config)
        .base_url()
        .await
        .unwrap_err()
        .to_string();
    assert!(err.contains("terminou ao iniciar"), "{err}");
    assert!(err.contains(": test"), "o erro traz o fim do log: {err}");
    assert!(
        std::fs::read_to_string(&log)
            .unwrap()
            .contains("servidor_falso")
    );
}

#[tokio::test]
async fn sidecar_sobe_responde_e_fecha_parado() {
    let exe = std::env::current_exe().unwrap();
    let config = ServerConfig {
        program: exe,
        args: vec![
            "servidor_falso".into(),
            "--exact".into(),
            "--nocapture".into(),
            "--test-threads=1".into(),
        ],
        env: vec![("GL_FAKE_LLAMA_PORT".into(), "{port}".into())],
        idle: Duration::from_millis(300),
        startup: Duration::from_secs(30),
        log: None,
    };
    let side = Sidecar::new(config);
    let base = side.base_url().await.unwrap();
    assert_eq!(
        side.base_url().await.unwrap(),
        base,
        "reaproveita o processo"
    );
    let d = Local::new(SystemOne::new(&base))
        .outcome_from_note("marquei reunião")
        .await;
    assert_eq!(d.model, "d1-2B-Q4_K_M");
    assert!(!side.reap_idle().await, "ainda em uso");
    tokio::time::sleep(Duration::from_millis(400)).await;
    assert!(side.reap_idle().await, "fechou por ociosidade");
    assert!(!side.is_running().await);

    let bad = Sidecar::new(ServerConfig::decisions(
        "/nao/existe/llama-server",
        "x.gguf",
    ));
    assert!(matches!(bad.base_url().await, Err(gl_ai::Error::Spawn(_))));
}
