//! Coleta contra um "Maps" local: a página pede a lista em JSON (respostas reais gravadas em
//! fixtures) ao abrir e a cada rolagem, como o Maps faz. Precisa de Chrome, Edge ou Chromium.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use gl_browser::{Browser, Options, find_browser};
use gl_collect::{
    Challenge, Collector, CollectorOptions, DbSink, Error, Flow, Progress, Search, SkipReason,
};
use gl_db::{Db, NewProject};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

const LIST: &str = include_str!("../../gl-core/tests/fixtures/maps/search-list.json");
const PLACE: &str = include_str!("../../gl-core/tests/fixtures/maps/place-preview.json");

/// Segunda página: os mesmos lugares com outros ids e nomes (filiais).
fn second_page() -> String {
    LIST.replace("0x9000000000a1b2c3", "0x917275bafd07317e")
        .replace("0xe000000000f7a8b9", "0xe6ba23b3c811ec00")
        .replace("0xc000000000d4e5f6", "0xcf2193f6447c514c")
        .replace(
            "Padaria Exemplo Batel - Pães e Doces",
            "Padaria Exemplo Batel Água Verde",
        )
        .replace(
            "Panificadora Modelo Batel",
            "Panificadora Modelo Bigorrilho",
        )
        .replace("Doces Fictícios", "Delícias do Juvevê")
}

const SEARCH_PAGE: &str = r#"<!doctype html><html><head><title>Google Maps</title></head><body>
<div role="feed" id="feed" style="height:300px; overflow:auto"></div>
<script>
  const feed = document.getElementById('feed');
  let page = 0, loading = false;
  function more() {
    if (loading) return;
    if (page > 2) { feed.insertAdjacentHTML('beforeend', '<p>Você chegou ao final da lista.</p>'); page++; return; }
    loading = true;
    fetch('/search?tbm=map&p=' + page).then(r => r.text()).then(() => {
      for (let i = 0; i < 8; i++) feed.insertAdjacentHTML('beforeend', '<div style="height:60px">item ' + page + '-' + i + '</div>');
      page++; loading = false;
    });
  }
  feed.addEventListener('scroll', () => { if (feed.scrollTop + feed.clientHeight >= feed.scrollHeight - 5) more(); });
  setTimeout(more, 100);
</script></body></html>"#;

/// Como o Maps real (visto no teste do Windows, 12/2026): cada pedido traz 20 lugares, mas a
/// lista mostra só 4 cartões por rolagem e pede a página seguinte quando todos já apareceram.
/// São 4 rolagens sem nenhum pedido novo antes da segunda página.
const SLOW_PAGE: &str = r#"<!doctype html><html><head><title>Google Maps</title></head><body>
<div role="feed" id="feed" style="height:300px; overflow:auto"></div>
<script>
  const feed = document.getElementById('feed');
  let page = 0, shown = 20, loading = false;
  function card() { feed.insertAdjacentHTML('beforeend', '<div style="height:60px">item ' + page + '-' + shown + '</div>'); shown++; }
  function more() {
    if (loading) return;
    if (shown < 20) { for (let i = 0; i < 4; i++) card(); return; }
    if (page > 1) { feed.insertAdjacentHTML('beforeend', '<p>Você chegou ao final da lista.</p>'); return; }
    loading = true;
    fetch('/search?tbm=map&p=' + page).then(r => r.text()).then(() => {
      page++; shown = 0; loading = false;
      for (let i = 0; i < 6; i++) card();
    });
  }
  feed.addEventListener('scroll', () => { if (feed.scrollTop + feed.clientHeight >= feed.scrollHeight - 5) more(); });
  setTimeout(more, 100);
</script></body></html>"#;

const CAPTCHA_PAGE: &str = "<!doctype html><title>Sorry</title><form id=\"captcha-form\"></form>";

async fn serve() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let second = Arc::new(second_page());
    tokio::spawn(async move {
        loop {
            let Ok((mut sock, _)) = listener.accept().await else {
                break;
            };
            let second = second.clone();
            tokio::spawn(async move {
                let mut buf = vec![0u8; 8192];
                let n = sock.read(&mut buf).await.unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..n]);
                let path = req.split_whitespace().nth(1).unwrap_or("/").to_string();
                let (ctype, body): (&str, String) = if path.contains("tbm=map&p=0") {
                    ("application/json", LIST.to_string())
                } else if path.contains("tbm=map&p=1") {
                    ("application/json", second.to_string())
                } else if path.contains("tbm=map&p=2") {
                    ("application/json", PLACE.to_string())
                } else if path.starts_with("/maps/search/") && path.contains("lenta") {
                    ("text/html; charset=utf-8", SLOW_PAGE.to_string())
                } else if path.contains("bloqueio") {
                    ("text/html", CAPTCHA_PAGE.to_string())
                } else if path.starts_with("/maps/search/") {
                    ("text/html; charset=utf-8", SEARCH_PAGE.to_string())
                } else {
                    ("text/plain", String::new())
                };
                let head = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                let _ = sock.write_all(head.as_bytes()).await;
                let _ = sock.write_all(body.as_bytes()).await;
            });
        }
    });
    format!("http://{addr}")
}

