//! Coleta no Maps com o mosaico ao vivo, e o enriquecimento pelos sites.
//!
//! Cada par palavra × local ganha uma janela do navegador (até `config.janelas` ao mesmo tempo),
//! numa thread própria. As janelas mandam quadros JPEG para o mosaico ("quadro") e os lugares
//! para uma thread única que grava no banco e avisa a interface ("coleta").

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, Instant};

use base64::Engine;
use gl_browser::{Browser, Options, ScreencastOptions};
use gl_collect::{Collector, DbSink, Flow, Found, Progress, Search, Totals};
use gl_core::maps::grid::Cell;
use gl_db::{ContactKind, ProjectId};
use serde_json::json;
use tauri::{AppHandle, Emitter, Manager, State};

use crate::state::{AppState, CmdResult, err};

/// Pares palavra × local, sem repetir, na ordem digitada.
pub fn pairs(palavras: &[String], locais: &[String]) -> Vec<(String, String)> {
    let clean = |v: &[String]| -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for s in v.iter().flat_map(|s| s.split(['\n', ';'])) {
            let s = s.trim();
            if !s.is_empty() && !out.iter().any(|o| o.eq_ignore_ascii_case(s)) {
                out.push(s.to_string());
            }
        }
        out
    };
    let (ws, ls) = (clean(palavras), clean(locais));
    let mut out = Vec::new();
    for l in &ls {
        for w in &ws {
            out.push((w.clone(), l.clone()));
        }
    }
    out
}

fn add_totals(a: &mut Totals, b: &Totals) {
    a.cells += b.cells;
    a.places += b.places;
    a.skipped += b.skipped;
    a.duplicates += b.duplicates;
    a.scrolls += b.scrolls;
    a.stopped |= b.stopped;
}

enum Msg {
    Found(usize, Box<Found>),
    Done(usize, Result<Totals, String>),
}

