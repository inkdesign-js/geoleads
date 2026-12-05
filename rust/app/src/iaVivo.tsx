import { Show } from "solid-js";
import { ia } from "./estado";

/** Nome curto do modelo ("d1-2B" de "d1-2B-Q4_K_M"). */
const curto = (m: string | null) => (m ? m.replace(/-Q\d.*$/i, "") : "");

/**
 * Etiqueta do lead na lista: "IA avaliando…" piscando enquanto a IA lê o lead, depois
 * "IA · 80" (ou "Regras · 60" quando a IA local não estava disponível).
 */
export function EtiquetaIa(props: { lead: number | null | undefined }) {
  const r = () => (props.lead != null ? ia.porLead[props.lead] : undefined);
  return (
    <Show when={r()}>
      {(v) => (
        <Show
          when={v().fase === "avaliado"}
          fallback={
            <span class="etiqueta-ia lendo" aria-live="polite">
              <span class="ponto tick" />IA avaliando…
            </span>
          }
        >
          <span
            class="etiqueta-ia"
            classList={{ regras: v().modelo === "regras", descartar: !!v().descartar }}
            title={v().modelo === "regras" ? "Avaliado pelas regras simples" : `Avaliado pela IA local (${curto(v().modelo)})${v().descartar ? ` · sugere descartar: ${v().descartar}` : ""}`}
          >
            {v().modelo === "regras" ? "Regras" : "IA"}
            {v().score != null ? ` · ${v().score}` : ""}
          </span>
        </Show>
      )}
    </Show>
  );
}

/** Cartão "IA local": quantos já foram avaliados, qual está sendo lido agora e o modelo. */
export function CartaoIa() {
  const pct = () => (ia.total ? (ia.feitos / ia.total) * 100 : 0);
  return (
    <Show when={ia.total > 0}>
      <div class="quadro cartao-ia" aria-live="polite">
        <div class="flex" style={{ "justify-content": "space-between", "align-items": "baseline" }}>
          <span class="rot-3">IA LOCAL</span>
          <span class="mono" style={{ "font-size": "11px", color: "var(--texto-3)" }}>{ia.modelo === "regras" ? "regras simples" : curto(ia.modelo) || "d1-2B"}</span>
        </div>
        <div class="flex" style={{ "justify-content": "space-between", "align-items": "baseline" }}>
          <span>{ia.ativo ? "Avaliando os leads" : "Leads avaliados"}</span>
          <span class="mono">{ia.feitos} / {ia.total}</span>
        </div>
        <div class="barra"><i class="encher" style={{ width: `${pct()}%`, background: "var(--mata)" }} /></div>
        <Show when={ia.ativo && ia.atual}>
          <span class="sub flex" style={{ gap: "6px" }}>
            <span class="ponto tick" style={{ color: "var(--marcador)" }} />Lendo {ia.atual}
          </span>
        </Show>
      </div>
    </Show>
  );
}
