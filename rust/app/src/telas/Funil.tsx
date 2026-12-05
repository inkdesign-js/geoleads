import { createMemo, createResource, createSignal, For, Show } from "solid-js";
import { openUrl } from "@tauri-apps/plugin-opener";
import { api, COLUNAS, ehCelular, fmt, scoreDe, type Lead } from "../api";
import { ir, mudou, versao } from "../estado";
import { avisar, Dialogo, Icone, tentar } from "../ui";

const canal = (l: Lead) => (ehCelular(l.phone) ? "WhatsApp" : l.phone ? "Telefone" : l.emails.length ? "E-mail" : "Site");

export default function Funil() {
  const [projetos] = createResource(versao, () => api.projetos());
  const [projeto, setProjeto] = createSignal<number | null>(null);
  const [leads, { mutate, refetch }] = createResource(() => [projeto(), versao()] as const, ([p]) => api.leads(p, ""));
  const [abertas, setAbertas] = createSignal<Record<string, number>>({});
  const [alvo, setAlvo] = createSignal<string | null>(null);
  const [selecionados, setSelecionados] = createSignal<Set<number>>(new Set());
  const [abordando, setAbordando] = createSignal<Lead[] | null>(null);
  const [busca, setBusca] = createSignal("");

  const porEtapa = createMemo(() => {
    const t = busca().trim().toLowerCase();
    const m: Record<string, Lead[]> = {};
    for (const c of COLUNAS) m[c.etapa] = [];
    for (const l of leads() ?? []) if (m[l.stage] && (!t || l.name.toLowerCase().includes(t))) m[l.stage].push(l);
    for (const k in m) m[k].sort((a, b) => scoreDe(b) - scoreDe(a));
    return m;
  });
  // Quem chegou a cada etapa: a etapa e todas as seguintes.
  const alcancou = (i: number) => COLUNAS.slice(i).reduce((s, c) => s + porEtapa()[c.etapa].length, 0);
  const nomeProjeto = () => (projetos() ?? []).find((p) => p.id === projeto())?.name ?? "TODOS OS PROJETOS";

  async function mover(id: number, etapa: string) {
    const l = (leads() ?? []).find((x) => x.id === id);
    if (!l || l.stage === etapa) return;
    mutate((ls) => ls?.map((x) => (x.id === id ? { ...x, stage: etapa } : x)));
    const ok = await tentar(() => api.mudarEtapa(id, etapa));
    if (ok === undefined) refetch();
    mudou();
  }
  function alternar(id: number) {
    setSelecionados((s) => {
      const n = new Set(s);
      if (n.has(id)) n.delete(id);
      else n.add(id);
      return n;
    });
  }
  function abordar() {
    const novos = porEtapa().novo;
    const sel = selecionados().size ? novos.filter((l) => selecionados().has(l.id)) : novos.slice(0, 24);
    const comCanal = sel.filter((l) => ehCelular(l.phone) || l.emails.length);
    if (!comCanal.length) return avisar("Nenhum dos selecionados tem celular ou e-mail.", true);
    setAbordando(comCanal);
  }

  return (
    <div class="pagina">
      <div class="topo">
        <div>
          <div class="migalha">{nomeProjeto().toUpperCase()}</div>
          <h1>Funil de <i>abordagem</i></h1>
        </div>
        <div class="cresce" />
        <select class="entrada" style={{ width: "220px" }} value={projeto() ?? ""} onChange={(e) => setProjeto(e.currentTarget.value ? Number(e.currentTarget.value) : null)} aria-label="Projeto">
          <option value="">Todos os projetos</option>
          <For each={projetos() ?? []}>{(p) => <option value={p.id}>{p.name}</option>}</For>
        </select>
        <label class="busca" style={{ "min-width": "180px" }}><Icone nome="busca" tamanho={15} /><input value={busca()} onInput={(e) => setBusca(e.currentTarget.value)} placeholder="Buscar" aria-label="Buscar lead" /></label>
        <button class="bt vermelho alto" onClick={abordar} disabled={!porEtapa().novo.length}>
          <Icone nome="whatsapp" tamanho={15} />Abordar {selecionados().size || Math.min(24, porEtapa().novo.length)} {selecionados().size ? "selecionados" : "primeiros"}
        </button>
      </div>

      <div class="funil-topo">
        <For each={COLUNAS}>
          {(c, i) => {
            const v = () => porEtapa()[c.etapa].length;
            const taxa = () => (i() === 0 ? "no funil" : `${fmt.pct(alcancou(i()), alcancou(i() - 1))} da etapa anterior`);
            return (
              <div>
                <span class="sub">{c.nome}</span>
                <div class="flex" style={{ "align-items": "baseline", gap: "8px" }}><span class="v">{fmt.num(v())}</span><span class="mono" style={{ "font-size": "11px", color: "var(--texto-2)" }}>{taxa()}</span></div>
                <div class="barra" style={{ height: "6px" }}><i class="encher" style={{ width: `${(alcancou(i()) / Math.max(1, alcancou(0))) * 100}%`, background: c.cor }} /></div>
              </div>
            );
          }}
        </For>
      </div>

      <div class="kanban">
        <For each={COLUNAS}>
          {(c, ci) => {
            const lista = () => porEtapa()[c.etapa];
            const limite = () => abertas()[c.etapa] ?? 12;
            return (
              <section
                class="coluna"
                classList={{ alvo: alvo() === c.etapa }}
                aria-label={c.nome}
                style={{ background: ci() === 0 ? "transparent" : undefined, border: ci() === 0 ? "1px dashed var(--linha-16)" : undefined }}
                onDragOver={(e) => { e.preventDefault(); setAlvo(c.etapa); }}
                onDragLeave={() => setAlvo(null)}
                onDrop={(e) => { e.preventDefault(); setAlvo(null); mover(Number(e.dataTransfer?.getData("text/plain")), c.etapa); }}
              >
                <div class="coluna-topo"><span class="ponto" style={{ color: c.cor }} /><span>{c.nome}</span><span class="mono">{fmt.num(lista().length)}</span></div>
                <For each={lista().slice(0, limite())}>
                  {(l, i) => {
                    const s = scoreDe(l);
                    return (
                      <article
                        class="fn-card subir"
                        draggable="true"
                        style={{ "animation-delay": `${ci() * 80 + Math.min(i(), 8) * 50}ms`, "box-shadow": selecionados().has(l.id) ? "0 0 0 1.5px var(--tinta)" : undefined }}
                        onDragStart={(e) => e.dataTransfer?.setData("text/plain", String(l.id))}
                        onClick={(e) => (e.ctrlKey || e.metaKey) && c.etapa === "novo" ? alternar(l.id) : ir("lead", { id: l.id, lista: lista().map((x) => x.id), origem: "FUNIL" })}
                      >
                        <div class="linha1">
                          <Show when={c.etapa === "novo"}>
                            <button class="caixa" role="checkbox" aria-checked={selecionados().has(l.id)} aria-label="Selecionar" onClick={(e) => { e.stopPropagation(); alternar(l.id); }}>
                              <span class="q">{selecionados().has(l.id) ? "✓" : ""}</span>
                            </button>
                          </Show>
                          <span>{l.name}</span>
                          <span class="s" style={{ color: s >= 85 ? "var(--mata)" : "var(--tinta)" }}>{s}</span>
                        </div>
                        <span class="sub">{[l.category, l.neighborhood, l.rating != null ? `★ ${fmt.nota(l.rating)}` : null].filter(Boolean).join(" · ")}</span>
                        <div class="linha3"><span>{canal(l)}</span><span>{fmt.relativo(l.created_at)}</span></div>
                      </article>
                    );
                  }}
                </For>
                <Show when={lista().length > limite()}>
                  <button class="bt texto" style={{ "justify-content": "center" }} onClick={() => setAbertas((a) => ({ ...a, [c.etapa]: limite() + 24 }))}>+ {fmt.num(lista().length - limite())} leads</button>
                </Show>
                <Show when={!lista().length}><span class="sub" style={{ padding: "10px 4px" }}>Arraste um card para cá.</span></Show>
              </section>
            );
          }}
        </For>
      </div>
      <p class="sub" style={{ margin: 0 }}>Arraste os cards entre as colunas para mudar a etapa. Ctrl + clique seleciona leads novos para abordar.</p>
      <Show when={abordando()}>{(ls) => <Abordagem leads={ls()} fechar={() => { setAbordando(null); setSelecionados(new Set<number>()); refetch(); }} />}</Show>
    </div>
  );
}

