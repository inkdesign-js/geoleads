// Estado que vive além de uma tela: a rota atual e a coleta em andamento (ela continua quando o
// usuário troca de tela, e o menu mostra o ponto vermelho enquanto roda).
import { createSignal } from "solid-js";
import { createStore, produce } from "solid-js/store";
import { api, fmt, ouvir, type Area } from "./api";
import { avisar, tentar } from "./ui";

export type Tela =
  | "coleta" | "mapa" | "funil" | "agenda" | "projetos" | "base"
  | "automacoes" | "resultados" | "configuracoes" | "projeto" | "lead";
export type Rota = { tela: Tela; id?: number; lista?: number[]; origem?: string };

const [rota, setRota] = createSignal<Rota>({ tela: "projetos" });
export { rota };
export function ir(tela: Tela, extra: Omit<Rota, "tela"> = {}) {
  setRota({ tela, ...extra });
  document.querySelector(".conteudo")?.scrollTo(0, 0);
}

/** Aumenta quando os dados mudam fora da tela atual (fim de coleta, importação). */
const [versao, setVersao] = createSignal(0);
export { versao };
export const mudou = () => setVersao((v) => v + 1);

export type Janela = {
  busca: string; url: string; quadro: string | null; achadosBusca: number;
  achados: number; situacao: "abrindo" | "buscando" | "lendo" | "erro" | "livre"; erro: string | null;
  /** Abertura do navegador desta janela (cartão "Inicialização"). */
  navegador: "aguarda" | "abrindo" | "pronto" | "erro";
};
export type Achado = {
  quando: number; nome: string; categoria: string | null; nota: number | null; avaliacoes: number | null;
  telefone: string | null; site: string | null; bairro: string | null; posicao: number; janela: number;
  /** Coordenadas do Maps, para o mini mapa da coleta em andamento. */
  lat: number | null; lng: number | null;
  /** Lead gravado no banco (para a etiqueta da IA e para abrir a ficha). */
  lead: number | null;
};
export type Registro = { quando: number; tipo: "busca" | "lugar" | "erro" | "fim" | "site"; texto: string };
export type AoTerminar = { emails: boolean; ia: boolean; funil: boolean };

type EstadoColeta = {
  job: number | null; projeto: number | null; palavras: string[]; locais: string[]; maximo: number;
  inicio: number; fimEm: number | null; totalBuscas: number; buscasIniciadas: number;
  janelas: Janela[]; achados: Achado[]; novos: number; vistos: number; registros: Registro[];
  aviso: string | null; ao: AoTerminar; enriquecendo: { feitos: number; total: number } | null;
  /** Navegador da coleta: o do PC ou o Chromium embarcado, baixado na primeira vez. */
  preparo: { estado: "aguarda" | "baixando" | "extraindo" | "dividindo" | "pronto" | "erro"; pct: number };
  /** Limite de lugares de cada janela (o máximo por busca dividido pelas partes). 0 = usar `maximo`. */
  maxParte: number;
};

const [coleta, setColeta] = createStore<EstadoColeta>({
  job: null, projeto: null, palavras: [], locais: [], maximo: 120, inicio: 0, fimEm: null,
  totalBuscas: 0, buscasIniciadas: 0, janelas: [], achados: [], novos: 0, vistos: 0, registros: [],
  // A IA local vem pronta no pacote completo: avaliar ao terminar já começa ligado.
  aviso: null, ao: { emails: true, ia: true, funil: true }, enriquecendo: null,
  preparo: { estado: "aguarda", pct: 0 },
  maxParte: 0,
});
export { coleta, setColeta };

export const coletando = () => coleta.job != null;

/**
 * IA avaliando os leads, em tempo real: quem está sendo lido agora e o resultado de cada um.
 * No teste no Windows (12/2026) não havia como ver a IA trabalhando.
 */
export type ResultadoIa = { fase: "avaliando" | "avaliado"; score: number | null; modelo: string | null; descartar: string | null };
type EstadoIa = { ativo: boolean; feitos: number; total: number; atual: string | null; modelo: string | null; porLead: Record<number, ResultadoIa> };
const [ia, setIa] = createStore<EstadoIa>({ ativo: false, feitos: 0, total: 0, atual: null, modelo: null, porLead: {} });
export { ia };

