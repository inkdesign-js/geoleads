import { createMemo, createResource, createSignal, For, Show } from "solid-js";
import { api, COLUNAS, fmt } from "../api";
import { ir, versao } from "../estado";
import { Icone } from "../ui";

const DIA = 86_400_000;
const BRT = 3 * 3_600_000;
const MESES = ["JANEIRO", "FEVEREIRO", "MARÇO", "ABRIL", "MAIO", "JUNHO", "JULHO", "AGOSTO", "SETEMBRO", "OUTUBRO", "NOVEMBRO", "DEZEMBRO"];
const FAIXAS = [8, 10, 12, 14, 16, 18];
const SEM_RESPOSTA = ["não atendeu", "número errado"];
/** Leads que chegaram a cada etapa desde `ini` (o histórico grava "antiga → nova"). */
export const SQL_ETAPAS = (ini: number) =>
  `SELECT substr(body, instr(body, '→ ') + 2) AS etapa, COUNT(DISTINCT lead_id) FROM activities WHERE kind = 'etapa' AND instr(body, '→ ') > 0 AND created_at >= ${ini} GROUP BY etapa`;
/** Ligações com resultado (no máximo 500 linhas: as mais recentes). */
export const SQL_LIGACOES = "SELECT starts_at, outcome FROM events WHERE kind = 'ligacao' AND outcome IS NOT NULL ORDER BY starts_at DESC";

/** Início do período (Brasília), o total de dias e quantos já passaram. */
function periodo(tipo: "semana" | "mes" | "trimestre") {
  const agora = new Date(Date.now() - BRT);
  const y = agora.getUTCFullYear(), m = agora.getUTCMonth(), d = agora.getUTCDate();
  if (tipo === "semana") {
    const dow = (agora.getUTCDay() + 6) % 7;
    return { ini: Date.UTC(y, m, d - dow) + BRT, dias: 7, passados: dow + 1 };
  }
  if (tipo === "trimestre") {
    const m0 = m - (m % 3);
    const ini = Date.UTC(y, m0, 1);
    return { ini: ini + BRT, dias: Math.round((Date.UTC(y, m0 + 3, 1) - ini) / DIA), passados: Math.floor((Date.UTC(y, m, d) - ini) / DIA) + 1 };
  }
  return { ini: Date.UTC(y, m, 1) + BRT, dias: new Date(Date.UTC(y, m + 1, 0)).getUTCDate(), passados: d };
}

