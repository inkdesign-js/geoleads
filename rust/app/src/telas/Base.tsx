import { createMemo, createResource, createSignal, For, onMount, Show } from "solid-js";
import { revealItemInDir } from "@tauri-apps/plugin-opener";
import { api, fmt, type Consulta } from "../api";
import { ir, versao } from "../estado";
import { avisar, copiar, tentar } from "../ui";

const BASE = `SELECT l.id, b.name AS nome, b.neighborhood AS bairro, b.phone AS telefone, l.score, l.stage AS etapa
FROM leads l JOIN businesses b ON b.id = l.business_id
WHERE l.deleted_at IS NULL`;
const EMAIL = "EXISTS (SELECT 1 FROM contacts c WHERE c.business_id = b.id AND c.kind = 'email')";

type Visao = { nome: string; sql: string; propria?: boolean };
const VISOES: Visao[] = [
  { nome: "Prontos para contato", sql: `${BASE}\n  AND b.phone IS NOT NULL AND ${EMAIL}\n  AND l.stage = 'novo'\nORDER BY l.score DESC, b.rating DESC` },
  { nome: "Todos", sql: `${BASE}\nORDER BY l.created_at DESC` },
  { nome: "Sem e-mail", sql: `${BASE}\n  AND NOT ${EMAIL}\nORDER BY b.rating DESC` },
  { nome: "Sem site", sql: `${BASE}\n  AND (b.website IS NULL OR b.website = '')\nORDER BY b.reviews DESC` },
  { nome: "Nota 4,5 ou mais", sql: `${BASE}\n  AND b.rating >= 4.5\nORDER BY b.reviews DESC` },
];

function lerVisoes(): Visao[] {
  try {
    return JSON.parse(localStorage.getItem("visoes") ?? "[]") as Visao[];
  } catch {
    return [];
  }
}

/** Resultado em CSV com ponto e vírgula, para colar numa planilha. */
const csv = (c: Consulta) =>
  [c.colunas, ...c.linhas].map((r) => r.map((v) => (v == null ? "" : String(v).includes(";") ? `"${String(v).replace(/"/g, '""')}"` : String(v))).join(";")).join("\n");

