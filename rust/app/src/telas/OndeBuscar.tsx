import { createMemo, createResource, createSignal, For, Show } from "solid-js";
import { api, type Area } from "../api";
import { Dialogo, Icone } from "../ui";
import { MapaBase } from "../mapaBase";
import { partes } from "../estado";

const UFS = ["AC", "AL", "AM", "AP", "BA", "CE", "DF", "ES", "GO", "MA", "MG", "MS", "MT", "PA", "PB", "PE", "PI", "PR", "RJ", "RN", "RO", "RR", "RS", "SC", "SE", "SP", "TO"];
const W = 470;
const H = 540;
const TILE = 256;
// A área coberta pela coleta tem 1024 px no zoom dela (ver gl-core::maps::grid). O mapa aqui é
// mostrado dois níveis mais longe, onde ela vira um quadrado de 256 px.
const LONGE = 2;
const LADO = 1024 / 2 ** LONGE;
const ZMIN = 11;
const ZMAX = 14;

const px = (lng: number, z: number) => ((lng + 180) / 360) * TILE * 2 ** z;
const py = (lat: number, z: number) => {
  const s = Math.sin((lat * Math.PI) / 180);
  return (0.5 - Math.log((1 + s) / (1 - s)) / (4 * Math.PI)) * TILE * 2 ** z;
};
const lngDe = (x: number, z: number) => (x / (TILE * 2 ** z)) * 360 - 180;
const latDe = (y: number, z: number) => {
  const n = Math.PI - (2 * Math.PI * y) / (TILE * 2 ** z);
  return (180 / Math.PI) * Math.atan(Math.sinh(n));
};
/** Metros por pixel no zoom z, na latitude dada. */
const mpp = (lat: number, z: number) => (156543.03392 * Math.cos((lat * Math.PI) / 180)) / 2 ** z;

/** Lê "@lat,lng,zoomz" de um link do Google Maps. */
export function areaDoLink(link: string): Area | null {
  const m = /@(-?\d{1,3}\.\d+),(-?\d{1,3}\.\d+),(\d{1,2}(?:\.\d+)?)z/.exec(link);
  if (!m) return null;
  const [lat, lng, z] = [Number(m[1]), Number(m[2]), Math.round(Number(m[3]))];
  if (Math.abs(lat) > 90 || Math.abs(lng) > 180) return null;
  return { latitude: lat, longitude: lng, zoom: Math.min(ZMAX, Math.max(ZMIN, z)) };
}

