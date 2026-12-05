import { createMemo, createResource, createSignal, For, Index, onCleanup, Show } from "solid-js";
import { openUrl } from "@tauri-apps/plugin-opener";
import { api, ehCelular, fmt } from "../api";
import { coleta, coletando, iniciarColeta, ir, pararColeta, partes, progresso, setColeta, versao } from "../estado";
import { avisar, copiar, FundoMapa, Icone, Regua, Rota, tentar } from "../ui";
import { CartaoIa, EtiquetaIa } from "../iaVivo";
import type { Area } from "../api";
import OndeBuscar from "./OndeBuscar";
import Categorias from "./Categorias";

export default function Coleta() {
  // Depois de uma coleta, o estúdio continua aberto até o usuário pedir uma nova.
  const [novaBusca, setNovaBusca] = createSignal(coleta.totalBuscas === 0);
  return (
    <Show when={!novaBusca() || coletando()} fallback={<Formulario iniciou={() => setNovaBusca(false)} />}>
      <Estudio nova={() => setNovaBusca(true)} />
    </Show>
  );
}

function Formulario(props: { iniciou: () => void }) {
  const [projetos] = createResource(versao, () => api.projetos());
  const [config] = createResource(api.config);
  const [palavras, setPalavras] = createSignal(coleta.palavras.join("; "));
  const [locais, setLocais] = createSignal(coleta.locais.join("; "));
  const [maximo, setMaximo] = createSignal(coleta.maximo);
  const [destino, setDestino] = createSignal<number | "novo">("novo");
  const [area, setArea] = createSignal<Area | null>(null);
  const [modal, setModal] = createSignal<"onde" | "categorias" | null>(null);
  const ws = () => partes(palavras());
  const ls = () => partes(locais());
  const buscas = () => ws().length * ls().length;

  async function iniciar() {
    if (!ws().length || !ls().length) return avisar("Informe ao menos uma palavra-chave e um local.", true);
    let p = destino();
    if (p === "novo") {
      const id = await tentar(() => api.criarProjeto("", ws().join(", "), ls().join(", ")));
      if (id == null) return;
      p = id;
    }
    if (await iniciarColeta(p, ws(), ls(), maximo(), area())) props.iniciou();
  }
  function repetir(nome: string) {
    const p = projetos()?.find((x) => x.name === nome);
    if (!p) return;
    setPalavras(p.keyword.split(", ").join("; "));
    setLocais(p.location.split(", ").join("; "));
    setDestino(p.id);
  }

  return (
    <div class="pagina" style={{ "max-width": "1100px" }}>
      <div class="topo">
        <div>
          <div class="migalha">NOVA COLETA · GOOGLE MAPS</div>
          <h1>Coleta</h1>
        </div>
      </div>
      <section class="subir" style={{ display: "flex", "flex-direction": "column", gap: "18px" }}>
        <p class="frase-form">
          Procurar <input value={palavras()} onInput={(e) => setPalavras(e.currentTarget.value)} placeholder="barbearia; pet shop" aria-label="Palavras-chave, separadas por ponto e vírgula" />{" "}
          em <input value={locais()} onInput={(e) => setLocais(e.currentTarget.value)} placeholder="Batel, Curitiba; Água Verde, Curitiba" aria-label="Locais, separados por ponto e vírgula" />.
        </p>
        <p class="sub" style={{ margin: 0 }}>
          Separe com ponto e vírgula. Vírgula faz parte do nome do local. Cada combinação de palavra e local é uma busca.
        </p>
        <div class="frase-extra">
          <a onClick={() => setModal("categorias")}>Escolher categorias</a>
          <a onClick={() => setModal("onde")}>{area() ? "Área no mapa marcada" : "Locais e área no mapa"}</a>
          <Show when={area()}>
            {(a) => (
              <span class="mono sub">
                {a().latitude.toFixed(4)}, {a().longitude.toFixed(4)} · zoom {a().zoom}{" "}
                <a onClick={() => setArea(null)}>tirar</a>
              </span>
            )}
          </Show>
        </div>
        <div class="flex" style={{ gap: "22px", "flex-wrap": "wrap", "font-size": "13px", color: "var(--texto-2)" }}>
          <label class="flex" style={{ gap: "8px" }}>
            Máximo por busca
            <span class="passo">
              <button onClick={() => setMaximo((m) => Math.max(20, m - 20))} aria-label="Menos">−</button>
              <span>{maximo()}</span>
              <button onClick={() => setMaximo((m) => Math.min(500, m + 20))} aria-label="Mais">+</button>
            </span>
          </label>
          <label class="flex" style={{ gap: "8px" }}>
            Guardar em
            <select class="entrada" style={{ width: "240px", height: "32px" }} value={String(destino())} onChange={(e) => setDestino(e.currentTarget.value === "novo" ? "novo" : Number(e.currentTarget.value))}>
              <option value="novo">Projeto novo</option>
              <For each={projetos() ?? []}>{(p) => <option value={p.id}>{p.name}</option>}</For>
            </select>
          </label>
          <span>Janelas <b class="mono" style={{ color: "var(--tinta)", "font-weight": 500 }}>{config()?.janelas ?? 3}</b></span>
          <a onClick={() => ir("configuracoes")}>Ajustar coleta</a>
        </div>
        <div class="flex" style={{ gap: "14px", "padding-top": "6px" }}>
          <button class="bt vermelho alto" onClick={iniciar} disabled={!buscas()}>
            <Icone nome="iniciar" tamanho={14} traco={2} /> Iniciar coleta
          </button>
          <span class="sub">
            {buscas() ? `${buscas()} ${buscas() === 1 ? "busca" : "buscas"} · até ${fmt.num(buscas() * maximo())} empresas` : "Preencha o que procurar e onde."}
          </span>
        </div>
      </section>

      <Show when={modal() === "onde"}>
        <OndeBuscar locais={locais()} area={area()} usar={(l, a) => { setLocais(l); setArea(a); }} fechar={() => setModal(null)} />
      </Show>
      <Show when={modal() === "categorias"}>
        <Categorias
          atuais={ws()}
          usar={(lista, modo) => { const tem = new Set(ws().map((w) => w.toLowerCase())); setPalavras((modo === "adicionar" ? [...ws(), ...lista.filter((c) => !tem.has(c.toLowerCase()))] : lista).join("; ")); }}
          fechar={() => setModal(null)}
        />
      </Show>

      <Show when={(projetos()?.length ?? 0) > 0}>
        <section style={{ display: "flex", "flex-direction": "column", gap: "0", "margin-top": "18px" }}>
          <div class="secao-topo"><h2 class="h">Buscas recentes</h2><span class="rot">REPETIR TRAZ SÓ EMPRESAS NOVAS</span></div>
          <table class="tabela">
            <tbody>
              <For each={projetos()!.slice(0, 6)}>
                {(p) => (
                  <tr>
                    <td><div class="proj-nome">{p.name}</div><div class="sub">{p.keyword} · {p.location}</div></td>
                    <td class="mono sub">{fmt.num(p.leads)} leads</td>
                    <td class="mono sub">{fmt.data(p.updated_at)}</td>
                    <td style={{ "text-align": "right" }}><button class="bt peq" onClick={() => repetir(p.name)}>Usar esta busca</button></td>
                  </tr>
                )}
              </For>
            </tbody>
          </table>
        </section>
      </Show>
    </div>
  );
}

