// Ponte com o backend em Rust: cada função chama um comando do Tauri com os tipos certos.
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

export type Projeto = {
  id: number; name: string; keyword: string; location: string; niche: string | null;
  status: string; created_at: number; updated_at: number; leads: number;
};
export type Lead = {
  id: number; project_id: number; business_id: number; stage: string;
  score: number | null; tier: string | null; tags: string[]; notes: string | null;
  search_position: number | null; name: string; category: string | null;
  address: string | null; neighborhood: string | null; city: string | null;
  phone: string | null; website: string | null; rating: number | null;
  reviews: number | null; latitude: number | null; longitude: number | null;
  maps_url: string | null; emails: string[]; created_at: number;
};
export type Contato = { id: number; kind: string; value: string; source: string; verification: string | null };
export type Atividade = { id: number; kind: string; body: string; created_at: number };
export type Decisao = { question: string; option: string; probability: number; model: string; needs_review?: boolean };
export type Evento = {
  id: number; lead_id: number | null; kind: string; title: string;
  starts_at: number; ends_at: number; outcome: string | null; notes: string | null;
};
export type LeadDetalhe = {
  lead: Lead; contatos: Contato[]; atividades: Atividade[]; decisoes: Decisao[];
  eventos: Evento[]; horario: [string, string][];
};
export type Painel = { projetos: number; leads: number; por_etapa: Record<string, number>; ligacoes_hoje: number };
export type Config = {
  nome: string; empresa: string; oferta: string; llama_server: string;
  janelas: number; navegador_visivel: boolean;
  paginas_site: number; limite_total: number; ticket_medio: number;
  metas: { leads: number; contatos: number; reunioes: number; clientes: number };
};
export type Coleta = {
  id: number; project_id: number; started_at: number; finished_at: number | null; status: string | null;
  totals: { places_seen: number; leads_added: number; errors: number }; note: string | null;
};
export type BaseInfo = {
  caminho: string; bytes: number; tabelas: [string, number][];
  copias: { nome: string; bytes: number; quando: number }[]; integridade: string;
};
export type Consulta = { colunas: string[]; linhas: unknown[][]; cortada: boolean; ms: number };
export type Duplicado = { a: [number, string, number]; b: [number, string, number]; telefone: string };
export type SituacaoEmail = "qualificado" | "arriscado" | "invalido" | "sem_verificar";
export type Formato = "xlsx" | "csv" | "json";
export type Modelo = { id: number; name: string; channel: string; body: string; updated_at: number };
export type Automacao = {
  id: number; nome: string; projeto: number | null; ativa: boolean; regra: unknown;
  quando: string | null; proxima: number | null; ultima: number | null;
};
export type Preenchido = { texto: string; faltando: string[]; desconhecidas: string[]; whatsapp: string | null; email: string | null };
export type IaEstado = {
  modelos: { nome: string; papel: string; tamanho: number; instalado: boolean }[];
  servidor: string; servidorOk: boolean; pasta: string;
};
export type TipoRascunho = "WhatsappOpening" | "EmailOpening" | "CallScript" | "Summary";
export type Rascunho = { kind: TipoRascunho; text: string; model: string };
export type ProximoPasso = { stage: string | null; follow_up: number | null; follow_up_title: string | null; note: string };

export const ETAPAS = ["novo", "contatado", "respondeu", "reuniao", "cliente", "descartado"] as const;
export const NOME_ETAPA: Record<string, string> = {
  novo: "Novo", contatado: "Contatado", respondeu: "Respondeu",
  reuniao: "Reunião", cliente: "Cliente", descartado: "Descartado",
};
/** Etapas do funil como colunas, com a cor de cada uma. */
export const COLUNAS: { etapa: string; nome: string; cor: string }[] = [
  { etapa: "novo", nome: "Novos", cor: "var(--tinta)" },
  { etapa: "contatado", nome: "Contatados", cor: "var(--rio)" },
  { etapa: "respondeu", nome: "Responderam", cor: "var(--ocre)" },
  { etapa: "reuniao", nome: "Reunião", cor: "var(--mata)" },
  { etapa: "cliente", nome: "Clientes", cor: "var(--marcador)" },
];