/** Modal "Onde buscar?": locais em texto, cidades do IBGE e uma área no mapa. */
export default function OndeBuscar(props: { locais: string; area: Area | null; usar: (locais: string, area: Area | null) => void; fechar: () => void }) {
  const [texto, setTexto] = createSignal(partes(props.locais).join("\n"));
  const [uf, setUf] = createSignal("PR");
  const [cidade, setCidade] = createSignal("");
  const [cidades] = createResource(uf, (u) => api.cidades(u).catch(() => [] as string[]));
  const [leads] = createResource(() => api.leads(null, "").catch(() => []));
  const inicial = (): Area => {
    if (props.area) return props.area;
    const ps = (leads() ?? []).filter((l) => l.latitude != null && l.longitude != null);
    if (!ps.length) return { latitude: -25.4284, longitude: -49.2733, zoom: 13 };
    const m = (f: (x: (typeof ps)[number]) => number) => ps.reduce((a, l) => a + f(l), 0) / ps.length;
    return { latitude: m((l) => l.latitude!), longitude: m((l) => l.longitude!), zoom: 13 };
  };
  const [centro, setCentro] = createSignal<Area | null>(props.area);
  const [comArea, setComArea] = createSignal(props.area != null);
  const [link, setLink] = createSignal("");
  const c = () => centro() ?? inicial();
  const zv = () => c().zoom - LONGE;

  const pontos = createMemo(() => {
    const z = zv();
    const cx = px(c().longitude, z) - W / 2;
    const cy = py(c().latitude, z) - H / 2;
    return (leads() ?? [])
      .filter((l) => l.latitude != null && l.longitude != null)
      .map((l) => [px(l.longitude!, z) - cx, py(l.latitude!, z) - cy] as const)
      .filter(([x, y]) => x > -10 && y > -10 && x < W + 10 && y < H + 10);
  });
  const km2 = () => {
    const lado = (1024 * mpp(c().latitude, c().zoom)) / 1000;
    return (lado * lado).toLocaleString("pt-BR", { maximumFractionDigits: 1 });
  };
  // Régua: 120 px no zoom da tela, arredondada para um número redondo.
  const escala = () => {
    const m = 120 * mpp(c().latitude, zv());
    const redondo = [100, 200, 250, 500, 1000, 2000, 2500, 5000, 10000].find((v) => v >= m / 2) ?? 10000;
    const f = (v: number) => (v >= 1000 ? `${(v / 1000).toLocaleString("pt-BR")} km` : `${v} m`);
    return { px: (redondo * 2 * 120) / m / 2, meio: f(redondo / 2), fim: f(redondo) };
  };

  let arrasto: { x: number; y: number; a: Area } | null = null;
  const comeca = (e: PointerEvent) => {
    // Botões de zoom: sem capturar o ponteiro, senão o clique não chega neles.
    if ((e.target as Element).closest("button")) return;
    arrasto = { x: e.clientX, y: e.clientY, a: c() };
    (e.currentTarget as Element).setPointerCapture(e.pointerId);
  };
  const move = (e: PointerEvent) => {
    if (!arrasto) return;
    const z = arrasto.a.zoom - LONGE;
    const x = px(arrasto.a.longitude, z) - (e.clientX - arrasto.x);
    const y = py(arrasto.a.latitude, z) - (e.clientY - arrasto.y);
    setCentro({ latitude: latDe(y, z), longitude: lngDe(x, z), zoom: arrasto.a.zoom });
    setComArea(true);
  };
  const solta = () => (arrasto = null);
  const zoom = (d: number) => {
    setCentro({ ...c(), zoom: Math.min(ZMAX, Math.max(ZMIN, c().zoom + d)) });
    setComArea(true);
  };
  const colar = (v: string) => {
    setLink(v);
    const a = areaDoLink(v);
    if (a) {
      setCentro(a);
      setComArea(true);
    }
  };
  const adicionarCidade = () => {
    const n = cidade().trim();
    if (!n) return;
    setTexto((t) => [...partes(t), `${n}, ${uf()}`].join("\n"));
    setCidade("");
  };
  const lista = () => partes(texto());
  const coord = (v: number) => v.toFixed(4).replace("-", "−");

  return (
    <Dialogo fechar={props.fechar} rotulo="Onde buscar" largura={860}>
      <div class="onde">
        <div class="onde-esq">
          <div>
            <div class="rot">LOCAL E ÁREA</div>
            <h2>Onde <i>buscar?</i></h2>
          </div>
          <label class="campo-rot">
            Locais
            <textarea rows={3} value={texto()} onInput={(e) => setTexto(e.currentTarget.value)} placeholder={"Curitiba, PR\nBatel\nÁgua Verde"} />
            <span class="fraco" style={{ "font-size": "11px" }}>Enter ou ; separam locais. Vírgula faz parte do nome.</span>
          </label>
          <div class="campo-rot">
            Ou pela lista do IBGE
            <div class="flex" style={{ gap: "6px" }}>
              <select class="entrada" style={{ width: "74px" }} value={uf()} onChange={(e) => setUf(e.currentTarget.value)} aria-label="Estado">
                <For each={UFS}>{(u) => <option>{u}</option>}</For>
              </select>
              <input class="entrada cresce" list="cidades-ibge" value={cidade()} onInput={(e) => setCidade(e.currentTarget.value)} onKeyDown={(e) => e.key === "Enter" && adicionarCidade()} placeholder={cidades.loading ? "Carregando…" : "Cidade"} aria-label="Cidade" />
              <datalist id="cidades-ibge"><For each={cidades() ?? []}>{(n) => <option value={n} />}</For></datalist>
            </div>
            <button class="bt tracejado" onClick={adicionarCidade} disabled={!cidade().trim()}>+ Adicionar cidade</button>
          </div>
          <label class="campo-rot">
            Ou cole um link do Google Maps
            <input class="entrada" value={link()} onInput={(e) => colar(e.currentTarget.value)} placeholder="https://www.google.com/maps/@-25.43,-49.28,14z" />
          </label>
          <div class="cresce" />
          <dl class="dl" style={{ "font-size": "12px" }}>
            <div><dt class="sub">Centro</dt><dd class="mono" style={{ margin: 0 }}>{comArea() ? `${coord(c().latitude)}, ${coord(c().longitude)}` : "sem área"}</dd></div>
            <div><dt class="sub">Zoom</dt><dd class="mono" style={{ margin: 0 }}>{comArea() ? `${c().zoom} · ≈ ${km2()} km²` : "—"}</dd></div>
          </dl>
        </div>
        <div class="onde-mapa" onPointerDown={comeca} onPointerMove={move} onPointerUp={solta} onPointerCancel={solta} onWheel={(e) => { e.preventDefault(); zoom(e.deltaY < 0 ? 1 : -1); }}>
          <MapaBase lat={c().latitude} lng={c().longitude} zoom={zv()} viewBox={{ w: W, h: H }} />
          <svg class="onde-camada" width="100%" height="100%" viewBox={`0 0 ${W} ${H}`} preserveAspectRatio="xMidYMid slice" fill="none" aria-hidden="true">
            <For each={pontos()}>{([x, y]) => <circle cx={x} cy={y} r="3" fill="#191816" fill-opacity=".55" />}</For>
            <Show when={comArea()}>
              <rect class="area-tracejada" x={(W - LADO) / 2} y={(H - LADO) / 2} width={LADO} height={LADO} rx="4" stroke="#C8381F" stroke-width="2" stroke-dasharray="8 6" fill="rgba(200,56,31,.06)" />
            </Show>
          </svg>
          <svg class="mira" width="36" height="36" viewBox="0 0 36 36" fill="none" stroke="#191816" stroke-width="1.5" aria-hidden="true">
            <circle cx="18" cy="18" r="10" /><path d="M18 2v8M18 26v8M2 18h8M26 18h8" /><circle cx="18" cy="18" r="2.5" fill="#C8381F" stroke="none" />
          </svg>
          <div class="zoom-bts">
            <button onClick={() => zoom(1)} aria-label="Aproximar">+</button>
            <button onClick={() => zoom(-1)} aria-label="Afastar">−</button>
          </div>
          <div class="escala-mini">
            <div style={{ width: `${escala().px * 2}px` }}><span /><span /><span /><span /></div>
            <span class="mono">0 · {escala().meio} · {escala().fim}</span>
          </div>
          <Show when={!comArea()}><p class="onde-dica">Arraste ou aproxime para marcar uma área. Os pontos são os leads que você já tem.</p></Show>
        </div>
      </div>
      <div class="rodape" style={{ "border-top": "1px solid var(--linha-10)", "padding-top": "14px" }}>
        <button class="bt texto" onClick={() => { setComArea(false); setCentro(null); setLink(""); }} disabled={!comArea()}>Limpar área</button>
        <span class="cresce" />
        <button class="bt texto" onClick={props.fechar}>Cancelar</button>
        <button class="bt escuro" disabled={!lista().length} onClick={() => { props.usar(lista().join("; "), comArea() ? c() : null); props.fechar(); }}>
          <Icone nome="mapa" tamanho={14} />
          {`Usar ${lista().length} ${lista().length === 1 ? "local" : "locais"}${comArea() ? " e esta área" : ""}`}
        </button>
      </div>
    </Dialogo>
  );
}