function Estudio(props: { nova: () => void }) {
  const [modo, setModo] = createSignal<"mosaico" | "foco" | "lista">("mosaico");
  const [foco, setFoco] = createSignal(0);
  const [filtro, setFiltro] = createSignal<"todos" | "telefone" | "semsite">("todos");
  const [config] = createResource(api.config);
  const [agora, setAgora] = createSignal(Date.now());
  const relogio = window.setInterval(() => setAgora(Date.now()), 1000);
  onCleanup(() => clearInterval(relogio));

  const decorrido = () => ((coleta.fimEm ?? agora()) - coleta.inicio) / 60000;
  const pct = createMemo(() => progresso());
  const ritmo = () => (decorrido() > 0.1 ? coleta.vistos / decorrido() : 0);
  const restante = () => {
    if (!coletando()) return "—";
    if (pct() < 3) return "calculando";
    const min = (decorrido() * (100 - pct())) / pct();
    return min < 1 ? "< 1 min" : `≈ ${Math.round(min)} min`;
  };
  const fase = () => {
    if (!coletando()) return coleta.fimEm ? "coleta\nconcluída" : "parada";
    if (!coleta.buscasIniciadas) return "abrindo os\nnavegadores";
    return coleta.vistos ? "lendo detalhes\ndas empresas" : "buscando\nno mapa";
  };
  const conta = createMemo(() => {
    const a = coleta.achados;
    return {
      telefone: a.filter((x) => x.telefone).length,
      site: a.filter((x) => x.site).length,
      nota: a.filter((x) => (x.nota ?? 0) >= 4.5).length,
      semSite: a.filter((x) => !x.site).length,
    };
  });
  const linhas = createMemo(() =>
    coleta.achados.filter((a) => (filtro() === "telefone" ? !!a.telefone : filtro() === "semsite" ? !a.site : true)).slice(0, 80),
  );
  const situacao = (s: string) =>
    s === "buscando" ? { t: "Buscando", c: "var(--marcador)", vivo: true }
    : s === "lendo" ? { t: "Lendo detalhes", c: "var(--mata)", vivo: false }
    : s === "erro" ? { t: "Com erro", c: "var(--marcador)", vivo: false }
    : s === "livre" ? { t: "Concluída", c: "var(--texto-3)", vivo: false }
    : { t: "Abrindo", c: "var(--texto-2)", vivo: true };
  const minutos = () => Math.max(0, Math.floor(decorrido()));
  // Enquanto nenhum navegador mostrou a primeira tela, o cartão "Inicialização" aparece.
  const iniciando = () => coletando() && coleta.janelas.length > 0 && !coleta.janelas.some((j) => j.quadro) && !coleta.vistos;

  async function parar() {
    await pararColeta();
    avisar("Coleta pausada", false, { texto: "O que já foi achado está salvo. Repita a busca para continuar.", acao: { rotulo: "Projetos", fazer: () => ir("projetos") } });
  }
  async function whatsapp(tel: string | null) {
    if (!ehCelular(tel)) return avisar("Este número não parece ser celular.", true);
    await openUrl(`https://wa.me/55${tel!.replace(/\D/g, "").replace(/^55/, "")}`);
  }

  return (
    <div class="pagina">
      <div class="flex" style={{ "font-size": "13px", color: "var(--texto-2)", "flex-wrap": "wrap", gap: "12px" }}>
        <span class="rot">COLETA</span>
        <span>·</span>
        <Show
          when={coletando()}
          fallback={<span style={{ color: "var(--tinta)" }}>{coleta.fimEm ? `Concluída em ${Math.max(1, minutos())} min` : "Parada"}</span>}
        >
          <span class="flex" style={{ gap: "6px", color: "var(--tinta)" }}><span class="ponto tick" style={{ color: "var(--marcador)" }} />Em andamento há {minutos()} min</span>
        </Show>
        <div class="cresce" />
        <Show
          when={coletando()}
          fallback={
            <>
              <Show when={coleta.projeto != null}><button class="bt" onClick={() => ir("projeto", { id: coleta.projeto! })}>Abrir projeto</button></Show>
              <button class="bt vermelho" onClick={props.nova}><Icone nome="iniciar" tamanho={13} traco={2} />Nova coleta</button>
            </>
          }
        >
          <button class="bt" onClick={() => { pararColeta(); props.nova(); }}>Cancelar</button>
          <button class="bt escuro" onClick={parar}><Icone nome="pausar" tamanho={14} traco={2.4} />Pausar</button>
        </Show>
      </div>

      <section aria-label="Busca" style={{ display: "flex", "flex-direction": "column", gap: "12px" }}>
        <div class="flex" style={{ gap: "28px", "align-items": "center" }}>
          <p class="frase cresce">
            Procurando <i>{coleta.palavras.join(", ")}</i> em <i>{coleta.locais.join(" · ")}</i>.
          </p>
          <Rota pct={pct()} />
        </div>
        <div class="flex" style={{ gap: "22px", "font-size": "13px", color: "var(--texto-2)", "flex-wrap": "wrap" }}>
          <span>Buscas <b class="mono" style={{ color: "var(--tinta)", "font-weight": 500 }}>{coleta.totalBuscas}</b></span>
          <span>Processos <b class="mono" style={{ color: "var(--tinta)", "font-weight": 500 }}>{coleta.janelas.length || config()?.janelas || "—"}</b></span>
          <span>Navegador <b style={{ color: "var(--tinta)", "font-weight": 500 }}>Chromium, dentro do app</b></span>
          <span>Máximo <b class="mono" style={{ color: "var(--tinta)", "font-weight": 500 }}>{coleta.maximo}</b> por busca</span>
          <Show when={!coletando()}><a style={{ "margin-left": "auto" }} onClick={props.nova}>Editar busca</a></Show>
        </div>
        <Show when={coleta.aviso}><p class="sub" style={{ margin: 0, color: "var(--marcador)" }}>{coleta.aviso}</p></Show>
      </section>

      <div class="flex" style={{ gap: "28px", "flex-wrap": "wrap", "align-items": "flex-start" }}>
        <section aria-label="Estúdio ao vivo" style={{ flex: "999 1 560px", "min-width": 0, display: "flex", "flex-direction": "column", gap: "12px" }}>
          <div class="flex" style={{ "align-items": "baseline", gap: "14px", "flex-wrap": "wrap" }}>
            <h2 class="h">Estúdio ao vivo</h2>
            <span class="sub">{coleta.janelas.length} {coleta.janelas.length === 1 ? "navegador" : "navegadores"} na tela · sites em segundo plano</span>
            <div class="cresce" />
            <div class="radios" role="radiogroup" aria-label="Modo do estúdio">
              <For each={[["mosaico", "Mosaico"], ["foco", "Foco"], ["lista", "Lista"]] as const}>
                {([v, n]) => <button role="radio" aria-checked={modo() === v} onClick={() => setModo(v)}>{n}</button>}
              </For>
            </div>
          </div>
          <Show when={iniciando()}>
            <Inicializacao />
          </Show>
          <Show when={modo() !== "lista"}>
            <div class="estudio" classList={{ foco: modo() === "foco" }}>
              <Index each={coleta.janelas}>
                {(j, i) => {
                  const s = () => situacao(j().situacao);
                  return (
                    <Show when={modo() === "mosaico" || foco() === i}>
                      <div class="janela" classList={{ ativa: foco() === i && modo() === "mosaico" }} onClick={() => setFoco(i)} title={j().busca}>
                        <div class="janela-barra">
                          <b style={{ "font-weight": 600 }}>{i + 1}</b>
                          <span class="janela-url">{j().url}</span>
                          <span class="flex" style={{ gap: "5px", color: s().c }}>
                            <Show when={s().vivo}><span class="ponto tick" /></Show>{s().t}
                          </span>
                        </div>
                        <div class="janela-tela">
                          <Show
                            when={j().quadro}
                            fallback={
                              <>
                                <FundoMapa />
                                <span class="sub" style={{ position: "absolute", left: "12px", bottom: "10px" }}>{j().erro ?? j().busca}</span>
                              </>
                            }
                          >
                            <img src={j().quadro!} alt={`Janela ${i + 1}: ${j().busca}`} />
                            {/* O navegador fecha quando a busca acaba: a imagem para ali. */}
                            <Show when={j().situacao === "livre"}><span class="janela-fim">Busca concluída · última imagem</span></Show>
                          </Show>
                          <span class="mono" style={{ position: "absolute", right: "8px", bottom: "8px", "font-size": "10px", padding: "2px 6px", background: "rgba(255,255,255,.9)", "border-radius": "3px" }}>{j().achados} achados</span>
                        </div>
                      </div>
                    </Show>
                  );
                }}
              </Index>
              <Show when={modo() === "mosaico"}>
                <div class="janela escura">
                  <div class="janela-barra">
                    <b style={{ "font-weight": 600 }}>{coleta.janelas.length + 1}</b>
                    <span class="janela-url">sem janela · requisições HTTP</span>
                    <span style={{ color: "var(--no-escuro)" }}>Segundo plano</span>
                  </div>
                  <div style={{ flex: 1, display: "flex", "min-height": 0 }}>
                    <div class="log cresce">
                      <For each={coleta.registros.slice(0, 14)}>
                        {(r) => (
                          <div>
                            <span style={{ color: "var(--texto-3)" }}>{fmt.hora(r.quando)}</span>{" "}
                            <span style={{ color: r.tipo === "erro" ? "#F2A493" : r.tipo === "site" ? "#9CC5B5" : r.tipo === "fim" ? "#F5F3EE" : "#B8B2A7" }}>
                              {r.tipo === "lugar" ? "achou" : r.tipo === "site" ? "e-mail" : r.tipo}
                            </span>{" "}
                            {r.texto}
                          </div>
                        )}
                      </For>
                    </div>
                    <div style={{ width: "120px", padding: "12px", "border-left": "1px solid rgba(245,243,238,.08)", display: "flex", "flex-direction": "column", "justify-content": "center", gap: "8px", color: "var(--papel)" }}>
                      <span style={{ font: "400 34px/1 var(--serif)" }}>{coleta.enriquecendo ? coleta.enriquecendo.feitos : fmt.num(coleta.vistos)}</span>
                      <span style={{ "font-size": "10px", color: "var(--no-escuro)" }}>{coleta.enriquecendo ? `de ${coleta.enriquecendo.total} sites visitados` : "empresas lidas nesta coleta"}</span>
                    </div>
                  </div>
                </div>
              </Show>
            </div>
          </Show>
          {/* Modo Lista: cada janela numa linha, sem as imagens (antes ficava em branco). */}
          <Show when={modo() === "lista"}>
            <table class="tabela">
              <thead>
                <tr><th style={{ width: "40px" }}>#</th><th>Busca</th><th>Situação</th><th style={{ "text-align": "right" }}>Achados</th></tr>
              </thead>
              <tbody>
                <Index each={coleta.janelas}>
                  {(j, i) => {
                    const s = () => situacao(j().situacao);
                    return (
                      <tr>
                        <td class="mono">{i + 1}</td>
                        <td>
                          <div class="nome">{j().busca}</div>
                          <div class="sub mono" style={{ "font-size": "11px" }}>{j().url}</div>
                        </td>
                        <td><span class="flex" style={{ gap: "6px", color: s().c }}><Show when={s().vivo}><span class="ponto tick" /></Show>{j().erro ?? s().t}</span></td>
                        <td class="mono" style={{ "text-align": "right" }}>{fmt.num(j().achados)}</td>
                      </tr>
                    );
                  }}
                </Index>
                <tr>
                  <td class="mono">{coleta.janelas.length + 1}</td>
                  <td><div class="nome">Sites em segundo plano</div><div class="sub">sem janela · requisições HTTP</div></td>
                  <td class="sub">{coleta.enriquecendo ? `visitando ${coleta.enriquecendo.feitos} de ${coleta.enriquecendo.total}` : coletando() ? "aguardando" : "concluído"}</td>
                  <td class="mono" style={{ "text-align": "right" }}>{fmt.num(coleta.vistos)}</td>
                </tr>
              </tbody>
            </table>
          </Show>
        </section>

        <aside aria-label="Andamento" style={{ flex: "1 1 280px", "max-width": "320px", display: "flex", "flex-direction": "column", gap: "20px" }}>
          <div>
            <div class="flex" style={{ "align-items": "baseline", "justify-content": "space-between" }}>
              <span class="grande-num">{Math.round(pct())}<small>%</small></span>
              <span class="sub" style={{ "text-align": "right", "white-space": "pre-line" }}>{fase()}</span>
            </div>
            <div style={{ "margin-top": "16px" }}><Regua pct={pct()} /></div>
          </div>
          <dl class="dl">
            <div><dt>Ritmo</dt><dd>{Math.round(ritmo())} / min</dd></div>
            <div><dt>Tempo restante</dt><dd>{restante()}</dd></div>
            <div><dt>Na fila</dt><dd>{Math.max(0, coleta.totalBuscas - coleta.buscasIniciadas)} {coleta.totalBuscas - coleta.buscasIniciadas === 1 ? "busca" : "buscas"}</dd></div>
          </dl>
          <div class="contagens">
            <For each={[
              ["Novos", coleta.novos, "var(--tinta)"],
              ["Telefone", conta().telefone, "var(--mata)"],
              ["Site", conta().site, "var(--rio)"],
              ["Nota 4,5+", conta().nota, "var(--ocre)"],
            ] as const}>
              {([n, v, c]) => (
                <div>
                  <span>{n}</span>
                  <div class="barra"><i class="encher" style={{ width: `${(Number(v) / Math.max(1, coleta.vistos)) * 100}%`, background: c }} /></div>
                  <span>{fmt.num(Number(v))}</span>
                </div>
              )}
            </For>
          </div>
          <CartaoIa />
          <div class="quadro">
            <span class="rot-3">AO TERMINAR</span>
            <For each={[["emails", "Buscar e-mails nos sites"], ["ia", "Avaliar os leads com a IA"], ["funil", "Mostrar os leads no Funil"]] as const}>
              {([k, n]) => (
                <button class="caixa" role="checkbox" aria-checked={coleta.ao[k]} onClick={() => setColeta("ao", k, (v) => !v)}>
                  <span class="q">{coleta.ao[k] ? "✓" : ""}</span>{n}
                </button>
              )}
            </For>
            <Show when={coleta.enriquecendo}>
              {(e) => <span class="sub">Visitando sites: {e().feitos} de {e().total}</span>}
            </Show>
          </div>
        </aside>
      </div>

      <section aria-label="Leads e atividade" class="flex" style={{ gap: "28px", "flex-wrap": "wrap", "align-items": "flex-start" }}>
        <div style={{ flex: "999 1 560px", "min-width": 0, display: "flex", "flex-direction": "column" }}>
          <div class="secao-topo">
            <h2 class="h">Leads desta coleta</h2>
            <span class="rot">{fmt.num(coleta.achados.length)} · ATUALIZA SOZINHO</span>
            <div class="cresce" />
            <For each={[["todos", "Todos", coleta.achados.length], ["telefone", "Com telefone", conta().telefone], ["semsite", "Sem site", conta().semSite]] as const}>
              {([v, n, q]) => (
                <a style={{ "font-size": "13px", color: filtro() === v ? "var(--tinta)" : "var(--texto-2)", "font-weight": filtro() === v ? 500 : 400 }} onClick={() => setFiltro(v)}>
                  {n}{v !== "todos" ? ` ${q}` : ""}
                </a>
              )}
            </For>
          </div>
          <div style={{ "overflow-x": "auto" }}>
            <Show when={linhas().length} fallback={<p class="vazio">Os leads aparecem aqui assim que as janelas acham as empresas.</p>}>
              <table class="tabela" style={{ "min-width": "720px" }}>
                <tbody>
                  <For each={linhas()}>
                    {(r) => (
                      <tr class="subir">
                        <td class="mono" style={{ width: "48px", "font-size": "11px", color: "var(--texto-3)" }}>{fmt.hora(r.quando)}</td>
                        <td>
                          <div class="nome flex" style={{ gap: "8px", "flex-wrap": "wrap" }}>{r.nome}<EtiquetaIa lead={r.lead} /></div>
                          <div class="sub">{[r.categoria, r.bairro].filter(Boolean).join(" · ") || "—"}</div>
                        </td>
                        <td class="estrela">★ {fmt.nota(r.nota)}</td>
                        <td class="mono" style={{ "font-size": "12px", color: "var(--texto-2)", "white-space": "nowrap" }}>{r.telefone ?? "—"}</td>
                        <td>
                          <span class="flex" style={{ gap: "6px", "font-size": "12px", color: r.site ? "var(--tinta)" : "var(--texto-3)" }}>
                            <span class="ponto" style={{ color: r.site ? "var(--mata)" : "var(--linha-16)" }} />
                            {r.site ? r.site.replace(/^https?:\/\/(www\.)?/, "").replace(/\/$/, "") : "sem site"}
                          </span>
                        </td>
                        <td style={{ "text-align": "right", "white-space": "nowrap" }}>
                          <span style={{ display: "inline-flex", gap: "6px" }}>
                            <button class="ic" aria-label="Abrir WhatsApp" disabled={!ehCelular(r.telefone)} onClick={() => whatsapp(r.telefone)}><Icone nome="whatsapp" tamanho={15} traco={1.6} /></button>
                            <button class="ic" aria-label="Copiar contato" disabled={!r.telefone} onClick={() => copiar(`${r.nome} ${r.telefone ?? ""}`.trim())}><Icone nome="copiar" tamanho={15} traco={1.6} /></button>
                          </span>
                        </td>
                      </tr>
                    )}
                  </For>
                </tbody>
              </table>
            </Show>
          </div>
        </div>
        <div style={{ flex: "1 1 280px", "max-width": "320px", display: "flex", "flex-direction": "column" }}>
          <div class="secao-topo"><h2 class="h">Linha do tempo</h2></div>
          <ul class="linha-tempo">
            <For each={coleta.registros.filter((r) => r.tipo !== "lugar").slice(0, 12)}>
              {(r) => (
                <li>
                  <span class="mono">{fmt.hora(r.quando)}</span>
                  <span class="ponto" style={{ color: r.tipo === "erro" ? "var(--marcador)" : r.tipo === "fim" || r.tipo === "site" ? "var(--mata)" : "var(--tinta)" }} />
                  <span>{r.texto}</span>
                </li>
              )}
            </For>
          </ul>
        </div>
      </section>
    </div>
  );
}