#[tauri::command(async)]
pub fn iniciar_coleta(
    app: AppHandle,
    state: State<'_, AppState>,
    projeto: ProjectId,
    palavras: Vec<String>,
    locais: Vec<String>,
    maximo: usize,
    area: Option<gl_core::maps::grid::Cell>,
) -> CmdResult<u64> {
    let tasks = pairs(&palavras, &locais);
    if tasks.is_empty() {
        return Err("Informe ao menos uma palavra-chave e um local.".into());
    }
    let config = state.config();
    let db = state.open_db()?;
    let (job, stop) = state.start_job();
    // Sempre as janelas da configuração (3 por padrão): com menos buscas que janelas, a área de
    // cada busca é repartida entre elas. Antes, 1 palavra × 1 local abria só 1 navegador.
    let windows = config.janelas.clamp(1, 6);
    let (tx, rx) = mpsc::channel::<Msg>();
    let _ = app.emit(
        "coleta",
        json!({ "job": job, "tipo": "inicio", "janelas": windows, "buscas": tasks.len() }),
    );

    // Acha o navegador (ou baixa o Chromium embarcado) e reparte as buscas antes de abrir as
    // janelas.
    let browser_dir = state.browser_dir();
    let (app_p, stop_p) = (app.clone(), stop.clone());
    std::thread::spawn(move || {
        let (app, stop) = (app_p, stop_p);
        let browser = match prepare_browser(&app, job, &browser_dir) {
            Ok(b) => b,
            Err(e) => {
                let _ = tx.send(Msg::Done(0, Err(e)));
                return;
            }
        };
        let units = plan(&app, job, &browser, tasks, area, windows, maximo);
        let windows = windows.min(units.len()).max(1);
        // Limite de cada parte, para a estimativa de tempo (com 120 por busca em 4 partes, cada
        // janela para em 30; a tela calculava com 120 e mostrava 14 min numa coleta de 2).
        let max_part = units
            .iter()
            .map(|u| u.search.max_places)
            .max()
            .unwrap_or(maximo);
        let _ = app.emit(
            "coleta",
            json!({ "job": job, "tipo": "inicio", "janelas": windows, "buscas": units.len(), "maxParte": max_part }),
        );
        let _ = app.emit(
            "coleta",
            json!({ "job": job, "tipo": "preparo", "estado": "pronto", "pct": 100 }),
        );
        // Fila invertida: `pop` tira na ordem.
        let mut queued: Vec<_> = units.into_iter().enumerate().collect();
        queued.reverse();
        let queue = Arc::new(Mutex::new(queued));
        for window in 0..windows {
            let (app, tx, queue, stop) = (app.clone(), tx.clone(), queue.clone(), stop.clone());
            let browser = browser.clone();
            std::thread::spawn(move || {
                let rt = match tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                {
                    Ok(rt) => rt,
                    Err(e) => return tx.send(Msg::Done(window, Err(e.to_string()))).unwrap_or(()),
                };
                loop {
                    let next = queue.lock().unwrap_or_else(|p| p.into_inner()).pop();
                    let Some((index, unit)) = next else {
                        break;
                    };
                    if stop.load(Ordering::Relaxed) {
                        break;
                    }
                    let _ = app.emit(
                        "coleta",
                        json!({ "job": job, "tipo": "busca", "janela": window, "indice": index, "palavra": unit.search.keyword, "local": unit.label }),
                    );
                    let result = rt.block_on(collect_one(
                        &app,
                        job,
                        window,
                        &browser,
                        &unit.search,
                        &stop,
                        &tx,
                    ));
                    let _ = tx.send(Msg::Done(window, result));
                }
            });
        }
    });
    let limit = config.limite_total;
    let started = gl_db::now_ms();

    // Grava tudo numa thread só (uma conexão, uma coleta registrada no projeto).
    std::thread::spawn(move || {
        let mut totals = Totals::default();
        let mut errors = Vec::new();
        match DbSink::start(&db, projeto) {
            Ok(mut sink) => {
                for msg in rx {
                    match msg {
                        Msg::Found(window, f) => {
                            let saved = sink.save(&f);
                            // Limite total atingido: as janelas param na próxima checagem.
                            if limit > 0 && sink.leads_added as usize >= limit {
                                stop.store(true, Ordering::Relaxed);
                            }
                            // Áreas vizinhas podem achar o mesmo lugar: só o novo vai para a tela.
                            let Some((lead, true)) = saved else {
                                continue;
                            };
                            let _ = app.emit(
                                "coleta",
                                json!({
                                    "job": job, "tipo": "lugar", "janela": window, "lead": lead,
                                    "nome": f.place.name, "categoria": f.place.categories.first(),
                                    "nota": f.place.rating, "avaliacoes": f.place.review_count,
                                    "telefone": f.place.phone, "site": f.place.website,
                                    "bairro": f.place.district, "posicao": f.position,
                                    "lat": f.place.latitude, "lng": f.place.longitude,
                                    "total": sink.leads_added,
                                }),
                            );
                        }
                        Msg::Done(_, Ok(t)) => add_totals(&mut totals, &t),
                        Msg::Done(window, Err(e)) => {
                            let _ = app.emit("coleta", json!({ "job": job, "tipo": "erro", "janela": window, "mensagem": e }));
                            errors.push(e);
                        }
                    }
                }
                let note = (!errors.is_empty()).then(|| errors.join("; "));
                let added = sink.leads_added;
                if let Err(e) = sink.finish(&totals, note.as_deref()) {
                    errors.push(e.to_string());
                }
                // Automações "quando um lead entrar pela coleta" nos leads novos desta coleta.
                let novos: Vec<i64> = db
                    .connection()
                    .prepare("SELECT id FROM leads WHERE project_id = ?1 AND created_at >= ?2 AND deleted_at IS NULL")
                    .and_then(|mut st| {
                        st.query_map([projeto, started], |r| r.get(0))?
                            .collect::<Result<Vec<i64>, _>>()
                    })
                    .unwrap_or_default();
                let efeitos = crate::agenda::disparar(
                    &db,
                    &config,
                    |t| matches!(t, gl_automation::Trigger::LeadCollected),
                    &novos,
                );
                let _ = app.emit(
                    "coleta",
                    json!({ "job": job, "tipo": "fim", "novos": added, "totais": totals, "erros": errors, "automacoes": efeitos }),
                );
            }
            Err(e) => {
                let _ = app.emit(
                    "coleta",
                    json!({ "job": job, "tipo": "fim", "novos": 0, "erros": [e.to_string()] }),
                );
            }
        }
        app.state::<AppState>().finish_job(job);
    });
    Ok(job)
}

/// Uma busca de uma janela: a busca do usuário inteira ou uma parte da área dela.
struct Unit {
    search: Search,
    /// Local como aparece na tela ("Batel, Curitiba · parte 2 de 3").
    label: String,
}

