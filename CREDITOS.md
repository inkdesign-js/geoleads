# Créditos e tecnologias de terceiros

O GeoLeads Pro só existe graças a projetos abertos e serviços gratuitos. Esta página lista tudo
o que o app usa, para que serve e sob qual licença. A lista completa de dependências, com
versões exatas, está em [`rust/Cargo.lock`](rust/Cargo.lock) e
[`rust/app/package-lock.json`](rust/app/package-lock.json).

## Mapas e dados geográficos

O app **não usa a API paga do Google Maps** nem nenhuma API de mapas com chave.

| O quê | Para que serve no app | Licença / termos |
|---|---|---|
| **Google Maps** (páginas públicas) | Fonte dos dados das empresas: o motor `gl-browser` abre o Maps num Chrome/Edge comum, como uma pessoa faria, e lê o que a página mostra. Não é a API do Google e o projeto não é afiliado ao Google. | Termos de uso do Google. "Google Maps" é marca do Google LLC. Use com responsabilidade. |
| **[MapLibre GL JS](https://maplibre.org)** | Desenha os mapas do app (Mapa de leads, Onde buscar, Painel, Ficha) | BSD-3-Clause |
| **[OpenStreetMap](https://www.openstreetmap.org/copyright)** | Os dados do mapa de fundo (ruas, bairros, rios) | ODbL 1.0 · © colaboradores do OpenStreetMap |
| **[OpenFreeMap](https://openfreemap.org)** | Serve os ladrilhos (tiles) do mundo de graça, sem chave | Gratuito, com atribuição |
| **[OpenMapTiles](https://openmaptiles.org)** | Esquema dos ladrilhos e estilo "positron" (tingido com as cores do app) | BSD-3-Clause (código) · CC-BY 4.0 (estilo) |
| **[PMTiles](https://github.com/protomaps/PMTiles)** (Protomaps) | Formato do arquivo do mapa do Brasil offline; lido pelo crate `pmtiles` | BSD-3-Clause / MIT-Apache |
| **[Planetiler](https://github.com/onthegomap/planetiler)** | Gera o mapa do Brasil offline a partir do OpenStreetMap | Apache-2.0 |
| **[Noto Sans](https://fonts.google.com/noto)** | Letras dos nomes no mapa | SIL OFL 1.1 |

## Inteligência artificial

| O quê | Para que serve | Licença |
|---|---|---|
| **[Liquid AI d1-2B](https://huggingface.co/LiquidAI/d1-2B-GGUF)** | Decisões sobre os leads (nicho, tipo de cadastro, chance de venda) | LFM Open License (ver condições de uso comercial) |
| **[Liquid AI LFM3-1.7B](https://huggingface.co/LiquidAI/LFM3-1.7B-GGUF)** | Rascunhos de mensagem, roteiro de ligação e resumo | LFM Open License |
| **[llama.cpp](https://github.com/ggml-org/llama.cpp)** | Roda os modelos no seu computador (`llama-server`, com Vulkan) | MIT |
| **[Hugging Face](https://huggingface.co)** | Hospeda os arquivos dos modelos que o app baixa | Termos do Hugging Face |

## Aplicativo

| O quê | Para que serve | Licença |
|---|---|---|
| **[Rust](https://www.rust-lang.org)** | Linguagem de todo o backend | MIT / Apache-2.0 |
| **[Tauri 2](https://tauri.app)** (+ plugins dialog e opener) | Janela do app, ponte entre interface e Rust, instalador | MIT / Apache-2.0 |
| **[WebView2](https://developer.microsoft.com/microsoft-edge/webview2/)** | Motor que mostra a interface no Windows (já vem no sistema) | Microsoft |
| **[NSIS](https://nsis.sourceforge.io)** | Instalador do Windows | zlib |
| **[SolidJS](https://www.solidjs.com)** | Interface reativa | MIT |
| **[Vite](https://vite.dev)** e **[TypeScript](https://www.typescriptlang.org)** | Build e tipagem da interface | MIT · Apache-2.0 |
| **[Geist e Geist Mono](https://vercel.com/font)** | Tipografia da interface | SIL OFL 1.1 |
| **[Instrument Serif](https://github.com/Instrument/instrument-serif)** | Títulos da interface | SIL OFL 1.1 |
| **[Fontsource](https://fontsource.org)** | Empacota as fontes dentro do app | MIT |

## Navegador e coleta

| O quê | Para que serve | Licença |
|---|---|---|
| **[Chrome DevTools Protocol](https://chromedevtools.github.io/devtools-protocol/)** | Protocolo público que o motor próprio `gl-browser` usa para controlar o navegador | Documentação do Google (CC-BY 4.0) |
| **Google Chrome / Microsoft Edge** | Navegador já instalado no PC, usado na coleta | Termos de cada fabricante |
| **[Chromium](https://www.chromium.org)** | Navegador aberto baixado só quando não há Chrome/Edge no PC | BSD-3-Clause |
| **[tokio-tungstenite](https://github.com/snapview/tokio-tungstenite)** | Conexão WebSocket com o navegador | MIT |

## Bibliotecas Rust principais

| Crate | Uso | Licença |
|---|---|---|
| [tokio](https://tokio.rs) | Execução assíncrona | MIT |
| [serde](https://serde.rs) / serde_json | Leitura e escrita de JSON | MIT / Apache-2.0 |
| [reqwest](https://github.com/seanmonstar/reqwest) | Downloads e visita aos sites das empresas | MIT / Apache-2.0 |
| [rusqlite](https://github.com/rusqlite/rusqlite) + [SQLite](https://sqlite.org) | Banco local com busca FTS5 | MIT · domínio público |
| [rust_xlsxwriter](https://github.com/jmcnamara/rust_xlsxwriter) | Planilhas Excel | MIT / Apache-2.0 |
| [scraper](https://github.com/rust-scraper/scraper) / ego-tree | Leitura do HTML dos sites | ISC |
| [hickory-resolver](https://github.com/hickory-dns/hickory-dns) | Consulta DNS/MX dos e-mails | MIT / Apache-2.0 |
| [regex](https://github.com/rust-lang/regex) / [fancy-regex](https://github.com/fancy-regex/fancy-regex) | Extração de telefones, e-mails e CNPJ | MIT / Apache-2.0 · MIT |
| [jiff](https://github.com/BurntSushi/jiff) | Datas, fusos e horários de funcionamento | MIT / Unlicense |
| [pmtiles](https://github.com/stadiamaps/pmtiles-rs) | Leitura do mapa offline | MIT / Apache-2.0 |
| url, idna, percent-encoding | Endereços e domínios | MIT / Apache-2.0 |
| sha1, sha2, base64, flate2, zip | Conferência de downloads e compactação | MIT / Apache-2.0 · MIT |
| thiserror, anyhow, tracing, futures-util, tempfile | Erros, registro e utilidades | MIT / Apache-2.0 |

## Dados

| O quê | Para que serve | Licença |
|---|---|---|
| **[disposable-email-domains](https://github.com/disposable-email-domains/disposable-email-domains)** | Lista de domínios de e-mail descartáveis | CC0 1.0 |

## Infraestrutura

- **[GitHub](https://github.com)** e **GitHub Actions**: código, testes automáticos e
  publicação do instalador.

---

Esqueceu de alguém? Abra uma issue ou um pull request: queremos dar o crédito certo.
