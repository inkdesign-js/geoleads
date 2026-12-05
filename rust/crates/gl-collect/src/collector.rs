//! O laço da coleta: abrir a busca, escutar o JSON, rolar a lista até o fim.

use std::collections::HashSet;
use std::time::{Duration, Instant};

use gl_browser::{Listener, Tab};
use gl_core::maps::challenge::{self, Challenge};
use gl_core::maps::{Place, category, parser};

use crate::query::{GOOGLE, search_text, search_url};
use crate::scripts::{BLOCKED_URLS, BLOCKED_URLS_NO_IMAGES, LISTEN_TARGETS, MAPS_GUARD};
use crate::{Error, Flow, Found, Progress, Result, Search, SkipReason, Totals};

/// Ajustes de ritmo. Os padrões imitam uma pessoa rolando a lista.
#[derive(Debug, Clone)]
pub struct CollectorOptions {
    /// Endereço base (troque só em testes).
    pub base_url: String,
    /// Bloqueia também ladrilhos do mapa e Street View.
    pub no_images: bool,
    /// Quanto esperar respostas depois de cada rolagem.
    pub scroll_wait: Duration,
    /// Rolagens seguidas sem lugar novo antes de desistir da célula.
    pub idle_scrolls: usize,
    /// Teto de rolagens por célula (o Maps mostra ~120 lugares, umas 20 rolagens).
    pub max_scrolls: usize,
    /// Espera pela primeira lista depois de abrir a busca.
    pub first_wait: Duration,
}

impl Default for CollectorOptions {
    fn default() -> Self {
        Self {
            base_url: GOOGLE.into(),
            no_images: true,
            scroll_wait: Duration::from_millis(1800),
            idle_scrolls: 3,
            max_scrolls: 40,
            first_wait: Duration::from_secs(8),
        }
    }
}

/// Fim da lista, como o Maps escreve em português e inglês.
const END_OF_LIST_JS: &str = "(() => { const f = document.querySelector(\"div[role='feed']\"); \
    const t = (f ? f.innerText : document.body.innerText) || ''; \
    return /chegou ao final da lista|reached the end of the list/i.test(t); })()";

/// Altura do conteúdo da lista. O Maps mostra os cartões de uma resposta aos poucos, uma leva
/// por rolagem, e só pede a página seguinte depois. Enquanto a lista cresce, a rolagem não
/// conta como parada, mesmo sem resposta nova.
const FEED_HEIGHT_JS: &str = "(() => { const f = document.querySelector(\"div[role='feed']\"); \
    return f ? f.scrollHeight : 0; })()";

/// Links de fichas visíveis na lista (reserva quando o JSON não chegou).
const PLACE_LINKS_JS: &str =
    "Array.from(document.querySelectorAll(\"a[href*='/maps/place/']\")).map(a => a.href)";

pub struct Collector {
    tab: Tab,
    opts: CollectorOptions,
}

/// Estado de uma coleta em andamento.
struct Run<'a, F> {
    search: &'a Search,
    on: F,
    seen: HashSet<String>,
    totals: Totals,
}

impl<F: FnMut(Progress) -> Flow> Run<'_, F> {
    fn emit(&mut self, p: Progress) -> bool {
        let go = (self.on)(p) == Flow::Continue;
        if !go {
            self.totals.stopped = true;
        }
        go
    }

    fn full(&self) -> bool {
        self.search.max_places > 0 && self.totals.places >= self.search.max_places
    }

    /// Trata os lugares de uma resposta; devolve quantos eram novos e se deve seguir.
    fn take(&mut self, places: Vec<Place>) -> (usize, bool) {
        let mut new = 0;
        for place in places {
            let key = if place.feature_id.is_empty() {
                place.name.to_lowercase()
            } else {
                place.feature_id.to_lowercase()
            };
            if !self.seen.insert(key) {
                self.totals.duplicates += 1;
                continue;
            }
            new += 1;
            let keyword = self.search.keyword.as_str();
            let matches = category::matches(keyword, &place.categories);
            let reason = if place.is_permanently_closed {
                Some(SkipReason::PermanentlyClosed)
            } else if self.search.strict_category && matches == Some(false) {
                Some(SkipReason::OtherCategory)
            } else if self.search.strict_category
                && category::name_looks_like_service(keyword, &place.name)
            {
                Some(SkipReason::ServiceProvider)
            } else {
                None
            };
            let go = match reason {
                Some(reason) => {
                    self.totals.skipped += 1;
                    self.emit(Progress::Skipped {
                        name: place.name.clone(),
                        reason,
                    })
                }
                None => {
                    self.totals.places += 1;
                    let maps_url = place_url(&place);
                    let found = Found {
                        place,
                        maps_url,
                        position: self.totals.places,
                        category_matches: matches,
                    };
                    self.emit(Progress::Place(Box::new(found)))
                }
            };
            if !go || self.full() {
                return (new, false);
            }
        }
        (new, true)
    }
}

