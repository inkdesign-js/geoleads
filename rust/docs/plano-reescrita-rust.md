# Plano: GeoLeads Pro reescrito em Rust

Dec 2, 2026

## Resumo

O plano reescreve o GeoLeads Pro do zero em Rust, em sete fases, incluindo o motor de coleta. Nenhum código C# ou Python sobrevive. O app em WPF continua sendo vendido até a versão nova passar no beta. O plano junta três trabalhos anteriores: o redesign Cartografia (16 telas), o banco SQLite com Agenda, Planilha e Resultados, e a IA local da Liquid AI.

Decisões principais:

- **Interface em Tauri 2 com WebView2.** As telas do redesign já existem em HTML e CSS, então viram a interface quase direto. O núcleo, a coleta, o banco e a IA ficam todos em Rust.
- **Motor de coleta próprio em Rust, no lugar do DrissionPage.** O app mostra as janelas do navegador ao vivo dentro do próprio mosaico da Coleta, como imagens transmitidas pelo Chrome. Assim o cliente continua vendo o progresso em tempo real. Nos passos sem navegador, só HTTP.
- **SQLite como fonte única de dados.** Projetos, leads, funil, agenda, automações e histórico ficam todos num arquivo local, com migrações versionadas.
- **IA local como processo separado.** O llama.cpp roda com o d1-2B, que limpa e classifica as listas, e com o LFM3-1.7B, que escreve rascunhos. Se a IA falhar, a coleta continua.
- **Projeto dividido em módulos (crates)** com fronteiras claras. Cada módulo pode ser testado sozinho, sem interface.

## Arquitetura

&#91;embedded content: arquitetura · interface, ponte, 9 crates, 3 processos\]

A interface envia comandos e recebe eventos, e nunca toca no banco ou no navegador. Chrome, IA e banco ficam fora do processo principal: se um deles falhar, o app avisa e segue funcionando.

## Stack

