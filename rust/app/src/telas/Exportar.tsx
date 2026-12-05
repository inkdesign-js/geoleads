import { createSignal, For, Show } from "solid-js";
import { open } from "@tauri-apps/plugin-dialog";
import { revealItemInDir } from "@tauri-apps/plugin-opener";
import { api, fmt, type Formato, type Projeto } from "../api";
import { avisar, Dialogo, Icone, tentar } from "../ui";

const FORMATOS: { f: Formato; nome: string; texto: string }[] = [
  { f: "xlsx", nome: "Excel", texto: ".xlsx com abas e filtros" },
  { f: "csv", nome: "CSV", texto: "para CRMs e importações" },
  { f: "json", nome: "JSON", texto: "para integrações" },
];

/** Colunas da planilha, na ordem em que saem. */
const COLUNAS = ["Nome", "Telefone", "WhatsApp", "E-mail", "Site", "Endereço", "Categoria", "Nota", "Avaliações", "Instagram", "Facebook", "Score", "Etapa", "Bairro", "Cidade", "Horário", "Latitude", "Longitude", "Mapa"];
/** Colunas que só existem no Excel (CSV e JSON não têm). */
const SO_EXCEL = new Set(["WhatsApp", "Bairro", "Cidade", "Horário"]);
const PRESETS: Record<string, string[]> = {
  "Prospecção": ["Nome", "Telefone", "WhatsApp", "E-mail", "Site", "Endereço", "Categoria", "Nota", "Avaliações", "Instagram", "Facebook", "Score"],
  Completo: COLUNAS,
  Mapa: ["Nome", "Endereço", "Bairro", "Cidade", "Latitude", "Longitude", "Mapa"],
};

const ler = (k: string) => {
  try {
    return localStorage.getItem(k);
  } catch {
    return null;
  }
};
const gravar = (k: string, v: string) => {
  try {
    localStorage.setItem(k, v);
  } catch {
    /* sem armazenamento local: só não lembra */
  }
};