export default function Resultados() {
  const [tipo, setTipo] = createSignal<"semana" | "mes" | "trimestre">("mes");
  const [config] = createResource(versao, () => api.config());
  const [leads] = createResource(versao, () => api.leads(null, ""));
  const p = createMemo(() => periodo(tipo()));
  // Mudanças de etapa e ligações do período vêm do histórico (consulta só de leitura).
  const [etapas] = createResource(() => [p().ini, versao()] as const, ([ini]) =>
    api.consultar(SQL_ETAPAS(Number(ini))).catch(() => null),
  );
  const [ligacoes] = createResource(versao, () =>
    api.consultar(SQL_LIGACOES).catch(() => null),
  );

  const movidos = (etapa: string) => Number(etapas()?.linhas.find((r) => r[0] === etapa)?.[1] ?? 0);
  const todos = () => leads() ?? [];
  const naEtapa = (e: string) => todos().filter((l) => l.stage === e).length;
  const ticket = () => config()?.ticket_medio ?? 1200;
  const multiplicador = () => (tipo() === "semana" ? 0.25 : tipo() === "trimestre" ? 3 : 1);
  const metas = createMemo(() => {
    const m = config()?.metas ?? { leads: 1000, contatos: 300, reunioes: 30, clientes: 10 };
    const k = multiplicador();
    return [
      { n: "Leads", v: todos().filter((l) => l.created_at >= p().ini).length, meta: Math.round(m.leads * k) },
      { n: "Contatos", v: movidos("contatado"), meta: Math.round(m.contatos * k) },
      { n: "Reuniões", v: movidos("reuniao"), meta: Math.round(m.reunioes * k) },
      { n: "Clientes", v: movidos("cliente"), meta: Math.max(1, Math.round(m.clientes * k)) },
    ];
  });
  const esperado = () => (p().passados / p().dias) * 100;
  // Quantos chegaram a cada etapa (a etapa ou alguma depois dela).
  const funil = createMemo(() => {
    const ordem = COLUNAS.map((c) => c.etapa);
    return COLUNAS.map((c, i) => ({ ...c, v: todos().filter((l) => ordem.indexOf(l.stage) >= i).length }));
  });
  const segmentos = createMemo(() => {
    const m = new Map<string, { abordados: number; responderam: number; clientes: number }>();
    for (const l of todos()) {
      if (!l.category || l.stage === "novo" || l.stage === "descartado") continue;
      const s = m.get(l.category) ?? { abordados: 0, responderam: 0, clientes: 0 };
      s.abordados++;
      if (["respondeu", "reuniao", "cliente"].includes(l.stage)) s.responderam++;
      if (l.stage === "cliente") s.clientes++;
      m.set(l.category, s);
    }
    return [...m.entries()].map(([n, s]) => ({ n, ...s, taxa: s.responderam / s.abordados })).sort((a, b) => b.taxa - a.taxa || b.abordados - a.abordados).slice(0, 6);
  });
  const calor = createMemo(() => {
    const c: { t: number; a: number }[][] = FAIXAS.map(() => [0, 1, 2, 3, 4].map(() => ({ t: 0, a: 0 })));
    for (const [ms, outcome] of (ligacoes()?.linhas ?? []) as [number, string][]) {
      const d = new Date(ms - BRT);
      const dia = (d.getUTCDay() + 6) % 7;
      const f = FAIXAS.findIndex((h, i) => d.getUTCHours() >= h && d.getUTCHours() < (FAIXAS[i + 1] ?? 24));
      if (dia > 4 || f < 0) continue;
      c[f][dia].t++;
      if (!SEM_RESPOSTA.includes(outcome)) c[f][dia].a++;
    }
    return c;
  });
  const melhor = createMemo(() => {
    let b: { f: number; d: number; r: number } | null = null;
    calor().forEach((row, f) => row.forEach((x, d) => { if (x.t >= 3 && (!b || x.a / x.t > b.r)) b = { f, d, r: x.a / x.t }; }));
    return b as { f: number; d: number; r: number } | null;
  });
  const titulo = () => {
    const a = new Date(Date.now() - BRT);
    return tipo() === "mes" ? `${MESES[a.getUTCMonth()]} · DIA ${a.getUTCDate()} DE ${p().dias}` : tipo() === "semana" ? `ESTA SEMANA · DIA ${p().passados} DE 7` : `TRIMESTRE · DIA ${p().passados} DE ${p().dias}`;
  };

  return (
    <div class="pagina">
      <div class="topo">
        <div><div class="migalha">{titulo()}</div><h1>Resultados</h1></div>
        <div class="cresce" />
        <div class="radios alto" role="radiogroup" aria-label="Período">
          <For each={[["semana", "Semana"], ["mes", "Mês"], ["trimestre", "Trimestre"]] as const}>{([v, n]) => <button role="radio" aria-checked={tipo() === v} onClick={() => setTipo(v)}>{n}</button>}</For>
        </div>
        <button class="bt alto" onClick={() => window.print()}><Icone nome="exportar" tamanho={14} />Relatório em PDF</button>
      </div>

      <section style={{ display: "grid", "grid-template-columns": "minmax(0, 1fr) minmax(0, 1fr)", gap: "48px", "align-items": "start" }}>
        <div style={{ display: "flex", "flex-direction": "column", gap: "12px" }}>
          <span class="sub" style={{ "font-size": "14px" }}>Em negociação agora</span>
          <span style={{ font: "400 112px/0.9 var(--serif)", "letter-spacing": "-0.03em" }}>
            {fmt.reais(naEtapa("reuniao") * ticket()).replace(/ mil$/, "")}
            <Show when={naEtapa("reuniao") * ticket() >= 1000}><span style={{ "font-size": "48px", color: "var(--texto-2)" }}> mil</span></Show>
          </span>
          <p style={{ margin: 0, color: "var(--texto-2)", "font-size": "14px", "line-height": 1.6, "max-width": "460px" }}>
            {naEtapa("reuniao")} {naEtapa("reuniao") === 1 ? "lead em reunião" : "leads em reunião"} × ticket médio de {fmt.reais(ticket())}, que você define em <a onClick={() => ir("configuracoes")}>Configurações</a>.
            Clientes no período: <b style={{ color: "var(--tinta)" }}>{fmt.reais(movidos("cliente") * ticket())}</b> em {movidos("cliente")} {movidos("cliente") === 1 ? "cliente" : "clientes"}.
          </p>
        </div>
        <div style={{ display: "flex", "flex-direction": "column", gap: "6px" }}>
          <div class="flex" style={{ "justify-content": "space-between", "align-items": "baseline" }}><h2 class="h">Metas {tipo() === "mes" ? "do mês" : tipo() === "semana" ? "da semana" : "do trimestre"}</h2><a style={{ "font-size": "13px" }} onClick={() => ir("configuracoes")}>Editar metas</a></div>
          <div class="metas">
            <For each={metas()}>
              {(g) => (
                <div>
                  <span>{g.n}</span>
                  <div class="barra"><i class="encher" style={{ width: `${Math.min(100, (g.v / Math.max(1, g.meta)) * 100)}%`, background: g.v / Math.max(1, g.meta) * 100 >= esperado() ? "var(--mata)" : "var(--tinta)" }} /><span class="esperado" style={{ left: `${esperado()}%` }} /></div>
                  <span class="mono" style={{ "text-align": "right" }}>{fmt.num(g.v)} / {fmt.num(g.meta)}</span>
                </div>
              )}
            </For>
          </div>
          <span class="flex sub" style={{ gap: "6px" }}><span style={{ width: "2px", height: "12px", background: "var(--marcador)" }} />ritmo esperado para hoje</span>
        </div>
      </section>

      <div style={{ display: "grid", "grid-template-columns": "repeat(3, minmax(0, 1fr))", gap: "40px", "align-items": "start" }}>
        <section style={{ display: "flex", "flex-direction": "column", gap: "12px" }}>
          <h2 class="h">Do lead ao cliente</h2>
          <For each={funil()}>
            {(f, i) => (
              <div style={{ display: "flex", "flex-direction": "column", gap: "5px" }}>
                <div class="flex" style={{ "justify-content": "space-between", "font-size": "13px" }}>
                  <span>{f.nome}</span>
                  <span><span style={{ font: "400 20px var(--serif)" }}>{fmt.num(f.v)}</span> <span class="mono fraco" style={{ "font-size": "11px" }}>{i() ? fmt.pct(f.v, funil()[i() - 1].v) : ""}</span></span>
                </div>
                <div class="barra" style={{ height: "8px" }}><i class="encher" style={{ width: `${(f.v / Math.max(1, funil()[0].v)) * 100}%`, background: f.cor, "animation-delay": `${i() * 0.1}s` }} /></div>
              </div>
            )}
          </For>
        </section>
        <section style={{ display: "flex", "flex-direction": "column", gap: "4px" }}>
          <h2 class="h" style={{ "margin-bottom": "8px" }}>Onde rende mais</h2>
          <div class="rot-3" style={{ display: "grid", "grid-template-columns": "1fr 80px 60px", padding: "6px 0", "border-bottom": "1px solid var(--tinta)" }}><span>SEGMENTO</span><span>RESPOSTA</span><span style={{ "text-align": "right" }}>CLIENTES</span></div>
          <For each={segmentos()} fallback={<p class="vazio">Aparece quando houver leads abordados.</p>}>
            {(s) => (
              <div style={{ display: "grid", "grid-template-columns": "1fr 80px 60px", padding: "8px 0", "border-bottom": "1px solid var(--linha-10)", "font-size": "13px" }}>
                <span>{s.n}</span><span class="mono">{Math.round(s.taxa * 100)}%</span><span class="mono" style={{ "text-align": "right" }}>{s.clientes}</span>
              </div>
            )}
          </For>
        </section>
        <section style={{ display: "flex", "flex-direction": "column", gap: "10px" }}>
          <h2 class="h">Melhor hora para ligar</h2>
          <div class="calor">
            <span class="cab" /><For each={["seg", "ter", "qua", "qui", "sex"]}>{(d) => <span class="cab">{d}</span>}</For>
            <For each={FAIXAS}>
              {(h, f) => (
                <>
                  <span class="cab">{String(h).padStart(2, "0")}h</span>
                  <For each={calor()[f()]}>
                    {(x) => {
                      const r = x.t ? x.a / x.t : null;
                      return <span style={{ background: r == null ? "var(--linha-08)" : `rgba(47, 93, 80, ${0.12 + r * 0.8})`, color: r != null && r > 0.55 ? "#fff" : "var(--texto-2)" }} title={`${x.a} de ${x.t} atenderam`}>{r == null ? "" : `${Math.round(r * 100)}`}</span>;
                    }}
                  </For>
                </>
              )}
            </For>
          </div>
          <p class="sub" style={{ margin: 0 }}>
            Taxa de atendimento das suas ligações registradas.
            <Show when={melhor()} fallback=" Registre os resultados na Agenda para ver o padrão.">
              {(b) => ` ${["Segunda", "Terça", "Quarta", "Quinta", "Sexta"][b().d]} às ${FAIXAS[b().f]}h atende mais.`}
            </Show>
          </p>
        </section>
      </div>
    </div>
  );
}