/** Score do lead: o da IA quando existe; senão uma estimativa pelos dados públicos. */
export function scoreDe(l: Lead): number {
  if (l.score != null) return l.score;
  let s = 30;
  if (l.phone) s += 15;
  if (l.emails.length) s += 20;
  if (l.website) s += 10;
  if (l.rating != null) s += Math.round(Math.max(0, l.rating - 3.5) * 10);
  if ((l.reviews ?? 0) >= 50) s += 5;
  return Math.min(99, s);
}

export const ehCelular = (tel: string | null) => !!tel && /^\(?\d{2}\)?\s?9\d{4}/.test(tel.replace(/^\+55\s?/, ""));

export const RESULTADOS = [
  "interessado", "ligar depois", "não atendeu", "sem interesse",
  "reunião marcada", "número errado", "fechou",
];

export const api = {
  config: () => invoke<Config>("config"),
  salvarConfig: (config: Config) => invoke<Config>("salvar_config", { config }),
  painel: () => invoke<Painel>("painel"),
  projetos: () => invoke<Projeto[]>("projetos"),
  criarProjeto: (nome: string, palavra: string, local: string) =>
    invoke<number>("criar_projeto", { nome, palavra, local }),
  renomearProjeto: (id: number, nome: string) => invoke<void>("renomear_projeto", { id, nome }),
  excluirProjeto: (id: number) => invoke<void>("excluir_projeto", { id }),
  leads: (projeto: number | null, busca: string) => invoke<Lead[]>("leads", { projeto, busca }),
  lead: (id: number) => invoke<LeadDetalhe>("lead", { id }),
  mudarEtapa: (id: number, etapa: string) => invoke<void>("mudar_etapa", { id, etapa }),
  anotar: (id: number, texto: string) => invoke<number>("anotar", { id, texto }),
  agendar: (lead: number, tipo: string, titulo: string, quando: number, minutos?: number) =>
    invoke<number>("agendar", { lead, tipo, titulo, quando, minutos }),
  salvarNotas: (id: number, notas: string) => invoke<void>("salvar_notas", { id, notas }),
  salvarEtiquetas: (id: number, etiquetas: string[]) => invoke<void>("salvar_etiquetas", { id, etiquetas }),
  exportarPlanilha: (projeto: number, caminho: string, formato: Formato = "xlsx", soQualificados = false, incluirArriscados = false, colunas: string[] | null = null) =>
    invoke<{ caminho: string; linhas: number }>("exportar_planilha", { projeto, caminho, formato, soQualificados, incluirArriscados, colunas }),
  verificarEmails: (projeto: number, refazer = false) => invoke<number>("verificar_emails", { projeto, refazer }),
  baseInfo: () => invoke<BaseInfo>("base_info"),
  backupAgora: () => invoke<string>("backup_agora"),
  consultar: (sql: string) => invoke<Consulta>("consultar", { sql }),
  duplicados: () => invoke<Duplicado[]>("duplicados"),
  coletas: (projeto: number) => invoke<Coleta[]>("coletas", { projeto }),
  emailsSituacao: (projeto: number | null) => invoke<Record<string, SituacaoEmail>>("emails_situacao", { projeto }),
  legadoEncontrado: () => invoke<{ pastas: string[]; projetos: number }>("legado_encontrado"),
  importarLegado: (pastas?: string[]) =>
    invoke<{ importados: number; leads: number; problemas: string[] }>("importar_legado", { pastas }),
  iniciarColeta: (projeto: number, palavras: string[], locais: string[], maximo: number, area: Area | null = null) =>
    invoke<number>("iniciar_coleta", { projeto, palavras, locais, maximo, area }),
  cidades: (uf: string) => invoke<string[]>("cidades", { uf }),
  parar: (job: number) => invoke<boolean>("parar", { job }),
  enriquecer: (projeto: number) => invoke<number>("enriquecer", { projeto }),
  agenda: (de: number, ate: number) => invoke<Evento[]>("agenda", { de, ate }),
  planejarLigacoes: (projeto: number | null, dias: number) =>
    invoke<Evento[]>("planejar_ligacoes", { projeto, dias }),
  registrarResultado: (evento: number, resultado: string, retornoEm: number | null) =>
    invoke<ProximoPasso>("registrar_resultado", { evento, resultado, retornoEm }),
  exportarAgenda: (caminho: string) => invoke<number>("exportar_agenda", { caminho }),
  modelos: () => invoke<Modelo[]>("modelos"),
  salvarModelo: (nome: string, canal: string, corpo: string) =>
    invoke<number>("salvar_modelo", { nome, canal, corpo }),
  excluirModelo: (nome: string) => invoke<void>("excluir_modelo", { nome }),
  preencherModelo: (lead: number, corpo: string, assunto?: string) =>
    invoke<Preenchido>("preencher_modelo", { lead, corpo, assunto }),
  automacoes: () => invoke<Automacao[]>("automacoes"),
  criarAutomacao: (nome: string, projeto: number | null, regra: unknown, agenda: unknown | null) =>
    invoke<number>("criar_automacao", { nome, projeto, regra, agenda }),
  alternarAutomacao: (id: number, ativa: boolean) => invoke<void>("alternar_automacao", { id, ativa }),
  excluirAutomacao: (id: number) => invoke<void>("excluir_automacao", { id }),
  iaEstado: () => invoke<IaEstado>("ia_estado"),
  baixarModelo: (nome: string) => invoke<string>("baixar_modelo", { nome }),
  triar: (leads: number[]) => invoke<[number, Decisao[]][]>("triar", { leads }),
  rascunho: (lead: number, tipo: TipoRascunho) => invoke<Rascunho>("rascunho", { lead, tipo }),
};

