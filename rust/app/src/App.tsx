import { createEffect, createMemo, createResource, createSignal, For, Match, onCleanup, onMount, Show, Switch } from "solid-js";
import { api, type Lead, type Projeto } from "./api";
import { coletando, ir, ouvirColeta, rota, versao, type Tela } from "./estado";
import { Avisos, Confirmacao, Icone, Marca, Pino, type NomeIcone } from "./ui";
import Coleta from "./telas/Coleta";
import Mapa from "./telas/Mapa";
import Funil from "./telas/Funil";
import Agenda from "./telas/Agenda";
import Projetos from "./telas/Projetos";
import Painel from "./telas/Painel";
import Ficha from "./telas/Ficha";
import Base from "./telas/Base";
import Automacoes from "./telas/Automacoes";
import Resultados from "./telas/Resultados";
import Configuracoes from "./telas/Configuracoes";

type Item = { tela: Tela; nome: string; icone: NomeIcone; anima: string };
const MENU: Item[] = [
  { tela: "coleta", nome: "Coleta", icone: "coleta", anima: "a-spin" },
  { tela: "mapa", nome: "Mapa de leads", icone: "mapa", anima: "a-bob" },
  { tela: "funil", nome: "Funil", icone: "funil", anima: "a-pulse" },
  { tela: "agenda", nome: "Agenda", icone: "agenda", anima: "a-swing" },
  { tela: "projetos", nome: "Projetos", icone: "projetos", anima: "a-bob" },
  { tela: "base", nome: "Base de dados", icone: "base", anima: "a-pulse" },
  { tela: "automacoes", nome: "Automações", icone: "automacoes", anima: "a-swing" },
  { tela: "resultados", nome: "Resultados", icone: "resultados", anima: "a-pulse" },
  { tela: "configuracoes", nome: "Configurações", icone: "configuracoes", anima: "a-swing" },
];

/** Tela a destacar no menu quando a rota é uma subtela. */
const PAI: Partial<Record<Tela, Tela>> = { projeto: "projetos", lead: "funil" };

const lerRecolhido = () => {
  try {
    return localStorage.getItem("menu-recolhido") === "1";
  } catch {
    return false;
  }
};

