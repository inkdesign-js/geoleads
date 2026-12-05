// Peças reaproveitadas pelas telas: logotipo, ícones, avisos, régua de progresso e diálogos.
import { createSignal, For, onCleanup, onMount, Show, type JSX } from "solid-js";
import { erroTexto } from "./api";

/** Traços dos ícones do canvas (24×24, traço 1,5). */
export const ICONES = {
  coleta: "M12 3a9 9 0 1 0 9 9M12 7a5 5 0 1 0 5 5M12 12l8-8",
  mapa: "M12 21s-7-6.5-7-11.5a7 7 0 0 1 14 0C19 14.5 12 21 12 21zM12 7.5v4",
  funil: "M3 4h18l-7 8v7l-4 2v-9z",
  agenda: "M3 5h18v16H3zM3 10h18M8 3v4M16 3v4",
  projetos: "M3 6h7l2 2h9v11H3zM3 11h18",
  base: "M4 6c0-1.7 3.6-3 8-3s8 1.3 8 3-3.6 3-8 3-8-1.3-8-3zM4 6v12c0 1.7 3.6 3 8 3s8-1.3 8-3V6M4 12c0 1.7 3.6 3 8 3s8-1.3 8-3",
  automacoes: "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM12 7v5l3 2",
  resultados: "M4 20V10M10 20V4M16 20v-7M22 20H2",
  configuracoes: "M4 7h9M17 7h3M4 17h3M11 17h9M15 5v4M9 15v4",
  area: "M3 7V3h4M17 3h4v4M21 17v4h-4M7 21H3v-4M12 9v6M9 12h6",
  iniciar: "M7 4l13 8-13 8z",
  pausar: "M7 4v16M17 4v16",
  exportar: "M12 3v12M7 10l5 5 5-5M4 21h16",
  email: "M3 5h18v14H3zM3 5l9 7 9-7",
  telefone: "M5 3h4l2 5-3 2a12 12 0 0 0 6 6l2-3 5 2v4a1 1 0 0 1-1 1C10 20 4 14 4 4a1 1 0 0 1 1-1z",
  site: "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM3 12h18M12 3c3 3 3 15 0 18M12 3c-3 3-3 15 0 18",
  avaliacao: "M12 3l2.6 5.8 6.4.6-4.8 4.3 1.4 6.3L12 16.8 6.4 20l1.4-6.3L3 9.4l6.4-.6z",
  filtro: "M3 5h18M6 12h12M10 19h4",
  enriquecer: "M12 3v4M12 17v4M3 12h4M17 12h4M6 6l2.5 2.5M15.5 15.5L18 18M18 6l-2.5 2.5M8.5 15.5L6 18",
  empresa: "M4 21V4h10v17M14 9h6v12M2 21h20M8 8h2M8 12h2M8 16h2",
  camadas: "M12 3l9 5-9 5-9-5zM3 13l9 5 9-5",
  ritmo: "M3 12h4l3-8 4 16 3-8h4",
  copiar: "M8 8h13v13H8zM16 8V3H3v13h5",
  lixeira: "M4 7h16M6 7l1 14h10l1-14M9 7V3h6v4",
  navegador: "M3 4h18v16H3zM3 9h18M6 6.5h1",
  comandos: "M4 4h16v16H4zM8 9l3 3-3 3M13 15h3",
  whatsapp: "M4 20l1.3-4A8 8 0 1 1 8 18.7z",
  busca: "M11 4a7 7 0 1 0 0 14 7 7 0 0 0 0-14zM20 20l-4-4",
  recolher: "M4 4h16v16H4zM9 4v16M15 10l-2 2 2 2",
  acima: "M6 15l6-6 6 6",
  abaixo: "M6 9l6 6 6-6",
  fechar: "M6 6l12 12M18 6L6 18",
  mais: "M12 5v14M5 12h14",
  ia: "M12 3l1.8 4.7L18.5 9.5l-4.7 1.8L12 16l-1.8-4.7L5.5 9.5l4.7-1.8zM18 15l.9 2.1L21 18l-2.1.9L18 21l-.9-2.1L15 18l2.1-.9z",
} as const;
export type NomeIcone = keyof typeof ICONES;

export function Icone(props: { nome: NomeIcone; tamanho?: number; classe?: string; traco?: number; estilo?: JSX.CSSProperties }) {
  return (
    <svg
      class={props.classe}
      style={{ flex: "0 0 auto", ...props.estilo }}
      width={props.tamanho ?? 16}
      height={props.tamanho ?? 16}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      stroke-width={props.traco ?? 1.5}
      stroke-linejoin="round"
      stroke-linecap="round"
      aria-hidden="true"
    >
      <path d={ICONES[props.nome]} />
    </svg>
  );
}