/** Cartão escuro "Inicialização" do canvas: um navegador por linha, até a primeira tela chegar. */
function Inicializacao() {
  // Primeira linha: o navegador da coleta. Sem Chrome nem Edge no PC, o Chromium embarcado é
  // baixado aqui na primeira vez; a linha usa o estado "abrindo" (mesma animação) e mostra o %.
  const preparo = () => {
    const p = coleta.preparo;
    if (p.estado === "baixando") return { nome: "Baixando navegador", estado: "abrindo" as const, texto: `${p.pct}%` };
    if (p.estado === "extraindo") return { nome: "Instalando navegador", estado: "abrindo" as const, texto: "instalando" };
    if (p.estado === "dividindo") return { nome: "Dividindo a área entre as janelas", estado: "abrindo" as const, texto: "no mapa" };
    if (p.estado === "erro") return { nome: "Preparando perfil", estado: "erro" as const, texto: "erro" };
    return { nome: "Preparando perfil", estado: p.estado === "pronto" ? ("pronto" as const) : ("abrindo" as const), texto: p.estado === "pronto" ? "pronto" : "abrindo" };
  };
  const texto = { aguarda: "aguarda", abrindo: "abrindo", pronto: "pronto", erro: "erro" };
  const linhas = () => [
    preparo(),
    ...coleta.janelas.map((j, i) => ({ nome: `Navegador ${i + 1}`, estado: j.navegador, texto: texto[j.navegador] })),
  ];
  return (
    <section class="boot" aria-label="Inicialização" aria-live="polite">
      <div class="flex" style={{ "justify-content": "space-between", "align-items": "baseline" }}>
        <h2 class="serif" style={{ margin: 0, "font-size": "24px" }}>Inicialização</h2>
        <span class="mono" style={{ "font-size": "11px", color: "var(--no-escuro)" }}>ABRINDO NAVEGADORES</span>
      </div>
      <For each={linhas()}>
        {(l) => (
          <div class="boot-linha" data-estado={l.estado}>
            <span class="boot-ic">{l.estado === "pronto" ? "✓" : l.estado === "erro" ? "!" : ""}</span>
            <span>{l.nome}</span>
            <div class="boot-barra"><div /></div>
            <span class="mono">{l.texto}</span>
          </div>
        )}
      </For>
      <div class="flex" style={{ gap: "10px" }}>
        <button class="bt boot-bt" onClick={() => pararColeta()}>Interromper</button>
        <span style={{ "font-size": "12px", color: "var(--no-escuro)" }}>Na primeira execução pode levar alguns segundos.</span>
      </div>
    </section>
  );
}
