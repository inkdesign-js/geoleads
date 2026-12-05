//! Mapa híbrido: o Brasil vem do arquivo local (`mapa/brasil.pmtiles`, que o pacote completo
//! instala) e o resto do mundo vem online do OpenFreeMap. Os dois usam o mesmo esquema
//! (OpenMapTiles), então um estilo só serve para os dois e a emenda não aparece.
//!
//! O app pede tudo ao endereço interno `glmapa://` (no Windows, `http://glmapa.localhost`):
//! - `/tiles/{z}/{x}/{y}.pbf`: do zoom 7 em diante, primeiro o arquivo local; fora do Brasil (ou
//!   sem o arquivo), online. Até o zoom 6 (continente) é o contrário: o recorte local só tem o
//!   Brasil e os vizinhos ficariam em branco, então online primeiro e local sem internet.
//! - `/fonts/{fonte}/{faixa}.pbf`: as faixas latinas vêm de dentro do app; as outras, online.
//!
//! Sem internet e fora do Brasil, o tile volta vazio: o mapa fica em branco ali, sem travar.

use std::io::Read;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use pmtiles::{AsyncPmTilesReader, FileBackend, HashMapCache, TileCoord};
use tauri::http::{Request, Response, StatusCode};
use tauri::{AppHandle, Manager};
use tokio::sync::OnceCell;

const TILEJSON: &str = "https://tiles.openfreemap.org/planet";
const FONTES: &str = "https://tiles.openfreemap.org/fonts";
/// Até este zoom o tile cobre países inteiros: online primeiro.
const ZOOM_CONTINENTE: u8 = 6;
/// Depois de uma falha de rede, fica offline por este tempo (sem esperar timeout a cada tile).
const PAUSA_OFFLINE: Duration = Duration::from_secs(30);

type Leitor = AsyncPmTilesReader<FileBackend, HashMapCache>;

pub struct Mapa {
    arquivo: PathBuf,
    local: OnceCell<Option<Leitor>>,
    /// Endereço dos tiles do OpenFreeMap (muda a cada versão do planeta; vem do TileJSON).
    modelo: tokio::sync::Mutex<Option<String>>,
    offline_ate: Mutex<Option<Instant>>,
    client: reqwest::Client,
}

impl Mapa {
    pub fn new(arquivo: PathBuf) -> Self {
        Self {
            arquivo,
            local: OnceCell::new(),
            modelo: tokio::sync::Mutex::new(None),
            offline_ate: Mutex::new(None),
            client: reqwest::Client::builder()
                .connect_timeout(Duration::from_secs(4))
                .timeout(Duration::from_secs(10))
                .build()
                .unwrap_or_default(),
        }
    }

    async fn leitor(&self) -> Option<&Leitor> {
        self.local
            .get_or_init(|| async {
                if !self.arquivo.is_file() {
                    return None;
                }
                AsyncPmTilesReader::new_with_path_and_cache(&self.arquivo, HashMapCache::default())
                    .await
                    .map_err(|e| tracing::warn!("mapa offline indisponível: {e}"))
                    .ok()
            })
            .await
            .as_ref()
    }

    async fn tile_local(&self, z: u8, x: u32, y: u32) -> Option<Vec<u8>> {
        let leitor = self.leitor().await?;
        let coord = TileCoord::new(z, x, y).ok()?;
        let bytes = leitor.get_tile_decompressed(coord).await.ok()??;
        Some(bytes.to_vec())
    }

    fn online(&self) -> bool {
        let ate = self.offline_ate.lock().unwrap_or_else(|p| p.into_inner());
        ate.is_none_or(|t| Instant::now() >= t)
    }

    fn marcar_offline(&self) {
        *self.offline_ate.lock().unwrap_or_else(|p| p.into_inner()) =
            Some(Instant::now() + PAUSA_OFFLINE);
    }