/** Progresso de 0 a 100: buscas concluídas mais a fração das buscas em andamento. */
export function progresso(): number {
  if (!coleta.totalBuscas) return 0;
  if (coleta.fimEm) return 100;
  const ativas = coleta.janelas.filter((j) => j.situacao === "buscando" || j.situacao === "lendo");
  const feitas = Math.max(0, coleta.buscasIniciadas - ativas.length);
  const parcial = ativas.reduce((s, j) => s + Math.min(0.95, j.achadosBusca / Math.max(1, coleta.maxParte || coleta.maximo)), 0);
  return Math.min(99, ((feitas + parcial) / coleta.totalBuscas) * 100);
}

function registrar(tipo: Registro["tipo"], texto: string) {
  setColeta("registros", (r) => [{ quando: Date.now(), tipo, texto }, ...r].slice(0, 200));
}

type EventoColeta = {
  job: number; tipo: string; janela?: number; janelas?: number; palavra?: string; local?: string;
  nome?: string; categoria?: string | null; nota?: number | null; avaliacoes?: number | null;
  telefone?: string | null; site?: string | null; bairro?: string | null; posicao?: number;
  total?: number; novos?: number; erros?: string[]; mensagem?: string; estado?: string; pct?: number;
  lat?: number | null; lng?: number | null; lead?: number; buscas?: number; maxParte?: number;
};

let ouvindo = false;
/**
 * Eventos que chegam enquanto `iniciar_coleta` ainda não devolveu o número do trabalho. O
 * backend avisa "inicio" (quantas janelas) antes de responder; sem guardar esse aviso a lista
 * de janelas ficava vazia e o mosaico não mostrava nenhum navegador (teste no Windows, 12/2026).
 */
let esperandoJob = false;
let pendentes: EventoColeta[] = [];
let tratarColeta: (e: EventoColeta) => void = () => {};

const novaJanela = (): Janela => ({
  busca: "abrindo o navegador…", url: "about:blank", quadro: null, achadosBusca: 0, achados: 0, situacao: "abrindo", erro: null, navegador: "aguarda",
});

/** Garante que a janela `i` existe (se o aviso "inicio" se perdeu, ela nasce aqui). */
function garantirJanela(i: number | undefined) {
  if (i == null || i < 0 || i > 16 || coleta.janelas[i]) return;
  setColeta("janelas", (js) => {
    const out = [...js];
    while (out.length <= i) out.push(novaJanela());
    return out;
  });
}

