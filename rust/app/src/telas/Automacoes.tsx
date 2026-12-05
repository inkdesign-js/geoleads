import { createMemo, createResource, createSignal, For, Show } from "solid-js";
import { api, fmt, NOME_ETAPA, RESULTADOS, type Automacao, type Modelo } from "../api";
import { ir, mudou, versao } from "../estado";
import { avisar, confirmar, Dialogo, Icone, tentar } from "../ui";

type Json = Record<string, unknown>;
const VARIAVEIS = ["saudacao", "nome", "categoria", "bairro", "cidade", "nota", "avaliacoes", "site", "meu_nome", "minha_empresa"];
const DIAS = ["seg", "ter", "qua", "qui", "sex", "sab", "dom"];

/** Frase curta de cada condição e ação, como os tokens do canvas. */
function texto(x: unknown): string {
  if (typeof x === "string") return x === "lead_collected" ? "entrar pela coleta" : x === "scheduled" ? "no horário" : x;
  const [k, v] = Object.entries(x as Json)[0] ?? ["", null];
  const o = v as Json;
  switch (k) {
    case "stage_changed": return `chegar em ${NOME_ETAPA[String(o.to)] ?? o.to}`;
    case "call_outcome": return `ligação: ${o.outcome}`;
    case "has_website": return v ? "tiver site" : "não tiver site";
    case "has_email": return v ? "tiver e-mail" : "não tiver e-mail";
    case "has_whatsapp": return v ? "tiver WhatsApp" : "sem WhatsApp";
    case "stage_is": return `estiver em ${NOME_ETAPA[String(v)] ?? v}`;
    case "min_rating": return `nota ≥ ${String(v).replace(".", ",")}`;
    case "min_reviews": return `${v}+ avaliações`;
    case "max_reviews": return `até ${v} avaliações`;
    case "score_at_least": return `score ≥ ${v}`;
    case "category_contains": return `categoria tem “${v}”`;
    case "city_is": return `cidade ${v}`;
    case "has_tag": return `etiqueta ${v}`;
    case "lacks_tag": return `sem etiqueta ${v}`;
    case "set_stage": return `mover para Funil › ${NOME_ETAPA[String(v)] ?? v}`;
    case "add_tag": return `etiquetar “${v}”`;
    case "schedule_call": return Number(o.after_work_days) ? `marcar ligação em ${o.after_work_days} dias úteis` : "marcar ligação";
    case "prepare_message": return `preparar mensagem “${o.template}”`;
    case "collect": return `coletar ${o.keyword} em ${o.location}`;
    default: return k;
  }
}
const regra = (a: Automacao) => (a.regra ?? {}) as { trigger?: unknown; conditions?: unknown[]; actions?: unknown[] };
const recorrente = (a: Automacao) => (regra(a).actions ?? []).some((x) => typeof x === "object" && x != null && "collect" in x);

