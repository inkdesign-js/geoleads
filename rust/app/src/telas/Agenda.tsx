import { createMemo, createResource, createSignal, For, onCleanup, Show } from "solid-js";
import { save } from "@tauri-apps/plugin-dialog";
import { openUrl } from "@tauri-apps/plugin-opener";
import { api, fmt, RESULTADOS, type Evento } from "../api";
import { ir, mudou, versao } from "../estado";
import { avisar, Icone, tentar } from "../ui";
import Agendar from "./Agendar";

const DIA = 86_400_000;
const H0 = 8;
const H1 = 18;
const PX = 60;
const NOMES = ["seg", "ter", "qua", "qui", "sex"];
const BRT = 3 * 3_600_000;

/** Segunda-feira 00:00 (Brasília) da semana de `ms`. */
function segunda(ms: number) {
  const local = new Date(ms - BRT);
  const dow = (local.getUTCDay() + 6) % 7;
  return Date.UTC(local.getUTCFullYear(), local.getUTCMonth(), local.getUTCDate()) - dow * DIA + BRT;
}
/** Minutos desde 00:00 em Brasília. */
const minutoDoDia = (ms: number) => { const d = new Date(ms - BRT); return d.getUTCHours() * 60 + d.getUTCMinutes(); };
const classe = (e: Evento) => (e.outcome ? "feito" : e.kind === "reuniao" || e.kind === "visita" ? "reuniao" : e.kind === "video" ? "video" : "");

