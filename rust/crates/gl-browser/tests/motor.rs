//! Testes do motor contra páginas locais (sem internet). Precisam de um Chrome, Edge ou Chromium
//! instalado; sem nenhum, os testes avisam e passam em branco.

use std::time::Duration;

use gl_browser::{Browser, Options, ScreencastOptions, find_browser};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

const PAGE: &str = r#"<!doctype html><html><head><title>Lugares de teste</title></head><body>
<h1>Padarias</h1>
<div class="card destaque" role="article" data-id="1">Padaria Exemplo Batel</div>
<div class="card" role="article" data-id="2">Panificadora Modelo</div>
<div class="card" role="article" data-id="3">Padaria América</div>
<a id="zap" href="https://wa.me/5541998761234">Fale no WhatsApp</a>
<button id="b" onclick="this.textContent='Clicado'">Clique aqui</button>
<input id="q">
<div id="lista" style="height:120px; overflow:auto"></div>
<div id="host"></div>
<iframe src="/frame" width="300" height="80"></iframe>
<script>
  const l = document.getElementById('lista');
  for (let i = 0; i < 60; i++) { const d = document.createElement('div'); d.textContent = 'item ' + i; l.appendChild(d); }
  const s = document.getElementById('host').attachShadow({ mode: 'open' });
  s.innerHTML = '<span class="sombra">dentro da sombra</span>';
  setTimeout(() => fetch('/api/maps/preview/place?pb=1'), 200);
</script>
</body></html>"#;

const FRAME: &str = "<!doctype html><p class='no-iframe'>texto do iframe</p>";
const MAPS_JSON: &str = ")]}'\n[null,[\"0x1:0x2\",\"Lugar\"]]";

/// Servidor HTTP mínimo: só o necessário para as páginas de teste.
async fn serve() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        loop {
            let Ok((mut sock, _)) = listener.accept().await else {
                break;
            };
            tokio::spawn(async move {
                let mut buf = vec![0u8; 8192];
                let n = sock.read(&mut buf).await.unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..n]);
                let path = req.split_whitespace().nth(1).unwrap_or("/").to_string();
                let (ctype, body, extra) = if path.starts_with("/api/maps") {
                    ("application/json", MAPS_JSON, "")
                } else if path.starts_with("/frame") {
                    ("text/html; charset=utf-8", FRAME, "")
                } else if path.starts_with("/favicon") {
                    ("text/plain", "", "")
                } else {
                    (
                        "text/html; charset=utf-8",
                        PAGE,
                        "Set-Cookie: sessao=abc123; Path=/\r\n",
                    )
                };
                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\n{extra}Connection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = sock.write_all(resp.as_bytes()).await;
            });
        }
    });
    format!("http://{addr}")
}

async fn open() -> Option<(Browser, gl_browser::Tab, String)> {
    if find_browser().is_none() {
        eprintln!("sem navegador instalado: teste ignorado");
        return None;
    }
    let base = serve().await;
    let browser = Browser::launch(Options::default().headless(true))
        .await
        .expect("abrir navegador");
    let tab = browser.new_tab().await.expect("nova aba");
    Some((browser, tab, base))
}