/** Liga os ouvintes dos eventos do backend uma vez, na abertura do app. */
export function ouvirColeta() {
  if (ouvindo) return;
  ouvindo = true;
  ouvirAutomacoes();
  const meu = (e: { job: number }) => e.job === coleta.job;
  ouvir<{ job: number; janela: number; jpeg: string }>("quadro", (q) => {
    if (!meu(q)) return;
    garantirJanela(q.janela);
    setColeta("janelas", q.janela, "quadro", `data:image/jpeg;base64,${q.jpeg}`);
  });
  ouvir<EventoColeta>("coleta", (e) => {
    if (coleta.job == null && esperandoJob) {
      pendentes.push(e);
      return;
    }
    if (meu(e)) tratarColeta(e);
  });
  tratarColeta = (e) => {
    if (e.tipo !== "inicio" && e.tipo !== "preparo" && e.tipo !== "fim") garantirJanela(e.janela);
    switch (e.tipo) {
      case "inicio":
        setColeta("janelas", Array.from({ length: e.janelas ?? 1 }, novaJanela));
        setColeta("preparo", { estado: "aguarda", pct: 0 });
        // Com a busca repartida entre as janelas, cada parte conta como uma busca no progresso.
        if (e.buscas) setColeta("totalBuscas", e.buscas);
        if (e.maxParte != null) setColeta("maxParte", e.maxParte);
        break;
      case "preparo":
        setColeta("preparo", { estado: (e.estado ?? "aguarda") as EstadoColeta["preparo"]["estado"], pct: e.pct ?? 0 });
        break;
      case "navegador":
        // Só a primeira abertura de cada janela conta: depois disso a janela já está "pronta".
        if (coleta.janelas[e.janela!] && coleta.janelas[e.janela!].navegador !== "pronto") setColeta("janelas", e.janela!, "navegador", (e.estado ?? "abrindo") as Janela["navegador"]);
        break;
      case "busca":
        setColeta("buscasIniciadas", (n) => n + 1);
        setColeta("janelas", e.janela!, produce((j) => {
          j.busca = `${e.palavra} · ${e.local}`;
          // "· parte 2 de 3" é só o rótulo da janela, não entra no endereço da busca.
          const local = (e.local ?? "").replace(/ · parte \d+ de \d+$/, "");
          j.url = `google.com/maps/search/${encodeURIComponent(`${e.palavra} ${local}`).replace(/%20/g, "+")}`;
          j.situacao = "buscando";
          j.achadosBusca = 0;
          j.erro = null;
        }));
        registrar("busca", `Janela ${e.janela! + 1} procura ${e.palavra} em ${e.local}`);
        break;
      case "lugar":
        setColeta("janelas", e.janela!, produce((j) => {
          j.achados += 1;
          j.achadosBusca += 1;
          j.situacao = "lendo";
          j.url = `google.com/maps/place/${(e.nome ?? "").replace(/\s+/g, "+")}`;
        }));
        setColeta("vistos", (n) => n + 1);
        setColeta("novos", e.total ?? coleta.novos);
        setColeta("achados", (a) => [{
          quando: Date.now(), nome: e.nome ?? "", categoria: e.categoria ?? null, nota: e.nota ?? null,
          avaliacoes: e.avaliacoes ?? null, telefone: e.telefone ?? null, site: e.site ?? null,
          bairro: e.bairro ?? null, posicao: e.posicao ?? 0, janela: e.janela!,
          lat: e.lat ?? null, lng: e.lng ?? null, lead: e.lead ?? null,
        }, ...a].slice(0, 500));
        registrar("lugar", e.nome ?? "");
        break;
      case "erro":
        setColeta("janelas", e.janela!, produce((j) => { j.situacao = "erro"; j.erro = e.mensagem ?? "erro"; }));
        registrar("erro", `Janela ${e.janela! + 1}: ${e.mensagem}`);
        break;
      case "fim": {
        const projeto = coleta.projeto;
        setColeta(produce((c) => {
          c.job = null;
          c.fimEm = Date.now();
          c.janelas.forEach((j) => { if (j.situacao !== "erro") j.situacao = "livre"; });
          c.aviso = e.erros?.length ? e.erros.join("; ") : null;
        }));
        registrar("fim", `${fmt.num(e.novos ?? 0)} leads novos gravados`);
        avisar("Coleta concluída", false, { texto: `${fmt.num(e.novos ?? 0)} leads novos gravados.`, acao: projeto != null ? { rotulo: "Abrir", fazer: () => ir("projeto", { id: projeto }) } : undefined });
        mudou();
        if (projeto != null) depoisDaColeta(projeto);
        break;
      }
    }
  };
  ouvir<{ fase: string; lead: number; nome: string; feitos: number; total: number; modelo?: string | null; score?: number | null; descartar?: string | null }>("triagem", (e) => {
    if (e.fase === "avaliando") {
      // Leva nova: o contador recomeça, mas as marcas dos leads já avaliados ficam.
      if (e.feitos === 0) setIa({ ativo: true, feitos: 0, total: e.total, modelo: null });
      setIa({ ativo: true, atual: e.nome, total: e.total });
      setIa("porLead", e.lead, { fase: "avaliando", score: null, modelo: null, descartar: null });
    } else {
      setIa("porLead", e.lead, { fase: "avaliado", score: e.score ?? null, modelo: e.modelo ?? null, descartar: e.descartar ?? null });
      const fim = e.feitos >= e.total;
      setIa({ feitos: e.feitos, modelo: e.modelo ?? ia.modelo, ativo: !fim, atual: fim ? null : ia.atual });
    }
  });
  // Diz quem avaliou: a IA local (d1 / LFM3) ou as regras, e por quê. Antes, uma falha do
  // servidor caía nas regras sem aviso nenhum (teste no Windows, 12/2026).
  ouvir<{ tipo: string; modelo: string; total: number; motivo: string | null }>("ia", (e) => {
    const oque = e.tipo === "triagem" ? `${fmt.num(e.total)} ${e.total === 1 ? "lead avaliado" : "leads avaliados"}` : "Rascunho escrito";
    if (e.modelo === "regras" || e.modelo === "modelo-base" || e.motivo) {
      avisar("IA local não usada", true, {
        texto: `${oque} pelas regras simples. Motivo: ${e.motivo ?? "sem resposta da IA"}.`,
        acao: { rotulo: "Configurações", fazer: () => ir("configuracoes") },
      });
    } else {
      avisar(`${oque} pela IA local`, false, { texto: `Modelo ${e.modelo}, rodando neste computador.` });
    }
  });
  ouvir<{ tipo: string; nome?: string; feitos?: number; total?: number; comEmail?: number; emails?: string[]; erro?: string }>("enriquecimento", (e) => {
    if (e.tipo === "inicio") setColeta("enriquecendo", { feitos: 0, total: e.total ?? 0 });
    if (e.tipo === "lead") {
      setColeta("enriquecendo", { feitos: e.feitos ?? 0, total: e.total ?? 0 });
      if (e.emails?.length) registrar("site", `${e.nome}: ${e.emails.join(", ")}`);
    }
    if (e.tipo === "fim") {
      setColeta("enriquecendo", null);
      avisar("Sites visitados", !!e.erro, { texto: e.erro ?? `${fmt.num(e.comEmail ?? 0)} leads ganharam e-mail.` });
      mudou();
    }
  });
}