export default function Agenda() {
  const [semana, setSemana] = createSignal(segunda(Date.now()));
  const [modo, setModo] = createSignal<"dia" | "semana" | "lista">("semana");
  const [eventos, { refetch }] = createResource(() => [semana(), versao()] as const, ([s]) => api.agenda(s, s + 7 * DIA));
  const [hojeEv, { refetch: refetchHoje }] = createResource(versao, () => { const s = segunda(Date.now()); return api.agenda(s, s + 7 * DIA); });
  const [agendando, setAgendando] = createSignal(false);
  const [roteiro, setRoteiro] = createSignal<string | null>(null);
  const [agora, setAgora] = createSignal(Date.now());
  const t = window.setInterval(() => setAgora(Date.now()), 60_000);
  onCleanup(() => clearInterval(t));

  const hojeIdx = () => (segunda(agora()) === semana() ? Math.floor((agora() - semana()) / DIA) : -1);
  const dias = createMemo(() =>
    NOMES.map((nome, i) => {
      const ini = semana() + i * DIA;
      const d = new Date(ini - BRT + 12 * 3_600_000);
      return { nome, ini, num: d.getUTCDate(), eventos: (eventos() ?? []).filter((e) => e.starts_at >= ini && e.starts_at < ini + DIA) };
    }),
  );
  const visiveis = () => (modo() === "dia" && hojeIdx() >= 0 ? [dias()[Math.min(4, hojeIdx())]] : dias());
  const pendentes = createMemo(() => (hojeEv() ?? []).filter((e) => !e.outcome).sort((a, b) => a.starts_at - b.starts_at));
  const proxima = createMemo(() => pendentes().find((e) => e.kind === "ligacao" && e.starts_at > agora() - 2 * 3_600_000) ?? pendentes()[0]);
  const [lead] = createResource(() => proxima()?.lead_id ?? null, (id) => (id != null ? api.lead(id) : Promise.resolve(null)));
  const doDia = createMemo(() => {
    const ini = segunda(agora()) + Math.max(0, hojeIdx()) * DIA;
    return (hojeEv() ?? []).filter((e) => e.starts_at >= ini && e.starts_at < ini + DIA).sort((a, b) => a.starts_at - b.starts_at);
  });
  const conta = (f: (e: Evento) => boolean) => (eventos() ?? []).filter(f).length;
  const periodo = () => {
    const a = new Date(semana() - BRT + 12 * 3_600_000), b = new Date(semana() + 4 * DIA - BRT + 12 * 3_600_000);
    const m = (d: Date) => d.toLocaleDateString("pt-BR", { month: "short", timeZone: "UTC" }).replace(".", "").toUpperCase();
    return `${a.getUTCDate()} ${m(a)} – ${b.getUTCDate()} ${m(b)}`;
  };

  async function planejar() {
    const r = await tentar(() => api.planejarLigacoes(null, 5));
    if (r) avisar(r.length ? `${r.length} ligações marcadas` : "Nenhum lead novo com telefone para encaixar", false, { texto: r.length ? "Nos horários em que cada empresa abre." : undefined });
    mudou();
  }
  async function exportar() {
    const caminho = await save({ defaultPath: "agenda-geoleads.ics", filters: [{ name: "Calendário", extensions: ["ics"] }] });
    if (!caminho) return;
    const n = await tentar(() => api.exportarAgenda(caminho));
    if (n != null) avisar(`${n} compromissos exportados`, false, { texto: "Abra o arquivo no Google Agenda ou no Outlook." });
  }
  async function resultado(e: Evento, r: string) {
    const passo = await tentar(() => api.registrarResultado(e.id, r, null));
    if (passo) avisar("Registrado", false, { texto: passo.note || r });
    setRoteiro(null);
    mudou();
    refetch();
    refetchHoje();
  }
  async function gerarRoteiro() {
    const id = proxima()?.lead_id;
    if (id == null) return;
    const r = await tentar(() => api.rascunho(id, "CallScript"));
    if (r) setRoteiro(r.text);
  }
  const abrir = (e: Evento) => e.lead_id != null && ir("lead", { id: e.lead_id, lista: [], origem: "AGENDA" });

  return (
    <div class="pagina">
      <div class="topo">
        <div>
          <div class="migalha">{periodo()} · {conta((e) => e.kind === "ligacao")} LIGAÇÕES · {conta((e) => e.kind !== "ligacao")} REUNIÕES</div>
          <h1>Agenda</h1>
        </div>
        <div class="cresce" />
        <div class="flex" style={{ gap: "4px" }}>
          <button class="ic" aria-label="Semana anterior" onClick={() => setSemana(semana() - 7 * DIA)}><span>‹</span></button>
          <button class="bt peq" onClick={() => setSemana(segunda(Date.now()))}>Hoje</button>
          <button class="ic" aria-label="Próxima semana" onClick={() => setSemana(semana() + 7 * DIA)}><span>›</span></button>
        </div>
        <div class="radios alto" role="radiogroup" aria-label="Visualização">
          <For each={[["dia", "Dia"], ["semana", "Semana"], ["lista", "Lista"]] as const}>{([v, n]) => <button role="radio" aria-checked={modo() === v} onClick={() => setModo(v)}>{n}</button>}</For>
        </div>
        <button class="bt alto" onClick={planejar} title="Encaixa ligações para leads novos com telefone">Planejar ligações</button>
        <button class="bt alto" onClick={exportar}><Icone nome="exportar" tamanho={14} />.ics</button>
        <button class="bt vermelho alto" onClick={() => setAgendando(true)}><Icone nome="mais" tamanho={14} traco={2} />Agendar</button>
      </div>

      <div class="flex" style={{ gap: "28px", "align-items": "flex-start", "flex-wrap": "wrap" }}>
        <section style={{ flex: "999 1 600px", "min-width": 0 }}>
          <Show
            when={modo() !== "lista"}
            fallback={
              <table class="tabela">
                <thead><tr><th>Quando</th><th>Compromisso</th><th>Tipo</th><th>Resultado</th></tr></thead>
                <tbody>
                  <For each={(eventos() ?? []).slice().sort((a, b) => a.starts_at - b.starts_at)} fallback={<tr><td colSpan={4} class="vazio">Nada marcado nesta semana.</td></tr>}>
                    {(e) => (
                      <tr class="clica" onClick={() => abrir(e)}>
                        <td class="mono" style={{ "font-size": "12px" }}>{fmt.dataHora(e.starts_at)}</td>
                        <td class="nome">{e.title}</td>
                        <td class="sub">{e.kind}</td>
                        <td class="sub">{e.outcome ?? "—"}</td>
                      </tr>
                    )}
                  </For>
                </tbody>
              </table>
            }
          >
            <div class="semana" style={{ "grid-template-columns": `52px repeat(${visiveis().length}, minmax(0, 1fr))` }}>
              <div class="cab" />
              <For each={visiveis()}>
                {(d) => <div class="cab" classList={{ hoje: dias().indexOf(d) === hojeIdx() }}><span class="sub">{d.nome}</span><b>{d.num}</b></div>}
              </For>
              <div class="horas" style={{ height: `${(H1 - H0) * PX}px` }}>
                <For each={Array.from({ length: H1 - H0 + 1 }, (_, i) => H0 + i)}>{(h) => <span style={{ top: `${(h - H0) * PX}px` }}>{String(h).padStart(2, "0")}h</span>}</For>
              </div>
              <For each={visiveis()}>
                {(d) => {
                  const hoje = () => dias().indexOf(d) === hojeIdx();
                  return (
                    <div class="dia" classList={{ hoje: hoje() }} style={{ height: `${(H1 - H0) * PX}px` }}>
                      <Show when={hoje() && minutoDoDia(agora()) >= H0 * 60 && minutoDoDia(agora()) <= H1 * 60}>
                        <div class="agora" style={{ top: `${((minutoDoDia(agora()) - H0 * 60) / 60) * PX}px` }} />
                      </Show>
                      <For each={d.eventos}>
                        {(e) => {
                          const ini = Math.max(H0 * 60, minutoDoDia(e.starts_at));
                          const dur = Math.max(22, ((e.ends_at - e.starts_at) / 60000 / 60) * PX);
                          return (
                            <div class={`ev ${classe(e)}${dur < 44 ? " curto" : ""}`} style={{ top: `${((ini - H0 * 60) / 60) * PX}px`, height: `${dur}px` }} onClick={() => abrir(e)} title={e.title}>
                              <span class="mono">{fmt.hora(e.starts_at)}</span>{e.title}
                            </div>
                          );
                        }}
                      </For>
                    </div>
                  );
                }}
              </For>
            </div>
          </Show>
        </section>

        <aside style={{ flex: "1 1 280px", "max-width": "330px", display: "flex", "flex-direction": "column", gap: "22px" }}>
          <div class="escuro-card">
            <span class="rot-3">PRÓXIMA LIGAÇÃO</span>
            <Show when={proxima()} fallback={<><span style={{ font: "400 24px/1.15 var(--serif)" }}>Nenhuma ligação pendente.</span><button class="bt vermelho" style={{ "align-self": "flex-start" }} onClick={planejar}>Planejar ligações</button></>}>
              {(e) => (
                <>
                  <div class="flex" style={{ "align-items": "flex-start" }}>
                    <span style={{ font: "400 26px/1.1 var(--serif)", flex: 1 }}>{lead()?.lead.name ?? e().title}</span>
                    <span class="tick" style={{ width: "34px", height: "34px", "border-radius": "50%", background: "var(--marcador)", display: "inline-flex", "align-items": "center", "justify-content": "center", color: "#fff" }}><Icone nome="telefone" tamanho={16} /></span>
                  </div>
                  <span style={{ "font-size": "12px", color: "var(--no-escuro)" }}>{fmt.dataHora(e().starts_at)}{lead()?.lead.category ? ` · ${lead()!.lead.category}` : ""}</span>
                  <Show when={lead()?.lead.phone}><span class="mono" style={{ "font-size": "18px" }}>{lead()!.lead.phone}</span></Show>
                  <span class="rot-3" style={{ "margin-top": "6px" }}>ROTEIRO</span>
                  <Show when={roteiro()} fallback={<a style={{ color: "#F2A493", "font-size": "13px" }} onClick={gerarRoteiro}>Escrever roteiro com a IA</a>}>
                    <p style={{ margin: 0, "font-size": "13px", "line-height": 1.5, color: "#E7E2D8", "white-space": "pre-wrap", "max-height": "160px", overflow: "auto" }}>{roteiro()}</p>
                  </Show>
                  <div class="flex" style={{ "margin-top": "4px" }}>
                    <button class="bt vermelho" disabled={!lead()?.lead.phone} onClick={() => openUrl(`tel:${lead()!.lead.phone!.replace(/[^\d+]/g, "")}`)}>Ligar agora</button>
                    <button class="bt" style={{ color: "var(--papel)", "border-color": "rgba(245,243,238,.25)" }} onClick={() => abrir(e())}>Ficha</button>
                  </div>
                  <span class="rot-3" style={{ "margin-top": "6px" }}>COMO FOI?</span>
                  <div class="flex" style={{ "flex-wrap": "wrap", gap: "6px" }}>
                    <For each={RESULTADOS}>{(r) => <button class="chip" style={{ color: "var(--papel)", "border-color": "rgba(245,243,238,.25)" }} onClick={() => resultado(e(), r)}>{r}</button>}</For>
                  </div>
                </>
              )}
            </Show>
          </div>
          <div>
            <div class="secao-topo"><h2 class="h">Hoje</h2><span class="rot">{doDia().length} COMPROMISSOS</span></div>
            <ul class="linha-tempo">
              <For each={doDia()} fallback={<li><span /><span /><span class="sub">Dia livre.</span></li>}>
                {(e) => (
                  <li style={{ cursor: "pointer", opacity: e.outcome ? 0.55 : 1 }} onClick={() => abrir(e)}>
                    <span class="mono">{fmt.hora(e.starts_at)}</span>
                    <span class="ponto" style={{ color: e.outcome ? "var(--texto-3)" : e.kind === "ligacao" ? "var(--tinta)" : e.kind === "video" ? "var(--rio)" : "var(--mata)" }} />
                    <span style={{ "text-decoration": e.outcome ? "line-through" : "none" }}>{e.title}</span>
                  </li>
                )}
              </For>
            </ul>
          </div>
        </aside>
      </div>
      <Show when={agendando()}><Agendar fechar={() => setAgendando(false)} feito={() => { refetch(); refetchHoje(); }} /></Show>
    </div>
  );
}
