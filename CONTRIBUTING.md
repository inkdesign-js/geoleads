# Como contribuir com o GeoLeads Pro

Obrigado pelo interesse! Este guia explica como propor mudanças. Escreva issues, commits e
comentários de código em **português do Brasil**.

## Branches

| Branch | Para quê |
|---|---|
| `main` | Versões estáveis. Cada versão publicada é uma tag `vX.Y.Z` na `main`. |
| `developer` | Integração do trabalho em andamento. **Todos os pull requests vão para cá.** |

Crie sua branch a partir da `developer` com um prefixo: `feat/`, `fix/`, `docs/`, `refactor/`
ou `test/` (ex.: `fix/telefone-com-ramal`).

## Ambiente

- [Rust estável](https://rustup.rs) (o `rust/rust-toolchain.toml` já pede `rustfmt` e `clippy`)
- Node 22 (interface em `rust/app`)
- Windows: Visual Studio Build Tools com C++ · Linux: `libwebkit2gtk-4.1-dev libsoup-3.0-dev librsvg2-dev`
- Chrome, Edge ou Chromium instalado para os testes do motor (`GL_BROWSER_PATH` aponta outro)

```bash
cd rust/app && npm ci && npm run build   # a interface compilada é embutida no executável
cd .. && cargo test --workspace
```

## Antes de abrir o pull request

O CI roda exatamente isto no Linux e no Windows; rode localmente antes:

```bash
cd rust
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cd app && npm run check
```

Checklist:

- [ ] Uma mudança por PR, com descrição do problema e de como testou.
- [ ] Testes para regras novas ou corrigidas (fixtures em `crates/*/tests/`).
- [ ] Sem `unsafe` (o workspace proíbe) e sem novas dependências sem justificar no PR.
- [ ] Textos da interface em PT-BR, no tom das telas existentes.
- [ ] Mudança visual? Inclua um print antes/depois.
- [ ] Nada de dados pessoais reais, chaves, certificados `.pfx` ou senhas no repositório.

## Commits

Mensagens curtas no imperativo, em português, dizendo o efeito para quem usa:
`Coleta: não repete empresas ao trocar de bairro`. Prefixos `feat:`/`fix:` são opcionais.

## Onde mexer

| Quero… | Comece por |
|---|---|
| Corrigir a leitura de um lugar do Maps | `rust/crates/gl-core/src/maps/parser.rs` e as fixtures em `gl-core/tests/fixtures/maps/` |
| Encontrar mais contatos nos sites | `rust/crates/gl-enrich/src/site.rs`, `email.rs` |
| Ajustar uma pergunta da IA | `rust/crates/gl-ai/src/questions.rs` (suba a versão da pergunta) e `rules.rs` |
| Mudar uma tela | `rust/app/src/telas/` e `rust/app/src/styles.css` |
| Novo comando do app | `rust/crates/gl-app/src/` e `rust/app/src/api.ts` |

## Relatar problemas

Abra uma issue com: versão do app, Windows, o que fez, o que esperava e o que aconteceu. Logs
e prints ajudam. **Falhas de segurança:** não abra issue pública; escreva para os mantenedores
pelo contato do perfil da organização.

## Licença

Ao contribuir, você concorda que sua contribuição seja distribuída sob a [licença MIT](LICENSE).