/** Abordagem um a um: mensagem preenchida com os dados do lead, enviada pelo WhatsApp ou e-mail do usuário. */
function Abordagem(props: { leads: Lead[]; fechar: () => void }) {
  const [modelos] = createResource(api.modelos);
  const [i, setI] = createSignal(0);
  const [modelo, setModelo] = createSignal<string>("");
  const [feitos, setFeitos] = createSignal(0);
  const atual = () => props.leads[i()];
  const corpo = () => modelos()?.find((m) => m.name === modelo())?.body ?? "[saudacao]! Vi a [nome] no Google ([nota] estrelas) e queria apresentar uma ideia rápida para vocês.";
  const [texto] = createResource(() => [atual()?.id, corpo()] as const, ([id, c]) => (id != null ? api.preencherModelo(id, c) : Promise.resolve(null)));

  async function enviar() {
    const t = texto();
    const l = atual();
    if (!t || !l) return;
    const link = t.whatsapp ?? t.email;
    if (!link) return avisar("Sem celular ou e-mail para este lead.", true);
    await openUrl(link);
    await tentar(() => api.mudarEtapa(l.id, "contatado"));
    setFeitos((n) => n + 1);
    proximo();
  }
  function proximo() {
    if (i() < props.leads.length - 1) setI(i() + 1);
    else {
      avisar("Abordagem concluída", false, { texto: `${feitos()} leads contatados.` });
      mudou();
      props.fechar();
    }
  }

  return (
    <Dialogo fechar={props.fechar} rotulo="Abordar leads" largura={600}>
      <div class="flex" style={{ "align-items": "flex-start" }}>
        <div class="cresce">
          <div class="rot">ABORDAGEM · {i() + 1} DE {props.leads.length}</div>
          <h2>{atual()?.name}</h2>
        </div>
        <button class="ic" onClick={props.fechar} aria-label="Fechar"><Icone nome="fechar" tamanho={14} /></button>
      </div>
      <label class="campo">
        Modelo
        <select value={modelo()} onChange={(e) => setModelo(e.currentTarget.value)}>
          <option value="">Primeiro contato (padrão)</option>
          <For each={modelos() ?? []}>{(m) => <option value={m.name}>{m.name}</option>}</For>
        </select>
      </label>
      <div class="bolha" style={{ "min-height": "90px", "font-size": "14px", "line-height": 1.55 }}>{texto()?.texto ?? "…"}</div>
      <Show when={(texto()?.faltando.length ?? 0) > 0}><span class="sub" style={{ color: "var(--ocre-texto)" }}>Sem dado para: {texto()!.faltando.join(", ")}</span></Show>
      <div class="rodape">
        <span class="sub cresce">Enviado do seu WhatsApp ou e-mail, um a um.</span>
        <button class="bt" onClick={proximo}>Pular</button>
        <button class="bt vermelho" onClick={enviar} disabled={!texto()?.whatsapp && !texto()?.email}>
          {texto()?.whatsapp ? "Abrir no WhatsApp" : "Abrir no e-mail"}
        </button>
      </div>
    </Dialogo>
  );
}