async fn collector() -> Option<(Browser, Collector)> {
    if find_browser().is_none() {
        eprintln!("sem navegador instalado: teste ignorado");
        return None;
    }
    let base = serve().await;
    let browser = Browser::launch(Options::default())
        .await
        .expect("abrir navegador");
    let tab = browser.new_tab().await.unwrap();
    let opts = CollectorOptions {
        base_url: base,
        scroll_wait: Duration::from_millis(1500),
        first_wait: Duration::from_secs(5),
        ..CollectorOptions::default()
    };
    let c = Collector::with_options(tab, opts).await.unwrap();
    Some((browser, c))
}

#[tokio::test(flavor = "multi_thread")]
async fn coleta_a_lista_inteira_e_grava_no_banco() {
    let Some((browser, mut c)) = collector().await else {
        return;
    };
    let db = Db::open_in_memory().unwrap();
    let project = db
        .create_project(&NewProject::new(
            "Padarias Batel",
            "padaria",
            "Batel, Curitiba",
        ))
        .unwrap();
    let mut sink = DbSink::start(&db, project).unwrap();
    let mut names = Vec::new();
    let mut ended = false;
    let search = Search::new("padaria", "Batel, Curitiba");
    let totals = c
        .run(&search, |p| {
            match p {
                Progress::Place(f) => {
                    names.push(f.place.name.clone());
                    sink.save(&f);
                }
                Progress::Skipped { name, reason } => panic!("{name} pulado: {reason:?}"),
                Progress::CellFinished { reached_end, .. } => ended = reached_end,
                _ => {}
            }
            Flow::Continue
        })
        .await
        .unwrap();
    sink.finish(&totals, None).unwrap();

    assert_eq!(names.len(), 6, "{names:?}");
    assert!(
        names.contains(&"Panificadora Modelo Bigorrilho".to_string()),
        "a rolagem trouxe a segunda página"
    );
    assert_eq!(totals.places, 6);
    assert_eq!(
        totals.duplicates, 1,
        "a ficha repetida na terceira página não entra de novo"
    );
    assert!(ended, "reconheceu o fim da lista");
    assert!(!totals.stopped);

    let leads = db.leads(project).unwrap();
    assert_eq!(leads.len(), 6);
    assert_eq!(leads[0].search_position, Some(1));
    assert!(
        leads
            .iter()
            .all(|l| l.maps_url.as_deref().is_some_and(|u| u.contains("cid=")))
    );
    let run = &db.runs(project).unwrap()[0];
    assert_eq!(
        (run.status.as_str(), run.totals.leads_added),
        ("concluida", 6)
    );
    browser.close().await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn lista_que_mostra_os_cartoes_aos_poucos_ainda_chega_na_segunda_pagina() {
    let Some((browser, mut c)) = collector().await else {
        return;
    };
    let mut names = Vec::new();
    let mut ended = false;
    let totals = c
        .run(&Search::new("padaria", "lenta"), |p| {
            match p {
                Progress::Place(f) => names.push(f.place.name.clone()),
                Progress::CellFinished { reached_end, .. } => ended = reached_end,
                _ => {}
            }
            Flow::Continue
        })
        .await
        .unwrap();
    assert!(
        names.contains(&"Panificadora Modelo Bigorrilho".to_string()),
        "parou antes da segunda página: {names:?}"
    );
    assert_eq!(totals.places, 6);
    assert!(ended, "reconheceu o fim da lista");
    browser.close().await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn limite_de_lugares_e_parada_pelo_usuario() {
    let Some((browser, mut c)) = collector().await else {
        return;
    };
    let totals = c
        .run(&Search::new("padaria", "Batel").max_places(2), |_| {
            Flow::Continue
        })
        .await
        .unwrap();
    assert_eq!(totals.places, 2);

    let seen = AtomicUsize::new(0);
    let totals = c
        .run(&Search::new("padaria", "Batel"), |p| {
            if matches!(p, Progress::Place(_)) && seen.fetch_add(1, Ordering::SeqCst) == 0 {
                return Flow::Stop;
            }
            Flow::Continue
        })
        .await
        .unwrap();
    assert!(totals.stopped);
    assert_eq!(totals.places, 1);
    browser.close().await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn categoria_diferente_fica_de_fora() {
    let Some((browser, mut c)) = collector().await else {
        return;
    };
    let mut skipped = Vec::new();
    let totals = c
        .run(&Search::new("dentista", "Batel"), |p| {
            if let Progress::Skipped { reason, .. } = p {
                skipped.push(reason);
            }
            Flow::Continue
        })
        .await
        .unwrap();
    assert_eq!(totals.places, 0);
    assert_eq!(skipped.len(), 6);
    assert!(skipped.iter().all(|r| *r == SkipReason::OtherCategory));
    browser.close().await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn captcha_para_a_coleta() {
    let Some((browser, mut c)) = collector().await else {
        return;
    };
    let r = c
        .run(&Search::new("bloqueio", ""), |_| Flow::Continue)
        .await;
    assert!(
        matches!(r, Err(Error::Blocked(Challenge::Captcha))),
        "{r:?}"
    );
    browser.close().await.unwrap();
}