#[tokio::test(flavor = "multi_thread")]
async fn abre_navega_e_localiza() {
    let Some((browser, tab, base)) = open().await else {
        return;
    };
    tab.get(&base).await.unwrap();
    assert_eq!(tab.title().await.unwrap(), "Lugares de teste");
    assert!(tab.url().await.unwrap().starts_with(&base));

    let cards = tab.find_all(".card").await.unwrap();
    assert_eq!(cards.len(), 3);
    assert_eq!(
        cards[0].attr("data-id").await.unwrap().as_deref(),
        Some("1")
    );
    assert_eq!(tab.find_all("@role=article").await.unwrap().len(), 3);
    assert_eq!(
        tab.find_all("css:div.card.destaque").await.unwrap().len(),
        1
    );
    assert_eq!(
        tab.find_all("x://div[@data-id='2']").await.unwrap().len(),
        1
    );

    let zap = tab
        .find("tag:a@@href:wa.me@@text():Fale")
        .await
        .unwrap()
        .expect("link do WhatsApp");
    assert_eq!(zap.text().await.unwrap(), "Fale no WhatsApp");
    let padaria = tab
        .find("text=Padaria América")
        .await
        .unwrap()
        .expect("texto exato");
    assert_eq!(padaria.attr("data-id").await.unwrap().as_deref(), Some("3"));
    assert!(
        tab.find("text=Padaria").await.unwrap().is_none(),
        "texto exato não aceita parte"
    );
    browser.close().await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn atravessa_sombra_e_iframe() {
    let Some((browser, tab, base)) = open().await else {
        return;
    };
    tab.get(&base).await.unwrap();
    let sombra = tab
        .wait_for(".sombra", Duration::from_secs(5))
        .await
        .unwrap();
    assert_eq!(sombra.text().await.unwrap(), "dentro da sombra");
    let frame = tab
        .wait_for("text:texto do iframe", Duration::from_secs(5))
        .await
        .unwrap();
    assert_eq!(
        frame.attr("class").await.unwrap().as_deref(),
        Some("no-iframe")
    );
    browser.close().await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn clica_digita_e_rola() {
    let Some((browser, tab, base)) = open().await else {
        return;
    };
    tab.get(&base).await.unwrap();
    tab.find("#b")
        .await
        .unwrap()
        .unwrap()
        .click()
        .await
        .unwrap();
    assert_eq!(
        tab.find("#b").await.unwrap().unwrap().text().await.unwrap(),
        "Clicado"
    );

    tab.find("#q")
        .await
        .unwrap()
        .unwrap()
        .input("pet shop curitiba")
        .await
        .unwrap();
    assert_eq!(
        tab.eval("document.getElementById('q').value")
            .await
            .unwrap(),
        "pet shop curitiba"
    );

    tab.find("#lista")
        .await
        .unwrap()
        .unwrap()
        .scroll_to_bottom()
        .await
        .unwrap();
    let top = tab
        .eval("document.getElementById('lista').scrollTop")
        .await
        .unwrap();
    assert!(top.as_f64().unwrap() > 100.0, "painel rolou: {top}");
    browser.close().await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn escuta_a_resposta_do_maps_e_le_cookies() {
    let Some((browser, tab, base)) = open().await else {
        return;
    };
    let mut listener = tab
        .listen(&["/maps/preview/place", "tbm=map"])
        .await
        .unwrap();
    tab.get(&base).await.unwrap();
    let packet = listener
        .wait(Duration::from_secs(10))
        .await
        .expect("resposta capturada");
    assert!(packet.url.contains("/api/maps/preview/place"));
    assert_eq!(packet.status, 200);
    assert_eq!(packet.body, MAPS_JSON);

    assert!(
        tab.cookie_header(&base)
            .await
            .unwrap()
            .contains("sessao=abc123")
    );
    assert!(
        tab.cookies()
            .await
            .unwrap()
            .iter()
            .any(|c| c.name == "sessao")
    );
    browser.close().await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn transmite_quadros_ao_vivo() {
    let Some((browser, tab, base)) = open().await else {
        return;
    };
    let mut cast = tab.screencast(ScreencastOptions::default()).await.unwrap();
    tab.get(&base).await.unwrap();
    // Página parada não gera quadro: troca a cor a cada tentativa para forçar uma pintura nova
    // (num runner de CI lento a primeira pintura pode sair antes do screencast ligar).
    let mut frame = None;
    for i in 0..20 {
        let cor = if i % 2 == 0 { "#F5F3EE" } else { "#EDEAE3" };
        tab.eval(&format!("document.body.style.background = '{cor}'"))
            .await
            .unwrap();
        frame = cast.next(Duration::from_secs(1)).await;
        if frame.is_some() {
            break;
        }
    }
    let frame = frame.expect("quadro recebido");
    assert_eq!(&frame.jpeg[..2], &[0xFF, 0xD8], "é JPEG");
    assert!(frame.width > 0 && frame.height > 0);
    cast.stop().await.unwrap();

    let shot = tab.screenshot_jpeg(70).await.unwrap();
    assert_eq!(&shot[..2], &[0xFF, 0xD8]);
    browser.close().await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn erro_de_script_e_elemento_ausente_viram_erros_claros() {
    let Some((browser, tab, base)) = open().await else {
        return;
    };
    tab.get(&base).await.unwrap();
    let err = tab.eval("naoExiste()").await.unwrap_err();
    assert!(err.to_string().contains("naoExiste"), "{err}");
    let r = tab.wait_for("#nada", Duration::from_millis(300)).await;
    assert!(matches!(r, Err(gl_browser::Error::NotFound(_))));
    browser.close().await.unwrap();
}