| Responsabilidade | Escolha | Por quê |
| --- | --- | --- |
| Janela e instalador | [Tauri 2](https://v2.tauri.app/blog/tauri-2.12) (2.12, set/2026) | Usa o WebView2 que já vem no Windows. Instalador pequeno, atualização automática e processos auxiliares (sidecars) inclusos |
| Interface | HTML e CSS do redesign + SolidJS + TypeScript | Reatividade fina, sem DOM virtual, o que poupa memória e CPU em tabelas longas |
| Tarefas em paralelo | tokio | Padrão do ecossistema para rede, processos e tarefas em paralelo |
| Navegador | gl-browser, motor próprio sobre CDP | Substitui o DrissionPage, sem Python e sem dependência de licença de terceiros. Detalhes na seção Motor próprio |
| HTTP e HTML | reqwest + scraper | Para APIs e sites que não precisam de navegador |
| Banco | SQLite via sqlx, com migrações | Consultas checadas na compilação e assíncronas |
| Busca no banco | SQLite FTS5 | Busca por texto instantânea em nome, categoria e bairro |
| E-mail | hickory-resolver (MX) + verificação SMTP própria | Verifica sem enviar mensagem |
| Planilha | [rust\_xlsxwriter](https://docs.rs/crate/rust_xlsxwriter/latest) | Formatação condicional, tabelas com filtro, cabeçalho fixo e várias abas |
| Agenda | icalendar | Exporta eventos .ics para Google Agenda e Outlook |
| Automações | tokio-cron-scheduler | Coletas recorrentes e regras por horário |
| IA local | llama-server (llama.cpp) como sidecar | Isola falhas. O binding direto [llama-cpp-2](https://docs.rs/crate/llama-cpp-2/latest) se declara inseguro de usar |
| Erros e logs | thiserror, anyhow, tracing | Erros tipados no núcleo e logs estruturados |
| Configuração | serde + TOML | Legível e versionada |
| Testes | cargo test, insta (snapshots), Playwright na interface | Cobre o núcleo sem interface, e as telas de ponta a ponta |

## Telas e funcionalidades

Cada tela do [redesign](https://claude.ai/artifact/7XfSxyB6gfLVS5Gb94GbvM) tem um módulo responsável. A interface só chama comandos e escuta eventos do núcleo, sem regra de negócio dentro dela.

| Tela | Módulos | O que entra de novo |
| --- | --- | --- |
| Coleta ao vivo | gl-collect, gl-ai, gl-enrich | Mosaico com janelas ao vivo, pedido em frase ("pet shops sem site em Curitiba"), filtro de nicho pelo d1, tabela de leads em tempo real |
| Projetos | gl-db | Índice editorial, mapa do projeto em andamento, lixeira recuperável |
| Dashboard e Resultados | gl-db, gl-core | Metas com ritmo, funil do lead ao cliente, melhor hora para ligar, segmentos que rendem mais |
| Mapa de leads | gl-db | Clusters, territórios, "Coletar aqui" |
| Funil | gl-db, gl-ai | Kanban em 5 etapas, cards que se movem pela resposta no WhatsApp |
| Lead | gl-db, gl-ai | Score explicável, histórico, resumo de duas linhas, próximo passo |
| Agenda | gl-agenda, gl-ai | Semana de ligações e reuniões, roteiro gerado, registro de resultado, exportação .ics |
| Base de dados | gl-db, gl-ai | Visões salvas, filtro por frase, SQL só leitura, junção de duplicados, backups |
| Automações | gl-automation | Coletas recorrentes, regras, modelos de mensagem com \[variáveis\] |
| Planilha (exportação) | gl-export | Excel formatado com abas, cores no score e aba Resumo, além de CSV e JSON |
| Modais | todos | Verificação de e-mail, Local e área (IBGE), Categorias, Atualização, confirmações |
| Configurações | gl-core | Ticket médio, metas, IA local liga/desliga, paleta de comandos, atalhos |

A barra lateral recolhível com ícones animados e as cinco barras de progresso do redesign viram componentes compartilhados da interface.

## Banco SQLite

Um arquivo `geoleads.db` por usuário, em modo WAL. Assim a coleta escreve enquanto as telas leem, sem travar.

| Tabela | Guarda | Ligações |
| --- | --- | --- |
| projects | Pedido, local, nicho, status, datas | tem muitos leads e runs |
| runs | Cada execução de coleta, com tempos e contadores | projeto |
| businesses | O negócio único: nome, endereço, coordenadas, telefone, site, nota | chave única pelo ID do lugar no Maps |
| leads | O negócio dentro de um projeto: etapa do funil, score, dono | projeto, negócio |
| contacts | E-mails e telefones, com origem e resultado da verificação | negócio |
| decisions | Cada resposta do d1: pergunta, opção, probabilidade, versão do modelo | lead |
| activities | Histórico: mensagens, ligações, notas, mudanças de etapa | lead |
| events | Agenda: ligações, reuniões, vídeos, com resultado | lead |
| automations | Regras e coletas recorrentes | projeto |
| templates | Modelos de mensagem com \[variáveis\] | — |
| goals | Metas do mês e ticket médio | — |
| saved\_views | Filtros salvos da Base de dados | — |
| leads\_fts | Índice FTS5 de busca por texto | leads |

Regras:

- **Negócio separado de lead.** O mesmo pet shop em dois projetos é um negócio só, e os duplicados deixam de nascer.
- **Nada se apaga de verdade.** Lixeira com `deleted_at`, recuperável até o usuário esvaziar.
- **Decisões auditáveis.** Toda resposta da IA fica gravada com probabilidade e versão do modelo. Se alguém perguntar por que um lead caiu, a resposta está lá.
- **Backup automático.** Uma cópia diária via `VACUUM INTO`, com as últimas 7 mantidas.
- **Importador.** Na primeira abertura, o app lê os projetos do app atual e grava tudo no banco novo.

## Coleta com navegador ao vivo

O cliente continua vendo o navegador trabalhar, mas dentro do app. O Chrome roda sem janela e transmite cada aba como uma sequência de imagens, pelo comando CDP `Page.startScreencast`. Essas imagens aparecem nos blocos do mosaico da Coleta.

Isso gasta menos que várias janelas de Chrome abertas por três motivos:

- **Um Chrome, várias abas.** Cada busca paralela é uma aba em contexto isolado, e não um navegador inteiro.
- **Transmissão só do que aparece.** Um bloco fora da tela, ou o app minimizado, para de transmitir. A coleta segue normalmente.
- **Imagem leve.** Quadros em JPEG, no tamanho do bloco, com limite de quadros por segundo.

Um botão "Abrir janela real" abre o Chrome visível para quem quiser acompanhar fora do app.

O caminho de cada pedido:

1. **Entender o pedido.** O LFM3-1.7B transforma a frase do usuário em nicho, termos de busca, local e exclusões. O usuário confere antes de começar.
2. **Dividir a área.** O município ou bairro do IBGE vira uma grade de células, para a busca não parar no limite de resultados do Maps.
3. **Buscar no Maps.** Uma aba por célula, visível no mosaico.
4. **Abrir os detalhes.** Telefone, site, nota, avaliações e horário, também visível.
5. **Visitar o site.** Primeiro por HTTP, no bloco "Segundo plano". O navegador só entra se o site depender de JavaScript.
6. **Decidir com o d1.** Nicho certo, site próprio e score, numa passada só por lead.
7. **Verificar o e-mail.** Consulta MX e checagem SMTP, sem enviar mensagem.
8. **Gravar e avisar a tela.** O lead entra no banco e aparece na tabela "Leads desta coleta" na hora.

Cada etapa grava seu ponto de parada na tabela `runs`. Se o PC desligar, a coleta continua de onde parou. Falhas têm nova tentativa com espera crescente, e o ritmo de requisições é configurável.

## Motor próprio: gl-browser no lugar do DrissionPage

O motor de coleta atual, o DrissionPage em Python, vira um módulo Rust nosso, o **gl-browser**. Isso tira o Python do produto. Também resolve a licença: os [termos do DrissionPage](https://pypi.org/project/DrissionPage/) exigem autorização do autor para uso comercial.

O módulo deve ser escrito do zero, a partir da documentação oficial do CDP, e não traduzindo o código do DrissionPage. Uma tradução linha a linha seria obra derivada e herdaria a mesma restrição. Do DrissionPage aproveitamos as ideias que funcionam, não o código.

| Camada | O que faz | Ideia equivalente no DrissionPage |
| --- | --- | --- |
| Transporte | Conexão WebSocket com o Chrome ou Edge e uma sessão por aba. Os tipos do protocolo são gerados na compilação a partir do JSON oficial do CDP | Conexão direta sem WebDriver |
| Navegador | Acha o Chrome ou Edge instalado, abre com perfil próprio ou reaproveita um já aberto | Reuso de navegador aberto |
| Aba | Navegação com modos de carga (completo, parcial, sem esperar), várias abas sem alternar | Abas simultâneas |
| Elementos | Localizadores curtos, como `@class=card`, `text:Ver mais` e `css:div > a`, com espera automática. Busca dentro de iframes e shadow roots sem trocar de contexto | Sintaxe de localização e esperas |
| Ações | Clique, digitação e rolagem com ritmo humano | Ações de mouse e teclado |
| Escuta de rede | Captura as respostas JSON do Maps direto da rede, sem ler o HTML | Escuta de pacotes |
| Modo sessão | Cliente HTTP (reqwest) que compartilha os cookies da aba. A coleta troca entre navegador e HTTP sem perder o login | Troca entre modo navegador e modo sessão |
| Downloads | Arquivos pela aba ou pelo modo sessão, com nome e conflito controlados | Ferramenta de download |
| Transmissão | Quadros ao vivo de cada aba para o mosaico da Coleta | Não existe: é novo |

A API em Rust fica parecida com o uso de hoje:

```rust
let browser = Browser::launch(Options::default().headless(true)).await?;
let tab = browser.new_tab().await?;
let places = tab.listen("maps/search").await?;      // escuta a rede
tab.get(&url_da_busca).await?;
let cards = tab.find_all("@role=article").await?;   // espera automática
let html = tab.session().get(&site).await?.text().await?; // modo sessão
```

O módulo tem testes próprios contra páginas locais de exemplo, sem depender da internet. Um teste diário separado roda contra o Maps real e avisa quando o Google muda a página. O crate [rust\_drission](https://docs.rs/crate/rust_drission/0.2.5/source/docs/usage.en.md) já copia a API do DrissionPage em Rust. Ele serve só como referência: é novo, não tem modo sessão e não tem downloads.

Essa é a fase mais longa do plano, porque é o coração do produto. Ela começa primeiro e roda em paralelo com o banco e a interface.

## IA local

A IA tem três papéis: deixar a busca mais nichada, deixar a lista mais limpa e escrever rascunhos. O detalhe de cada pergunta está na [análise da Liquid AI](https://claude.ai/artifact/MTW6BvuBFUzYXYxMrnXcZK).

| Papel | Modelo | Quando roda | Resultado na tela |
| --- | --- | --- | --- |
| Busca nichada | LFM3-1.7B | Antes da coleta | O pedido vira termos, local e exclusões que o usuário confere |
| Lista limpa | d1-2B | Durante a coleta, por lead | Fora do nicho, agregadores e e-mails de terceiros saem da lista. Casos duvidosos ficam marcados para revisão |
| Score e sinais de venda | d1-2B, com o print do site | Durante a coleta | Score de 1 a 5 explicado, e o selo "site desatualizado" |
| Funil e Agenda | d1-2B | Quando chega resposta ou nota | Etapa do funil e resultado da ligação sugeridos |
| Rascunhos | LFM3-1.7B | Quando o usuário pede | Abertura da mensagem, roteiro da ligação, resumo do lead |

Como isso entra no código:

- O módulo **gl-ai** define cada pergunta como um tipo Rust: nome, tipo de resposta, opções e limite de confiança. As perguntas ficam versionadas no código, e não soltas em texto.
- O llama-server sobe só quando a IA local está ligada e fecha após alguns minutos sem uso, devolvendo a memória.
- Os modelos são baixados na primeira ativação, com barra de progresso e checagem do arquivo.
- Sem IA, o app funciona igual ao de hoje, com regras fixas no lugar do d1. A IA melhora a lista, mas não é obrigatória.

## Metas de desempenho e memória

As metas abaixo são propostas, não medições. A Fase 0 mede o app WPF atual nos mesmos pontos, e as metas finais saem dessa comparação.

| Ponto medido | Meta proposta | Como medir |
| --- | --- | --- |
| Abrir o app até a Coleta | menos de 1,5 s | Cronômetro interno via tracing, num notebook de 8 GB |
| Memória parado, sem coleta | menos de 150 MB somando app e WebView2 | Gerenciador de tarefas e contador do Windows |
| Memória com 4 abas transmitindo | até metade do app atual na mesma coleta | Mesmo projeto rodado nos dois apps |
| Tabela com 50 mil leads | rolagem sem travar e busca em menos de 100 ms | Lista virtualizada e FTS5 |
| Exportar 10 mil leads para Excel | menos de 3 s | Teste automatizado com dados sintéticos |
| Instalador | menos de 20 MB, sem os modelos | Saída do bundler do Tauri |

Práticas que sustentam as metas:

- Listas grandes são virtualizadas: a tela só desenha as linhas visíveis.
- O núcleo manda eventos pequenos para a interface, como "lead 412 mudou de etapa", e não a lista inteira.
- Strings e imagens grandes não são copiadas entre módulos.
- Um teste de desempenho roda a cada mudança e falha se algum número piorar mais de 10%.

## Roadmap

&#91;embedded content: roadmap · 7 fases e seus critérios\]

O motor (gl-browser) começa já na Fase 0 e segue em paralelo com a Fase 1, porque é a parte mais longa. As Fases 3 e 4 também podem correr juntas. Não coloquei prazos: eles dependem do tamanho da equipe, que está nas perguntas abaixo.

## Riscos e perguntas em aberto

| Risco | Impacto | Como reduzir |
| --- | --- | --- |
| Reescrita longa trava as vendas | Alto | O app WPF segue sendo vendido e corrigido até o beta. Nada de recurso novo nele |
| O Maps muda a página e quebra a coleta | Alto | Seletores num arquivo de configuração atualizável sem nova versão, e testes que rodam todo dia contra o Maps real |
| Coletar do Maps contraria os termos de uso do Google | Médio | Ritmo moderado, e avaliar a Places API oficial como alternativa paga |
| IA fraca em português ou lenta em CPU | Médio | A IA é opcional e só vai para o produto se passar no teste da Fase 0 |
| Licença dos modelos | Médio | Grátis abaixo de US$ 10 milhões de receita. Confirmar no model card antes de distribuir |
| LGPD com dados de contato | Médio | Dados locais, opt-out respeitado no Funil, e exclusão de um negócio sob pedido |
| Equipe sem experiência em Rust | Médio | Começar pelos módulos sem interface, com revisão de código e clippy rigoroso |

Perguntas para você:

- [ ] Como o app atual guarda os projetos (arquivos, JSON, outro banco)? Isso define o importador.
- [ ] Quantas pessoas vão trabalhar na reescrita, e com quanta experiência em Rust? Isso define o prazo de cada fase.
- [ ] O app precisa rodar em Mac ou Linux no futuro? O Tauri permite, mas muda os testes.
- [ ] Haverá conta online ou sincronização entre PCs? Se sim, o banco precisa de IDs globais desde o início.

## Fontes

- [Redesign Cartografia do GeoLeads Pro](https://claude.ai/artifact/7XfSxyB6gfLVS5Gb94GbvM)
- [Análise: GeoLeads Pro + Liquid AI](https://claude.ai/artifact/MTW6BvuBFUzYXYxMrnXcZK)
- [Announcing Tauri 2.12](https://v2.tauri.app/blog/tauri-2.12)
- [chromiumoxide no GitHub](https://github.com/mattsse/chromiumoxide)
- [rust\_xlsxwriter no docs.rs](https://docs.rs/crate/rust_xlsxwriter/latest)
- [llama-cpp-2 no docs.rs](https://docs.rs/crate/llama-cpp-2/latest)
- [LFM3 Technical Report](https://arxiv.org/html/2612.00514)

* [DrissionPage no PyPI (termos de uso)](https://pypi.org/project/DrissionPage/)
* [rust\_drission no docs.rs](https://docs.rs/crate/rust_drission/0.2.5/source/docs/usage.en.md)
