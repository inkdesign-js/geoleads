<div align="center">

# GeoLeads Pro

**Prospecção de clientes locais a partir do Google Maps: coleta, contatos, funil, agenda e IA local, tudo no seu computador.**

[![Licença MIT](https://img.shields.io/badge/licen%C3%A7a-MIT-2f6b4f)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-stable-b7410e?logo=rust)](rust/)
[![Tauri 2](https://img.shields.io/badge/Tauri-2-24c8db?logo=tauri)](https://tauri.app)
[![CI](https://github.com/inkdesign-js/geoleads/actions/workflows/rust.yml/badge.svg)](https://github.com/inkdesign-js/geoleads/actions/workflows/rust.yml)
![Windows](https://img.shields.io/badge/Windows-10%20%7C%2011-0078d4)

### [⬇ Baixar o instalador para Windows (versão mais recente)](https://github.com/inkdesign-js/geoleads/releases/latest/download/GeoLeadsPro-Setup-x64.exe)

<sub>Todas as versões e notas: [Releases](https://github.com/inkdesign-js/geoleads/releases)</sub>

![Estúdio ao vivo da coleta](docs/imagens/coleta-ao-vivo.png)

</div>

---

## Sumário

- [O que é](#o-que-é)
- [Para que serve](#para-que-serve)
- [Como funciona](#como-funciona)
- [Telas](#telas)
- [Inteligência artificial local](#inteligência-artificial-local)
- [Mapas: o que usamos](#mapas-o-que-usamos)
- [Arquitetura](#arquitetura)
- [Instalar](#instalar)
- [Fazer fork e compilar](#fazer-fork-e-compilar)
- [Compilar a partir do código](#compilar-a-partir-do-código)
- [Privacidade e uso responsável](#privacidade-e-uso-responsável)
- [Contribuir](#contribuir)
- [Créditos](#créditos)
- [Licença](#licença)

## O que é

O **GeoLeads Pro** é um aplicativo desktop de código aberto que transforma buscas do Google
Maps em uma lista de clientes em potencial pronta para trabalhar. Você digita *o que* procura
("padaria", "dentista", "pet shop") e *onde* ("Batel, Curitiba"), e o app:

1. **coleta** as empresas que aparecem no Maps (nome, categoria, endereço, telefone, site,
   nota, avaliações, horário e coordenadas), com vários navegadores trabalhando em paralelo e
   um **mosaico ao vivo** mostrando cada um deles;
2. **enriquece** os contatos visitando o site de cada empresa (e-mails, WhatsApp, redes
   sociais, CNPJ) e confere se o domínio do e-mail recebe mensagens;
3. **avalia** cada lead com uma **IA que roda no seu computador**, sem enviar dados para fora;
4. organiza o trabalho em **funil**, **agenda de ligações**, **automações** e **relatórios**;
5. **exporta** para Excel, CSV, JSON e calendário (.ics).

Esta é a versão 2, reescrita do zero em **Rust** com **Tauri 2** e interface em
**SolidJS** (direção visual "Cartografia"). O motor de navegador também é próprio (`gl-browser`),
falando direto com o Chrome/Edge pelo Chrome DevTools Protocol.

> **Estado:** `2.0.0-alpha`. Funciona de ponta a ponta e já passou por teste real no Windows,
> mas ainda é alfa: espere mudanças e relate problemas.

## Para que serve

| Quem | Uso típico |
|---|---|
| Agências e freelancers (sites, marketing, design) | Achar empresas bem avaliadas **sem site** e abordar com uma proposta sob medida |
| Vendedores B2B e representantes | Montar a carteira de um bairro ou cidade, planejar a semana de ligações e registrar cada resultado |
| Prestadores de serviço para o comércio local | Encontrar o nicho certo (clínicas, restaurantes, oficinas) e priorizar quem tem mais chance de comprar |
| Pesquisa de mercado | Medir concentração de concorrentes, notas e presença digital por região |

O foco é o **pequeno negócio local brasileiro**: telefone com DDD e celular/WhatsApp, CNPJ,
endereços com bairro, horário comercial e mensagens em português.

## Como funciona

```mermaid
flowchart LR
    A["🔎 Busca<br/>palavra × local"] --> B["🗺️ Coleta no Maps<br/>até 6 navegadores<br/>em paralelo"]
    B --> C["🌐 Enriquecimento<br/>site, e-mail, WhatsApp,<br/>redes, CNPJ, MX"]
    C --> D["🧠 IA local<br/>nicho, tipo de cadastro,<br/>chance de venda"]
    D --> E["📋 Funil<br/>novo → contatado →<br/>respondeu → reunião → cliente"]
    E --> F["📅 Agenda<br/>ligações no horário<br/>de cada empresa"]
    E --> G["💬 Mensagens<br/>WhatsApp e e-mail<br/>com rascunho da IA"]
    F --> H["📊 Resultados<br/>metas, conversão,<br/>melhor hora"]
    G --> H
    E --> I["📤 Exportação<br/>.xlsx · .csv · .json · .ics"]
```

### A coleta por dentro

```mermaid
sequenceDiagram
    autonumber
    participant U as Você
    participant App as App (Tauri)
    participant Col as gl-collect
    participant Nav as gl-browser (CDP)
    participant Maps as Google Maps
    participant DB as SQLite local

    U->>App: "padaria" em "Batel; Água Verde"
    App->>Col: inicia o trabalho (palavras × locais)
    loop uma janela por busca (até 6)
        Col->>Nav: abre Chrome/Edge sem interface
        Nav->>Maps: abre a busca e rola a lista
        Maps-->>Nav: JSON interno dos lugares
        Nav-->>App: quadros JPEG da tela (mosaico ao vivo)
        Nav-->>Col: lugares lidos
        Col->>Col: filtra categoria, detecta captcha, remove duplicados
        Col->>DB: grava empresas e leads (uma única thread escreve)
    end
    Col-->>App: fim · N leads novos
    App->>App: ao terminar: e-mails dos sites, IA e funil
```

Repetir uma busca traz **só empresas novas**: cada lugar tem uma identidade estável (ID do
Maps + coordenadas), e a base não duplica.

## Telas

| | |
|---|---|
| ![Painel do projeto](docs/imagens/painel.png) **Painel do projeto** — quantos leads estão prontos para contato, qualidade dos e-mails, ritmo da coleta e onde as empresas estão. | ![Funil](docs/imagens/funil.png) **Funil de abordagem** — colunas por etapa, score de cada lead e abordagem em lote. |
| ![Ficha do lead](docs/imagens/ficha.png) **Ficha do lead** — contatos, histórico, anotações, horário de funcionamento, score explicado, concorrentes a 1 km e rascunhos da IA. | ![Agenda](docs/imagens/agenda.png) **Agenda** — semana de ligações dentro do seu expediente *e* do horário de cada empresa; resultado da ligação move o lead no funil. |
| ![Mapa de leads](docs/imagens/mapa.png) **Mapa de leads** — agrupado, calor ou por etapa, com filtros por categoria, nota e tipo de contato. O mapa do Brasil funciona offline. | ![Resultados](docs/imagens/resultados.png) **Resultados** — valor em negociação, metas do mês, conversão por etapa, segmentos que mais respondem e melhor hora para ligar. |
| ![Automações](docs/imagens/automacoes.png) **Automações** — coletas recorrentes, regras "quando / se / então", modelos de mensagem com `[variáveis]` e integrações. | ![Configurações](docs/imagens/configuracoes.png) **Configurações** — seus dados para assinar as mensagens, número de navegadores, páginas por site, metas e IA. |

<sub>As imagens usam dados de exemplo (empresas fictícias).</sub>

## Inteligência artificial local

O GeoLeads Pro usa **dois modelos de linguagem pequenos da Liquid AI**, rodando **no seu
computador** pelo [llama.cpp](https://github.com/ggml-org/llama.cpp). Nada do que você coleta
é enviado para serviços de IA na nuvem, e não há custo por uso.

| Modelo | Arquivo | Tamanho | Papel no app |
|---|---|---|---|
| **[d1-2B](https://huggingface.co/LiquidAI/d1-2B-GGUF)** (Liquid AI) | `d1-2B-Q4_K_M.gguf` | ~1,1 GB | **Decisões.** Responde perguntas fechadas (sim/não, escolha, nota de 1 a 5) com **probabilidade calibrada**, numa passada só, pela API `/v1/systemone` do `llama-server`. |
| **[LFM3-1.7B](https://huggingface.co/LiquidAI/LFM3-1.7B-GGUF)** (Liquid AI) | `LFM3-1.7B-Q4_K_M.gguf` | ~1,1 GB | **Rascunhos.** Escreve a primeira mensagem de WhatsApp, o primeiro e-mail, o roteiro de ligação e o resumo do lead, sempre para você revisar. |

Os dois são quantizados em **Q4_K_M** e rodam bem em CPU comum; com placa de vídeo, o
`llama-server` com Vulkan usa a GPU (NVIDIA, AMD ou Intel) automaticamente. No teste real:
~5 s com GPU e ~15 s só com CPU para a triagem e um rascunho.

### O que a IA decide

Cada pergunta tem **nome, versão e limite de confiança** (ex.: `score_venda@2`). Abaixo do
limite, o lead é marcado **para revisão** em vez de ser decidido no escuro.

| Pergunta | Tipo | Para quê | Limite |
|---|---|---|---|
| `nicho@1` | sim / não | A empresa é mesmo do ramo que você buscou? (revendas e fornecedores não contam) | 70% |
| `tipo_cadastro@2` | escolha | `empresa`, `rede`, `agregador`, `publico` ou `autonomo` — tira guias, franquias e órgãos públicos da lista | 60% |
| `score_venda@2` | nota 1–5 | **Chance de venda** da sua oferta, com régua explícita (sem site + boa nota + muitas avaliações = 5) | 45% |
| `etapa_resposta@1` | escolha | Pela resposta do lead, em que etapa do funil ele está agora | 60% |
| `resultado_ligacao@1` | escolha | Pela sua anotação, qual foi o resultado da ligação (interessado, ligar depois, não atendeu…) | 60% |

Leads "fora do nicho", "agregador" ou "órgão público" com confiança suficiente saem da lista
automaticamente, e o app mostra **quem avaliou e por quê**.

### Como a IA se encaixa

```mermaid
flowchart TB
    subgraph App["GeoLeads Pro"]
        L["Lead coletado"] --> Q{"IA ligada e<br/>servidor no ar?"}
        Q -- sim --> S1["d1-2B<br/>/v1/systemone"]
        Q -- não --> R["Regras fixas<br/>(mesmas perguntas)"]
        S1 --> C{"confiança ≥ limite?"}
        C -- sim --> D["Decisão gravada<br/>(pergunta@versão, opção, %)"]
        C -- não --> V["Marcado para revisão"]
        R --> D
        D --> F["Score, descarte e etapa no funil"]
        F --> W["Pedido de rascunho"] --> S2["LFM3-1.7B<br/>/v1/chat/completions"]
        S2 --> T["Texto para você revisar e enviar"]
    end
    subgraph PC["Seu computador"]
        LS["llama-server (llama.cpp)<br/>sobe sob demanda · fecha após 5 min parado"]
    end
    S1 -. HTTP 127.0.0.1 .-> LS
    S2 -. HTTP 127.0.0.1 .-> LS
```

- **A coleta nunca para por causa da IA.** Se o modelo falhar ou estiver desligado, as
  **regras fixas** (`gl-ai/src/rules.rs`) respondem as mesmas perguntas.
- **Processo separado.** O `llama-server` sobe só quando precisa e fecha depois de 5 minutos
  parado, devolvendo a memória.
- **Sem configuração.** O app procura um `llama-server` instalado; se não houver, baixa uma vez
  o llama.cpp de versão fixa (MIT), conferido por SHA-256. Os modelos são baixados do Hugging
  Face com retomada e conferência de SHA-256, ou já vêm no pacote completo.
- **Licença dos modelos.** Os pesos não fazem parte deste repositório; são baixados do Hugging
  Face e seguem a licença da Liquid AI (LFM Open License), que tem condições próprias para uso
  comercial. Leia antes de distribuir.

Mais detalhes: [`rust/docs/ia-liquid-ai.md`](rust/docs/ia-liquid-ai.md).

## Mapas: o que usamos

O GeoLeads Pro **não usa a API paga do Google Maps** nem nenhuma API de mapas que peça chave ou
cobrança por uso.

| Parte | Tecnologia | Como funciona |
|---|---|---|
| **De onde vêm as empresas** | Páginas públicas do **Google Maps** | O motor próprio `gl-browser` abre o Maps num Chrome/Edge comum (sem interface), como uma pessoa faria, rola a lista e lê os dados que a própria página carrega. Não é a API do Google. |
| **Mapa desenhado no app** | **[MapLibre GL JS](https://maplibre.org)** (BSD-3) | Mostra os pinos, o calor e os bairros no Mapa de leads, no Onde buscar, no Painel e na Ficha. |
| **Dados do mapa de fundo** | **[OpenStreetMap](https://www.openstreetmap.org/copyright)** (ODbL) | Ruas, bairros, rios e áreas verdes, mantidos pela comunidade. |
| **Ladrilhos do mundo** | **[OpenFreeMap](https://openfreemap.org)** | Serviço gratuito, sem chave, com uso comercial liberado mediante atribuição. Estilo "positron" do **OpenMapTiles**, tingido com as cores do app. |
| **Brasil offline** | Arquivo **[PMTiles](https://github.com/protomaps/PMTiles)** gerado com o **[Planetiler](https://github.com/onthegomap/planetiler)** | No pacote completo, o mapa do Brasil vem num arquivo local e funciona sem internet; o resto do mundo continua online. |

```mermaid
flowchart LR
    subgraph Coleta["Coleta de dados"]
        GM["Google Maps<br/>(página pública)"] --> BR["gl-browser<br/>Chrome/Edge via CDP"] --> DB["SQLite local"]
    end
    subgraph Exibicao["Mapa no app"]
        DB --> ML["MapLibre GL JS"]
        OSM["OpenStreetMap"] --> OFM["OpenFreeMap<br/>(online)"] --> ML
        OSM --> PM["Brasil .pmtiles<br/>(offline)"] --> ML
    end
```

## Arquitetura

O código fica em [`rust/`](rust/): um workspace Cargo com módulos pequenos e testados, mais a
interface web empacotada pelo Tauri.

```mermaid
flowchart TB
    UI["app/ — interface SolidJS + Vite<br/>(Cartografia, MapLibre)"] <-- "comandos e eventos Tauri" --> APP["gl-app<br/>Tauri 2 · comandos, estado, mapa offline"]
    APP --> COL["gl-collect<br/>coleta no Maps"]
    APP --> ENR["gl-enrich<br/>contatos dos sites + DNS/MX"]
    APP --> AI["gl-ai<br/>IA local + regras"]
    APP --> AG["gl-agenda<br/>semana de ligações, .ics"]
    APP --> AUT["gl-automation<br/>modelos, horários, regras"]
    APP --> EXP["gl-export<br/>Excel/CSV/JSON"]
    APP --> IMP["gl-import<br/>projetos do app antigo"]
    COL --> BR["gl-browser<br/>motor CDP próprio"]
    COL --> CORE
    ENR --> CORE["gl-core<br/>parser do Maps, telefone, CNPJ,<br/>endereço, redes, grade de busca"]
    AI --> DB
    COL --> DB["gl-db<br/>SQLite (rusqlite) · FTS5 · backup"]
    ENR --> DB
    AG --> DB
    AUT --> DB
    EXP --> DB
    IMP --> DB
    BR -. "WebSocket CDP" .-> CH["Chrome / Edge / Chromium"]
    AI -. "HTTP local" .-> LL["llama-server"]
```

| Módulo | O que faz |
|---|---|
| `gl-core` | Regras puras: leitura do JSON do Maps, identidade do lugar, grade de busca, telefone, CNPJ, endereço, redes sociais |
| `gl-browser` | Motor de navegador próprio via Chrome DevTools Protocol: abas, localizadores, rede, screencast |
| `gl-collect` | Coleta no Google Maps: grade, rolagem, leitura, filtro de categoria, captcha, gravação |
| `gl-enrich` | Contatos do site (e-mail, telefone, WhatsApp, redes, CNPJ), robots.txt, sitemap, Linktree, verificação MX, lista de e-mails descartáveis |
| `gl-db` | Banco SQLite local: projetos, empresas, leads, contatos, agenda, histórico, decisões da IA, busca FTS5, lixeira e cópias diárias |
| `gl-ai` | IA local (d1-2B e LFM3-1.7B), regras fixas, download dos modelos, servidor sob demanda |
| `gl-agenda` | Ligações no expediente e no horário de cada empresa, resultado → próximo passo, exportação .ics |
| `gl-automation` | Modelos com `[variáveis]` e link de WhatsApp, horários recorrentes, regras "quando / se / então" |
| `gl-export` | Planilha Excel com aba Resumo, filtros, números tipados e links; CSV e JSON |
| `gl-import` | Importa projetos do GeoLeads Pro 1.x (WPF) sem alterar a pasta antiga e sem duplicar |
| `gl-app` | App Tauri 2 que liga tudo à interface |

Decisões de projeto:

- **Motor de navegador escrito do zero**, a partir da documentação pública do CDP.
- **Sem `unsafe`** em todo o workspace (`unsafe_code = "forbid"`).
- **Tudo local:** os dados ficam em `%APPDATA%\br.com.inkdesign.geoleadspro` (`geoleads.db`,
  cópias diárias em `copias\`, modelos em `modelos\`, `config.json`).
- **Datas em milissegundos UTC** no banco; a interface mostra no fuso do usuário.

## Instalar

1. Baixe o **[instalador mais recente](https://github.com/inkdesign-js/geoleads/releases/latest/download/GeoLeadsPro-Setup-x64.exe)**
   (Windows 10/11, 64 bits).
2. Rode o `.exe`. A instalação é por usuário e não pede administrador.
3. Na primeira coleta, o app usa o Chrome ou o Edge do seu PC; se não houver nenhum, baixa um
   Chromium de versão fixa. Na primeira avaliação com IA, baixa o llama.cpp e os modelos
   (~2,2 GB), uma vez só.

> O instalador das versões alfa ainda **não é assinado**: o Windows SmartScreen pode avisar.
> Clique em "Mais informações" → "Executar assim mesmo", ou compile você mesmo.

### Baixar os modelos de IA

A IA é opcional: sem ela, o app usa regras fixas e funciona normalmente. Para ligar:

1. Abra **Configurações → IA local**.
2. Clique em **Baixar** nos dois modelos (d1-2B e LFM3-1.7B, ~1,1 GB cada). O download mostra
   o progresso, **continua de onde parou** se a internet cair e confere o SHA-256 no final.
3. Pronto. O app encontra um `llama-server` no PC ou baixa o llama.cpp sozinho (~38 MB) na
   primeira avaliação.

**Sem internet no PC de trabalho?** Baixe os arquivos em outro computador e copie para a pasta
de modelos do app:

| Arquivo | Link direto |
|---|---|
| `d1-2B-Q4_K_M.gguf` | [huggingface.co/LiquidAI/d1-2B-GGUF](https://huggingface.co/LiquidAI/d1-2B-GGUF/resolve/main/d1-2B-Q4_K_M.gguf) |
| `LFM3-1.7B-Q4_K_M.gguf` | [huggingface.co/LiquidAI/LFM3-1.7B-GGUF](https://huggingface.co/LiquidAI/LFM3-1.7B-GGUF/resolve/main/LFM3-1.7B-Q4_K_M.gguf) |

Pasta: `%APPDATA%\br.com.inkdesign.geoleadspro\modelos\` (cole no Explorador do Windows).

| O que | Onde fica | Tamanho | Quando baixa |
|---|---|---|---|
| App | instalador da Release | ~9 MB | você baixa |
| Navegador da coleta | usa Chrome/Edge do PC; senão `navegador\` | ~380 MB | só se não houver Chrome/Edge |
| llama.cpp | `llama\` | ~38 MB | primeira avaliação com IA |
| Modelos de IA | `modelos\` | ~2,2 GB | quando você clica em Baixar |
| Mapa | online (OpenFreeMap) | — | ao abrir os mapas |

Já usava o GeoLeads Pro 1.x? Em **Projetos → Importar do app anterior** seus projetos e
anotações vêm para a versão nova.

## Fazer fork e compilar

1. Clique em **Fork** no topo desta página (ou `gh repo fork inkdesign-js/geoleads --clone`).
2. No seu fork, o CI roda sozinho a cada push (aba **Actions**; ative os workflows na primeira vez).
3. Para gerar o seu próprio instalador, crie uma tag no seu fork:
   `git tag v2.0.0-meu.1 && git push origin v2.0.0-meu.1`. O workflow **Release** compila e
   publica o `.exe` na página de Releases do seu fork.

## Compilar a partir do código

Requisitos: [Rust estável](https://rustup.rs), Node 22, e no Windows o Visual Studio Build
Tools com C++ (o WebView2 já vem no Windows 10/11). No Linux, `libwebkit2gtk-4.1-dev`,
`libsoup-3.0-dev` e `librsvg2-dev`.

```bash
git clone https://github.com/inkdesign-js/geoleads.git
cd geoleads/rust/app && npm ci          # interface (uma vez)
cd ../crates/gl-app
../../app/node_modules/.bin/tauri dev       # app com recarga ao vivo
../../app/node_modules/.bin/tauri build     # instalador NSIS em rust/target/release/bundle/nsis
```

Testes e exemplos de cada módulo:

```bash
cd rust
cargo test --workspace                       # os testes do motor usam Chrome, Edge ou Chromium
cargo run -p gl-collect --example coletar -- "padaria" "Batel, Curitiba - PR" 40
cargo run -p gl-enrich  --example enriquecer -- padariax.com.br
cargo run -p gl-export  --example amostra
cargo run -p gl-ai      --example ia -- C:\llama.cpp\llama-server.exe
```

Detalhes por módulo: [`rust/README.md`](rust/README.md).

## Privacidade e uso responsável

- O app lê **informações públicas** que as empresas publicam no Google Maps e nos próprios
  sites. Os dados ficam **somente no seu computador**.
- Respeite a **LGPD**, os termos de uso dos sites e as regras de cada canal: aborde empresas com
  propostas relevantes, identifique-se e atenda pedidos de remoção ou de não contato.
- Não use para spam, mensagens em massa não solicitadas ou revenda de dados pessoais.
- O projeto não é afiliado ao Google. "Google Maps" é marca do Google LLC.

## Contribuir

Contribuições são bem-vindas: correções, testes, novos extratores de contato, melhorias de
interface e documentação. Leia o **[guia de contribuição](CONTRIBUTING.md)**.

Fluxo resumido:

1. Abra uma *issue* descrevendo o problema ou a ideia.
2. Crie sua branch a partir de **`developer`** (`feat/...`, `fix/...`).
3. Rode `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` e
   `cargo test --workspace` antes de enviar.
4. Abra o *pull request* para **`developer`**. A `main` recebe só versões estáveis.

```mermaid
gitGraph
    commit id: "v2.0.0-alpha.1"
    branch developer
    checkout developer
    branch feat/minha-ideia
    commit id: "feat"
    commit id: "testes"
    checkout developer
    merge feat/minha-ideia
    checkout main
    merge developer tag: "v2.0.0"
```

## Créditos

Desenvolvido por **Tiago F. Santiago** · [InkDesign](https://inkdesign.com.br) — [inkdesign.com.br](https://inkdesign.com.br)

### Tecnologias e projetos que usamos

Somos transparentes sobre tudo o que está dentro do app. Lista completa, com licenças, em
**[CREDITOS.md](CREDITOS.md)**.

| Área | Tecnologias |
|---|---|
| App | [Rust](https://www.rust-lang.org), [Tauri 2](https://tauri.app), [SolidJS](https://www.solidjs.com), [Vite](https://vite.dev), [TypeScript](https://www.typescriptlang.org), WebView2, [NSIS](https://nsis.sourceforge.io) |
| Mapas | [MapLibre GL JS](https://maplibre.org), [OpenStreetMap](https://www.openstreetmap.org/copyright), [OpenFreeMap](https://openfreemap.org), [OpenMapTiles](https://openmaptiles.org), [PMTiles](https://github.com/protomaps/PMTiles), [Planetiler](https://github.com/onthegomap/planetiler) |
| IA local | [Liquid AI](https://www.liquid.ai) d1-2B e LFM3-1.7B, [llama.cpp](https://github.com/ggml-org/llama.cpp), [Hugging Face](https://huggingface.co) |
| Coleta | [Chrome DevTools Protocol](https://chromedevtools.github.io/devtools-protocol/), Chrome/Edge, [Chromium](https://www.chromium.org) |
| Dados e bibliotecas | [SQLite](https://sqlite.org) + rusqlite, tokio, reqwest, serde, rust_xlsxwriter, scraper, hickory-resolver, jiff, [disposable-email-domains](https://github.com/disposable-email-domains/disposable-email-domains) |
| Fontes | Geist, Geist Mono, Instrument Serif, Noto Sans (SIL OFL) |

## Licença

[MIT](LICENSE) © InkDesign. Os modelos de IA e os componentes baixados em tempo de uso
(Chromium, llama.cpp, mapas do OpenStreetMap/OpenFreeMap) seguem as próprias licenças.