    /// Baixa `url`. `Some(vazio)` quando o servidor diz que o tile não existe.
    async fn baixar(&self, url: &str) -> Option<Vec<u8>> {
        if !self.online() {
            return None;
        }
        match self.client.get(url).send().await {
            Ok(r) if r.status() == reqwest::StatusCode::NOT_FOUND => Some(Vec::new()),
            Ok(r) if r.status().is_success() => match r.bytes().await {
                Ok(b) => Some(gunzip(b.to_vec())),
                Err(_) => None,
            },
            _ => {
                self.marcar_offline();
                None
            }
        }
    }

    async fn modelo_online(&self) -> Option<String> {
        let mut m = self.modelo.lock().await;
        if m.is_none() && self.online() {
            let json: Option<serde_json::Value> = match self.client.get(TILEJSON).send().await {
                Ok(r) => r.json().await.ok(),
                Err(_) => {
                    self.marcar_offline();
                    None
                }
            };
            *m = json.and_then(|j| j["tiles"][0].as_str().map(str::to_string));
        }
        m.clone()
    }

    async fn tile_online(&self, z: u8, x: u32, y: u32) -> Option<Vec<u8>> {
        let modelo = self.modelo_online().await?;
        let url = modelo
            .replace("{z}", &z.to_string())
            .replace("{x}", &x.to_string())
            .replace("{y}", &y.to_string());
        self.baixar(&url).await
    }

    /// O tile pedido, pela ordem descrita no início do arquivo. `None`: nenhum dos dois tem.
    pub async fn tile(&self, z: u8, x: u32, y: u32) -> Option<Vec<u8>> {
        if z <= ZOOM_CONTINENTE {
            match self.tile_online(z, x, y).await {
                Some(t) => Some(t),
                None => self.tile_local(z, x, y).await,
            }
        } else {
            match self.tile_local(z, x, y).await {
                Some(t) => Some(t),
                None => self.tile_online(z, x, y).await,
            }
        }
    }

    /// Faixa de uma fonte: de dentro do app, ou online.
    pub async fn fonte(&self, app: &AppHandle, fonte: &str, faixa: &str) -> Option<Vec<u8>> {
        if let Some(a) = app
            .asset_resolver()
            .get(format!("mapa/fonts/{fonte}/{faixa}.pbf"))
        {
            return Some(a.bytes);
        }
        let url = format!(
            "{FONTES}/{}/{faixa}.pbf",
            percent_encoding::utf8_percent_encode(fonte, percent_encoding::NON_ALPHANUMERIC)
        );
        self.baixar(&url).await.filter(|b| !b.is_empty())
    }
}

/// Alguns servidores mandam o tile ainda em gzip, sem avisar no cabeçalho.
fn gunzip(bytes: Vec<u8>) -> Vec<u8> {
    if bytes.starts_with(&[0x1f, 0x8b]) {
        let mut out = Vec::new();
        if flate2::read::GzDecoder::new(bytes.as_slice())
            .read_to_end(&mut out)
            .is_ok()
        {
            return out;
        }
    }
    bytes
}

/// Lê "/tiles/12/1500/2300.pbf".
fn coordenadas(caminho: &str) -> Option<(u8, u32, u32)> {
    let resto = caminho.strip_prefix("/tiles/")?.strip_suffix(".pbf")?;
    let mut p = resto.split('/');
    let z = p.next()?.parse().ok()?;
    let x = p.next()?.parse().ok()?;
    let y = p.next()?.parse().ok()?;
    p.next().is_none().then_some((z, x, y))
}

/// Lê "/fonts/Noto%20Sans%20Regular/0-255.pbf".
fn fonte_e_faixa(caminho: &str) -> Option<(String, String)> {
    let resto = caminho.strip_prefix("/fonts/")?.strip_suffix(".pbf")?;
    let (fonte, faixa) = resto.rsplit_once('/')?;
    let fonte = percent_encoding::percent_decode_str(fonte)
        .decode_utf8()
        .ok()?
        .into_owned();
    let ok = !fonte.contains(['/', '\\', '.'])
        && faixa.split('-').count() == 2
        && faixa.split('-').all(|n| n.parse::<u32>().is_ok());
    ok.then(|| (fonte, faixa.to_string()))
}

