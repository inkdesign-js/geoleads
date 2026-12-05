import { createEffect, createMemo, createSignal, For, onCleanup, onMount, Show } from "solid-js";
import type * as maplibregl from "maplibre-gl";
import "maplibre-gl/dist/maplibre-gl.css";
// O MapLibre 6 procura o worker ao lado do próprio arquivo, mas o Vite não o copia sozinho:
// sem isso o mapa fica em branco no app empacotado.
import workerUrl from "maplibre-gl/dist/maplibre-gl-worker.mjs?url";

/**
 * Mapa de verdade por baixo das telas de mapa: MapLibre GL (BSD-3) com o mapa do OpenStreetMap
 * servido pelo OpenFreeMap (gratuito, sem chave, uso comercial liberado com atribuição).
 *
 * Ele não tem interação própria: só segue o centro e o zoom que a tela já calcula (pinos,
 * agrupamento e arrasto continuam na tela). O zoom das telas é em ladrilhos de 256 px, e o
 * MapLibre usa 512 px, por isso o `- 1`.
 */
/**
 * Estilo "positron" do OpenFreeMap, guardado dentro do app (scripts/mapa-recursos.ps1). Tiles e
 * fontes vêm do endereço interno glmapa, que o backend atende com o Brasil do arquivo local e o
 * resto do mundo online (crates/gl-app/src/mapa.rs). No Windows o endereço é http://glmapa.localhost.
 */
const GLMAPA = /windows/i.test(navigator.userAgent) ? "http://glmapa.localhost" : "glmapa://localhost";
let estiloPronto: Promise<maplibregl.StyleSpecification> | null = null;
function estilo(): Promise<maplibregl.StyleSpecification> {
  estiloPronto ??= fetch("/mapa/estilo.json")
    .then((r) => r.text())
    .then((t) => JSON.parse(t.replaceAll("{glmapa}", GLMAPA).replaceAll("{app}", location.origin)));
  return estiloPronto;
}

/** Tons de papel do canvas "Cartografia" no lugar dos cinzas do estilo. */
const TINTAS: [string, keyof maplibregl.AllPaintProperties, string][] = [
  ["background", "background-color", "#ece8df"],
  ["water", "fill-color", "#dce3e6"],
  ["park", "fill-color", "#e2e6d8"],
  ["landcover_wood", "fill-color", "#e2e6d8"],
  ["landuse_residential", "fill-color", "#e8e3d8"],
  ["building", "fill-color", "#e2ddd2"],
];

export function MapaBase(props: {
  lat: number;
  lng: number;
  /** Zoom em ladrilhos de 256 px, como `TILE * 2 ** z` nas telas. */
  zoom: number;
  /** Quando a tela desenha num viewBox com `slice` (ex.: 470 × 540), o mapa acompanha a escala. */
  viewBox?: { w: number; h: number };
}) {
  let el!: HTMLDivElement;
  let mapa: maplibregl.Map | undefined;
  let vivo = true;
  const [extra, setExtra] = createSignal(0);
  const [falhou, setFalhou] = createSignal(false);
  const [pronto, setPronto] = createSignal(false);

  const zoomMapa = () => props.zoom - 1 + extra();

  onMount(() => {
    if (props.viewBox) {
      const vb = props.viewBox;
      const ro = new ResizeObserver(() => {
        const s = Math.max(el.clientWidth / vb.w, el.clientHeight / vb.h);
        setExtra(s > 0 ? Math.log2(s) : 0);
      });
      ro.observe(el);
      onCleanup(() => ro.disconnect());
    }
    // O MapLibre (~800 kB) só carrega quando uma tela de mapa abre.
    Promise.all([import("maplibre-gl"), estilo()])
      .then(([ml, style]) => {
        if (!vivo) return;
        ml.setWorkerUrl(workerUrl);
        mapa = new ml.Map({
          container: el,
          style,
          center: [props.lng, props.lat],
          zoom: zoomMapa(),
          interactive: false,
          attributionControl: { compact: true },
          fadeDuration: 0,
        });
        mapa.on("style.load", () => {
          for (const [camada, prop, cor] of TINTAS) {
            if (mapa?.getLayer(camada)) mapa.setPaintProperty(camada, prop, cor);
          }
        });
        setPronto(true);
      })
      .catch(() => {
        // Sem WebGL: fica o fundo de papel da tela, e os pinos continuam funcionando.
        setFalhou(true);
      });
  });

  createEffect(() => {
    const center: [number, number] = [props.lng, props.lat];
    const zoom = zoomMapa();
    if (pronto()) mapa?.jumpTo({ center, zoom });
  });

  onCleanup(() => {
    vivo = false;
    mapa?.remove();
  });

  return (
    <div ref={el} class="mapa-base" aria-hidden="true">
      <Show when={falhou()}>
        <span class="mapa-base-aviso">Mapa indisponível neste computador.</span>
      </Show>
    </div>
  );
}

