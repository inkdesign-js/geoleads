import { createMemo, createResource, createSignal, For, Match, onCleanup, onMount, Show, Switch } from "solid-js";
import { openUrl } from "@tauri-apps/plugin-opener";
import { api, COLUNAS, ehCelular, ETAPAS, fmt, NOME_ETAPA, RESULTADOS, scoreDe, type Contato, type Lead, type Rascunho, type TipoRascunho } from "../api";
import { ir, mudou, versao } from "../estado";
import { avisar, copiar, Icone, tentar, type NomeIcone } from "../ui";
import { MiniMapa } from "../mapaBase";
import Agendar from "./Agendar";

const RASCUNHOS: [TipoRascunho, string][] = [
  ["WhatsappOpening", "WhatsApp"],
  ["EmailOpening", "E-mail"],
  ["CallScript", "Roteiro de ligação"],
  ["Summary", "Resumo"],
];

/** Cor do e-mail pela verificação gravada (qualificado, arriscado ou inválido). */
function corEmail(c: Contato): string {
  if (!c.verification) return "var(--texto-3)";
  try {
    const v = JSON.parse(c.verification) as { quality?: string; deliverability?: string };
    if (v.deliverability === "Invalid" || v.quality === "Unusable") return "var(--marcador)";
    if ((v.quality === "Preferred" || v.quality === "Usable") && (v.deliverability === "DomainAcceptsMail" || v.deliverability === "MailboxLikelyValid")) return "var(--mata)";
    return "var(--ocre)";
  } catch {
    return "var(--texto-3)";
  }
}

/** Distância em metros entre dois pontos. */
function metros(a: Lead, b: Lead): number {
  const r = Math.PI / 180;
  const dLa = (b.latitude! - a.latitude!) * r;
  const dLo = (b.longitude! - a.longitude!) * r;
  const h = Math.sin(dLa / 2) ** 2 + Math.cos(a.latitude! * r) * Math.cos(b.latitude! * r) * Math.sin(dLo / 2) ** 2;
  return 6_371_000 * 2 * Math.asin(Math.sqrt(h));
}

const semProtocolo = (u: string) => u.replace(/^https?:\/\/(www\.)?/, "").replace(/\/$/, "");