export default function App() {
  const [recolhido, setRecolhido] = createSignal(lerRecolhido());
  const [paleta, setPaleta] = createSignal(false);
  const [painel] = createResource(versao, () => api.painel().catch(() => null));
  ouvirColeta();

  createEffect(() => {
    try {
      localStorage.setItem("menu-recolhido", recolhido() ? "1" : "0");
    } catch {
      /* sem armazenamento local: só não lembra */
    }
  });

  const teclas = (e: KeyboardEvent) => {
    const mod = e.ctrlKey || e.metaKey;
    if (mod && e.key.toLowerCase() === "b") {
      e.preventDefault();
      setRecolhido((r) => !r);
    }
    if (mod && e.key.toLowerCase() === "k") {
      e.preventDefault();
      setPaleta((p) => !p);
    }
  };
  onMount(() => window.addEventListener("keydown", teclas));
  onCleanup(() => window.removeEventListener("keydown", teclas));

  const ativo = () => PAI[rota().tela] ?? rota().tela;
  const conta = (t: Tela): string => {
    const p = painel();
    if (!p) return "";
    const e = p.por_etapa;
    if (t === "funil") return String((e.contatado ?? 0) + (e.respondeu ?? 0) + (e.reuniao ?? 0) || "");
    if (t === "projetos") return String(p.projetos || "");
    if (t === "agenda") return String(p.ligacoes_hoje || "");
    if (t === "base") return p.leads ? new Intl.NumberFormat("pt-BR").format(p.leads) : "";
    return "";
  };

  return (
    <div class="casca">
      <nav class="sb" classList={{ recolhido: recolhido() }} aria-label="Navegação principal">
        <div class="sb-marca">
          <Pino tamanho={24} simples />
          <Marca />
        </div>
        <For each={MENU}>
          {(it, i) => (
            <button class="sb-it" aria-current={ativo() === it.tela ? "page" : undefined} aria-label={it.nome} onClick={() => ir(it.tela)}>
              <Icone nome={it.icone} tamanho={19} classe={it.anima} estilo={{ "animation-delay": `${i() * 0.15}s` }} />
              <span class="rotulo">{it.nome}</span>
              <Show when={!(it.tela === "coleta" && coletando())}><span class="conta">{conta(it.tela)}</span></Show>
              <span class="sb-tip">{it.nome}</span>
              <Show when={it.tela === "coleta" && coletando()}><span class="sb-vivo tick" /></Show>
            </button>
          )}
        </For>
        <div style={{ flex: 1, "min-height": "30px" }} />
        <button class="sb-it" onClick={() => setPaleta(true)} aria-label="Paleta de comandos">
          <Icone nome="comandos" tamanho={19} />
          <span class="rotulo">Buscar</span>
          <span class="conta">Ctrl K</span>
          <span class="sb-tip">Buscar · Ctrl K</span>
        </button>
        <button class="sb-recolher" onClick={() => setRecolhido((r) => !r)} aria-label={recolhido() ? "Expandir menu" : "Recolher menu"}>
          <Icone nome="recolher" tamanho={18} />
          <span class="rotulo sb-nome">Recolher menu</span>
          <span class="sb-atalho">Ctrl B</span>
        </button>
      </nav>
      <main class="conteudo">
        <Switch>
          <Match when={rota().tela === "coleta"}><Coleta /></Match>
          <Match when={rota().tela === "mapa"}><Mapa /></Match>
          <Match when={rota().tela === "funil"}><Funil /></Match>
          <Match when={rota().tela === "agenda"}><Agenda /></Match>
          <Match when={rota().tela === "projetos"}><Projetos /></Match>
          <Match when={rota().tela === "projeto"}><Painel id={rota().id!} /></Match>
          <Match when={rota().tela === "lead"}><Ficha id={rota().id!} lista={rota().lista ?? []} origem={rota().origem} /></Match>
          <Match when={rota().tela === "base"}><Base /></Match>
          <Match when={rota().tela === "automacoes"}><Automacoes /></Match>
          <Match when={rota().tela === "resultados"}><Resultados /></Match>
          <Match when={rota().tela === "configuracoes"}><Configuracoes /></Match>
        </Switch>
      </main>
      <Show when={paleta()}><Paleta fechar={() => setPaleta(false)} /></Show>
      <Confirmacao />
      <Avisos />
    </div>
  );
}

type Comando = { grupo: string; texto: string; detalhe?: string; icone?: NomeIcone; fazer: () => void };

