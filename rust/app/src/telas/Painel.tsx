import { createMemo, createResource, createSignal, For, Show } from "solid-js";
import { api, fmt, NOME_ETAPA, scoreDe, type Lead, type SituacaoEmail } from "../api";
import { ia, ir, mudou, versao } from "../estado";
import { EtiquetaIa } from "../iaVivo";
import { avisar, Icone, tentar } from "../ui";
import { MiniMapa, type Ponto } from "../mapaBase";
import Exportar from "./Exportar";
import Verificar from "./Verificar";

export const COR_EMAIL: Record<SituacaoEmail | "nenhum", string> = {
  qualificado: "var(--mata)", arriscado: "var(--ocre)", invalido: "var(--marcador)", sem_verificar: "var(--texto-3)", nenhum: "var(--linha-16)",
};
export const NOME_EMAIL: Record<SituacaoEmail | "nenhum", string> = {
  qualificado: "qualificado", arriscado: "arriscado", invalido: "inválido", sem_verificar: "não verificado", nenhum: "sem e-mail",
};

/** Leads como pontos do mini mapa (coordenadas coletadas no Maps). */
export const pontosDe = (ls: Lead[]): Ponto[] => ls.map((l) => ({ id: l.id, lat: l.latitude, lng: l.longitude }));

