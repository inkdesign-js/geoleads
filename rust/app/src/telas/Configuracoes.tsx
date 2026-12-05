import { createEffect, createMemo, createResource, createSignal, For, onCleanup, Show, type JSX } from "solid-js";
import { open } from "@tauri-apps/plugin-dialog";
import { revealItemInDir } from "@tauri-apps/plugin-opener";
import { api, fmt, ouvir, type Config } from "../api";
import { mudou } from "../estado";
import { avisar, Icone, tentar } from "../ui";

function Linha(props: { titulo: string; texto: string; children: JSX.Element }) {
  return (
    <div class="cf-row">
      <div><div class="t">{props.titulo}</div><div class="d">{props.texto}</div></div>
      {props.children}
    </div>
  );
}

function Passo(props: { valor: number; min: number; max: number; passo?: number; mudar: (v: number) => void; rotulo: string }) {
  const p = () => props.passo ?? 1;
  return (
    <span class="passo">
      <button aria-label={`Menos ${props.rotulo}`} onClick={() => props.mudar(Math.max(props.min, props.valor - p()))}>−</button>
      <span>{props.valor}</span>
      <button aria-label={`Mais ${props.rotulo}`} onClick={() => props.mudar(Math.min(props.max, props.valor + p()))}>+</button>
    </span>
  );
}