/** Paleta de comandos (Ctrl K): telas, ações, projetos e leads pelo nome. */
function Paleta(props: { fechar: () => void }) {
  const [texto, setTexto] = createSignal("");
  const [sel, setSel] = createSignal(0);
  const [projetos] = createResource(() => api.projetos().catch(() => [] as Projeto[]));
  const [leads] = createResource(texto, (t) => (t.trim().length >= 2 ? api.leads(null, t).catch(() => [] as Lead[]) : Promise.resolve([] as Lead[])));
  let campo!: HTMLInputElement;
  onMount(() => campo.focus());

  const comandos = createMemo<Comando[]>(() => {
    const t = texto().trim().toLowerCase();
    const casa = (s: string) => !t || s.toLowerCase().includes(t);
    const acoes: Comando[] = [
      { grupo: "AÇÕES", texto: "Nova coleta", icone: "iniciar", fazer: () => ir("coleta") },
      { grupo: "AÇÕES", texto: "Exportar um projeto", icone: "exportar", fazer: () => ir("projetos") },
      { grupo: "AÇÕES", texto: "Planejar ligações da semana", icone: "telefone", fazer: () => ir("agenda") },
      { grupo: "AÇÕES", texto: "Fazer backup do banco agora", icone: "base", fazer: () => ir("base") },
      { grupo: "AÇÕES", texto: "Importar projetos do app anterior", icone: "projetos", fazer: () => ir("configuracoes") },
      ...MENU.map((m): Comando => ({ grupo: "IR PARA", texto: m.nome, icone: m.icone, fazer: () => ir(m.tela) })),
    ];
    const ps: Comando[] = (projetos() ?? [])
      .filter((p) => casa(`${p.name} ${p.location}`))
      .slice(0, 5)
      .map((p) => ({ grupo: "PROJETOS", texto: p.name, detalhe: p.location, fazer: () => ir("projeto", { id: p.id }) }));
    const ls: Comando[] = (leads() ?? []).slice(0, 6).map((l) => ({
      grupo: "LEADS", texto: l.name, detalhe: l.neighborhood ?? l.city ?? "", icone: "empresa",
      fazer: () => ir("lead", { id: l.id, lista: (leads() ?? []).map((x) => x.id), origem: "BUSCA" }),
    }));
    return [...acoes.filter((c) => casa(c.texto)), ...ps, ...ls];
  });
  createEffect(() => { texto(); setSel(0); });

  const executar = (c?: Comando) => {
    if (!c) return;
    props.fechar();
    c.fazer();
  };
  const tecla = (e: KeyboardEvent) => {
    const n = comandos().length;
    if (e.key === "ArrowDown") { e.preventDefault(); setSel((s) => (s + 1) % Math.max(1, n)); }
    if (e.key === "ArrowUp") { e.preventDefault(); setSel((s) => (s - 1 + n) % Math.max(1, n)); }
    if (e.key === "Enter") executar(comandos()[sel()]);
    if (e.key === "Escape") props.fechar();
  };
  // Destaca o trecho digitado em negrito, como no canvas.
  const realce = (s: string) => {
    const t = texto().trim();
    const i = t ? s.toLowerCase().indexOf(t.toLowerCase()) : -1;
    if (i < 0) return s;
    return <>{s.slice(0, i)}<b>{s.slice(i, i + t.length)}</b>{s.slice(i + t.length)}</>;
  };

  return (
    <div class="veu" onClick={(e) => e.target === e.currentTarget && props.fechar()}>
      <section class="paleta" role="dialog" aria-label="Paleta de comandos">
        <div class="paleta-busca">
          <Icone nome="busca" tamanho={18} />
          <input ref={campo} value={texto()} onInput={(e) => setTexto(e.currentTarget.value)} onKeyDown={tecla} placeholder="Buscar tela, ação, projeto ou empresa…" aria-label="Buscar" />
        </div>
        <div class="paleta-lista" role="listbox">
          <Show when={comandos().length} fallback={<p class="vazio" style={{ padding: "14px" }}>Nada encontrado.</p>}>
            <For each={comandos()}>
              {(c, i) => (
                <>
                  <Show when={i() === 0 || comandos()[i() - 1].grupo !== c.grupo}><div class="paleta-grupo rot-3">{c.grupo}</div></Show>
                  <div class="paleta-item" role="option" aria-selected={sel() === i()} onMouseEnter={() => setSel(i())} onClick={() => executar(c)}>
                    <Show when={c.icone} fallback={<span class="ponto" style={{ color: "var(--marcador)", margin: "0 5px" }} />}>
                      <Icone nome={c.icone!} tamanho={16} />
                    </Show>
                    <span>{realce(c.texto)}</span>
                    <Show when={c.detalhe}><span class="fraco">{c.detalhe}</span></Show>
                    <Show when={sel() === i() && !c.detalhe}><span class="fraco mono" style={{ "font-size": "11px" }}>Enter</span></Show>
                  </div>
                </>
              )}
            </For>
          </Show>
        </div>
        <div class="paleta-rodape"><span>↑↓ navegar</span><span>Enter executar</span><span>Esc fechar</span></div>
      </section>
    </div>
  );
}
