import { createMemo, createSignal, For, Show } from "solid-js";
import { Dialogo, Icone } from "../ui";

/** Categorias comuns do Google Maps no Brasil, por grupo (os nomes que o Maps mostra). */
export const GRUPOS: [string, string[]][] = [
  ["ANIMAIS", ["Pet shop", "Banho e tosa pet", "Clínica veterinária", "Hotel para pets", "Adestrador de cães", "Loja de rações", "Aquário e pets"]],
  ["BELEZA", ["Barbearia", "Salão de beleza", "Manicure e pedicure", "Estúdio de sobrancelhas", "Clínica de estética", "Estúdio de tatuagem", "Spa", "Depilação"]],
  ["SAÚDE", ["Clínica odontológica", "Dentista", "Clínica médica", "Fisioterapeuta", "Psicólogo", "Nutricionista", "Laboratório", "Ótica", "Farmácia"]],
  ["ESPORTE", ["Academia", "Estúdio de pilates", "Crossfit", "Escola de natação", "Escola de artes marciais", "Estúdio de yoga", "Quadra esportiva"]],
  ["ALIMENTAÇÃO", ["Padaria", "Restaurante", "Pizzaria", "Hamburgueria", "Cafeteria", "Lanchonete", "Doceria", "Restaurante japonês", "Açaí", "Sorveteria", "Bar", "Cervejaria"]],
  ["COMÉRCIO", ["Loja de roupas", "Loja de calçados", "Loja de móveis", "Loja de materiais de construção", "Floricultura", "Papelaria", "Loja de presentes", "Joalheria", "Loja de celulares", "Mercado", "Hortifrúti", "Loja de cosméticos"]],
  ["AUTOMOTIVO", ["Oficina mecânica", "Auto elétrica", "Lava-rápido", "Funilaria e pintura", "Loja de autopeças", "Borracharia", "Concessionária", "Autoescola"]],
  ["SERVIÇOS", ["Imobiliária", "Escritório de contabilidade", "Escritório de advocacia", "Agência de marketing", "Gráfica", "Chaveiro", "Lavanderia", "Assistência técnica", "Despachante", "Seguradora", "Coworking"]],
  ["CASA E OBRA", ["Arquiteto", "Engenheiro civil", "Marcenaria", "Vidraçaria", "Serralheria", "Eletricista", "Encanador", "Dedetizadora", "Paisagismo", "Construtora"]],
  ["EDUCAÇÃO", ["Escola", "Escola de idiomas", "Curso pré-vestibular", "Escola de música", "Creche", "Escola de dança", "Escola de informática"]],
  ["EVENTOS E TURISMO", ["Hotel", "Pousada", "Salão de festas", "Buffet", "Fotógrafo", "Agência de viagens", "Decoração de festas"]],
];

const chave = (s: string) => s.normalize("NFD").replace(/[̀-ͯ]/g, "").toLowerCase();

/** Modal "Categorias": escolhe palavras-chave prontas e adiciona ou substitui as digitadas. */
export default function Categorias(props: { atuais: string[]; usar: (lista: string[], modo: "adicionar" | "substituir") => void; fechar: () => void }) {
  const [busca, setBusca] = createSignal("");
  const atuais = new Set(props.atuais.map(chave));
  const [marcadas, setMarcadas] = createSignal<string[]>(GRUPOS.flatMap(([, cs]) => cs).filter((c) => atuais.has(chave(c))));
  const [modo, setModo] = createSignal<"adicionar" | "substituir">("adicionar");
  let campo!: HTMLInputElement;

  const grupos = createMemo(() => {
    const t = chave(busca().trim());
    return GRUPOS.map(([g, cs]) => [g, t ? cs.filter((c) => chave(c).includes(t) || chave(g).includes(t)) : cs] as const).filter(([, cs]) => cs.length);
  });
  // Algo digitado que não está na lista também pode virar categoria.
  const livre = () => {
    const t = busca().trim();
    return t && !GRUPOS.some(([, cs]) => cs.some((c) => chave(c) === chave(t))) ? t : "";
  };
  const alternar = (c: string) => setMarcadas((m) => (m.includes(c) ? m.filter((x) => x !== c) : [...m, c]));
  const realce = (s: string) => {
    const t = busca().trim();
    const i = t ? chave(s).indexOf(chave(t)) : -1;
    if (i < 0) return s;
    return <>{s.slice(0, i)}<b>{s.slice(i, i + t.length)}</b>{s.slice(i + t.length)}</>;
  };

  return (
    <Dialogo fechar={props.fechar} rotulo="Escolher categorias" largura={620}>
      <div class="flex" style={{ "align-items": "baseline", gap: "12px" }}>
        <h2 style={{ margin: 0 }}>Categorias</h2>
        <span class="mono fraco" style={{ "font-size": "11px" }}>{marcadas().length} {marcadas().length === 1 ? "MARCADA" : "MARCADAS"}</span>
      </div>
      <label class="busca-linha">
        <Icone nome="busca" tamanho={16} />
        <input ref={(el) => { campo = el; setTimeout(() => campo.focus()); }} value={busca()} onInput={(e) => setBusca(e.currentTarget.value)} placeholder="Buscar categoria" aria-label="Buscar categoria" />
      </label>
      <div class="cat-grade">
        <Show when={livre()}>
          <div>
            <div class="rot-3">DIGITADA</div>
            <button class="caixa cat" role="checkbox" aria-checked={marcadas().includes(livre())} onClick={() => alternar(livre())}>
              <span class="q">{marcadas().includes(livre()) ? "✓" : ""}</span><span>Usar “{livre()}”</span>
            </button>
          </div>
        </Show>
        <For each={grupos()}>
          {([g, cs]) => (
            <div>
              <div class="rot-3">{g}</div>
              <For each={cs}>
                {(c) => (
                  <button class="caixa cat" role="checkbox" aria-checked={marcadas().includes(c)} onClick={() => alternar(c)}>
                    <span class="q">{marcadas().includes(c) ? "✓" : ""}</span><span>{realce(c)}</span>
                  </button>
                )}
              </For>
            </div>
          )}
        </For>
        <Show when={!grupos().length && !livre()}><p class="vazio">Nenhuma categoria com esse nome.</p></Show>
      </div>
      <div class="rodape">
        <div class="radios" role="radiogroup" aria-label="Como usar">
          <button role="radio" aria-checked={modo() === "adicionar"} onClick={() => setModo("adicionar")}>Adicionar</button>
          <button role="radio" aria-checked={modo() === "substituir"} onClick={() => setModo("substituir")}>Substituir</button>
        </div>
        <span class="cresce" />
        <button class="bt texto" onClick={props.fechar}>Cancelar</button>
        <button class="bt escuro" disabled={!marcadas().length} onClick={() => { props.usar(marcadas(), modo()); props.fechar(); }}>
          Usar {marcadas().length} {marcadas().length === 1 ? "categoria" : "categorias"}
        </button>
      </div>
    </Dialogo>
  );
}