export default function Configuracoes() {
  const [salvo, { mutate: mutateSalvo }] = createResource(api.config);
  const [c, setC] = createSignal<Config | null>(null);
  const [ia, { refetch: recarregarIa }] = createResource(api.iaEstado);
  const [legado, { refetch: recarregarLegado }] = createResource(api.legadoEncontrado);
  const [info] = createResource(api.baseInfo);
  const [baixando, setBaixando] = createSignal<Record<string, number>>({});
  const [importando, setImportando] = createSignal<string | null>(null);
  const [resultado, setResultado] = createSignal<{ importados: number; leads: number; problemas: string[] } | null>(null);
  createEffect(() => { const s = salvo(); if (s && !c()) setC(structuredClone(s)); });

  const desligar = [
    ouvir<{ nome: string; feito: number; total: number }>("download", (d) => setBaixando((b) => ({ ...b, [d.nome]: d.total ? d.feito / d.total : 0 }))),
    ouvir<{ nome: string; leads: number; ja: boolean }>("importacao", (p) => setImportando(`${p.nome}: ${p.ja ? "já importado" : `${fmt.num(p.leads)} leads`}`)),
  ];
  onCleanup(() => desligar.forEach((p) => p.then((f) => f())));

  const campo = <K extends keyof Config>(k: K, v: Config[K]) => setC((x) => (x ? { ...x, [k]: v } : x));
  const meta = (k: keyof Config["metas"], v: number) => setC((x) => (x ? { ...x, metas: { ...x.metas, [k]: v } } : x));
  const alteracoes = createMemo(() => {
    const a = c(), b = salvo();
    if (!a || !b) return 0;
    const planas = (x: Config) => ({ ...x, metas: undefined, ...Object.fromEntries(Object.entries(x.metas).map(([k, v]) => [`meta_${k}`, v])) }) as Record<string, unknown>;
    const pa = planas(a), pb = planas(b);
    return Object.keys(pa).filter((k) => JSON.stringify(pa[k]) !== JSON.stringify(pb[k])).length;
  });

  async function salvar() {
    const x = c();
    if (!x) return;
    const r = await tentar(() => api.salvarConfig(x));
    if (r) {
      mutateSalvo(r);
      setC(structuredClone(r));
      avisar("Configurações salvas");
      recarregarIa();
      mudou();
    }
  }
  async function escolherServidor() {
    const f = await open({ multiple: false, filters: [{ name: "llama-server", extensions: ["exe", ""] }] });
    if (typeof f === "string") campo("llama_server", f);
  }
  async function baixar(nome: string) {
    setBaixando((b) => ({ ...b, [nome]: 0 }));
    await tentar(() => api.baixarModelo(nome));
    setBaixando((b) => { const { [nome]: _, ...resto } = b; return resto; });
    recarregarIa();
  }
  async function importar(pastas?: string[]) {
    setImportando("começando…");
    const r = await tentar(() => api.importarLegado(pastas));
    setImportando(null);
    if (r) {
      setResultado(r);
      mudou();
    }
    recarregarLegado();
  }
  async function outraPasta() {
    const f = await open({ directory: true, multiple: false });
    if (typeof f === "string") importar([f]);
  }

  return (
    <div class="pagina">
      <div class="cf">
        <main>
          <div class="flex" style={{ "align-items": "flex-end" }}>
            <h1 style={{ margin: 0, font: "400 56px/1 var(--serif)", "letter-spacing": "-0.02em" }}>Configurações</h1>
            <div class="cresce" />
            <Show when={alteracoes()}><span class="flex sub" style={{ gap: "6px" }}><span class="ponto" style={{ color: "var(--marcador)" }} />{alteracoes()} {alteracoes() === 1 ? "alteração" : "alterações"}</span></Show>
            <button class="bt escuro alto" disabled={!alteracoes()} onClick={salvar}>Salvar</button>
          </div>
          <Show when={c()}>
            {(x) => (
              <>
                <h2>Você</h2>
                <p class="sub" style={{ margin: "0 0 8px" }}>Assina as mensagens e orienta a IA.</p>
                <Linha titulo="Seu nome" texto="Entra em [meu_nome] nos modelos."><input class="entrada" style={{ width: "260px" }} value={x().nome} onInput={(e) => campo("nome", e.currentTarget.value)} /></Linha>
                <Linha titulo="Sua empresa" texto="Entra em [minha_empresa]."><input class="entrada" style={{ width: "260px" }} value={x().empresa} onInput={(e) => campo("empresa", e.currentTarget.value)} /></Linha>
                <Linha titulo="O que você vende" texto="A IA usa para julgar se o lead combina com a sua oferta."><input class="entrada" style={{ width: "260px" }} value={x().oferta} placeholder="sites para clínicas" onInput={(e) => campo("oferta", e.currentTarget.value)} /></Linha>

                <h2>Coleta de dados</h2>
                <p class="sub" style={{ margin: "0 0 8px" }}>Vale para as próximas coletas.</p>
                <Linha titulo="Navegadores ao mesmo tempo" texto="Mais janelas terminam antes, mas pesam mais no computador."><Passo rotulo="janelas" valor={x().janelas} min={1} max={6} mudar={(v) => campo("janelas", v)} /></Linha>
                <Linha titulo="Mostrar as janelas do navegador" texto="Além do mosaico ao vivo dentro do app.">
                  <button class="sw" role="switch" aria-checked={x().navegador_visivel} aria-label="Mostrar janelas" onClick={() => campo("navegador_visivel", !x().navegador_visivel)} />
                </Linha>
                <Linha titulo="Páginas do site por empresa" texto="Mais páginas encontram mais e-mails, mas demoram mais."><Passo rotulo="páginas" valor={x().paginas_site} min={1} max={15} mudar={(v) => campo("paginas_site", v)} /></Linha>
                <Linha titulo="Limite total de empresas" texto="A coleta termina ao gravar este número de leads novos. Zero: sem limite.">
                  <input class="entrada mono" style={{ width: "120px", "text-align": "right" }} inputmode="numeric" value={x().limite_total} onInput={(e) => campo("limite_total", Math.max(0, Number(e.currentTarget.value.replace(/\D/g, "")) || 0))} aria-label="Limite total de empresas" />
                </Linha>

                <h2>Resultados</h2>
                <p class="sub" style={{ margin: "0 0 8px" }}>Usados na tela Resultados.</p>
                <Linha titulo="Ticket médio" texto="Valor médio de um cliente fechado, em reais.">
                  <input class="entrada mono" style={{ width: "120px", "text-align": "right" }} inputmode="decimal" value={x().ticket_medio} onInput={(e) => campo("ticket_medio", Math.max(0, Number(e.currentTarget.value.replace(",", ".")) || 0))} aria-label="Ticket médio" />
                </Linha>
                <Linha titulo="Metas do mês" texto="Leads, contatos, reuniões e clientes.">
                  <span class="flex" style={{ gap: "6px" }}>
                    <For each={[["leads", "Leads"], ["contatos", "Contatos"], ["reunioes", "Reuniões"], ["clientes", "Clientes"]] as const}>
                      {([k, n]) => <input class="entrada mono" title={n} aria-label={`Meta de ${n.toLowerCase()}`} style={{ width: "72px", "text-align": "right", padding: "0 8px" }} value={x().metas[k]} onInput={(e) => meta(k, Math.max(0, Number(e.currentTarget.value.replace(/\D/g, "")) || 0))} />}
                    </For>
                  </span>
                </Linha>

                <h2>IA local</h2>
                <p class="sub" style={{ margin: "0 0 8px" }}>Roda no seu computador, sem enviar dados para fora. Sem os modelos, o app usa regras simples.</p>
                <Linha titulo="llama-server" texto={baixando()["llama.cpp"] !== undefined ? `Baixando o llama.cpp · ${Math.round((baixando()["llama.cpp"] ?? 0) * 100)}%` : "Vazio: o app usa o do PC ou baixa o llama.cpp (36 MB)."}>
                  <span class="flex" style={{ gap: "6px" }}>
                    <input class="entrada" style={{ width: "220px" }} value={x().llama_server} placeholder={ia()?.servidor || "automático"} onInput={(e) => campo("llama_server", e.currentTarget.value)} />
                    <button class="bt" onClick={escolherServidor}>Escolher</button>
                  </span>
                </Linha>
                <For each={ia()?.modelos ?? []}>
                  {(m) => (
                    <Linha titulo={m.nome} texto={`${m.papel} · ${fmt.bytes(m.tamanho)}`}>
                      <Show when={!m.instalado} fallback={<span class="flex sub" style={{ gap: "6px" }}><span class="ponto" style={{ color: "var(--mata)" }} />instalado</span>}>
                        <Show when={baixando()[m.nome] !== undefined} fallback={<button class="bt" onClick={() => baixar(m.nome)}>Baixar</button>}>
                          <span class="flex" style={{ gap: "8px", width: "160px" }}><div class="barra cresce"><i style={{ width: `${(baixando()[m.nome] ?? 0) * 100}%` }} /></div><span class="mono">{Math.round((baixando()[m.nome] ?? 0) * 100)}%</span></span>
                        </Show>
                      </Show>
                    </Linha>
                  )}
                </For>
                <p class="flex sub" style={{ gap: "6px" }}>
                  <span class="ponto" style={{ color: ia()?.servidorOk && ia()?.modelos.every((m) => m.instalado) ? "var(--mata)" : "var(--ocre)" }} />
                  {ia()?.servidorOk && ia()?.modelos.every((m) => m.instalado) ? "IA pronta." : "IA por regras até o servidor e os dois modelos estarem prontos."}
                </p>

                <h2>Projetos do app anterior</h2>
                <p class="sub" style={{ margin: "0 0 8px" }}>A importação só lê os arquivos antigos e pode ser repetida: o que já veio é pulado.</p>
                <Linha titulo={legado()?.projetos ? `${fmt.num(legado()!.projetos)} projetos encontrados` : "Nenhum projeto encontrado"} texto={legado()?.pastas.join(" · ") || "Procurei nas pastas padrão do GeoLeads anterior."}>
                  <span class="flex" style={{ gap: "6px" }}>
                    <button class="bt" disabled={importando() != null} onClick={outraPasta}>Outra pasta</button>
                    <button class="bt vermelho" disabled={importando() != null || !legado()?.projetos} onClick={() => importar()}>Importar</button>
                  </span>
                </Linha>
                <Show when={importando()}><p class="sub">{importando()}</p></Show>
                <Show when={resultado()}>
                  {(r) => (
                    <div class="quadro">
                      <span>{fmt.num(r().importados)} projetos e {fmt.num(r().leads)} leads importados.</span>
                      <Show when={r().problemas.length > 0}>
                        <details><summary class="sub">{r().problemas.length} arquivos com problema</summary><For each={r().problemas}>{(p) => <div class="sub mono">{p}</div>}</For></details>
                      </Show>
                    </div>
                  )}
                </Show>
              </>
            )}
          </Show>
        </main>

        <aside style={{ display: "flex", "flex-direction": "column", gap: "16px", position: "sticky", top: "28px" }}>
          <span class="rot">ATALHOS</span>
          <div class="cartao" style={{ padding: "6px 16px" }}>
            <For each={[["Ctrl K", "Paleta de comandos: telas, ações, projetos e empresas"], ["Ctrl B", "Recolher ou abrir o menu"], ["↑ ↓", "Lead anterior e próximo na ficha"], ["Ctrl Enter", "Rodar a consulta na Base de dados"]] as const}>
              {([k, d]) => <div class="flex" style={{ padding: "10px 0", "border-bottom": "1px solid var(--linha-08)", "font-size": "13px" }}><span class="mono tok" style={{ height: "24px", "min-width": "70px", "justify-content": "center" }}>{k}</span><span class="muted">{d}</span></div>}
            </For>
          </div>
          <span class="rot" style={{ "margin-top": "8px" }}>DADOS</span>
          <div class="cartao" style={{ padding: "14px 16px", display: "flex", "flex-direction": "column", gap: "8px", "font-size": "13px" }}>
            <span class="muted">Tudo fica neste computador, num arquivo só, com cópia diária.</span>
            <span class="mono fraco" style={{ "font-size": "11px", "word-break": "break-all" }}>{info()?.caminho}</span>
            <a onClick={() => info() && revealItemInDir(info()!.caminho)}><Icone nome="projetos" tamanho={13} estilo={{ "vertical-align": "-2px", "margin-right": "4px" }} />Mostrar na pasta</a>
          </div>
          <span class="rot" style={{ "margin-top": "8px" }}>VERSÃO</span>
          <div class="flex sub"><span style={{ font: "600 15px var(--sans)", "letter-spacing": "-0.04em", color: "var(--tinta)" }}>GeoLeads</span><span style={{ font: "italic 15px var(--serif)", color: "var(--marcador)" }}>Pro</span><span class="mono">2.0.0-alpha.1</span></div>
        </aside>
      </div>
    </div>
  );
}