/** Centro e zoom de uma área do mapa (a coleta varre a área em grade). */
export type Area = { latitude: number; longitude: number; zoom: number };

/** Contagens do modal "Conferindo e-mails". */
export type ContagemEmails = { qualificados: number; inconclusivos: number; invalidos: number; erros: number; sem_email: number; do_cache: number };
export type EventoVerificacao = {
  job: number; tipo: "inicio" | "lead" | "fim"; total?: number; feitos?: number; emails?: number; conferidos?: number;
  sintaxeRuim?: number; contagem: ContagemEmails; erro?: string | null; parado?: boolean;
};

/** Assina um evento do backend; devolve a função que cancela. */
export function ouvir<T>(nome: string, fn: (payload: T) => void): Promise<UnlistenFn> {
  return listen<T>(nome, (e) => fn(e.payload));
}

const dataHora = new Intl.DateTimeFormat("pt-BR", { dateStyle: "short", timeStyle: "short", timeZone: "America/Sao_Paulo" });
const hora = new Intl.DateTimeFormat("pt-BR", { hour: "2-digit", minute: "2-digit", timeZone: "America/Sao_Paulo" });
const numero = new Intl.NumberFormat("pt-BR");
const dataCurta = new Intl.DateTimeFormat("pt-BR", { day: "numeric", month: "short", timeZone: "America/Sao_Paulo" });
const moeda = new Intl.NumberFormat("pt-BR", { maximumFractionDigits: 1 });
export const fmt = {
  dataHora: (ms: number) => dataHora.format(new Date(ms)),
  hora: (ms: number) => hora.format(new Date(ms)),
  num: (n: number | null | undefined) => (n == null ? "—" : numero.format(n)),
  nota: (n: number | null | undefined) => (n == null ? "—" : n.toFixed(1).replace(".", ",")),
  bytes: (n: number) => `${(n / 1024 ** 3).toFixed(1).replace(".", ",")} GB`,
  mb: (n: number) => (n < 1024 ** 2 ? `${Math.max(1, Math.round(n / 1024))} KB` : `${numero.format(Math.round(n / 1024 ** 2))} MB`),
  data: (ms: number) => dataCurta.format(new Date(ms)).replace(".", ""),
  reais: (v: number) => (v >= 1000 ? `R$ ${moeda.format(v / 1000)} mil` : `R$ ${numero.format(Math.round(v))}`),
  pct: (a: number, b: number) => (b ? `${Math.round((a / b) * 100)}%` : "—"),
  relativo: (ms: number) => {
    const min = Math.round((Date.now() - ms) / 60000);
    if (min < 1) return "agora";
    if (min < 60) return `há ${min} min`;
    const h = Math.round(min / 60);
    if (h < 24) return `há ${h} h`;
    const d = Math.round(h / 24);
    return d === 1 ? "ontem" : `há ${d} dias`;
  },
};

export function erroTexto(e: unknown): string {
  return typeof e === "string" ? e : e instanceof Error ? e.message : JSON.stringify(e);
}