export default function Painel(props: { id: number }) {
  const [projeto] = createResource(() => [props.id, versao()] as const, ([id]) => api.projetos().then((ps) => ps.find((p) => p.id === id) ?? null));
  const [leads, { refetch }] = createResource(() => [props.id, versao()] as const, ([id]) => api.leads(id, ""));
  const [situacao] = createResource(() => [props.id, versao()] as const, ([id]) => api.emailsSituacao(id));
  const [coletas] = createResource(() => [props.id, versao()] as const, ([id]) => api.coletas(id));
  const [busca, setBusca] = createSignal("");
  const [soQualificados, setSoQualificados] = createSignal(false);
  const [notaAlta, setNotaAlta] = createSignal(false);
  const [exportando, setExportando] = createSignal(false);
  const [verificando, setVerificando] = createSignal(false);
  const [avaliando, setAvaliando] = createSignal(false);

  const sit = (l: Lead): SituacaoEmail | "nenhum" => (situacao() ?? {})[l.id] ?? (l.emails.length ? "sem_verificar" : "nenhum");
  const todos = () => leads() ?? [];
  const n = (f: (l: Lead) => boolean) => todos().filter(f).length;
  const qualificados = () => n((l) => sit(l) === "qualificado");
  const arriscados = () => n((l) => sit(l) === "arriscado");
  const pendentes = () => n((l) => sit(l) === "sem_verificar");
  const prontos = createMemo(() => (qualificados() ? n((l) => !!l.phone && sit(l) === "qualificado") : n((l) => !!l.phone)));
  const media = createMemo(() => {
    const r = todos().filter((l) => l.rating != null);
    return r.length ? r.reduce((s, l) => s + l.rating!, 0) / r.length : null;
  });
  const avaliacoes = () => todos().reduce((s, l) => s + (l.reviews ?? 0), 0);
  const bairros = createMemo(() => {
    const m = new Map<string, number>();
    for (const l of todos()) {
      const b = l.neighborhood ?? l.city;
      if (b) m.set(b, (m.get(b) ?? 0) + 1);
    }
    return [...m.entries()].sort((a, b) => b[1] - a[1]).slice(0, 4);
  });
  const qualidade = createMemo(() => {
    const t = Math.max(1, todos().length);
    const c = (s: string) => n((l) => sit(l) === s);
    return [
      { nome: "Qualificados", v: c("qualificado"), cor: "var(--mata)" },
      { nome: "Arriscados", v: c("arriscado") + c("sem_verificar"), cor: "var(--ocre)" },
      { nome: "Inválidos", v: c("invalido"), cor: "var(--marcador)" },
      { nome: "Sem e-mail", v: c("nenhum"), cor: "" },
    ].map((x) => ({ ...x, pct: (x.v / t) * 100 }));
  });
  const ritmo = createMemo(() => (coletas() ?? []).slice(0, 24).reverse());
  const pico = () => Math.max(1, ...ritmo().map((r) => r.totals.leads_added));
  const linhas = createMemo(() => {
    const t = busca().trim().toLowerCase();
    return todos()
      .filter((l) => (!soQualificados() || sit(l) === "qualificado") && (!notaAlta() || (l.rating ?? 0) >= 4.5))
      .filter((l) => !t || [l.name, l.phone, l.website, ...l.emails].some((x) => x?.toLowerCase().includes(t)))
      .sort((a, b) => scoreDe(b) - scoreDe(a));
  });

  async function enriquecer() {
    const id = await tentar(() => api.enriquecer(props.id));
    if (id != null) {
      avisar("Procurando e-mails nos sites", false, { texto: "Acompanhe o andamento na Coleta.", acao: { rotulo: "Ver", fazer: () => ir("coleta") } });
    }
  }
  async function avaliar() {
    const ids = todos().filter((l) => l.score == null && l.stage !== "descartado").map((l) => l.id).slice(0, 300);
    if (!ids.length) return avisar("Todos os leads já foram avaliados.");
    setAvaliando(true);
    await tentar(() => api.triar(ids));
    setAvaliando(false);
    mudou();
    refetch();
    // O aviso de quem avaliou (IA local ou regras) vem do evento "ia".
  }
  const titulo = () => {
    const p = projeto();
    if (!p) return null;
    const k = p.keyword.split(", ")[0] ?? p.name;
    return { k: k.charAt(0).toUpperCase() + k.slice(1), l: p.location.split(", ").slice(0, 2).join(", ") };
  };

  return (
    <div class="pagina">
      <div class="topo">
        <div>
          <div class="migalha"><a onClick={() => ir("projetos")}>PROJETOS</a> / {projeto()?.name.toUpperCase()}</div>
          <h1 style={{ "font-size": "48px" }}>
            <Show when={titulo()} fallback="Projeto">{(t) => <>{t().k} em <i>{t().l}</i></>}</Show>
          </h1>
        </div>
        <div class="cresce" />
        <button class="bt alto" onClick={enriquecer} disabled={!todos().some((l) => l.website && !l.emails.length)}>
          <Icone nome="enriquecer" tamanho={15} />Enriquecer leads
        </button>
        <button class="bt alto" onClick={avaliar} disabled={avaliando() || !todos().length}>
          <Icone nome="ia" tamanho={15} />{avaliando() ? `Avaliando ${ia.feitos} de ${ia.total || "…"}` : "Avaliar com IA"}
        </button>
        <button class="bt alto" onClick={() => setVerificando(true)} disabled={!todos().some((l) => l.emails.length)}>
          <Icone nome="email" tamanho={15} />{pendentes() ? `Verificar ${fmt.num(pendentes())} e-mails` : "Verificar e-mails"}
        </button>
        <button class="bt vermelho alto" disabled={!todos().length} onClick={() => setExportando(true)}>
          <Icone nome="exportar" tamanho={15} traco={1.8} />Exportar
        </button>
      </div>

      <section style={{ display: "grid", "grid-template-columns": "minmax(0, 1fr) minmax(0, 1fr)", gap: "48px", "align-items": "end" }}>
        <div style={{ display: "flex", "flex-direction": "column", gap: "14px" }}>
          <div class="flex" style={{ "align-items": "baseline", gap: "14px" }}>
            <span style={{ font: "400 132px/0.85 var(--serif)", "letter-spacing": "-0.04em" }}>{fmt.num(prontos())}</span>
            <span style={{ font: "italic 400 30px/1.1 var(--serif)", color: "var(--marcador)" }}>prontos<br />para contato</span>
          </div>
          <p style={{ margin: 0, color: "var(--texto-2)", "font-size": "14px", "line-height": 1.6, "max-width": "460px" }}>
            {qualificados()
              ? `Empresas com telefone e e-mail qualificado, ${fmt.pct(prontos(), todos().length)} das ${fmt.num(todos().length)} encontradas.`
              : `Empresas com telefone, de ${fmt.num(todos().length)} encontradas. Busque e-mails nos sites para qualificar.`}
            {media() != null ? ` Avaliação média de ${fmt.nota(media())} em ${fmt.num(avaliacoes())} avaliações.` : ""}
          </p>
        </div>
        <dl style={{ margin: 0, display: "grid", "grid-template-columns": "repeat(2, minmax(0, 1fr))", "column-gap": "32px" }}>
          <For each={[
            ["Encontradas", todos().length, ""],
            ["Com telefone", n((l) => !!l.phone), fmt.pct(n((l) => !!l.phone), todos().length)],
            ["Com site", n((l) => !!l.website), fmt.pct(n((l) => !!l.website), todos().length)],
            ["Com e-mail", n((l) => l.emails.length > 0), fmt.pct(n((l) => l.emails.length > 0), todos().length)],
            ["No funil", n((l) => l.stage !== "novo" && l.stage !== "descartado"), ""],
            ["Clientes", n((l) => l.stage === "cliente"), ""],
          ] as const}>
            {([r, v, p]) => (
              <div style={{ display: "flex", "justify-content": "space-between", "align-items": "baseline", padding: "13px 0", "border-bottom": "1px solid var(--linha-12)" }}>
                <dt style={{ "font-size": "13px", color: "var(--texto-2)" }}>{r}</dt>
                <dd style={{ margin: 0, display: "flex", "align-items": "baseline", gap: "8px" }}>
                  <span style={{ font: "400 28px var(--serif)" }}>{fmt.num(v)}</span>
                  <span class="mono" style={{ "font-size": "11px", color: "var(--mata)" }}>{p}</span>
                </dd>
              </div>
            )}
          </For>
        </dl>
      </section>

      <section style={{ display: "grid", "grid-template-columns": "minmax(0, 1.3fr) minmax(0, 1fr) minmax(0, 1fr)", gap: "40px" }}>
        <div style={{ display: "flex", "flex-direction": "column", gap: "14px" }}>
          <div class="flex" style={{ "justify-content": "space-between", "align-items": "baseline" }}>
            <h2 class="h">Ritmo da coleta</h2>
            <span class="rot">LEADS POR COLETA · PICO {pico()}</span>
          </div>
          <div role="img" aria-label="Leads novos por coleta" style={{ height: "150px", display: "flex", "align-items": "flex-end", gap: "5px", "border-bottom": "1px solid var(--tinta)" }}>
            <Show when={ritmo().length} fallback={<span class="sub" style={{ "align-self": "center" }}>Nenhuma coleta registrada.</span>}>
              <For each={ritmo()}>
                {(r, i) => (
                  <div
                    title={`${fmt.dataHora(r.started_at)} · ${r.totals.leads_added} novos`}
                    style={{ flex: 1, "max-width": "36px", height: `${Math.max(2, (r.totals.leads_added / pico()) * 100)}%`, background: i() === ritmo().length - 1 ? "var(--marcador)" : "var(--tinta)", "transform-origin": "bottom", animation: `subir .5s ${i() * 30}ms both` }}
                  />
                )}
              </For>
            </Show>
          </div>
          <div class="mono flex" style={{ "justify-content": "space-between", "font-size": "10px", color: "var(--texto-3)" }}>
            <span>{ritmo()[0] ? fmt.data(ritmo()[0].started_at).toUpperCase() : ""}</span>
            <span>{ritmo().length > 1 ? fmt.data(ritmo()[ritmo().length - 1].started_at).toUpperCase() : ""}</span>
          </div>
        </div>
        <div style={{ display: "flex", "flex-direction": "column", gap: "14px" }}>
          <h2 class="h">Qualidade dos e-mails</h2>
          <div role="img" aria-label="Qualidade dos e-mails" style={{ display: "flex", height: "34px", gap: "2px" }}>
            <For each={qualidade()}>
              {(q, i) => (
                <Show when={q.pct > 0}>
                  <div class="encher" style={{ width: `${q.pct}%`, background: q.cor || "repeating-linear-gradient(135deg,rgba(25,24,22,.18) 0 1px,transparent 1px 6px)", "animation-delay": `${i() * 0.15}s` }} />
                </Show>
              )}
            </For>
          </div>
          <dl style={{ margin: 0, display: "flex", "flex-direction": "column", gap: "8px", "font-size": "13px" }}>
            <For each={qualidade()}>
              {(q) => (
                <div class="flex" style={{ gap: "8px" }}>
                  <span style={{ width: "10px", height: "10px", background: q.cor || "transparent", border: q.cor ? "0" : "1px solid rgba(25,24,22,.4)" }} />
                  <dt style={{ flex: 1, color: "var(--texto-2)" }}>{q.nome}</dt>
                  <dd class="mono" style={{ margin: 0 }}>{fmt.num(q.v)} · {Math.round(q.pct)}%</dd>
                </div>
              )}
            </For>
          </dl>
        </div>
        <div style={{ display: "flex", "flex-direction": "column", gap: "14px" }}>
          <div class="flex" style={{ "justify-content": "space-between", "align-items": "baseline" }}>
            <h2 class="h">Onde estão</h2>
            <a style={{ "font-size": "13px" }} onClick={() => ir("mapa")}>Ver no mapa</a>
          </div>
          <MiniMapa pontos={pontosDe(todos())} altura={150} aoClicar={(lead) => ir("lead", { id: lead, lista: todos().map((l) => l.id), origem: "MAPA" })} />
          <ol style={{ margin: 0, padding: 0, "list-style": "none", display: "flex", "flex-direction": "column", "font-size": "13px" }}>
            <For each={bairros()}>
              {([b, v], i) => (
                <li style={{ display: "flex", "justify-content": "space-between", padding: "5px 0", "border-bottom": i() < bairros().length - 1 ? "1px solid var(--linha-10)" : "0" }}>
                  <span>{b}</span><span class="mono">{fmt.num(v)}</span>
                </li>
              )}
            </For>
          </ol>
        </div>
      </section>

      <section aria-label="Leads" style={{ display: "flex", "flex-direction": "column" }}>
        <div class="secao-topo" style={{ "align-items": "center" }}>
          <h2 class="h">Leads</h2>
          <button class="chip" aria-pressed={soQualificados()} onClick={() => setSoQualificados((v) => !v)}>E-mail qualificado{soQualificados() ? " ✕" : ""}</button>
          <button class="chip" aria-pressed={notaAlta()} onClick={() => setNotaAlta((v) => !v)}>Avaliação ≥ 4,5{notaAlta() ? " ✕" : ""}</button>
          <span class="rot">{fmt.num(linhas().length)}</span>
          <div class="cresce" />
          <label class="busca" style={{ width: "300px" }}><Icone nome="busca" tamanho={15} /><input value={busca()} onInput={(e) => setBusca(e.currentTarget.value)} placeholder="Nome, telefone, e-mail ou site" aria-label="Buscar leads" /></label>
        </div>
        <div style={{ "overflow-x": "auto" }}>
          <table class="tabela" style={{ "min-width": "860px" }}>
            <thead><tr><th>Score</th><th>Empresa</th><th>Avaliação</th><th>Telefone</th><th>E-mail</th><th>Etapa</th></tr></thead>
            <tbody>
              <For each={linhas().slice(0, 300)}>
                {(l) => {
                  const s = scoreDe(l);
                  return (
                    <tr class="clica" onClick={() => ir("lead", { id: l.id, lista: linhas().map((x) => x.id), origem: projeto()?.name })}>
                      <td style={{ width: "70px" }}><span class="score" classList={{ alto: s >= 85 }} style={{ "font-size": "24px", opacity: l.score == null ? 0.55 : 1 }} title={l.score == null ? "estimado pelos dados públicos" : "avaliado pela IA"}>{s}</span></td>
                      <td><div class="nome flex" style={{ gap: "8px", "flex-wrap": "wrap" }}>{l.name}<EtiquetaIa lead={l.id} /></div><div class="sub">{[l.category, l.neighborhood].filter(Boolean).join(" · ")}</div></td>
                      <td class="estrela">★ {fmt.nota(l.rating)} <span style={{ color: "var(--texto-3)" }}>({fmt.num(l.reviews)})</span></td>
                      <td class="mono" style={{ "font-size": "12px", color: "var(--texto-2)", "white-space": "nowrap" }}>{l.phone ?? "—"}</td>
                      <td>
                        <span class="flex" style={{ gap: "6px", "font-size": "12px", color: l.emails.length ? "var(--tinta)" : "var(--texto-3)" }}>
                          <span class="ponto" style={{ color: COR_EMAIL[sit(l)] }} />{l.emails[0] ?? "sem e-mail"}
                        </span>
                      </td>
                      <td class="sub">{NOME_ETAPA[l.stage] ?? l.stage}</td>
                    </tr>
                  );
                }}
              </For>
            </tbody>
          </table>
          <Show when={!todos().length}><p class="vazio">Este projeto ainda não tem leads. Rode uma coleta para ele.</p></Show>
        </div>
      </section>
      <Show when={exportando() && projeto()}>
        {(p) => <Exportar projeto={p()} qualificados={qualificados()} arriscados={arriscados()} fechar={() => setExportando(false)} />}
      </Show>
      <Show when={verificando() && projeto()}>
        {(p) => <Verificar projeto={p()} refazer={!pendentes()} fechar={() => setVerificando(false)} />}
      </Show>
    </div>
  );
}