export default function Automacoes() {
  const [lista, { refetch }] = createResource(versao, () => api.automacoes());
  const [modelos, { refetch: recarregarModelos }] = createResource(versao, () => api.modelos());
  const [novos] = createResource(versao, () => api.leads(null, "").then((ls) => ls.filter((l) => l.stage === "novo").sort((a, b) => b.created_at - a.created_at).slice(0, 6)));
  const [nova, setNova] = createSignal(false);
  const [editando, setEditando] = createSignal<Modelo | null>(null);
  const [modeloSel, setModeloSel] = createSignal(0);

  const coletas = createMemo(() => (lista() ?? []).filter(recorrente));
  const regras = createMemo(() => (lista() ?? []).filter((a) => !recorrente(a)));
  const ativas = () => (lista() ?? []).filter((a) => a.ativa).length;
  const proxima = () => (lista() ?? []).filter((a) => a.ativa && a.proxima).sort((a, b) => a.proxima! - b.proxima!)[0];
  const modelo = () => (modelos() ?? [])[modeloSel()];

  async function alternar(a: Automacao) {
    await tentar(() => api.alternarAutomacao(a.id, !a.ativa));
    refetch();
  }
  function excluir(a: Automacao) {
    confirmar(`Excluir “${a.nome}”?`, "A automação para de rodar. O que ela já fez continua no histórico dos leads.", "Excluir", async () => {
      await tentar(() => api.excluirAutomacao(a.id));
      refetch();
    });
  }
  async function aoFunil(id: number) {
    await tentar(() => api.mudarEtapa(id, "contatado"));
    mudou();
  }
  // Destaca as variáveis [assim] dentro do texto do modelo.
  const marcado = (t: string) => t.split(/(\[[^\]]+\])/g).map((p) => (p.startsWith("[") ? <mark>{p}</mark> : p));

  return (
    <div class="pagina">
      <div class="topo">
        <div>
          <div class="migalha">{ativas()} {ativas() === 1 ? "ROTINA ATIVA" : "ROTINAS ATIVAS"}{proxima() ? ` · PRÓXIMA ${fmt.dataHora(proxima()!.proxima!).toUpperCase()}` : ""}</div>
          <h1>Automações</h1>
        </div>
        <div class="cresce" />
        <button class="bt vermelho alto" onClick={() => setNova(true)}><Icone nome="mais" tamanho={14} traco={2} />Nova automação</button>
      </div>

      <div style={{ display: "grid", "grid-template-columns": "minmax(0, 1.25fr) minmax(0, 1fr)", gap: "36px", "align-items": "start" }}>
        <div style={{ display: "flex", "flex-direction": "column", gap: "30px" }}>
          <section aria-label="Coletas recorrentes">
            <div class="secao-topo"><h2 class="h">Coletas recorrentes</h2><span class="sub">rodam sozinhas e trazem só empresas novas</span></div>
            <table class="tabela">
              <tbody>
                <For each={coletas()} fallback={<tr><td class="vazio">Nenhuma coleta recorrente. Crie uma em “Nova automação”.</td></tr>}>
                  {(a) => (
                    <tr>
                      <td><div class="nome">{a.nome}</div><div class="sub">{a.quando ?? "—"}</div></td>
                      <td><span class="rot-3">PRÓXIMA</span><br /><span style={{ "font-size": "13px" }}>{a.ativa && a.proxima ? fmt.dataHora(a.proxima) : "—"}</span></td>
                      <td><span class="rot-3">ÚLTIMA</span><br /><span style={{ "font-size": "13px" }}>{a.ultima ? fmt.relativo(a.ultima) : "nunca"}</span></td>
                      <td style={{ "text-align": "right", "white-space": "nowrap" }}>
                        <span class="flex" style={{ "justify-content": "flex-end" }}>
                          <button class="sw" role="switch" aria-checked={a.ativa} aria-label="Ativar rotina" onClick={() => alternar(a)} />
                          <button class="ic" aria-label="Excluir" onClick={() => excluir(a)}><Icone nome="lixeira" tamanho={14} /></button>
                        </span>
                      </td>
                    </tr>
                  )}
                </For>
              </tbody>
            </table>
          </section>

          <section aria-label="Regras" style={{ display: "flex", "flex-direction": "column", gap: "12px" }}>
            <div class="secao-topo"><h2 class="h">Regras</h2><span class="sub">quando acontecer, faça</span></div>
            <For each={regras()} fallback={<p class="vazio">Nenhuma regra ainda. As receitas em “Nova automação” resolvem os casos comuns.</p>}>
              {(a) => (
                <div class="au-regra" style={{ opacity: a.ativa ? 1 : 0.55 }}>
                  <div class="flex"><b style={{ "font-weight": 500 }} class="cresce">{a.nome}</b>
                    <Show when={a.quando}><span class="sub">{a.quando}</span></Show>
                    <button class="sw" role="switch" aria-checked={a.ativa} aria-label="Ativar regra" onClick={() => alternar(a)} />
                    <button class="ic" aria-label="Excluir" onClick={() => excluir(a)}><Icone nome="lixeira" tamanho={14} /></button>
                  </div>
                  <div>
                    <span class="rot-3">QUANDO UM LEAD</span>
                    <div class="toks" style={{ "margin-top": "6px" }}>
                      <span class="tok"><b>{texto(regra(a).trigger)}</b></span>
                      <For each={regra(a).conditions ?? []}>{(c) => <span class="tok">e {texto(c)}</span>}</For>
                    </div>
                  </div>
                  <svg width="14" height="16" viewBox="0 0 14 16" aria-hidden="true" style={{ "margin-left": "8px" }}><path d="M7 0v14M2 9l5 5 5-5" fill="none" stroke="var(--marcador)" stroke-width="1.5" /></svg>
                  <div>
                    <span class="rot-3">ENTÃO</span>
                    <div class="toks" style={{ "margin-top": "6px" }}><For each={regra(a).actions ?? []}>{(c) => <span class="tok"><b>{texto(c)}</b></span>}</For></div>
                  </div>
                  <span class="sub">{a.ultima ? `Rodou pela última vez ${fmt.relativo(a.ultima)}.` : a.quando ? "Ainda não rodou." : "Roda a cada evento."}</span>
                </div>
              )}
            </For>
          </section>

          <section aria-label="Novas empresas">
            <div class="secao-topo"><h2 class="h">Novas no mapa</h2><span class="ponto tick" style={{ color: "var(--marcador)" }} /><div class="cresce" /><a style={{ "font-size": "13px" }} onClick={() => ir("mapa")}>Ver todas</a></div>
            <p class="sub" style={{ margin: "10px 0" }}>Empresas que entraram pelas últimas coletas e ainda não foram abordadas.</p>
            <For each={novos() ?? []} fallback={<p class="vazio">Nada novo por enquanto.</p>}>
              {(l) => (
                <div class="flex" style={{ padding: "9px 0", "border-top": "1px solid var(--linha-10)", "font-size": "13px" }}>
                  <span class="nome cresce" style={{ cursor: "pointer" }} onClick={() => ir("lead", { id: l.id, lista: (novos() ?? []).map((x) => x.id), origem: "AUTOMAÇÕES" })}>{l.name}</span>
                  <span class="mono fraco" style={{ "font-size": "11px" }}>{fmt.relativo(l.created_at)}</span>
                  <span class="sub" style={{ width: "160px", overflow: "hidden", "text-overflow": "ellipsis", "white-space": "nowrap" }}>{[l.category, l.neighborhood].filter(Boolean).join(" · ")}</span>
                  <a onClick={() => aoFunil(l.id)}>+ Funil</a>
                </div>
              )}
            </For>
          </section>
        </div>

        <div style={{ display: "flex", "flex-direction": "column", gap: "30px" }}>
          <section aria-label="Integrações">
            <div class="secao-topo"><h2 class="h">Integrações</h2><span class="sub">leve os leads para onde sua equipe trabalha</span></div>
            <div class="integracoes" style={{ "margin-top": "12px" }}>
              <For each={[
                ["XL", "#1D6F42", "Planilha Excel", "Exportar .xlsx com abas e resumo", "Pronto", () => ir("projetos")],
                ["CSV", "#57534C", "CSV e JSON", "Para CRMs e importações", "Pronto", () => ir("projetos")],
                ["ICS", "#3D5A80", "Google Agenda e Outlook", "Ligações e reuniões em .ics", "Pronto", () => ir("agenda")],
                ["WA", "#25D366", "WhatsApp", "Abre a conversa no seu celular, um a um", "Pronto", () => ir("funil")],
                ["@", "#C8381F", "E-mail", "Abre a mensagem no seu programa de e-mail", "Pronto", () => ir("funil")],
                ["IA", "#191816", "IA local", "Avalia e escreve sem enviar dados para fora", "Ver ajuste", () => ir("configuracoes")],
              ] as const}>
                {([m, cor, n, d, s, f]) => (
                  <div onClick={f}>
                    <div class="flex" style={{ gap: "8px" }}><span class="marca" style={{ background: cor }}>{m}</span><span style={{ "font-weight": 500, "font-size": "13px" }}>{n}</span></div>
                    <span class="sub">{d}</span>
                    <span class="flex" style={{ gap: "6px", "font-size": "12px" }}><span class="ponto" style={{ color: s === "Pronto" ? "var(--mata)" : "var(--ocre)" }} />{s}</span>
                  </div>
                )}
              </For>
            </div>
          </section>

          <section aria-label="Modelo de mensagem" style={{ display: "flex", "flex-direction": "column", gap: "12px" }}>
            <div class="secao-topo"><h2 class="h">Modelo de mensagem</h2><div class="cresce" /><a style={{ "font-size": "13px" }} onClick={() => setEditando({ id: 0, name: "", channel: "whatsapp", body: "[saudacao]! Vi a [nome] no Google ([nota] estrelas, [avaliacoes] avaliações) e ", updated_at: 0 })}>+ Novo modelo</a></div>
            <Show when={(modelos()?.length ?? 0) > 0} fallback={<p class="vazio">Nenhum modelo ainda. Crie o primeiro: ele é preenchido com os dados de cada lead.</p>}>
              <div class="flex" style={{ gap: "6px", "flex-wrap": "wrap" }}>
                <For each={modelos()}>{(m, i) => <button class="chip" aria-pressed={modeloSel() === i()} onClick={() => setModeloSel(i())}>{m.name}</button>}</For>
              </div>
              <Show when={modelo()}>
                {(m) => (
                  <div class="cartao" style={{ padding: "16px", display: "flex", "flex-direction": "column", gap: "10px" }}>
                    <span class="rot-3">{m().channel === "email" ? "E-MAIL" : m().channel === "ligacao" ? "ROTEIRO DE LIGAÇÃO" : "WHATSAPP"} · {m().name.toUpperCase()}</span>
                    <p class="modelo-texto" style={{ margin: 0, font: "400 20px/1.4 var(--serif)", "white-space": "pre-wrap" }}>{marcado(m().body)}</p>
                    <span class="sub">Preenchido com os dados de cada lead. Envio pelo seu WhatsApp ou e-mail, um a um.</span>
                    <div class="flex">
                      <button class="bt peq" onClick={() => setEditando(m())}>Editar</button>
                      <button class="bt peq texto" onClick={() => confirmar(`Excluir o modelo “${m().name}”?`, "As automações que usam este modelo vão pular a mensagem.", "Excluir", async () => { await tentar(() => api.excluirModelo(m().name)); setModeloSel(0); recarregarModelos(); })}>Excluir</button>
                    </div>
                  </div>
                )}
              </Show>
            </Show>
          </section>
        </div>
      </div>
      <Show when={nova()}><NovaAutomacao modelos={modelos() ?? []} fechar={() => setNova(false)} criada={() => { setNova(false); refetch(); }} /></Show>
      <Show when={editando()}>{(m) => <EditarModelo modelo={m()} fechar={() => setEditando(null)} salvo={() => { setEditando(null); recarregarModelos(); }} />}</Show>
    </div>
  );
}