/// Endereço estável da ficha: pelo CID quando há.
fn place_url(p: &Place) -> String {
    if !p.cid.is_empty() {
        format!("https://www.google.com/maps?cid={}", p.cid)
    } else {
        format!(
            "https://www.google.com/maps/place/?q=place_id:{}",
            p.place_id.as_deref().unwrap_or_default()
        )
    }
}

/// Todos os lugares das respostas que já chegaram.
fn drain_places(listener: &mut Listener) -> Vec<Place> {
    listener
        .drain()
        .into_iter()
        .flat_map(|p| parser::parse_all(&p.body))
        .collect()
}

impl Collector {
    /// Prepara a aba para o Maps: bloqueios, guarda contra o convite de login.
    pub async fn new(tab: Tab) -> Result<Self> {
        Self::with_options(tab, CollectorOptions::default()).await
    }

    pub async fn with_options(tab: Tab, opts: CollectorOptions) -> Result<Self> {
        let mut blocked: Vec<&str> = BLOCKED_URLS.to_vec();
        if opts.no_images {
            blocked.extend_from_slice(BLOCKED_URLS_NO_IMAGES);
        }
        tab.set_blocked_urls(&blocked).await?;
        tab.add_init_script(MAPS_GUARD).await?;
        Ok(Self { tab, opts })
    }

    pub fn tab(&self) -> &Tab {
        &self.tab
    }

    /// Centro e zoom que o próprio Maps escolhe para o local da busca ("@lat,lng,zoomz" na URL,
    /// depois que a busca carrega). Com isso o app reparte a área da cidade entre as janelas.
    pub async fn locate(&mut self, search: &Search) -> Result<Option<gl_core::maps::grid::Cell>> {
        let text = search_text(&search.keyword, &search.location);
        let url = search_url(&self.opts.base_url, &text, None, &search.language);
        self.tab.get(&url).await?;
        self.check_blocked().await?;
        let deadline = Instant::now() + self.opts.first_wait;
        loop {
            if let Some(cell) = gl_core::maps::grid::parse_viewport(&self.tab.url().await?) {
                return Ok(Some(cell));
            }
            if Instant::now() >= deadline {
                return Ok(None);
            }
            tokio::time::sleep(Duration::from_millis(300)).await;
        }
    }

    /// Roda a busca inteira (uma célula ou a grade), chamando `on` a cada evento.
    pub async fn run(
        &mut self,
        search: &Search,
        on: impl FnMut(Progress) -> Flow,
    ) -> Result<Totals> {
        let text = search_text(&search.keyword, &search.location);
        let cells: Vec<Option<gl_core::maps::grid::Cell>> = match (&search.cells, &search.grid) {
            // Áreas exatas (uma parte da grade da cidade, quando a busca é repartida entre janelas).
            (Some(cells), _) if !cells.is_empty() => cells.iter().copied().map(Some).collect(),
            (_, grid) => match grid {
                // O centro primeiro (a grade não o inclui), depois a espiral em volta.
                Some(g) => std::iter::once(Some(g.center))
                    .chain(
                        gl_core::maps::grid::build(g.center, g.max_cells, g.cell_zoom)
                            .into_iter()
                            .map(Some),
                    )
                    .collect(),
                None => vec![None],
            },
        };
        let mut run = Run {
            search,
            on,
            seen: HashSet::new(),
            totals: Totals::default(),
        };
        let total = cells.len();
        for (index, cell) in cells.iter().enumerate() {
            let url = search_url(&self.opts.base_url, &text, cell.as_ref(), &search.language);
            run.totals.cells += 1;
            if !run.emit(Progress::CellStarted {
                index,
                total,
                url: url.clone(),
            }) {
                break;
            }
            let (places, reached_end, go) = self.cell(&url, &mut run).await?;
            if !run.emit(Progress::CellFinished {
                index,
                places,
                reached_end,
            }) || !go
                || run.full()
            {
                break;
            }
        }
        Ok(run.totals)
    }