type EventoAutomacao = {
  id: number; nome: string; projeto: number | null; erro: string | null;
  efeitos: Record<string, Record<string, unknown>>[] | null;
};

/** Automações agendadas: avisa o que fizeram e começa a coleta que pedirem. */
export function ouvirAutomacoes() {
  ouvir<EventoAutomacao>("automacao", async (e) => {
    if (e.erro) return avisar(`Automação “${e.nome}” falhou`, true, { texto: e.erro });
    const efeitos = e.efeitos ?? [];
    const coleta_ = efeitos.map((x) => x.collect_requested).find(Boolean) as { keyword: string; location: string; max_places: number } | undefined;
    if (coleta_ && e.projeto != null && !coletando()) {
      await iniciarColeta(e.projeto, [coleta_.keyword], [coleta_.location], coleta_.max_places || 120);
      avisar(`Automação “${e.nome}” começou uma coleta`, false, { acao: { rotulo: "Ver", fazer: () => ir("coleta") } });
    } else if (efeitos.length) {
      avisar(`Automação “${e.nome}” rodou`, false, { texto: `${efeitos.length} ações aplicadas.` });
    }
    mudou();
  });
}

/** O que a caixa "Ao terminar" pede: buscar e-mails nos sites e avaliar com a IA. */
async function depoisDaColeta(projeto: number) {
  if (coleta.ao.emails) await tentar(() => api.enriquecer(projeto));
  if (coleta.ao.ia) {
    const leads = (await tentar(() => api.leads(projeto, ""))) ?? [];
    const ids = leads.filter((l) => l.score == null).map((l) => l.id).slice(0, 300);
    if (ids.length) {
      await tentar(() => api.triar(ids));
      mudou();
    }
  }
}

export async function iniciarColeta(projeto: number, palavras: string[], locais: string[], maximo: number, area: Area | null = null) {
  setColeta(produce((c) => {
    c.projeto = projeto; c.palavras = palavras; c.locais = locais; c.maximo = maximo;
    c.inicio = Date.now(); c.fimEm = null; c.totalBuscas = palavras.length * locais.length;
    c.buscasIniciadas = 0; c.janelas = []; c.achados = []; c.novos = 0; c.vistos = 0; c.registros = []; c.aviso = null;
    c.maxParte = 0;
  }));
  pendentes = [];
  esperandoJob = true;
  const id = await tentar(() => api.iniciarColeta(projeto, palavras, locais, maximo, area));
  esperandoJob = false;
  const chegaram = pendentes;
  pendentes = [];
  if (id != null) {
    setColeta("job", id);
    registrar("busca", `Coleta iniciada: ${palavras.length * locais.length} buscas`);
    for (const e of chegaram) if (e.job === id && coleta.job === id) tratarColeta(e);
    mudou();
    return true;
  }
  return false;
}

export async function pararColeta() {
  if (coleta.job != null) await api.parar(coleta.job);
}

/** Separa palavras ou locais digitados por linha, ";" ou ", " (projetos antigos). */
export const partes = (s: string) => s.split(/\n|;/).map((x) => x.trim()).filter(Boolean);
