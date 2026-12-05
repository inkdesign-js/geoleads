import { createEffect, createMemo, createResource, createSignal, For, onCleanup, onMount, Show } from "solid-js";
import { openUrl } from "@tauri-apps/plugin-opener";
import { api, COLUNAS, ehCelular, fmt, scoreDe, type Lead } from "../api";
import { ir, mudou, versao } from "../estado";
import { Icone, tentar } from "../ui";
import { MapaBase } from "../mapaBase";

const TILE = 256;
const mx = (lng: number, z: number) => ((lng + 180) / 360) * TILE * 2 ** z;
const my = (lat: number, z: number) => {
  const s = Math.sin((lat * Math.PI) / 180);
  return (0.5 - Math.log((1 + s) / (1 - s)) / (4 * Math.PI)) * TILE * 2 ** z;
};
const lngDe = (x: number, z: number) => (x / (TILE * 2 ** z)) * 360 - 180;
const latDe = (y: number, z: number) => {
  const n = Math.PI - (2 * Math.PI * y) / (TILE * 2 ** z);
  return (180 / Math.PI) * Math.atan(0.5 * (Math.exp(n) - Math.exp(-n)));
};

type Grupo = { x: number; y: number; leads: Lead[] };
const CONTATO: [string, string, (l: Lead) => boolean][] = [
  ["telefone", "Telefone", (l) => !!l.phone],
  ["email", "E-mail", (l) => l.emails.length > 0],
  ["whatsapp", "WhatsApp", (l) => ehCelular(l.phone)],
  ["site", "Site", (l) => !!l.website],
];
const ETAPA_FILTRO: [string, string, (l: Lead) => boolean][] = [
  ["novo", "Ainda não abordado", (l) => l.stage === "novo"],
  ["contato", "Em contato", (l) => ["contatado", "respondeu", "reuniao"].includes(l.stage)],
  ["cliente", "Cliente", (l) => l.stage === "cliente"],
];

