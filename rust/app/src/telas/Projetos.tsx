import { createMemo, createResource, createSignal, For, Show } from "solid-js";
import { api, fmt, type Projeto } from "../api";
import { coleta, coletando, iniciarColeta, ir, mudou, progresso, versao } from "../estado";
import { avisar, confirmar, Icone, Regua, tentar } from "../ui";
import { MiniMapa } from "../mapaBase";
import Exportar from "./Exportar";

/** Estado do projeto como aparece na tabela: rótulo, cor e forma do marcador. */
export function estadoDe(status: string) {
  switch (status) {
    case "concluida":
    case "concluido":
      return { nome: "Concluído", cor: "var(--mata)", forma: "ponto", grupo: "concluidos" };
    case "interrompida":
    case "pausado":
      return { nome: "Pausado", cor: "var(--ocre)", forma: "quad", grupo: "pausados" };
    case "falhou":
      return { nome: "Falhou", cor: "var(--marcador)", forma: "quad", grupo: "falha" };
    case "coletando":
      return { nome: "Coletando", cor: "var(--marcador)", forma: "ponto tick", grupo: "todos" };
    default:
      return { nome: "Sem coleta", cor: "var(--texto-3)", forma: "ponto", grupo: "todos" };
  }
}

export default function Projetos() {
  const [projetos, { refetch }] = createResource(versao, () => api.projetos());
  const [todos] = createResource(versao, () => api.leads(null, ""));
  const [situacao] = createResource(versao, () => api.emailsSituacao(null));
  const [aba, setAba] = createSignal<"todos" | "concluidos" | "pausados" | "falha">("todos");
  const [busca, setBusca] = createSignal("");
  const [exportando, setExportando] = createSignal<Projeto | null>(null);
  const [editando, setEditando] = createSignal<number | null>(null);

  /** E-mails qualificados por projeto. */
  const qualificados = createMemo(() => {
    const s = situacao() ?? {};
    const m = new Map<number, number>();
    for (const l of todos() ?? []) if (s[l.id] === "qualificado") m.set(l.project_id, (m.get(l.project_id) ?? 0) + 1);
    return m;
  });
  const arriscados = createMemo(() => {
    const s = situacao() ?? {};
    const m = new Map<number, number>();
    for (const l of todos() ?? []) if (s[l.id] === "arriscado") m.set(l.project_id, (m.get(l.project_id) ?? 0) + 1);
    return m;
  });
  const contagem = (g: string) => (projetos() ?? []).filter((p) => g === "todos" || estadoDe(p.status).grupo === g).length;
  const lista = createMemo(() => {
    const t = busca().trim().toLowerCase();
    return (projetos() ?? []).filter(
      (p) => (aba() === "todos" || estadoDe(p.status).grupo === aba()) && (!t || `${p.name} ${p.keyword} ${p.location}`.toLowerCase().includes(t)),
    );
  });
  const totalLeads = () => (projetos() ?? []).reduce((s, p) => s + p.leads, 0);
  const atual = () => (projetos() ?? []).find((p) => p.id === coleta.projeto);

  async function retomar(p: Projeto) {
    if (coletando()) return avisar("Já há uma coleta em andamento.", true);
    const palavras = p.keyword.split(", ").filter(Boolean);
    const locais = p.location.split(", ").filter(Boolean);
    if (!palavras.length || !locais.length) return ir("coleta");
    if (await iniciarColeta(p.id, palavras, locais, coleta.maximo)) ir("coleta");
  }
  function excluir(p: Projeto) {
    confirmar(`Mover “${p.name}” para a lixeira?`, `Os ${fmt.num(p.leads)} leads continuam recuperáveis até você esvaziar a lixeira.`, "Mover", async () => {
      await tentar(() => api.excluirProjeto(p.id));
      mudou();
      refetch();
    });
  }
  async function renomear(p: Projeto, nome: string) {
    if (nome.trim() && nome.trim() !== p.name) {
      await tentar(() => api.renomearProjeto(p.id, nome.trim()));
      refetch();
    }
  }

  return (
    <div class="pagina">
      <div class="topo">
        <div>
          <div class="migalha">{fmt.num(projetos()?.length ?? 0)} PROJETOS · {fmt.num(totalLeads())} LEADS NESTE COMPUTADOR</div>
          <h1>Projetos</h1>
          <p class="sub" style={{ margin: "8px 0 0", "font-size": "14px" }}>Cada projeto guarda as buscas, os leads e o histórico de contato.</p>
        </div>
        <div class="cresce" />
        <button class="bt alto" onClick={() => ir("configuracoes")}>Importar do app anterior</button>
        <button class="bt vermelho alto" onClick={() => ir("coleta")}><Icone nome="iniciar" tamanho={13} traco={2} />Nova coleta</button>
      </div>

      <Show when={coletando() && atual()}>
        {(p) => (
          <article class="andamento subir" aria-label="Coleta em andamento">
            <div>
              <div class="flex" style={{ gap: "8px" }}><span class="ponto tick" style={{ color: "var(--marcador)" }} /><span class="rot" style={{ color: "var(--marcador)" }}>EM ANDAMENTO</span></div>
              <div style={{ font: "400 36px/1.05 var(--serif)" }}>{p().name}</div>
              <dl class="stats">
                <div><dd>{fmt.num(coleta.novos)}</dd><dt>empresas novas</dt></div>
                <div><dd>{fmt.num(coleta.vistos)}</dd><dt>lidas no mapa</dt></div>
                <div><dd>{coleta.buscasIniciadas}<span style={{ "font-size": "20px", color: "var(--texto-3)" }}>/{coleta.totalBuscas}</span></dd><dt>buscas</dt></div>
              </dl>
              <Regua pct={progresso()} />
              <div class="flex"><button class="bt escuro" onClick={() => ir("coleta")}>Ver ao vivo</button><span class="sub">{Math.round(progresso())}% · {coleta.janelas.length} navegadores</span></div>
            </div>
            <div class="mapa-lado">
              {/* Os lugares achados nas coordenadas do Maps; o mais recente em vermelho. */}
              <MiniMapa pontos={coleta.achados.map((a, i) => ({ id: coleta.achados.length - i, lat: a.lat, lng: a.lng }))} destaque={coleta.achados.length} zoomMax={15} />
            </div>
          </article>
        )}
      </Show>

      <div class="flex" style={{ "align-items": "flex-end", gap: "18px", "flex-wrap": "wrap" }}>
        <div class="abas cresce" role="tablist">
          <For each={[["todos", "Todos"], ["concluidos", "Concluídos"], ["pausados", "Pausados"], ["falha", "Com falha"]] as const}>
            {([v, n]) => (
              <button role="tab" aria-selected={aba() === v} onClick={() => setAba(v)}>{n}<span class="mono">{contagem(v)}</span></button>
            )}
          </For>
        </div>
        <label class="busca"><Icone nome="busca" tamanho={15} /><input value={busca()} onInput={(e) => setBusca(e.currentTarget.value)} placeholder="Buscar projeto" aria-label="Buscar projeto" /></label>
      </div>

      <Show
        when={lista().length}
        fallback={
          <div class="vazio">
            <Show when={(projetos()?.length ?? 0) === 0} fallback="Nenhum projeto com esse filtro.">
              <p style={{ font: "400 28px var(--serif)", color: "var(--tinta)", margin: "0 0 8px" }}>Nenhum projeto ainda.</p>
              Comece uma coleta ou traga os projetos do GeoLeads anterior em Configurações.
            </Show>
          </div>
        }
      >
        <table class="tabela" style={{ "margin-top": "-10px" }}>
          <thead>
            <tr><th>Projeto</th><th>Estado</th><th>Empresas</th><th>E-mails qualificados</th><th>Data</th><th /></tr>
          </thead>
          <tbody>
            <For each={lista()}>
              {(p) => {
                const e = () => estadoDe(p.status);
                const q = () => qualificados().get(p.id) ?? 0;
                return (
                  <tr class="clica" onClick={() => ir("projeto", { id: p.id })}>
                    <td style={{ "padding-top": "14px", "padding-bottom": "14px" }}>
                      <Show
                        when={editando() === p.id}
                        fallback={<div class="proj-nome" onDblClick={(ev) => { ev.stopPropagation(); setEditando(p.id); }} title="Clique duas vezes para renomear">{p.name}</div>}
                      >
                        <input
                          class="entrada proj-nome" style={{ height: "34px", "max-width": "420px" }} value={p.name} ref={(el) => setTimeout(() => el.select())}
                          onClick={(ev) => ev.stopPropagation()}
                          onKeyDown={(ev) => { if (ev.key === "Enter") ev.currentTarget.blur(); if (ev.key === "Escape") setEditando(null); }}
                          onBlur={(ev) => { if (editando() === p.id) renomear(p, ev.currentTarget.value); setEditando(null); }}
                          aria-label="Nome do projeto"
                        />
                      </Show>
                      <div class="sub">{p.keyword} · {p.location}</div>
                    </td>
                    <td><span class="estado"><span class={e().forma} style={{ color: e().cor }} />{e().nome}</span></td>
                    <td class="mono">{fmt.num(p.leads)}</td>
                    <td>
                      <div class="mini-barra">
                        <div class="barra"><i style={{ width: `${p.leads ? (q() / p.leads) * 100 : 0}%` }} /></div>
                        <span class="mono" style={{ "font-size": "12px" }}>{fmt.num(q())}</span>
                      </div>
                    </td>
                    <td class="mono sub">{fmt.data(p.updated_at)}</td>
                    <td style={{ "text-align": "right", "white-space": "nowrap" }} onClick={(ev) => ev.stopPropagation()}>
                      <span style={{ display: "inline-flex", gap: "6px", "align-items": "center" }}>
                        <button class="ic" aria-label="Exportar" title="Exportar" disabled={!p.leads} onClick={() => setExportando(p)}><Icone nome="exportar" tamanho={15} /></button>
                        <button class="ic" aria-label="Mover para a lixeira" title="Mover para a lixeira" onClick={() => excluir(p)}><Icone nome="lixeira" tamanho={15} /></button>
                        <Show
                          when={e().grupo === "pausados" || e().grupo === "falha"}
                          fallback={<button class="bt peq" onClick={() => ir("projeto", { id: p.id })}>Abrir</button>}
                        >
                          <button class="bt peq escuro" onClick={() => retomar(p)}>Retomar</button>
                        </Show>
                      </span>
                    </td>
                  </tr>
                );
              }}
            </For>
          </tbody>
        </table>
      </Show>
      <Show when={exportando()}>{(p) => <Exportar projeto={p()} qualificados={qualificados().get(p().id) ?? 0} arriscados={arriscados().get(p().id) ?? 0} fechar={() => setExportando(null)} />}</Show>
    </div>
  );
}