function EditarModelo(props: { modelo: Modelo; fechar: () => void; salvo: () => void }) {
  const [nome, setNome] = createSignal(props.modelo.name);
  const [canal, setCanal] = createSignal(props.modelo.channel);
  const [corpo, setCorpo] = createSignal(props.modelo.body);
  let campo!: HTMLTextAreaElement;
  function inserir(v: string) {
    const ini = campo.selectionStart ?? corpo().length;
    setCorpo(corpo().slice(0, ini) + `[${v}]` + corpo().slice(campo.selectionEnd ?? ini));
    campo.focus();
  }
  async function salvar() {
    if (!nome().trim()) return avisar("Dê um nome ao modelo.", true);
    const r = await tentar(() => api.salvarModelo(nome(), canal(), corpo()));
    if (r != null) props.salvo();
  }
  return (
    <Dialogo fechar={props.fechar} rotulo="Modelo de mensagem" largura={600}>
      <div><div class="rot">MODELO DE MENSAGEM</div><h2>{props.modelo.name || "Novo modelo"}</h2></div>
      <div class="grade-2">
        <label class="campo">Nome<input value={nome()} onInput={(e) => setNome(e.currentTarget.value)} placeholder="Oferta de site" /></label>
        <label class="campo">Canal
          <select value={canal()} onChange={(e) => setCanal(e.currentTarget.value)}>
            <option value="whatsapp">WhatsApp</option><option value="email">E-mail</option><option value="ligacao">Roteiro de ligação</option>
          </select>
        </label>
      </div>
      <label class="campo">Texto<textarea ref={campo} rows="6" value={corpo()} onInput={(e) => setCorpo(e.currentTarget.value)} /></label>
      <div class="flex" style={{ "flex-wrap": "wrap", gap: "6px" }}>
        <For each={VARIAVEIS}>{(v) => <button class="tok" style={{ cursor: "pointer" }} onClick={() => inserir(v)}>[{v}]</button>}</For>
      </div>
      <span class="sub">Use [variavel|padrão] para um texto de reserva quando o lead não tiver o dado.</span>
      <div class="rodape"><button class="bt" onClick={props.fechar}>Cancelar</button><button class="bt vermelho" onClick={salvar}>Salvar modelo</button></div>
    </Dialogo>
  );
}