export default function Base() {
  const [info, { refetch }] = createResource(versao, () => api.baseInfo());
  const [dups] = createResource(versao, () => api.duplicados());
  const [painel] = createResource(versao, () => api.painel());
  const [proprias, setProprias] = createSignal<Visao[]>(lerVisoes());
  const [visao, setVisao] = createSignal(VISOES[0].nome);
  const [sql, setSql] = createSignal(VISOES[0].sql);
  const [mostrarSql, setMostrarSql] = createSignal(false);
  const [res, setRes] = createSignal<Consulta | null>(null);
  const [erro, setErro] = createSignal<string | null>(null);
  const [salvando, setSalvando] = createSignal(false);

  async function rodar(texto = sql()) {
    try {
      setRes(await api.consultar(texto));
      setErro(null);
    } catch (e) {
      setErro(String(e));
    }
  }
  onMount(() => rodar());
  function escolher(v: Visao) {
    setVisao(v.nome);
    setSql(v.sql);
    rodar(v.sql);
  }
  const [nomeVisao, setNomeVisao] = createSignal<string | null>(null);
  function salvarVisao() {
    const n = (nomeVisao() || `Visão ${proprias().length + 1}`).trim();
    setNomeVisao(null);
    const lista = [...proprias().filter((v) => v.nome !== n), { nome: n, sql: sql(), propria: true }];
    setProprias(lista);
    setVisao(n);
    try { localStorage.setItem("visoes", JSON.stringify(lista)); } catch { /* sem armazenamento: vale até fechar */ }
  }
  async function backup() {
    setSalvando(true);
    const p = await tentar(() => api.backupAgora());
    setSalvando(false);
    if (p) {
      avisar("Backup feito", false, { texto: p.split(/[\\/]/).pop(), acao: { rotulo: "Abrir pasta", fazer: () => revealItemInDir(p) } });
      refetch();
    }
  }
  const tabela = (n: string) => info()?.tabelas.find((t) => t[0] === n)?.[1] ?? 0;
  const maior = () => Math.max(1, ...(info()?.tabelas.map((t) => t[1]) ?? [1]));
  const idCol = createMemo(() => res()?.colunas.indexOf("id") ?? -1);
  const pasta = () => (info()?.caminho ?? "").replace(/[\\/][^\\/]+$/, "");

  return (
    <div class="pagina">
      <div class="topo">
        <div>
          <div class="migalha">GEOLEADS.DB · SQLITE · NESTE COMPUTADOR</div>
          <h1>Base de <i>dados</i></h1>
        </div>
        <div class="cresce" />
        <button class="bt alto" onClick={() => ir("configuracoes")}>Importar do app anterior</button>
        <button class="bt escuro alto" disabled={salvando()} onClick={backup}>{salvando() ? "Copiando…" : "Fazer backup agora"}</button>
      </div>

      <dl class="bd-stats">
        <For each={[
          [fmt.num(tabela("empresas")), "empresas"],
          [fmt.num(tabela("contatos")), "contatos"],
          [fmt.num((painel()?.por_etapa.novo ?? 0)), "leads ainda não abordados"],
          [info() ? fmt.mb(info()!.bytes) : "—", "tamanho do arquivo"],
          [info()?.copias[0] ? fmt.relativo(info()!.copias[0].quando) : "nunca", "último backup"],
        ] as const}>
          {([v, l]) => <div><dd>{v}</dd><dt>{l}</dt></div>}
        </For>
      </dl>

      <div class="bd-grade">
        <section aria-label="Tabelas">
          <h2 class="h" style={{ "font-size": "22px", "margin-bottom": "8px" }}>Tabelas</h2>
          <For each={info()?.tabelas ?? []}>
            {([n, c], i) => (
              <div class="bd-tabela">
                <div class="flex"><span style={{ color: i() === 0 ? "var(--tinta)" : "var(--texto-2)" }}>{n}</span><span class="fraco">{fmt.num(c)}</span></div>
                <div class="barra" style={{ height: "3px" }}><i class="encher" style={{ width: `${(c / maior()) * 100}%`, background: i() === 0 ? "var(--tinta)" : "var(--texto-3)", "animation-delay": `${i() * 70}ms` }} /></div>
              </div>
            )}
          </For>
          <p class="sub" style={{ "margin-top": "12px" }}>O banco fica em um arquivo só, neste computador. As consultas aqui só leem: nada é alterado.</p>
        </section>

        <section aria-label="Explorador" style={{ display: "flex", "flex-direction": "column", gap: "12px", "min-width": 0 }}>
          <div class="bd-visoes">
            <For each={[...VISOES, ...proprias()]}>
              {(v) => <button aria-pressed={visao() === v.nome} onClick={() => escolher(v)}>{v.nome}</button>}
            </For>
            <button onClick={() => { setMostrarSql(true); setVisao(""); }}>+ Nova visão</button>
            <div class="cresce" />
            <button aria-pressed={mostrarSql()} onClick={() => setMostrarSql((v) => !v)}><span class="mono">SQL</span></button>
          </div>
          <Show when={mostrarSql()}>
            <textarea class="sql" value={sql()} onInput={(e) => setSql(e.currentTarget.value)} onKeyDown={(e) => { if ((e.ctrlKey || e.metaKey) && e.key === "Enter") rodar(); }} spellcheck={false} aria-label="Consulta SQL" />
            <div class="flex"><button class="bt peq escuro" onClick={() => rodar()}>Rodar</button><span class="sub">Ctrl + Enter · só SELECT</span></div>
          </Show>
          <Show when={erro()}><p class="sub" style={{ color: "var(--marcador)", margin: 0 }}>{erro()}</p></Show>
          <div class="tabela-rolavel">
            <table class="tabela">
              <thead><tr><For each={res()?.colunas ?? []}>{(c) => <th>{c}</th>}</For></tr></thead>
              <tbody>
                <For each={res()?.linhas ?? []}>
                  {(r) => (
                    <tr classList={{ clica: idCol() >= 0 }} onClick={() => idCol() >= 0 && ir("lead", { id: Number(r[idCol()]), lista: (res()?.linhas ?? []).map((x) => Number(x[idCol()])), origem: "BASE DE DADOS" })}>
                      <For each={r}>{(v, i) => <td class={typeof v === "number" || res()!.colunas[i()] === "telefone" ? "mono" : ""}>{v == null ? "—" : String(v)}</td>}</For>
                    </tr>
                  )}
                </For>
              </tbody>
            </table>
          </div>
          <div class="flex sub">
            <span>{res() ? `${fmt.num(res()!.linhas.length)}${res()!.cortada ? "+" : ""} linhas · ${res()!.ms} ms` : ""}</span>
            <div class="cresce" />
            <Show when={nomeVisao() !== null} fallback={<a onClick={() => setNomeVisao("")}>Salvar visão</a>}>
              <input class="entrada" style={{ height: "28px", width: "180px" }} value={nomeVisao()!} placeholder="Nome da visão" ref={(el) => setTimeout(() => el.focus())}
                onInput={(e) => setNomeVisao(e.currentTarget.value)} onKeyDown={(e) => { if (e.key === "Enter") salvarVisao(); if (e.key === "Escape") setNomeVisao(null); }} />
              <a onClick={salvarVisao}>Salvar</a>
            </Show>
            <a onClick={() => res() && copiar(csv(res()!))}>Copiar como CSV</a>
          </div>
        </section>

        <aside style={{ display: "flex", "flex-direction": "column", gap: "26px" }}>
          <section aria-label="Duplicados" style={{ display: "flex", "flex-direction": "column", gap: "10px" }}>
            <div class="flex" style={{ "justify-content": "space-between", "align-items": "baseline" }}><h2 class="h" style={{ "font-size": "22px" }}>Duplicados</h2><span class="rot">{dups()?.length ?? 0} PARES</span></div>
            <Show when={dups()?.length} fallback={<span class="sub">Nenhuma empresa repetida com o mesmo telefone.</span>}>
              <For each={dups()!.slice(0, 3)}>
                {(d) => (
                  <div style={{ display: "flex", "flex-direction": "column", gap: "6px" }}>
                    <div class="dup">
                      <div style={{ cursor: "pointer" }} onClick={() => ir("lead", { id: d.a[0], lista: [d.a[0], d.b[0]], origem: "BASE DE DADOS" })}><b style={{ "font-weight": 500 }}>{d.a[1]}</b><div class="mono fraco">{d.telefone}</div><div class="fraco">projeto nº {d.a[2]}</div></div>
                      <div style={{ cursor: "pointer" }} onClick={() => ir("lead", { id: d.b[0], lista: [d.a[0], d.b[0]], origem: "BASE DE DADOS" })}><b style={{ "font-weight": 500 }}>{d.b[1]}</b><div class="mono fraco">{d.telefone}</div><div class="fraco">projeto nº {d.b[2]}</div></div>
                    </div>
                    <span class="sub">Mesmo telefone · clique para abrir a ficha</span>
                  </div>
                )}
              </For>
            </Show>
          </section>
          <section aria-label="Backups" style={{ display: "flex", "flex-direction": "column", gap: "8px" }}>
            <div class="flex" style={{ "justify-content": "space-between", "align-items": "baseline" }}><h2 class="h" style={{ "font-size": "22px" }}>Backups</h2><span class="sub">diário, guarda 7</span></div>
            <For each={(info()?.copias ?? []).slice(0, 5)} fallback={<span class="sub">Nenhuma cópia ainda.</span>}>
              {(c) => (
                <div class="flex" style={{ "font-size": "13px", padding: "6px 0", "border-top": "1px solid var(--linha-10)" }}>
                  <span class="cresce">{fmt.dataHora(c.quando)}</span><span class="mono fraco" style={{ "font-size": "11px" }}>{fmt.mb(c.bytes)}</span>
                  <a onClick={() => revealItemInDir(`${pasta()}/copias/${c.nome}`)}>Mostrar</a>
                </div>
              )}
            </For>
            <div class="flex sub" style={{ gap: "8px" }}>
              <span class="ponto" style={{ color: info()?.integridade === "ok" ? "var(--mata)" : "var(--marcador)" }} />
              {info()?.integridade === "ok" ? "Integridade verificada agora · sem erros" : `Verificação: ${info()?.integridade ?? "…"}`}
            </div>
            <a style={{ "font-size": "13px" }} onClick={() => info() && revealItemInDir(info()!.caminho)}>Mostrar o arquivo do banco</a>
          </section>
        </aside>
      </div>
    </div>
  );
}