/** Logo A, "pino de curvas": contorno do pino, uma curva de nível e o ponto vermelho. */
export function Pino(props: { tamanho?: number; simples?: boolean; cor?: string }) {
  const cor = () => props.cor ?? "var(--tinta)";
  return (
    <svg width={props.tamanho ?? 24} height={props.tamanho ?? 24} viewBox="0 0 64 64" fill="none" style={{ flex: "0 0 auto" }} aria-hidden="true">
      <Show
        when={!props.simples}
        fallback={
          <>
            <path d="M32 5C20.5 5 12 13.8 12 24.8 12 39.5 32 59 32 59s20-19.5 20-34.2C52 13.8 43.5 5 32 5z" stroke={cor()} stroke-width="4" />
            <circle cx="32" cy="25" r="7" fill="var(--marcador)" />
          </>
        }
      >
        <path d="M32 5C20.5 5 12 13.8 12 24.8 12 39.5 32 59 32 59s20-19.5 20-34.2C52 13.8 43.5 5 32 5z" stroke={cor()} stroke-width="2.4" />
        <path d="M32 13c-6.9 0-12 5.3-12 12 0 8.6 12 20.5 12 20.5S44 33.6 44 25c0-6.7-5.1-12-12-12z" stroke={cor()} stroke-width="2" />
        <circle cx="32" cy="25" r="4.6" fill="var(--marcador)" />
      </Show>
    </svg>
  );
}

export function Marca(props: { tamanho?: number }) {
  const t = () => props.tamanho ?? 17;
  return (
    <span class="sb-nome" style={{ display: "inline-flex", "align-items": "baseline", gap: "2px" }}>
      <span style={{ font: `600 ${t()}px var(--sans)`, "letter-spacing": "-0.04em" }}>GeoLeads</span>
      <span style={{ font: `italic 400 ${t()}px var(--serif)`, color: "var(--marcador)" }}>Pro</span>
    </span>
  );
}

/* ---------- Avisos ---------- */
type Aviso = { id: number; titulo: string; texto?: string; erro: boolean; acao?: { rotulo: string; fazer: () => void } };
const [avisos, setAvisos] = createSignal<Aviso[]>([]);
let proximo = 1;

/** Aviso no canto da tela; some sozinho. */
export function avisar(titulo: string, erro = false, extra?: { texto?: string; acao?: Aviso["acao"] }) {
  const id = proximo++;
  setAvisos((a) => [...a.slice(-2), { id, titulo, erro, ...extra }]);
  window.setTimeout(() => setAvisos((a) => a.filter((x) => x.id !== id)), erro ? 8000 : 4500);
}

/** Roda uma ação e mostra o erro, se houver. */
export async function tentar<T>(acao: () => Promise<T>): Promise<T | undefined> {
  try {
    return await acao();
  } catch (e) {
    avisar(erroTexto(e), true);
    return undefined;
  }
}

export function Avisos() {
  return (
    <div class="avisos" aria-live="polite">
      <For each={avisos()}>
        {(a) => (
          <div class="aviso" classList={{ erro: a.erro }} role="status">
            <span class="ponto" />
            <div class="cresce">
              <div>{a.titulo}</div>
              <Show when={a.texto}><div class="sub">{a.texto}</div></Show>
            </div>
            <Show when={a.acao}>{(x) => <a onClick={x().fazer}>{x().rotulo}</a>}</Show>
          </div>
        )}
      </For>
    </div>
  );
}

/** Régua de escala: 10 segmentos; os completos em tinta, o atual em vermelho. */
export function Regua(props: { pct: number; marcas?: boolean }) {
  const p = () => Math.max(0, Math.min(100, props.pct));
  return (
    <div>
      <div class="regua" role="progressbar" aria-valuenow={Math.round(p())} aria-valuemin="0" aria-valuemax="100">
        <For each={Array.from({ length: 10 }, (_, i) => i)}>
          {(i) => {
            const enchido = () => Math.max(0, Math.min(10, p() - i * 10)) * 10;
            return (
              <div classList={{ atual: enchido() > 0 && enchido() < 100 }}>
                <i style={{ width: `${enchido()}%` }} />
              </div>
            );
          }}
        </For>
      </div>
      <Show when={props.marcas !== false}>
        <div class="regua-marcas"><span>0</span><span>25</span><span>50</span><span>75</span><span>100</span></div>
      </Show>
    </div>
  );
}

/** Diálogo modal: fecha com Esc ou clicando fora. */
export function Dialogo(props: { fechar: () => void; children: JSX.Element; largura?: number; rotulo: string }) {
  const tecla = (e: KeyboardEvent) => e.key === "Escape" && props.fechar();
  onMount(() => window.addEventListener("keydown", tecla));
  onCleanup(() => window.removeEventListener("keydown", tecla));
  return (
    <div class="veu" onClick={(e) => e.target === e.currentTarget && props.fechar()}>
      <section class="dialogo" role="dialog" aria-modal="true" aria-label={props.rotulo} style={props.largura ? { width: `min(${props.largura}px, calc(100vw - 32px))` } : undefined}>
        {props.children}
      </section>
    </div>
  );
}