/** Web Mercator em ladrilhos de 256 px, a mesma conta das telas de mapa. */
const TILE = 256;
const mx = (lng: number, z: number) => ((lng + 180) / 360) * TILE * 2 ** z;
const my = (lat: number, z: number) => {
  const s = Math.sin((lat * Math.PI) / 180);
  return (0.5 - Math.log((1 + s) / (1 - s)) / (4 * Math.PI)) * TILE * 2 ** z;
};
const lngDe = (x: number, z: number) => (x / (TILE * 2 ** z)) * 360 - 180;
const latDe = (y: number, z: number) => {
  const n = Math.PI - (2 * Math.PI * y) / (TILE * 2 ** z);
  return (180 / Math.PI) * Math.atan(Math.sinh(n));
};

export type Ponto = { id: number; lat: number | null; lng: number | null };

/**
 * Mapa pequeno com as empresas nas coordenadas coletadas: enquadra todos os pontos sozinho e
 * pode destacar um (a empresa da ficha, o último lead achado). Usado no painel do projeto, no
 * cartão da coleta em andamento e na ficha do lead, no lugar dos desenhos decorativos.
 */
export function MiniMapa(props: {
  pontos: Ponto[];
  destaque?: number;
  /** Altura em px; sem ela, ocupa a altura do contêiner. */
  altura?: number;
  /** Zoom máximo ao enquadrar (um ponto só, ou pontos muito juntos). */
  zoomMax?: number;
  aoClicar?: (id: number) => void;
}) {
  let el!: HTMLDivElement;
  const [tam, setTam] = createSignal({ w: 300, h: props.altura ?? 160 });
  onMount(() => {
    const ro = new ResizeObserver(() => setTam({ w: el.clientWidth || 300, h: el.clientHeight || props.altura || 160 }));
    ro.observe(el);
    onCleanup(() => ro.disconnect());
  });
  const validos = createMemo(() =>
    props.pontos.filter((p): p is { id: number; lat: number; lng: number } => p.lat != null && p.lng != null && Math.abs(p.lat) <= 85 && Math.abs(p.lng) <= 180),
  );
  // Enquadra: o maior zoom em que todos os pontos cabem, com margem para os pinos.
  const vista = createMemo(() => {
    const ps = validos();
    if (!ps.length) return null;
    const la = ps.map((p) => p.lat), lo = ps.map((p) => p.lng);
    const [a, b, c, d] = [Math.min(...la), Math.max(...la), Math.min(...lo), Math.max(...lo)];
    const w = Math.max(60, tam().w - 32), h = Math.max(60, tam().h - 32);
    let z = props.zoomMax ?? 16;
    while (z > 2 && (mx(d, z) - mx(c, z) > w || my(a, z) - my(b, z) > h)) z -= 0.25;
    return { z, lat: latDe((my(a, z) + my(b, z)) / 2, z), lng: lngDe((mx(c, z) + mx(d, z)) / 2, z) };
  });
  const tela = (p: { lat: number; lng: number }) => {
    const v = vista()!;
    return { x: mx(p.lng, v.z) - mx(v.lng, v.z) + tam().w / 2, y: my(p.lat, v.z) - my(v.lat, v.z) + tam().h / 2 };
  };
  // O destaque por último, para ficar por cima dos outros pinos.
  const ordem = createMemo(() => {
    const ps = validos().slice(0, 800);
    return [...ps.filter((p) => p.id !== props.destaque), ...ps.filter((p) => p.id === props.destaque)];
  });
  return (
    <div ref={el} class="mini-mapa" style={{ height: props.altura ? `${props.altura}px` : "100%" }}>
      <Show when={vista()} fallback={<span class="mini-mapa-vazio">Sem coordenadas ainda.</span>}>
        {(v) => (
          <>
            <MapaBase lat={v().lat} lng={v().lng} zoom={v().z} />
            <svg class="mini-mapa-pinos" aria-label="Empresas no mapa">
              <For each={ordem()}>
                {(p) => {
                  const pos = () => tela(p);
                  const forte = () => p.id === props.destaque;
                  return (
                    <circle
                      cx={pos().x}
                      cy={pos().y}
                      r={forte() ? 6 : 3.4}
                      fill={forte() ? "var(--marcador)" : "var(--tinta)"}
                      fill-opacity={forte() ? 1 : 0.75}
                      stroke="#fff"
                      stroke-width={forte() ? 2 : 1}
                      style={{ cursor: props.aoClicar ? "pointer" : "default" }}
                      onClick={() => props.aoClicar?.(p.id)}
                    />
                  );
                }}
              </For>
            </svg>
          </>
        )}
      </Show>
    </div>
  );
}