    /// Uma célula: abre, lê a primeira lista e rola até o fim. Devolve (lugares novos, chegou ao fim, seguir).
    async fn cell<F: FnMut(Progress) -> Flow>(
        &mut self,
        url: &str,
        run: &mut Run<'_, F>,
    ) -> Result<(usize, bool, bool)> {
        let mut listener = self.tab.listen(LISTEN_TARGETS).await?;
        self.tab.get(url).await?;
        self.check_blocked().await?;

        // Primeira lista (ou a ficha, quando a busca cai direto num lugar só).
        let mut found = 0;
        let deadline = Instant::now() + self.opts.first_wait;
        let mut first = Vec::new();
        while first.is_empty() && Instant::now() < deadline {
            if let Some(packet) = listener.wait(Duration::from_millis(250)).await {
                first.extend(parser::parse_all(&packet.body));
                first.extend(drain_places(&mut listener));
            }
        }
        if first.is_empty() {
            first = self.places_from_links(&mut listener).await?;
        }
        let (new, go) = run.take(first);
        found += new;
        if !go {
            return Ok((found, false, false));
        }

        // Rola a lista enquanto vierem lugares novos.
        let mut idle = 0;
        let mut reached_end = false;
        let mut height = self.feed_height().await?;
        for scroll in 1..=self.opts.max_scrolls {
            if self.tab.eval(END_OF_LIST_JS).await?.as_bool() == Some(true) {
                reached_end = true;
                break;
            }
            let Some(feed) = self.tab.find("css:div[role='feed']").await? else {
                break;
            };
            feed.scroll_to_bottom().await?;
            run.totals.scrolls += 1;
            let mut batch = Vec::new();
            if let Some(packet) = listener.wait(self.opts.scroll_wait).await {
                batch.extend(parser::parse_all(&packet.body));
                tokio::time::sleep(Duration::from_millis(150)).await;
                batch.extend(drain_places(&mut listener));
            }
            let (new, go) = run.take(batch);
            found += new;
            if !go
                || !run.emit(Progress::Scrolled {
                    scrolls: scroll,
                    new,
                })
            {
                return Ok((found, reached_end, false));
            }
            let grew = {
                let now = self.feed_height().await?;
                let grew = now > height;
                height = now;
                grew
            };
            idle = if new == 0 && !grew { idle + 1 } else { 0 };
            if idle >= self.opts.idle_scrolls {
                break;
            }
        }
        if !reached_end {
            reached_end = self.tab.eval(END_OF_LIST_JS).await?.as_bool() == Some(true);
        }
        Ok((found, reached_end, true))
    }

    async fn feed_height(&self) -> Result<f64> {
        Ok(self.tab.eval(FEED_HEIGHT_JS).await?.as_f64().unwrap_or(0.0))
    }

    /// Para na hora se o Google mostrou CAPTCHA, consentimento ou acesso negado.
    async fn check_blocked(&self) -> Result<()> {
        let url = self.tab.url().await?;
        let html = self.tab.html().await?;
        match challenge::detect(&html, &url) {
            Challenge::None => Ok(()),
            c => Err(Error::Blocked(c)),
        }
    }

    /// Reserva: quando a lista não veio em JSON, abre cada ficha da lista e lê o JSON dela.
    async fn places_from_links(&mut self, listener: &mut Listener) -> Result<Vec<Place>> {
        let links = self.tab.eval(PLACE_LINKS_JS).await?;
        let mut urls: Vec<String> = links
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|v| v.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default();
        urls.dedup();
        let mut places = Vec::new();
        for url in urls.into_iter().take(20) {
            self.tab.get(&url).await?;
            if let Some(packet) = listener.wait(self.opts.first_wait).await {
                places.extend(parser::parse_all(&packet.body));
            }
        }
        Ok(places)
    }

    /// Abre uma ficha e devolve o lugar completo (horários, atributos, avaliações em destaque).
    pub async fn open_place(&mut self, maps_url: &str) -> Result<Option<Place>> {
        let mut listener = self.tab.listen(&["/maps/preview/place"]).await?;
        self.tab.get(maps_url).await?;
        self.check_blocked().await?;
        let fid = gl_core::maps::identity::feature_id(maps_url);
        let deadline = Instant::now() + self.opts.first_wait;
        while Instant::now() < deadline {
            let left = deadline.saturating_duration_since(Instant::now());
            match listener.wait(left).await {
                Some(packet) => {
                    if let Some(p) = parser::parse_for(&packet.body, &fid) {
                        return Ok(Some(p));
                    }
                }
                None => break,
            }
        }
        Ok(None)
    }
}