/// Reparte a área de uma busca em `parts` listas: o centro (a cidade toda, no zoom que o Maps
/// escolheu) e os bairros em volta, intercalados para que toda janela comece perto do centro.
fn split_area(center: Cell, parts: usize) -> Vec<Vec<Cell>> {
    let parts = parts.max(1);
    let zoom = (center.zoom + 1).clamp(13, 16);
    let cells = std::iter::once(center).chain(gl_core::maps::grid::build(center, 24, zoom));
    let mut out = vec![Vec::new(); parts];
    for (i, c) in cells.enumerate() {
        out[i % parts].push(c);
    }
    out.retain(|v| !v.is_empty());
    out
}

/// Transforma as buscas do usuário nas buscas das janelas. Com menos buscas que janelas, a área
/// de cada uma é repartida (o centro vem do próprio Maps, num navegador invisível); senão, cada
/// janela pega buscas inteiras, como antes.
fn plan(
    app: &AppHandle,
    job: u64,
    browser: &std::path::Path,
    tasks: Vec<(String, String)>,
    area: Option<Cell>,
    windows: usize,
    maximo: usize,
) -> Vec<Unit> {
    let whole = |keyword: &str, location: &str| {
        let mut search = Search::new(keyword, location).max_places(maximo);
        if let Some(c) = area {
            search = search.grid(gl_collect::Grid {
                center: c,
                max_cells: 24,
                cell_zoom: (c.zoom + 1).clamp(13, 16),
            });
        }
        Unit {
            search,
            label: location.to_string(),
        }
    };
    if tasks.len() >= windows {
        return tasks.iter().map(|(k, l)| whole(k, l)).collect();
    }
    let _ = app.emit(
        "coleta",
        json!({ "job": job, "tipo": "preparo", "estado": "dividindo", "pct": 0 }),
    );
    let centers: Vec<Option<Cell>> = match area {
        Some(c) => vec![Some(c); tasks.len()],
        None => locate_all(browser, &tasks).unwrap_or_else(|| vec![None; tasks.len()]),
    };
    let mut units = Vec::new();
    for (i, ((keyword, location), center)) in tasks.iter().zip(centers).enumerate() {
        // Janelas desta busca: a divisão igual, e a sobra para as primeiras.
        let share = windows / tasks.len() + usize::from(i < windows % tasks.len());
        let Some(center) = center.filter(|_| share > 1) else {
            units.push(whole(keyword, location));
            continue;
        };
        let parts = split_area(center, share);
        let n = parts.len();
        let per_part = if maximo == 0 { 0 } else { maximo.div_ceil(n) };
        for (p, cells) in parts.into_iter().enumerate() {
            units.push(Unit {
                search: Search::new(keyword, location)
                    .max_places(per_part)
                    .cells(cells),
                label: format!("{location} · parte {} de {n}", p + 1),
            });
        }
    }
    units
}

/// Centro de cada local pelo próprio Maps, num navegador invisível. `None` se não abrir.
fn locate_all(browser: &std::path::Path, tasks: &[(String, String)]) -> Option<Vec<Option<Cell>>> {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .ok()?;
    rt.block_on(async {
        let b = Browser::launch(Options::default().headless(true).browser_path(browser))
            .await
            .ok()?;
        let mut out = Vec::new();
        if let Ok(tab) = b.new_tab().await
            && let Ok(mut c) = Collector::new(tab).await
        {
            for (keyword, location) in tasks {
                out.push(
                    c.locate(&Search::new(keyword, location))
                        .await
                        .ok()
                        .flatten(),
                );
            }
        }
        let _ = b.close().await;
        (out.len() == tasks.len()).then_some(out)
    })
}

/// Acha o navegador ou baixa o Chromium embarcado, avisando o cartão "Inicialização".
fn prepare_browser(app: &AppHandle, job: u64, dir: &std::path::Path) -> Result<PathBuf, String> {
    let emit = |estado: &str, pct: u64| {
        let _ = app.emit(
            "coleta",
            json!({ "job": job, "tipo": "preparo", "estado": estado, "pct": pct }),
        );
    };
    if let Some(p) = crate::navegador::find(dir) {
        emit("pronto", 100);
        return Ok(p);
    }
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| e.to_string())?;
    let mut last = u64::MAX;
    let result = rt.block_on(crate::navegador::ensure(dir, |step| match step {
        crate::navegador::Step::Download(p) => {
            let pct = (p.done * 100).checked_div(p.total).unwrap_or(0);
            if pct != last {
                last = pct;
                emit("baixando", pct);
            }
        }
        crate::navegador::Step::Extract => emit("extraindo", 100),
    }));
    emit(if result.is_ok() { "pronto" } else { "erro" }, 100);
    result
}