/// Atende um pedido do `glmapa://`.
pub async fn responder(app: &AppHandle, pedido: Request<Vec<u8>>) -> Response<Vec<u8>> {
    let caminho = pedido.uri().path().to_string();
    let mapa = app.state::<Mapa>();
    let corpo = if let Some((z, x, y)) = coordenadas(&caminho) {
        mapa.tile(z, x, y).await
    } else if let Some((fonte, faixa)) = fonte_e_faixa(&caminho) {
        mapa.fonte(app, &fonte, &faixa).await
    } else {
        return resposta(StatusCode::NOT_FOUND, Vec::new());
    };
    match corpo {
        Some(b) if !b.is_empty() => resposta(StatusCode::OK, b),
        // Sem o tile (fora do Brasil e sem internet, ou tile de mar vazio): vazio, sem erro.
        _ => resposta(StatusCode::NO_CONTENT, Vec::new()),
    }
}

fn resposta(status: StatusCode, corpo: Vec<u8>) -> Response<Vec<u8>> {
    Response::builder()
        .status(status)
        .header("Content-Type", "application/x-protobuf")
        .header("Access-Control-Allow-Origin", "*")
        .header("Cache-Control", "max-age=86400")
        .body(corpo)
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_os_caminhos_do_glmapa() {
        assert_eq!(
            coordenadas("/tiles/12/1500/2300.pbf"),
            Some((12, 1500, 2300))
        );
        assert_eq!(coordenadas("/tiles/12/1500.pbf"), None);
        assert_eq!(coordenadas("/tiles/a/1/2.pbf"), None);
        assert_eq!(
            fonte_e_faixa("/fonts/Noto%20Sans%20Regular/0-255.pbf"),
            Some(("Noto Sans Regular".into(), "0-255".into()))
        );
        assert_eq!(fonte_e_faixa("/fonts/..%2F..%2Fsegredo/0-255.pbf"), None);
        assert_eq!(fonte_e_faixa("/fonts/Noto Sans/abc.pbf"), None);
    }

    #[test]
    fn tile_em_gzip_sem_aviso_e_aberto() {
        use std::io::Write;
        let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        gz.write_all(b"tile").unwrap();
        assert_eq!(gunzip(gz.finish().unwrap()), b"tile");
        assert_eq!(gunzip(b"cru".to_vec()), b"cru");
    }

    /// Lê tiles de um brasil.pmtiles de verdade (GL_PMTILES=caminho). Só roda quando pedido:
    /// `cargo test -p gl-app arquivo_do_brasil -- --ignored`.
    #[tokio::test]
    #[ignore]
    async fn arquivo_do_brasil_responde_offline() {
        let caminho = std::env::var("GL_PMTILES").expect("defina GL_PMTILES");
        let m = Mapa::new(PathBuf::from(caminho));
        // Sem rede: tudo tem de vir do arquivo.
        m.marcar_offline();
        // Batel, Curitiba (z14) e o Brasil inteiro (z4).
        for (z, x, y) in [(14, 5949, 9309), (10, 371, 581), (4, 5, 8)] {
            let t = m.tile(z, x, y).await.unwrap_or_default();
            assert!(
                t.len() > 1000,
                "tile {z}/{x}/{y} veio com {} bytes",
                t.len()
            );
            assert!(!t.starts_with(&[0x1f, 0x8b]), "tile já descompactado");
        }
        // Lisboa, fora do Brasil: não está no arquivo, e sem rede volta vazio.
        assert_eq!(m.tile(14, 7781, 6285).await, None);
    }

    /// Sem o arquivo local e sem internet (endereço que recusa conexão): tile vazio, sem travar.
    #[tokio::test]
    async fn sem_arquivo_e_sem_internet_devolve_nada() {
        let m = Mapa::new(PathBuf::from("nao-existe.pmtiles"));
        *m.modelo.lock().await = Some("http://127.0.0.1:9/{z}/{x}/{y}.pbf".into());
        assert_eq!(m.tile(10, 1, 1).await, None);
        assert!(!m.online(), "marcou offline depois da falha");
        assert_eq!(m.tile(3, 1, 1).await, None);
    }
}