/** Receitas prontas e o construtor de coleta recorrente. */
function NovaAutomacao(props: { modelos: Modelo[]; fechar: () => void; criada: () => void }) {
  const [projetos] = createResource(() => api.projetos());
  const [tipo, setTipo] = createSignal<"receita" | "coleta" | "regra">("receita");
  // Coleta recorrente
  const [palavra, setPalavra] = createSignal("");
  const [local, setLocal] = createSignal("");
  const [projeto, setProjeto] = createSignal<number | null>(null);
  const [dias, setDias] = createSignal<Set<string>>(new Set(["seg"]));
  const [hora, setHora] = createSignal("07:00");
  // Regra
  const [gatilho, setGatilho] = createSignal("lead_collected");
  const [alvo, setAlvo] = createSignal("respondeu");
  const [resultado, setResultado] = createSignal(RESULTADOS[0]);
  const [conds, setConds] = createSignal<Set<string>>(new Set());
  const [acao, setAcao] = createSignal("schedule_call");
  const [param, setParam] = createSignal("");

  const RECEITAS = [
    { nome: "Ligar para leads bem avaliados", texto: "Toda segunda às 9h, marca ligação para leads novos com nota 4,5 ou mais e telefone.", regra: { trigger: "scheduled", conditions: [{ stage_is: "novo" }, { min_rating: 4.5 }], actions: [{ schedule_call: { after_work_days: 0 } }], limit: 20 }, agenda: { weekly: { days: ["seg"], at: "09:00" } } },
    { nome: "Sem site: oferta de site", texto: "Lead novo sem site ganha a etiqueta “sem site”.", regra: { trigger: "lead_collected", conditions: [{ has_website: false }], actions: [{ add_tag: "sem site" }] }, agenda: null },
    { nome: "Quentes direto para o funil", texto: "Lead com score 80+, e-mail e WhatsApp vai para Contatados com ligação marcada.", regra: { trigger: "lead_collected", conditions: [{ score_at_least: 80 }, { has_email: true }, { has_whatsapp: true }], actions: [{ set_stage: "contatado" }, { schedule_call: { after_work_days: 1 } }] }, agenda: null },
    { nome: "Retomar quem não atendeu", texto: "Ligação sem resposta vira nova tentativa em 2 dias úteis.", regra: { trigger: { call_outcome: { outcome: "não atendeu" } }, actions: [{ schedule_call: { after_work_days: 2 } }] }, agenda: null },
    { nome: "Reunião marcada vira etapa", texto: "Resultado “reunião marcada” move o lead para Reunião.", regra: { trigger: { call_outcome: { outcome: "reunião marcada" } }, actions: [{ set_stage: "reuniao" }] }, agenda: null },
  ];
  const CONDS: [string, string, Json][] = [
    ["score", "score ≥ 80", { score_at_least: 80 }],
    ["nota", "nota ≥ 4,5", { min_rating: 4.5 }],
    ["email", "tem e-mail", { has_email: true }],
    ["whats", "tem WhatsApp", { has_whatsapp: true }],
    ["semsite", "não tem site", { has_website: false }],
  ];

  async function criar(nome: string, regra: unknown, agenda: unknown, p: number | null = null) {
    const id = await tentar(() => api.criarAutomacao(nome, p, regra, agenda));
    if (id != null) {
      avisar("Automação criada", false, { texto: nome });
      props.criada();
    }
  }
  function criarColeta() {
    if (!palavra().trim() || !local().trim()) return avisar("Informe o que procurar e onde.", true);
    if (projeto() == null) return avisar("Escolha o projeto que recebe os leads.", true);
    if (!dias().size) return avisar("Escolha ao menos um dia.", true);
    criar(`${palavra()} · ${local()}`, { trigger: "scheduled", actions: [{ collect: { keyword: palavra().trim(), location: local().trim(), max_places: 120 } }] }, { weekly: { days: DIAS.filter((d) => dias().has(d)), at: hora() } }, projeto());
  }
  function criarRegra() {
    const trigger = gatilho() === "stage_changed" ? { stage_changed: { to: alvo() } } : gatilho() === "call_outcome" ? { call_outcome: { outcome: resultado() } } : "lead_collected";
    const a: Json =
      acao() === "set_stage" ? { set_stage: param() || "contatado" }
      : acao() === "add_tag" ? { add_tag: param() || "prioridade" }
      : acao() === "prepare_message" ? { prepare_message: { template: param() || props.modelos[0]?.name || "" } }
      : { schedule_call: { after_work_days: Number(param()) || 0 } };
    if (acao() === "prepare_message" && !props.modelos.length) return avisar("Crie um modelo de mensagem antes.", true);
    criar(`Quando ${texto(trigger)}: ${texto(a)}`, { trigger, conditions: CONDS.filter((c) => conds().has(c[0])).map((c) => c[2]), actions: [a] }, null);
  }

  return (
    <Dialogo fechar={props.fechar} rotulo="Nova automação" largura={640}>
      <div><div class="rot">AUTOMAÇÕES</div><h2>O que deve rodar sozinho?</h2></div>
      <div class="radios alto" role="radiogroup" aria-label="Tipo">
        <For each={[["receita", "Receitas prontas"], ["coleta", "Coleta recorrente"], ["regra", "Regra"]] as const}>{([v, n]) => <button role="radio" aria-checked={tipo() === v} onClick={() => setTipo(v)}>{n}</button>}</For>
      </div>
      <Show when={tipo() === "receita"}>
        <div class="opcoes">
          <For each={RECEITAS}>
            {(r) => (
              <div class="opcao" style={{ cursor: "default" }}>
                <div class="cresce"><b>{r.nome}</b><div class="sub">{r.texto}</div></div>
                <button class="bt peq escuro" onClick={() => criar(r.nome, r.regra, r.agenda)}>Ativar</button>
              </div>
            )}
          </For>
        </div>
      </Show>
      <Show when={tipo() === "coleta"}>
        <div class="grade-2">
          <label class="campo">Procurar<input value={palavra()} onInput={(e) => setPalavra(e.currentTarget.value)} placeholder="barbearia" /></label>
          <label class="campo">Em<input value={local()} onInput={(e) => setLocal(e.currentTarget.value)} placeholder="Batel, Curitiba" /></label>
        </div>
        <label class="campo">Guardar no projeto
          <select value={projeto() ?? ""} onChange={(e) => setProjeto(e.currentTarget.value ? Number(e.currentTarget.value) : null)}>
            <option value="">Escolha…</option>
            <For each={projetos() ?? []}>{(p) => <option value={p.id}>{p.name}</option>}</For>
          </select>
        </label>
        <div class="campo">Dias e horário
          <div class="flex" style={{ gap: "6px", "flex-wrap": "wrap" }}>
            <For each={DIAS}>{(d) => <button class="chip" aria-pressed={dias().has(d)} onClick={() => { const n = new Set(dias()); if (n.has(d)) n.delete(d); else n.add(d); setDias(n); }}>{d}</button>}</For>
            <input type="time" class="entrada" style={{ width: "110px", height: "30px" }} value={hora()} onInput={(e) => setHora(e.currentTarget.value)} />
          </div>
        </div>
        <span class="sub">Com o app aberto, a coleta começa sozinha no horário e grava só empresas que ainda não estão no projeto.</span>
        <div class="rodape"><button class="bt" onClick={props.fechar}>Cancelar</button><button class="bt vermelho" onClick={criarColeta}>Criar coleta recorrente</button></div>
      </Show>
      <Show when={tipo() === "regra"}>
        <label class="campo">Quando um lead
          <select value={gatilho()} onChange={(e) => setGatilho(e.currentTarget.value)}>
            <option value="lead_collected">entrar pela coleta</option>
            <option value="stage_changed">mudar de etapa no funil</option>
            <option value="call_outcome">tiver uma ligação registrada</option>
          </select>
        </label>
        <Show when={gatilho() === "stage_changed"}>
          <select class="entrada" value={alvo()} onChange={(e) => setAlvo(e.currentTarget.value)}><For each={Object.entries(NOME_ETAPA)}>{([k, n]) => <option value={k}>para {n}</option>}</For></select>
        </Show>
        <Show when={gatilho() === "call_outcome"}>
          <select class="entrada" value={resultado()} onChange={(e) => setResultado(e.currentTarget.value)}><For each={RESULTADOS}>{(r) => <option value={r}>com resultado “{r}”</option>}</For></select>
        </Show>
        <div class="campo">E também
          <div class="flex" style={{ gap: "6px", "flex-wrap": "wrap" }}>
            <For each={CONDS}>{([k, n]) => <button class="chip" aria-pressed={conds().has(k)} onClick={() => { const s = new Set(conds()); if (s.has(k)) s.delete(k); else s.add(k); setConds(s); }}>{n}</button>}</For>
          </div>
        </div>
        <div class="grade-2">
          <label class="campo">Então
            <select value={acao()} onChange={(e) => { setAcao(e.currentTarget.value); setParam(""); }}>
              <option value="schedule_call">marcar ligação</option>
              <option value="set_stage">mover no funil</option>
              <option value="add_tag">pôr etiqueta</option>
              <option value="prepare_message">preparar mensagem</option>
            </select>
          </label>
          <label class="campo">
            {acao() === "schedule_call" ? "Daqui a (dias úteis)" : acao() === "set_stage" ? "Para a etapa" : acao() === "add_tag" ? "Etiqueta" : "Modelo"}
            <Show when={acao() === "set_stage"} fallback={
              <Show when={acao() === "prepare_message"} fallback={<input value={param()} onInput={(e) => setParam(e.currentTarget.value)} placeholder={acao() === "schedule_call" ? "0" : "prioridade"} />}>
                <select value={param()} onChange={(e) => setParam(e.currentTarget.value)}><For each={props.modelos}>{(m) => <option value={m.name}>{m.name}</option>}</For></select>
              </Show>
            }>
              <select value={param() || "contatado"} onChange={(e) => setParam(e.currentTarget.value)}><For each={Object.entries(NOME_ETAPA)}>{([k, n]) => <option value={k}>{n}</option>}</For></select>
            </Show>
          </label>
        </div>
        <div class="rodape"><button class="bt" onClick={props.fechar}>Cancelar</button><button class="bt vermelho" onClick={criarRegra}>Criar regra</button></div>
      </Show>
    </Dialogo>
  );
}