/// Uma busca numa janela: abre o navegador, transmite a tela e coleta.
async fn collect_one(
    app: &AppHandle,
    job: u64,
    window: usize,
    browser_path: &std::path::Path,
    search: &Search,
    stop: &Arc<AtomicBool>,
    tx: &mpsc::Sender<Msg>,
) -> Result<Totals, String> {
    let headless = !app.state::<AppState>().config().navegador_visivel;
    let aviso = |estado: &str| {
        let _ = app.emit(
            "coleta",
            json!({ "job": job, "tipo": "navegador", "janela": window, "estado": estado }),
        );
    };
    aviso("abrindo");
    let options = Options::default()
        .headless(headless)
        .size(1280, 860)
        .browser_path(browser_path);
    let browser = match Browser::launch(options).await {
        Ok(b) => b,
        Err(e) => {
            aviso("erro");
            return Err(format!("navegador não abriu: {e}"));
        }
    };
    aviso("pronto");
    let result = async {
        let tab = browser.new_tab().await.map_err(err)?;
        let mut cast = tab
            .screencast(ScreencastOptions {
                quality: 55,
                max_width: 720,
                max_height: 480,
                every_nth_frame: 1,
            })
            .await
            .map_err(err)?;
        let (app2, stop2) = (app.clone(), stop.clone());
        let frames = tokio::spawn(async move {
            // Até 4 quadros por segundo por janela: o mosaico não precisa de mais.
            const INTERVALO: Duration = Duration::from_millis(250);
            let mut last = Instant::now() - Duration::from_secs(1);
            // Quadro que chegou cedo demais. Fica guardado para ser mostrado quando o intervalo
            // passar; se fosse descartado e a página parasse, o mosaico ficaria com imagem velha.
            let mut pending: Option<Vec<u8>> = None;
            while !stop2.load(Ordering::Relaxed) {
                let wait = if pending.is_some() {
                    INTERVALO.saturating_sub(last.elapsed())
                } else {
                    Duration::from_secs(2)
                };
                if let Some(frame) = cast.next(wait).await {
                    pending = Some(frame.jpeg);
                }
                if last.elapsed() < INTERVALO {
                    continue;
                }
                let Some(jpeg) = pending.take() else {
                    continue;
                };
                last = Instant::now();
                let jpeg = base64::engine::general_purpose::STANDARD.encode(&jpeg);
                let _ = app2.emit(
                    "quadro",
                    json!({ "job": job, "janela": window, "jpeg": jpeg }),
                );
            }
            let _ = cast.stop().await;
        });
        let mut collector = Collector::new(tab).await.map_err(err)?;
        let totals = collector
            .run(search, |p| {
                if let Progress::Place(f) = p {
                    let _ = tx.send(Msg::Found(window, f));
                }
                if stop.load(Ordering::Relaxed) {
                    Flow::Stop
                } else {
                    Flow::Continue
                }
            })
            .await
            .map_err(err);
        frames.abort();
        totals
    }
    .await;
    let _ = browser.close().await;
    result
}

#[tauri::command]
pub fn parar(state: State<'_, AppState>, job: u64) -> bool {
    state.stop_job(job)
}