export default function Mapa() {
  const [projetos] = createResource(versao, () => api.projetos());
  const [projeto, setProjeto] = createSignal<number | null>(null);
  const [leads] = createResource(() => [projeto(), versao()] as const, ([p]) => api.leads(p, ""));
  const [cats, setCats] = createSignal<Set<string>>(new Set());
  const [todasCats, setTodasCats] = createSignal(false);
  const [notaMin, setNotaMin] = createSignal(0);
  const [contato, setContato] = createSignal<Set<string>>(new Set());
  const [etapas, setEtapas] = createSignal<Set<string>>(new Set());
  const [camada, setCamada] = createSignal<"agrupado" | "calor" | "etapa">("agrupado");
  const [sel, setSel] = createSignal<Lead | null>(null);
  const [tam, setTam] = createSignal({ w: 1000, h: 700 });
  const [vista, setVista] = createSignal({ lat: -15.8, lng: -47.9, z: 4 });
  let caixa!: HTMLDivElement;

  onMount(() => {
    const ro = new ResizeObserver(() => setTam({ w: caixa.clientWidth, h: caixa.clientHeight }));
    ro.observe(caixa);
    onCleanup(() => ro.disconnect());
  });

  const comPosicao = createMemo(() => (leads() ?? []).filter((l) => l.latitude != null && l.longitude != null));
  const categorias = createMemo(() => {
    const m = new Map<string, number>();
    for (const l of comPosicao()) if (l.category) m.set(l.category, (m.get(l.category) ?? 0) + 1);
    return [...m.entries()].sort((a, b) => b[1] - a[1]);
  });
  const alterna = (sig: () => Set<string>, set: (s: Set<string>) => void, k: string) => {
    const n = new Set(sig());
    if (n.has(k)) n.delete(k);
    else n.add(k);
    set(n);
  };
  const filtrados = createMemo(() =>
    comPosicao().filter(
      (l) =>
        (!cats().size || cats().has(l.category ?? "")) &&
        (l.rating ?? 0) >= notaMin() &&
        CONTATO.every(([k, , f]) => !contato().has(k) || f(l)) &&
        (!etapas().size || ETAPA_FILTRO.some(([k, , f]) => etapas().has(k) && f(l))),
    ),
  );

  /** Enquadra todos os leads filtrados. */
  function enquadrar() {
    const ps = filtrados().length ? filtrados() : comPosicao();
    if (!ps.length) return;
    const la = ps.map((p) => p.latitude!), lo = ps.map((p) => p.longitude!);
    const [a, b, c, d] = [Math.min(...la), Math.max(...la), Math.min(...lo), Math.max(...lo)];
    // Espaço livre à esquerda para o painel de filtros.
    const w = Math.max(200, tam().w - 400), h = Math.max(200, tam().h - 120);
    let z = 17;
    while (z > 3 && (mx(d, z) - mx(c, z) > w || my(a, z) - my(b, z) > h)) z -= 0.5;
    const cx = (mx(c, z) + mx(d, z)) / 2 - 180;
    setVista({ lat: latDe((my(a, z) + my(b, z)) / 2, z), lng: lngDe(cx, z), z });
  }
  let enquadrado = false;
  createEffect(() => {
    if (comPosicao().length && !enquadrado) {
      enquadrado = true;
      enquadrar();
    }
  });
  createEffect(() => { projeto(); enquadrado = false; });

  const origem = () => ({ x: mx(vista().lng, vista().z) - tam().w / 2, y: my(vista().lat, vista().z) - tam().h / 2 });
  const tela = (l: Lead) => ({ x: mx(l.longitude!, vista().z) - origem().x, y: my(l.latitude!, vista().z) - origem().y });
  const visiveis = createMemo(() => filtrados().filter((l) => { const p = tela(l); return p.x > -20 && p.y > -20 && p.x < tam().w + 20 && p.y < tam().h + 20; }));
  const grupos = createMemo<Grupo[]>(() => {
    const cel = 64;
    const m = new Map<string, Grupo>();
    for (const l of visiveis()) {
      const p = tela(l);
      const k = `${Math.floor(p.x / cel)}:${Math.floor(p.y / cel)}`;
      const g = m.get(k);
      if (g) { g.leads.push(l); g.x += p.x; g.y += p.y; }
      else m.set(k, { x: p.x, y: p.y, leads: [l] });
    }
    return [...m.values()].map((g) => ({ ...g, x: g.x / g.leads.length, y: g.y / g.leads.length }));
  });

  // Arrastar move o mapa; a roda do mouse aproxima no ponto do cursor.
  let arrasto: { x: number; y: number; ox: number; oy: number } | null = null;
  const baixo = (e: PointerEvent) => {
    if ((e.target as HTMLElement).closest(".mapa-filtros, .pop, .mapa-ferramentas, .pin")) return;
    arrasto = { x: e.clientX, y: e.clientY, ox: mx(vista().lng, vista().z), oy: my(vista().lat, vista().z) };
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
  };
  const move = (e: PointerEvent) => {
    if (!arrasto) return;
    const z = vista().z;
    setVista({ z, lng: lngDe(arrasto.ox - (e.clientX - arrasto.x), z), lat: latDe(arrasto.oy - (e.clientY - arrasto.y), z) });
  };
  const solta = () => { arrasto = null; };
  const zoom = (delta: number, cx = tam().w / 2, cy = tam().h / 2) => {
    const v = vista();
    const z2 = Math.max(3, Math.min(19, v.z + delta));
    const o = origem();
    const lat = latDe(o.y + cy, v.z), lng = lngDe(o.x + cx, v.z);
    setVista({ z: z2, lng: lngDe(mx(lng, z2) - cx + tam().w / 2, z2), lat: latDe(my(lat, z2) - cy + tam().h / 2, z2) });
  };
  const roda = (e: WheelEvent) => {
    if ((e.target as HTMLElement).closest(".mapa-filtros")) return;
    e.preventDefault();
    const r = caixa.getBoundingClientRect();
    zoom(e.deltaY < 0 ? 0.5 : -0.5, e.clientX - r.left, e.clientY - r.top);
  };
  const escala = createMemo(() => {
    const mpp = (156543.03 * Math.cos((vista().lat * Math.PI) / 180)) / 2 ** vista().z;
    const alvo = mpp * 120;
    const passos = [50, 100, 200, 500, 1000, 2000, 5000, 10000, 20000, 50000, 100000, 200000, 500000];
    const m = passos.find((p) => p >= alvo) ?? 500000;
    return { px: m / mpp, rot: m >= 1000 ? `${m / 1000} km` : `${m} m` };
  });
  const corEtapa = (l: Lead) => COLUNAS.find((c) => c.etapa === l.stage)?.cor ?? "var(--texto-3)";
  const nomeProjeto = () => (projetos() ?? []).find((p) => p.id === projeto())?.name ?? "Todos os projetos";

  async function aoFunil(l: Lead) {
    await tentar(() => api.mudarEtapa(l.id, "contatado"));
    mudou();
    setSel({ ...l, stage: "contatado" });
  }

  return (
    <div ref={caixa} class="mapa-tela" onPointerDown={baixo} onPointerMove={move} onPointerUp={solta} onWheel={roda} style={{ cursor: arrasto ? "grabbing" : "grab", height: "100vh" }}>
      <MapaBase lat={vista().lat} lng={vista().lng} zoom={vista().z} />

      <svg style={{ position: "absolute", inset: 0, width: "100%", height: "100%" }} aria-label="Leads no mapa">
        <Show when={camada() === "calor"}>
          <For each={visiveis()}>{(l) => { const p = tela(l); return <circle cx={p.x} cy={p.y} r="22" fill="var(--marcador)" fill-opacity="0.08" />; }}</For>
        </Show>
        <For each={camada() === "agrupado" ? grupos() : visiveis().map((l) => ({ ...tela(l), leads: [l] }))}>
          {(g) => (
            <Show
              when={g.leads.length > 1}
              fallback={
                <g class="pin" transform={`translate(${g.x} ${g.y})`} onClick={() => setSel(g.leads[0])} role="button" aria-label={g.leads[0].name}>
                  <circle r={sel()?.id === g.leads[0].id ? 8 : 5.5} fill={camada() === "etapa" ? corEtapa(g.leads[0]) : sel()?.id === g.leads[0].id ? "var(--marcador)" : "var(--tinta)"} stroke="#fff" stroke-width="2" />
                </g>
              }
            >
              <g class="pin" transform={`translate(${g.x} ${g.y})`} onClick={() => zoom(1.5, g.x, g.y)} role="button" aria-label={`${g.leads.length} leads`}>
                <g style={{ animation: "surgir .3s ease-out both" }}>
                  <circle r={Math.min(34, 14 + Math.sqrt(g.leads.length) * 3)} fill="var(--tinta)" fill-opacity="0.88" stroke="#fff" stroke-width="2" />
                  <text text-anchor="middle" dy="4" fill="var(--papel)" style={{ font: "500 12px var(--mono)" }}>{g.leads.length}</text>
                </g>
              </g>
            </Show>
          )}
        </For>
      </svg>

      <Show when={sel()}>
        {(l) => {
          const p = () => tela(l());
          return (
            <div class="pop" style={{ left: `${Math.min(tam().w - 300, p().x + 16)}px`, top: `${Math.max(16, Math.min(tam().h - 240, p().y - 40))}px` }}>
              <div class="pop-titulo"><span>{l().name}</span><span style={{ font: "400 22px var(--serif)", color: scoreDe(l()) >= 85 ? "var(--mata)" : "var(--tinta)" }}>{scoreDe(l())}</span></div>
              <span class="sub">{[l().category, l().neighborhood, l().rating != null ? `★ ${fmt.nota(l().rating)} (${fmt.num(l().reviews)})` : null].filter(Boolean).join(" · ")}</span>
              <Show when={l().phone}><div class="mono" style={{ "font-size": "13px" }}>{l().phone}</div></Show>
              <div class="flex" style={{ gap: "6px", "flex-wrap": "wrap" }}>
                <For each={CONTATO}>{([, n, f]) => <span class="tok" style={{ height: "22px", opacity: f(l()) ? 1 : 0.45 }}>{f(l()) ? n : `Sem ${n.toLowerCase()}`}</span>}</For>
              </div>
              <div class="flex" style={{ gap: "6px" }}>
                <button class="bt peq escuro" onClick={() => ir("lead", { id: l().id, lista: visiveis().map((x) => x.id), origem: "MAPA" })}>Abrir ficha</button>
                <Show when={ehCelular(l().phone)}><button class="bt peq" onClick={() => openUrl(`https://wa.me/55${l().phone!.replace(/\D/g, "").replace(/^55/, "")}`)}>WhatsApp</button></Show>
                <Show when={l().stage === "novo"}><button class="bt peq" onClick={() => aoFunil(l())}>+ Funil</button></Show>
                <div class="cresce" />
                <button class="ic" aria-label="Fechar" onClick={() => setSel(null)}><Icone nome="fechar" tamanho={12} /></button>
              </div>
            </div>
          );
        }}
      </Show>

      <aside class="mapa-filtros" aria-label="Filtros">
        <div>
          <div class="migalha">{nomeProjeto().toUpperCase()}</div>
          <h1>Mapa de <i>leads</i></h1>
        </div>
        <select class="entrada" value={projeto() ?? ""} onChange={(e) => setProjeto(e.currentTarget.value ? Number(e.currentTarget.value) : null)} aria-label="Projeto">
          <option value="">Todos os projetos</option>
          <For each={projetos() ?? []}>{(p) => <option value={p.id}>{p.name}</option>}</For>
        </select>
        <div class="flex" style={{ "align-items": "baseline", gap: "10px" }}>
          <span style={{ font: "400 44px/1 var(--serif)" }}>{fmt.num(visiveis().length)}</span>
          <span class="sub">leads nesta área do mapa<Show when={comPosicao().length < (leads()?.length ?? 0)}><br />{fmt.num((leads()?.length ?? 0) - comPosicao().length)} sem coordenadas</Show></span>
        </div>
        <div class="grupo">
          <span>Categoria</span>
          <div class="chips">
            <For each={categorias().slice(0, todasCats() ? 40 : 5)}>
              {([c]) => <button class="chip" aria-pressed={cats().has(c)} onClick={() => alterna(cats, setCats, c)}>{c}</button>}
            </For>
            <Show when={categorias().length > 5}><button class="chip" onClick={() => setTodasCats((v) => !v)}>{todasCats() ? "menos" : `+ ${categorias().length - 5}`}</button></Show>
          </div>
        </div>
        <div class="grupo">
          <div class="flex" style={{ "justify-content": "space-between" }}><span>Avaliação mínima</span><span class="mono">{notaMin() ? `${fmt.nota(notaMin())} ★` : "qualquer"}</span></div>
          <input type="range" min="0" max="5" step="0.1" value={notaMin()} onInput={(e) => setNotaMin(Number(e.currentTarget.value))} style={{ "accent-color": "var(--tinta)" }} aria-label="Avaliação mínima" />
        </div>
        <div class="grupo">
          <span>Tem contato por</span>
          <div class="chips"><For each={CONTATO}>{([k, n]) => <button class="chip" aria-pressed={contato().has(k)} onClick={() => alterna(contato, setContato, k)}>{n}</button>}</For></div>
        </div>
        <div class="grupo">
          <span>Etapa no funil</span>
          <div class="chips"><For each={ETAPA_FILTRO}>{([k, n]) => <button class="chip" aria-pressed={etapas().has(k)} onClick={() => alterna(etapas, setEtapas, k)}>{n}</button>}</For></div>
        </div>
        <div class="grupo">
          <span>Bairros com mais leads</span>
          <For each={bairros(visiveis())}>
            {([b, v]) => <div class="flex" style={{ "font-size": "13px" }}><span class="ponto" /><span class="cresce">{b}</span><span class="mono fraco" style={{ "font-size": "11px" }}>{fmt.num(v)} leads</span></div>}
          </For>
        </div>
      </aside>

      <div class="mapa-ferramentas">
        <div class="radios" role="radiogroup" aria-label="Camada">
          <For each={[["agrupado", "Agrupado"], ["calor", "Calor"], ["etapa", "Por etapa"]] as const}>
            {([v, n]) => <button role="radio" aria-checked={camada() === v} onClick={() => setCamada(v)}>{n}</button>}
          </For>
        </div>
        <button class="bt peq claro" onClick={enquadrar}><Icone nome="area" tamanho={14} />Enquadrar</button>
        <button class="ic" aria-label="Aproximar" onClick={() => zoom(1)}><Icone nome="mais" tamanho={14} /></button>
        <button class="ic" aria-label="Afastar" onClick={() => zoom(-1)}><span style={{ "font-size": "16px", "line-height": 1 }}>−</span></button>
      </div>
      <Show when={!comPosicao().length}>
        <div style={{ position: "absolute", left: "380px", right: "40px", top: "45%", "text-align": "center", font: "400 28px var(--serif)", color: "var(--texto-2)" }}>
          Os leads aparecem aqui depois da primeira coleta.
        </div>
      </Show>
      <div class="mapa-escala">
        <div style={{ width: `${escala().px}px`, height: "6px", border: "1px solid var(--tinta)", "border-top": 0, background: "linear-gradient(90deg, var(--tinta) 50%, transparent 50%)" }} />
        <span>0 · {escala().rot} · {vista().lat.toFixed(2).replace(".", ",")}, {vista().lng.toFixed(2).replace(".", ",")}</span>
      </div>
    </div>
  );
}

function bairros(ls: Lead[]): [string, number][] {
  const m = new Map<string, number>();
  for (const l of ls) if (l.neighborhood) m.set(l.neighborhood, (m.get(l.neighborhood) ?? 0) + 1);
  return [...m.entries()].sort((a, b) => b[1] - a[1]).slice(0, 4);
}