const [confirmacao, setConfirmacao] = createSignal<{ titulo: string; texto: string; sim: string; fazer: () => void } | null>(null);

/** Pede confirmação antes de uma ação que apaga ou move algo. */
export function confirmar(titulo: string, texto: string, sim: string, fazer: () => void) {
  setConfirmacao({ titulo, texto, sim, fazer });
}

export function Confirmacao() {
  return (
    <Show when={confirmacao()}>
      {(c) => (
        <Dialogo fechar={() => setConfirmacao(null)} rotulo={c().titulo} largura={440}>
          <div style={{ display: "flex", gap: "14px" }}>
            <span style={{ width: "38px", height: "38px", "border-radius": "50%", background: "var(--marcador-claro)", color: "var(--marcador)", display: "inline-flex", "align-items": "center", "justify-content": "center", flex: "0 0 auto" }}>
              <Icone nome="lixeira" tamanho={18} />
            </span>
            <div>
              <div style={{ font: "400 24px/1.1 var(--serif)" }}>{c().titulo}</div>
              <p class="sub" style={{ margin: "6px 0 0", "font-size": "13px" }}>{c().texto}</p>
            </div>
          </div>
          <div class="rodape">
            <button class="bt" onClick={() => setConfirmacao(null)}>Manter</button>
            <button class="bt vermelho" onClick={() => { c().fazer(); setConfirmacao(null); }}>{c().sim}</button>
          </div>
        </Dialogo>
      )}
    </Show>
  );
}

/** Fundo de mapa desenhado (ruas e curvas de nível), para áreas sem imagem. */
export function FundoMapa(props: { classe?: string }) {
  return (
    <svg class={props.classe ?? "fundo"} viewBox="0 0 240 206" preserveAspectRatio="xMidYMid slice" fill="none" aria-hidden="true">
      <g stroke="var(--tinta)" stroke-opacity=".07">
        <path d="M-10 40C40 20 90 60 140 40S220 10 260 30" />
        <path d="M-10 80C40 60 90 100 140 80S220 50 260 70" />
        <path d="M-10 120C40 100 90 140 140 120S220 90 260 110" />
        <path d="M-10 160C40 140 90 180 140 160S220 130 260 150" />
      </g>
      <path d="M0 130L240 90M90 0L120 206" stroke="#fff" stroke-width="7" />
      <path d="M0 50L240 70M190 0L170 206M0 180L240 170" stroke="#fff" stroke-width="3" />
    </svg>
  );
}

/** Copia para a área de transferência e avisa. */
export function copiar(texto: string) {
  navigator.clipboard.writeText(texto).then(
    () => avisar("Copiado", false, { texto }),
    () => avisar("Não foi possível copiar.", true),
  );
}

const ROTA = "M8 78C60 78 70 20 130 26S200 80 250 64 320 14 344 18";

/** Progresso em rota (canvas "Progresso"): o pino percorre o caminho entre os locais buscados. */
export function Rota(props: { pct: number; rotulo?: string }) {
  const p = () => Math.max(0, Math.min(100, props.pct));
  return (
    <div class="rota" role="progressbar" aria-valuenow={Math.round(p())} aria-valuemin="0" aria-valuemax="100" aria-label={props.rotulo ?? "Progresso da busca"}>
      <svg width="352" height="96" viewBox="0 0 352 96" fill="none" aria-hidden="true">
        <path d={ROTA} stroke="rgba(25,24,22,.2)" stroke-width="2" stroke-dasharray="3 5" pathLength="100" />
        <path d={ROTA} stroke="#191816" stroke-width="2.5" stroke-linecap="round" pathLength="100" stroke-dasharray="100" stroke-dashoffset={100 - p()} style={{ transition: "stroke-dashoffset .6s ease" }} />
        <circle cx="8" cy="78" r="4" fill="#191816" />
        <circle cx="344" cy="18" r="5" fill="none" stroke="#191816" stroke-width="1.5" />
      </svg>
      <svg class="rota-pino" style={{ "offset-path": `path('${ROTA}')`, "offset-distance": `${p()}%` }} width="18" height="24" viewBox="0 0 24 32" aria-hidden="true">
        <path d="M12 31s10-9.6 10-17.5A10 10 0 0 0 2 13.5C2 21.4 12 31 12 31z" fill="#C8381F" />
        <circle cx="12" cy="13" r="3.6" fill="#FFFFFF" />
      </svg>
    </div>
  );
}