/// Visita o site dos leads do projeto que ainda não têm e-mail e grava os contatos achados.
#[tauri::command(async)]
pub fn enriquecer(
    app: AppHandle,
    state: State<'_, AppState>,
    projeto: ProjectId,
) -> CmdResult<u64> {
    let db = state.open_db()?;
    let crawl_options = gl_enrich::CrawlOptions {
        max_pages: state.config().paginas_site.clamp(1, 15),
        ..Default::default()
    };
    let pending: Vec<(i64, i64, String, String)> = db
        .leads(projeto)
        .map_err(err)?
        .into_iter()
        .filter(|l| l.emails.is_empty())
        .filter_map(|l| Some((l.id, l.business_id, l.website.clone()?, l.name)))
        .collect();
    let (job, stop) = state.start_job();
    std::thread::spawn(move || {
        let total = pending.len();
        let _ = app.emit(
            "enriquecimento",
            json!({ "job": job, "tipo": "inicio", "total": total }),
        );
        let rt = match tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
        {
            Ok(rt) => rt,
            Err(e) => {
                let _ = app.emit(
                    "enriquecimento",
                    json!({ "job": job, "tipo": "fim", "erro": e.to_string() }),
                );
                return;
            }
        };
        let summary = rt.block_on(async {
            let fetcher = Arc::new(gl_enrich::Fetcher::new(gl_enrich::FetchOptions::default()).map_err(err)?);
            let dns = Arc::new(gl_enrich::DnsVerifier::system()?);
            let mut found = 0usize;
            let mut done = 0usize;
            // Quatro sites por vez; a gravação fica nesta thread.
            for chunk in pending.chunks(4) {
                if stop.load(Ordering::Relaxed) {
                    break;
                }
                let mut set = tokio::task::JoinSet::new();
                for (lead, business, site, name) in chunk.iter().cloned() {
                    let (fetcher, dns, options) = (fetcher.clone(), dns.clone(), crawl_options.clone());
                    set.spawn(async move {
                        let report = gl_enrich::crawl(&fetcher, &site, &options).await;
                        let verified = gl_enrich::verify_all(
                            &report.emails,
                            report.final_url.as_deref().unwrap_or(&site),
                            &*dns,
                        )
                        .await;
                        (lead, business, name, report, verified)
                    });
                }
                while let Some(Ok((lead, business, name, report, verified))) = set.join_next().await {
                    done += 1;
                    let mut new = 0;
                    for v in &verified {
                        if db.add_contact(business, ContactKind::Email, &v.address, "site").unwrap_or(false) {
                            new += 1;
                        }
                        if let (Ok(Some(id)), Ok(js)) = (
                            db.contact_id(business, ContactKind::Email, &v.address),
                            serde_json::to_string(v),
                        ) {
                            let _ = db.set_contact_verification(id, &js);
                        }
                    }
                    for p in &report.findings.phones {
                        let _ = db.add_contact(business, ContactKind::Phone, p, "site");
                    }
                    for w in &report.findings.whatsapp {
                        let _ = db.add_contact(business, ContactKind::Whatsapp, w, "site");
                    }
                    for (_, url) in &report.findings.socials {
                        let _ = db.add_contact(business, ContactKind::Social, url, "site");
                    }
                    if new > 0 {
                        found += 1;
                        let _ = db.add_activity(lead, "enriquecimento", &format!("{new} e-mail(s) achados no site"));
                    }
                    let _ = app.emit(
                        "enriquecimento",
                        json!({
                            "job": job, "tipo": "lead", "nome": name, "feitos": done, "total": total,
                            "emails": verified.iter().map(|v| &v.address).collect::<Vec<_>>(),
                            "erro": report.error,
                        }),
                    );
                }
            }
            Ok::<_, String>(found)
        });
        let _ = app.emit(
            "enriquecimento",
            json!({ "job": job, "tipo": "fim", "comEmail": summary.as_ref().ok(), "erro": summary.err() }),
        );
        app.state::<AppState>().finish_job(job);
    });
    Ok(job)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pares_sem_repeticao() {
        let p = pairs(
            &["padaria\nconfeitaria".into(), "Padaria".into()],
            &["Batel, Curitiba; Água Verde, Curitiba".into()],
        );
        assert_eq!(p.len(), 4);
        assert_eq!(p[0], ("padaria".into(), "Batel, Curitiba".into()));
        assert!(pairs(&[], &["x".into()]).is_empty());
    }

    /// Teste no Windows (12/2026): 1 palavra × 1 local abria só 1 navegador, mesmo com 3 janelas.
    /// Agora a área é repartida: cada janela recebe uma parte da grade, e a 1ª começa no centro.
    #[test]
    fn reparte_a_area_de_uma_busca_entre_as_janelas() {
        let centro = Cell {
            latitude: -15.9,
            longitude: -48.25,
            zoom: 13,
        };
        let partes = split_area(centro, 3);
        assert_eq!(partes.len(), 3);
        assert_eq!(partes[0][0], centro, "a 1ª janela começa pela cidade toda");
        let total: usize = partes.iter().map(Vec::len).sum();
        assert_eq!(total, 25, "o centro e 24 bairros em volta");
        let (menor, maior) = (
            partes.iter().map(Vec::len).min().unwrap(),
            partes.iter().map(Vec::len).max().unwrap(),
        );
        assert!(maior - menor <= 1, "partes do mesmo tamanho");
        let todas: Vec<Cell> = partes.concat();
        for (i, a) in todas.iter().enumerate() {
            assert!(!todas[i + 1..].contains(a), "nenhuma área em duas janelas");
        }
        assert_eq!(split_area(centro, 1).len(), 1);
    }
}
