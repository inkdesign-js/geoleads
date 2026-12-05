# GeoLeads Pro 2 (Rust)

Workspace Rust do GeoLeads Pro: os módulos `gl-*` e o app Tauri. Visão geral do projeto, prints
e instalador no [README principal](../README.md).

## Crates

| Crate | O que faz | Estado |
|---|---|---|
| `gl-core` | Regras puras portadas do C#: parser do JSON do Maps, identidade do lugar, grade de busca, telefone, CNPJ, endereço, redes sociais | pronto |
| `gl-browser` | Motor de navegador próprio via Chrome DevTools Protocol, no lugar do DrissionPage | base pronta |
| `gl-db` | Banco local SQLite: projetos, negócios, leads, contatos, agenda, histórico, decisões da IA, busca FTS5, lixeira e backup | pronto |
| `gl-export` | Planilha Excel com aba Resumo, tabelas com filtro, números tipados e links | pronto |
| `gl-collect` | Coleta no Google Maps pelo motor próprio: grade de busca, rolagem da lista, leitura do JSON, filtro de categoria, detecção de captcha, gravação no banco | pronto |
| `gl-enrich` | Contatos a partir do site (e-mail, telefone, WhatsApp, redes, CNPJ), robots.txt, sitemap, Linktree e verificação do domínio do e-mail por DNS (MX) | pronto |
| `gl-agenda` | Semana de ligações no expediente e no horário de funcionamento de cada empresa, resultado da ligação com próximo passo no funil e retorno agendado, exportação .ics | pronto |
| `gl-automation` | Modelos de mensagem com `[variáveis]` e link do WhatsApp, horários recorrentes sem cron, regras "quando / se / então" em JSON | pronto |
| `gl-ai` | IA local no llama-server separado: d1-2B responde perguntas tipadas e versionadas pela API `/v1/systemone`; LFM3-1.7B escreve rascunhos; regras fixas quando a IA está desligada ou falha; download dos modelos com retomada e conferência SHA-256 | pronto |
| `gl-import` | Importa os projetos do app anterior (project.json, organization-data.json e anotações dos leads), sem alterar a pasta antiga e sem duplicar ao repetir | pronto |
| `gl-app` | App Tauri 2: interface Cartografia (SolidJS, em `app/`) ligada a todos os módulos; coleta com mosaico ao vivo das janelas do navegador | pronto, falta teste real no Windows |

## Rodar

O app (precisa de Node 22 e, no Linux, do WebKitGTK 4.1):

```bash
cd rust/app && npm ci                               # uma vez
cd ../crates/gl-app
../../app/node_modules/.bin/tauri dev               # app com recarga ao vivo
../../app/node_modules/.bin/tauri build             # instalador (.exe NSIS no Windows)
```

O CI gera um instalador de teste do Windows a cada envio (artefato
`geoleads-pro-instalador-teste` na execução do GitHub Actions).

Módulos e exemplos:

```bash
cd rust
cargo test --workspace                       # testes (os do motor precisam de Chrome, Edge ou Chromium)
cargo run -p gl-export --example amostra     # gera amostra.xlsx
cargo run -p gl-collect --example coletar -- "padaria" "Batel, Curitiba - PR" 40   # coleta real no Maps
cargo run -p gl-enrich --example enriquecer -- padariax.com.br                      # contatos de um site
cargo run -p gl-ai --example ia -- C:\llama.cpp\llama-server.exe                    # IA local (baixa ~2,2 GB de modelos)
cargo run -p gl-import --example importar -- geoleads.db                            # importa os projetos do app anterior
```

Sem navegador instalado, os testes do motor avisam e passam em branco. Para apontar um
navegador específico, use `GL_BROWSER_PATH`.

## Decisões

- **Motor escrito do zero.** O `gl-browser` foi escrito a partir da documentação pública do
  Chrome DevTools Protocol, sem copiar código do DrissionPage (cuja licença exige autorização
  para uso comercial). A sintaxe dos localizadores (`#id`, `.classe`, `@atributo=valor`,
  `text:trecho`, `tag:a@@href:wa.me`) é parecida para facilitar a migração das rotinas.
- **`rusqlite` no lugar de `sqlx`.** O banco é local e de um usuário só; `rusqlite` com SQLite
  embutido compila sem servidor, sem macros de verificação em tempo de build e com FTS5 incluso.
- **Datas em milissegundos Unix (UTC)** no banco; o app formata no fuso do usuário.
- **Sem `unsafe`** em todo o workspace (`unsafe_code = "forbid"`).
- **Dados do app** em `%APPDATA%\br.com.inkdesign.geoleadspro` (banco `geoleads.db`, cópias
  diárias em `copias\`, modelos de IA em `modelos\`, `config.json`).
- **Coleta em paralelo:** cada par palavra × local ganha uma janela própria do navegador (até 6);
  cada janela transmite a tela para o mosaico e uma única thread grava no banco.
