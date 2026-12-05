# Convenções — GeoLeads Pro

## Idioma
**Responda sempre em português (PT-BR).** Comentários no código também em PT-BR, no estilo do
código existente.

## O que é o projeto
App desktop (Windows 10/11) de prospecção a partir do Google Maps: coleta, enriquecimento de
contatos, funil, agenda, automações, IA local e exportação. Rust + Tauri 2, interface SolidJS.

## Mapa das pastas
- `rust/` — workspace Cargo: `crates/gl-*` (módulos) e `app/` (interface SolidJS + Vite).
- `rust/crates/gl-app/` — app Tauri (comandos, estado, `tauri.conf.json`, ícones, hooks do NSIS).
- `rust/docs/` — plano da reescrita, IA, especificação visual (canvas "Cartografia").
- `docs/imagens/` — prints usados no README.

## Compilar e testar
```bash
cd rust/app && npm ci && npm run build
cd .. && cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace
```

## Branches e release
- PRs vão para `developer`; `main` recebe só versões estáveis.
- Release: tag `vX.Y.Z` na `main` → `.github/workflows/release.yml` compila e publica o instalador.

## Atenção
- Nunca versionar `.pfx`, chaves privadas ou senhas; a assinatura usa variáveis de ambiente
  (`rust/scripts/assinar.ps1`).
- Sem `unsafe` (`unsafe_code = "forbid"`).
- O canvas "Cartografia" é a fonte da verdade visual.