/** Modal "Levar os leads para onde?": formato, pasta e nome, filtro de e-mail e colunas. */
export default function Exportar(props: { projeto: Projeto; qualificados?: number; arriscados?: number; fechar: () => void }) {
  const [formato, setFormato] = createSignal<Formato>((ler("exportar-formato") as Formato) || "xlsx");
  const [so, setSo] = createSignal(false);
  const [arriscados, setArriscados] = createSignal(false);
  const [pasta, setPasta] = createSignal(ler("exportar-pasta") ?? "");
  const [nome, setNome] = createSignal(props.projeto.name.normalize("NFD").replace(/[̀-ͯ]/g, "").replace(/[^\w]+/g, "-").replace(/^-|-$/g, "").toLowerCase() || "leads");
  const [cols, setCols] = createSignal<string[]>(JSON.parse(ler("exportar-colunas") ?? "null") ?? PRESETS["Prospecção"]);
  const [menu, setMenu] = createSignal(false);
  const [salvando, setSalvando] = createSignal(false);

  const disponiveis = () => (formato() === "xlsx" ? COLUNAS : COLUNAS.filter((c) => !SO_EXCEL.has(c)));
  const marcadas = () => disponiveis().filter((c) => cols().includes(c));
  const preset = () => Object.entries(PRESETS).find(([, v]) => v.length === cols().length && v.every((c) => cols().includes(c)))?.[0] ?? "Personalizado";
  const total = () => (so() ? (props.qualificados ?? 0) + (arriscados() ? props.arriscados ?? 0 : 0) : props.projeto.leads);
  const sep = () => (pasta().includes("/") && !pasta().includes("\\") ? "/" : "\\");
  const pastaVisivel = () => (pasta() ? pasta().replace(/[\\/]?$/, sep()) : "");

  const alternar = (c: string) => {
    if (c === "Nome") return; // o nome sempre vai
    setCols((v) => (v.includes(c) ? v.filter((x) => x !== c) : [...v, c]));
  };

  async function escolherPasta() {
    const d = await open({ directory: true, defaultPath: pasta() || undefined });
    if (typeof d === "string") setPasta(d);
  }

  async function exportar() {
    let dir = pasta();
    if (!dir) {
      const d = await open({ directory: true });
      if (typeof d !== "string") return;
      dir = d;
      setPasta(d);
    }
    const caminho = `${dir.replace(/[\\/]$/, "")}${sep()}${nome().trim() || "leads"}.${formato()}`;
    setSalvando(true);
    const r = await tentar(() => api.exportarPlanilha(props.projeto.id, caminho, formato(), so(), so() && arriscados(), cols()));
    setSalvando(false);
    if (!r) return;
    gravar("exportar-pasta", dir);
    gravar("exportar-formato", formato());
    gravar("exportar-colunas", JSON.stringify(cols()));
    props.fechar();
    avisar("Exportação concluída", false, {
      texto: `${fmt.num(r.linhas)} leads em ${r.caminho.split(/[\\/]/).pop()}`,
      acao: { rotulo: "Abrir pasta", fazer: () => revealItemInDir(r.caminho) },
    });
  }

  return (
    <Dialogo fechar={props.fechar} rotulo="Exportar leads" largura={640}>
      <div class="flex" style={{ "align-items": "flex-start" }}>
        <div class="cresce">
          <div class="rot">EXPORTAR · {fmt.num(total())} LEADS SELECIONADOS</div>
          <h2>Levar os leads para onde?</h2>
        </div>
        <button class="ic" onClick={props.fechar} aria-label="Fechar"><Icone nome="fechar" tamanho={14} /></button>
      </div>
      <div class="formatos" role="radiogroup" aria-label="Formato">
        <For each={FORMATOS}>
          {(x) => (
            <button class="formato" role="radio" aria-checked={formato() === x.f} onClick={() => setFormato(x.f)}>
              <span class="serif">{x.nome}</span>
              <span>{x.texto}</span>
            </button>
          )}
        </For>
      </div>
      <label class="salvar-como">
        Salvar como
        <span class="linha">
          <span class="mono fraco pasta" title={pasta()}>{pastaVisivel() || "Escolha a pasta"}</span>
          <input value={nome()} onInput={(e) => setNome(e.currentTarget.value.replace(/[\\/:*?"<>|]/g, ""))} aria-label="Nome do arquivo" />
          <span class="mono fraco">.{formato()}</span>
          <button type="button" class="bt peq" onClick={escolherPasta}>Alterar pasta</button>
        </span>
      </label>
      <div>
        <button class="caixa" role="checkbox" aria-checked={so()} onClick={() => setSo((v) => !v)}>
          <span class="q">{so() ? "✓" : ""}</span>Só leads com e-mail qualificado
          <Show when={props.qualificados != null}><span class="sub mono">{fmt.num(props.qualificados)}</span></Show>
        </button>
        <button class="caixa" role="checkbox" aria-checked={so() && arriscados()} disabled={!so()} style={{ "margin-top": "10px" }} onClick={() => setArriscados((v) => !v)}>
          <span class="q">{so() && arriscados() ? "✓" : ""}</span>Incluir e-mails arriscados
          <Show when={props.arriscados != null}><span class="sub mono">{fmt.num(props.arriscados)}</span></Show>
        </button>
      </div>
      <div>
        <div class="flex" style={{ "align-items": "baseline", gap: "10px", "margin-bottom": "4px", position: "relative" }}>
          <span class="serif" style={{ "font-size": "20px" }}>Colunas</span>
          <span class="mono fraco" style={{ "font-size": "11px" }}>{marcadas().length} / {disponiveis().length}</span>
          <span class="cresce" />
          <a role="button" onClick={() => setMenu((m) => !m)} aria-expanded={menu()}>{preset()} ▾</a>
          <Show when={menu()}>
            <div class="menu-flutuante" role="menu">
              <For each={Object.keys(PRESETS)}>
                {(k) => <button role="menuitem" onClick={() => { setCols(PRESETS[k]); setMenu(false); }}>{k}</button>}
              </For>
            </div>
          </Show>
        </div>
        <div class="colunas">
          <For each={disponiveis()}>
            {(c) => (
              <button class="caixa" role="checkbox" aria-checked={cols().includes(c)} onClick={() => alternar(c)} disabled={c === "Nome"}>
                <span class="q">{cols().includes(c) ? "✓" : ""}</span>{c}
              </button>
            )}
          </For>
        </div>
      </div>
      <div class="rodape">
        <span class="sub cresce">Se o arquivo existir, um número é adicionado ao nome.</span>
        <button class="bt texto" onClick={props.fechar}>Cancelar</button>
        <button class="bt escuro" disabled={salvando() || total() === 0} onClick={exportar}>
          {salvando() ? "Exportando…" : `Exportar ${fmt.num(total())} leads`}
        </button>
      </div>
    </Dialogo>
  );
}