export default function Ficha(props: { id: number; lista: number[]; origem?: string }) {
  const [id, setId] = createSignal(props.id);
  const [d, { refetch }] = createResource(() => [id(), versao()] as const, ([x]) => api.lead(x));
  const [vizinhos] = createResource(() => d()?.lead.project_id, (p) => api.leads(p, ""));
  const [aba, setAba] = createSignal<"historico" | "escrever" | "horario">("historico");
  const [nota, setNota] = createSignal("");
  const [rascunho, setRascunho] = createSignal<Rascunho | null>(null);
  const [escrevendo, setEscrevendo] = createSignal(false);
  const [agendando, setAgendando] = createSignal(false);
  const [resultado, setResultado] = createSignal(false);

  const pos = () => props.lista.indexOf(id());
  const mover = (delta: number) => {
    const p = pos();
    const prox = props.lista[p + delta];
    if (prox != null) {
      setId(prox);
      setRascunho(null);
      setResultado(false);
    }
  };
  const tecla = (e: KeyboardEvent) => {
    if ((e.target as HTMLElement).closest("input, textarea, select")) return;
    if (e.key === "ArrowUp" || e.key === "k") mover(-1);
    if (e.key === "ArrowDown" || e.key === "j") mover(1);
  };
  onMount(() => window.addEventListener("keydown", tecla));
  onCleanup(() => window.removeEventListener("keydown", tecla));

  const l = () => d()?.lead;
  const contatos = (k: string) => (d()?.contatos ?? []).filter((c) => c.kind === k);
  const whatsapp = () => contatos("whatsapp")[0]?.value ?? (ehCelular(l()?.phone ?? null) ? l()!.phone : null);
  const proximo = createMemo(() => (d()?.eventos ?? []).filter((e) => !e.outcome).sort((a, b) => a.starts_at - b.starts_at)[0]);
  const concorrentes = createMemo(() => {
    const me = l();
    if (!me || me.latitude == null) return [];
    return (vizinhos() ?? [])
      .filter((o) => o.id !== me.id && o.latitude != null && o.longitude != null && (!me.category || o.category === me.category))
      .map((o) => ({ o, m: metros(me, o) }))
      .filter((x) => x.m <= 1000)
      .sort((a, b) => (b.o.rating ?? 0) - (a.o.rating ?? 0))
      .slice(0, 4);
  });
  const fatores = createMemo(() => {
    const x = l();
    if (!x) return [];
    return [
      { n: "Telefone", v: x.phone ? 100 : 0 },
      { n: "E-mail", v: x.emails.length ? 100 : 0 },
      { n: "Site", v: x.website ? 100 : 0 },
      { n: "Avaliação", v: x.rating != null ? Math.round((x.rating / 5) * 100) : 0 },
      { n: "Reputação", v: Math.min(100, Math.round(((x.reviews ?? 0) / 200) * 100)) },
    ];
  });
  const linhaTempo = createMemo(() => {
    const x = d();
    if (!x) return [];
    const itens: { quando: number; titulo: string; texto?: string; cor: string }[] = [
      ...x.atividades.map((a) =>
        a.kind === "nota"
          ? { quando: a.created_at, titulo: "Anotação", texto: a.body, cor: "var(--tinta)" }
          : { quando: a.created_at, titulo: a.body, cor: "var(--rio)" },
      ),
      ...x.eventos.map((e) => ({ quando: e.starts_at, titulo: e.title, texto: e.outcome ? `Resultado: ${e.outcome}${e.notes ? ` · ${e.notes}` : ""}` : "Agendado", cor: e.outcome ? "var(--mata)" : "var(--marcador)" })),
      { quando: x.lead.created_at, titulo: "Entrou na base pela coleta", cor: "var(--texto-3)" },
    ];
    return itens.sort((a, b) => b.quando - a.quando);
  });

  async function etapa(e: string) {
    await tentar(() => api.mudarEtapa(id(), e));
    mudou();
    refetch();
  }
  async function salvarNota() {
    const r = await tentar(() => api.anotar(id(), nota()));
    if (r != null) {
      setNota("");
      refetch();
    }
  }
  async function escrever(tipo: TipoRascunho) {
    setAba("escrever");
    setEscrevendo(true);
    const r = await tentar(() => api.rascunho(id(), tipo));
    setEscrevendo(false);
    if (r) setRascunho(r);
  }
  async function abrirWhatsapp() {
    let texto = rascunho()?.kind === "WhatsappOpening" ? rascunho()!.text : "";
    if (!texto) {
      const r = await tentar(() => api.rascunho(id(), "WhatsappOpening"));
      if (!r) return;
      setRascunho(r);
      setAba("escrever");
      texto = r.text;
    }
    const p = await tentar(() => api.preencherModelo(id(), texto));
    const numero = whatsapp()?.replace(/\D/g, "").replace(/^55/, "");
    const link = p?.whatsapp ?? (numero ? `https://wa.me/55${numero}?text=${encodeURIComponent(p?.texto ?? texto)}` : null);
    if (!link) return avisar("Este lead não tem celular válido para WhatsApp.", true);
    await openUrl(link);
    if (l()?.stage === "novo") etapa("contatado");
  }
  async function registrar(r: string) {
    const e = proximo();
    if (!e) return;
    const passo = await tentar(() => api.registrarResultado(e.id, r, null));
    setResultado(false);
    if (passo) avisar("Registrado", false, { texto: passo.note || r });
    mudou();
    refetch();
  }
  async function adiar() {
    const e = proximo();
    if (!e) return;
    const passo = await tentar(() => api.registrarResultado(e.id, "ligar depois", null));
    if (passo) avisar("Adiado", false, { texto: passo.note });
    mudou();
    refetch();
  }
  const linha = (icone: NomeIcone, valor: () => unknown, extra?: () => unknown) => (
    <div class="ld-row">
      <Icone nome={icone} tamanho={16} />
      <span class="valor">{valor() as never}</span>
      {extra?.() as never}
    </div>
  );

  return (
    <div class="pagina">
      <div class="flex">
        <span class="migalha">
          <a onClick={() => ir(props.origem && props.origem !== "FUNIL" ? "projetos" : "funil")}>{(props.origem ?? "FUNIL").toUpperCase()}</a>
          {" / "}{(NOME_ETAPA[l()?.stage ?? ""] ?? "").toUpperCase()}
          <Show when={props.lista.length > 1}>{` / ${pos() + 1} DE ${props.lista.length}`}</Show>
        </span>
        <div class="cresce" />
        <button class="ic" aria-label="Lead anterior" disabled={pos() <= 0} onClick={() => mover(-1)}><Icone nome="acima" tamanho={15} /></button>
        <button class="ic" aria-label="Próximo lead" disabled={pos() < 0 || pos() >= props.lista.length - 1} onClick={() => mover(1)}><Icone nome="abaixo" tamanho={15} /></button>
      </div>

      <Show when={l()} fallback={<p class="vazio">Carregando…</p>}>
        {(x) => (
          <div class="ficha subir">
            <section aria-label="Contato" style={{ display: "flex", "flex-direction": "column", gap: "16px" }}>
              <div>
                <h1>
                  <Show when={x().neighborhood && x().name.endsWith(x().neighborhood!)} fallback={x().name}>
                    {x().name.slice(0, -x().neighborhood!.length)}<i>{x().neighborhood}</i>
                  </Show>
                </h1>
                <p class="sub" style={{ margin: "8px 0 0", "font-size": "13px" }}>
                  {[x().category, x().rating != null ? `★ ${fmt.nota(x().rating)}` : null, x().reviews ? `${fmt.num(x().reviews)} avaliações` : null].filter(Boolean).join(" · ")}
                </p>
              </div>
              <div class="flex" style={{ gap: "6px", "flex-wrap": "wrap" }}>
                <span class="chip on" style={{ cursor: "default" }}>
                  <span class="ponto" style={{ color: COLUNAS.find((c) => c.etapa === x().stage)?.cor ?? "var(--papel)" }} />{NOME_ETAPA[x().stage] ?? x().stage}
                </span>
                <Show when={x().tier}><span class="chip" style={{ cursor: "default" }}>{x().tier}</span></Show>
                <For each={x().tags}>{(t) => <span class="chip" style={{ cursor: "default" }}>{t}</span>}</For>
              </div>
              <div class="flex" style={{ gap: "8px" }}>
                <button class="bt escuro alto cresce" style={{ "justify-content": "center" }} onClick={abrirWhatsapp} disabled={!whatsapp()}>
                  <Icone nome="whatsapp" tamanho={15} />{x().stage === "respondeu" ? "Responder no WhatsApp" : "Chamar no WhatsApp"}
                </button>
                <button class="bt alto" disabled={!x().phone} onClick={() => openUrl(`tel:${x().phone!.replace(/[^\d+]/g, "")}`)}><Icone nome="telefone" tamanho={15} />Ligar</button>
              </div>
              <div>
                <Show when={x().phone}>{linha("telefone", () => <span class="mono">{x().phone}</span>, () => <button class="ic" aria-label="Copiar telefone" onClick={() => copiar(x().phone!)}><Icone nome="copiar" tamanho={14} /></button>)}</Show>
                <For each={contatos("whatsapp").filter((c) => c.value !== x().phone)}>
                  {(c) => linha("whatsapp", () => <span class="mono">{c.value}</span>, () => <button class="ic" aria-label="Copiar WhatsApp" onClick={() => copiar(c.value)}><Icone nome="copiar" tamanho={14} /></button>)}
                </For>
                <For each={contatos("email")}>
                  {(c) => linha("email", () => <span class="flex" style={{ gap: "6px" }}><span class="ponto" style={{ color: corEmail(c) }} />{c.value}</span>, () => <button class="ic" aria-label="Copiar e-mail" onClick={() => copiar(c.value)}><Icone nome="copiar" tamanho={14} /></button>)}
                </For>
                <Show when={x().website}>{linha("site", () => <a onClick={() => openUrl(x().website!)}>{semProtocolo(x().website!)}</a>)}</Show>
                <For each={contatos("social")}>{(c) => linha("camadas", () => <a onClick={() => openUrl(c.value)}>{semProtocolo(c.value)}</a>)}</For>
                <Show when={x().address}>{linha("mapa", () => <span style={{ "white-space": "normal" }}>{x().address}</span>)}</Show>
              </div>
              <div class="quadro">
                <span class="rot-3">NO GOOGLE MAPS</span>
                <div class="flex sub" style={{ "justify-content": "space-between" }}><span>Posição na busca</span><span class="mono">{x().search_position ?? "—"}</span></div>
                <div class="flex sub" style={{ "justify-content": "space-between" }}><span>Coordenadas</span><span class="mono">{x().latitude != null ? `${x().latitude!.toFixed(4)}, ${x().longitude!.toFixed(4)}` : "—"}</span></div>
                <div class="flex sub" style={{ "justify-content": "space-between" }}><span>Coletado em</span><span class="mono">{fmt.data(x().created_at)}</span></div>
                <Show when={x().maps_url}><a style={{ "font-size": "13px" }} onClick={() => openUrl(x().maps_url!)}>Abrir no Google Maps</a></Show>
              </div>
            </section>

            <section aria-label="Histórico" style={{ display: "flex", "flex-direction": "column", gap: "16px", "min-width": 0 }}>
              <div class="abas" role="tablist">
                <button role="tab" aria-selected={aba() === "historico"} onClick={() => setAba("historico")}>Histórico<span class="mono">{linhaTempo().length}</span></button>
                <button role="tab" aria-selected={aba() === "escrever"} onClick={() => setAba("escrever")}>Escrever com IA</button>
                <button role="tab" aria-selected={aba() === "horario"} onClick={() => setAba("horario")}>Horário</button>
              </div>
              <div class="radios" role="radiogroup" aria-label="Etapa no funil" style={{ "align-self": "flex-start" }}>
                <For each={ETAPAS}>{(e) => <button role="radio" aria-checked={x().stage === e} onClick={() => etapa(e)}>{NOME_ETAPA[e]}</button>}</For>
              </div>
              <Switch>
                <Match when={aba() === "historico"}>
                  <label class="campo">
                    <span class="rot-3">NOVA ANOTAÇÃO</span>
                    <textarea rows="2" value={nota()} onInput={(e) => setNota(e.currentTarget.value)} placeholder="Escreva uma anotação, combine o próximo passo…" />
                    <span class="flex" style={{ "justify-content": "space-between" }}>
                      <span class="sub">Fica só neste computador.</span>
                      <button class="bt peq escuro" disabled={!nota().trim()} onClick={salvarNota}>Salvar</button>
                    </span>
                  </label>
                  <ol style={{ margin: 0, padding: 0, "list-style": "none", display: "flex", "flex-direction": "column" }}>
                    <For each={linhaTempo()}>
                      {(e, i) => (
                        <li class="subir" style={{ display: "grid", "grid-template-columns": "18px 1fr", gap: "12px", "animation-delay": `${i() * 40}ms` }}>
                          <span style={{ display: "flex", "flex-direction": "column", "align-items": "center" }}>
                            <span style={{ width: "9px", height: "9px", "border-radius": "50%", background: e.cor, "margin-top": "5px" }} />
                            <Show when={i() < linhaTempo().length - 1}><span style={{ flex: 1, width: "1px", background: "var(--linha-14)" }} /></Show>
                          </span>
                          <div style={{ "padding-bottom": "18px", display: "flex", "flex-direction": "column", gap: "6px" }}>
                            <div class="flex" style={{ "justify-content": "space-between" }}><span style={{ "font-weight": 500, "font-size": "13px" }}>{e.titulo}</span><span class="mono fraco" style={{ "font-size": "11px" }}>{fmt.dataHora(e.quando)}</span></div>
                            <Show when={e.texto}><div class="bolha">{e.texto}</div></Show>
                          </div>
                        </li>
                      )}
                    </For>
                  </ol>
                </Match>
                <Match when={aba() === "escrever"}>
                  <div class="flex" style={{ gap: "8px", "flex-wrap": "wrap" }}>
                    <For each={RASCUNHOS}>{([t, n]) => <button class="bt" disabled={escrevendo()} onClick={() => escrever(t)}>{n}</button>}</For>
                  </div>
                  <Show when={escrevendo()}><p class="sub">Escrevendo…</p></Show>
                  <Show when={rascunho()}>
                    {(r) => (
                      <div style={{ display: "flex", "flex-direction": "column", gap: "8px" }}>
                        <div class="bolha" style={{ "font-size": "14px", "line-height": 1.55 }}>{r().text}</div>
                        <div class="flex">
                          <button class="bt peq" onClick={() => copiar(r().text)}><Icone nome="copiar" tamanho={13} />Copiar</button>
                          <Show when={r().kind === "WhatsappOpening"}><button class="bt peq escuro" onClick={abrirWhatsapp}>Abrir no WhatsApp</button></Show>
                          <Show when={r().kind === "EmailOpening" && x().emails[0]}>
                            <button class="bt peq escuro" onClick={() => openUrl(`mailto:${x().emails[0]}?body=${encodeURIComponent(r().text)}`)}>Abrir no e-mail</button>
                          </Show>
                          <span class="sub">{r().model === "modelo-base" ? "texto-base (IA desligada)" : r().model}</span>
                        </div>
                      </div>
                    )}
                  </Show>
                  <Show when={(d()?.decisoes.length ?? 0) > 0}>
                    <div class="quadro">
                      <span class="rot-3">AVALIAÇÃO DA IA</span>
                      <For each={d()!.decisoes.slice(0, 6)}>
                        {(dc) => <div class="flex sub" style={{ "justify-content": "space-between" }}><span>{dc.question.split("@")[0].replace(/_/g, " ")}</span><span><b style={{ color: "var(--tinta)", "font-weight": 500 }}>{dc.option}</b> · {Math.round(dc.probability * 100)}%</span></div>}
                      </For>
                    </div>
                  </Show>
                </Match>
                <Match when={aba() === "horario"}>
                  <Show when={d()!.horario.length} fallback={<p class="vazio">O Maps não informou o horário desta empresa.</p>}>
                    <dl class="dl">
                      <For each={d()!.horario}>{([dia, h]) => <div><dt>{dia}</dt><dd>{h}</dd></div>}</For>
                    </dl>
                  </Show>
                </Match>
              </Switch>
            </section>

            <aside aria-label="Score e próximos passos" style={{ display: "flex", "flex-direction": "column", gap: "20px" }}>
              <div class="cartao" style={{ padding: "18px", display: "flex", "flex-direction": "column", gap: "12px" }}>
                <div class="flex" style={{ "justify-content": "space-between", "align-items": "baseline" }}>
                  <span style={{ "font-size": "13px", "font-weight": 500 }}>Score</span>
                  <span style={{ font: "400 64px/0.9 var(--serif)", color: scoreDe(x()) >= 85 ? "var(--mata)" : "var(--tinta)" }}>{scoreDe(x())}</span>
                </div>
                <Show when={x().score == null}><span class="sub">Estimado pelos dados públicos. Avalie com a IA no projeto.</span></Show>
                <div class="fatores">
                  <For each={fatores()}>
                    {(f) => <div><span class="muted">{f.n}</span><div class="barra"><i class="encher" style={{ width: `${f.v}%` }} /></div><span class="mono" style={{ "text-align": "right" }}>{f.v}</span></div>}
                  </For>
                </div>
              </div>
              <div class="escuro-card">
                <span class="rot-3">PRÓXIMO PASSO</span>
                <Show
                  when={proximo()}
                  fallback={
                    <>
                      <span style={{ font: "400 22px/1.2 var(--serif)" }}>Nada marcado para este lead.</span>
                      <div class="flex"><button class="bt vermelho" onClick={() => setAgendando(true)}>Agendar</button></div>
                    </>
                  }
                >
                  {(e) => (
                    <>
                      <span style={{ font: "400 22px/1.2 var(--serif)" }}>{e().title}</span>
                      <span style={{ "font-size": "12px", color: "var(--no-escuro)" }}>{fmt.dataHora(e().starts_at)}{e().starts_at < Date.now() ? " · atrasado" : ""}</span>
                      <Show
                        when={resultado()}
                        fallback={<div class="flex"><button class="bt vermelho" onClick={() => setResultado(true)}>Feito</button><button class="bt" style={{ color: "var(--papel)", "border-color": "rgba(245,243,238,.25)" }} onClick={adiar}>Adiar</button></div>}
                      >
                        <span class="rot-3">COMO FOI?</span>
                        <div class="flex" style={{ "flex-wrap": "wrap", gap: "6px" }}>
                          <For each={RESULTADOS}>{(r) => <button class="chip" style={{ color: "var(--papel)", "border-color": "rgba(245,243,238,.25)" }} onClick={() => registrar(r)}>{r}</button>}</For>
                        </div>
                      </Show>
                    </>
                  )}
                </Show>
              </div>
              <div style={{ display: "flex", "flex-direction": "column", gap: "4px" }}>
                <span style={{ "font-size": "13px", "font-weight": 500, "padding-bottom": "6px" }}>Concorrentes a 1 km</span>
                {/* A empresa (vermelho) e os concorrentes nas coordenadas coletadas no Maps. */}
                <Show when={l()?.latitude != null}>
                  <MiniMapa
                    pontos={[l()!, ...concorrentes().map((c) => c.o)].map((x) => ({ id: x.id, lat: x.latitude, lng: x.longitude }))}
                    destaque={l()!.id}
                    altura={150}
                    zoomMax={16}
                    aoClicar={(outro) => outro !== l()!.id && setId(outro)}
                  />
                </Show>
                <Show when={concorrentes().length} fallback={<span class="sub">Nenhum do mesmo ramo coletado a 1 km.</span>}>
                  <For each={concorrentes()}>
                    {(c) => (
                      <div class="flex" style={{ padding: "7px 0", "border-top": "1px solid var(--linha-10)", "font-size": "13px", cursor: "pointer" }} onClick={() => setId(c.o.id)}>
                        <span class="cresce">{c.o.name}</span><span class="estrela">★ {fmt.nota(c.o.rating)}</span><span class="mono fraco" style={{ "font-size": "11px", width: "48px", "text-align": "right" }}>{c.m < 1000 ? `${Math.round(c.m)} m` : "1 km"}</span>
                      </div>
                    )}
                  </For>
                </Show>
              </div>
            </aside>
          </div>
        )}
      </Show>
      <Show when={agendando() && l()}>{(x) => <Agendar lead={x()} fechar={() => setAgendando(false)} feito={refetch} />}</Show>
    </div>
  );
}
