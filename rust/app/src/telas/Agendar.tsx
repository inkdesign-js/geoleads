import { createResource, createSignal, For, Show } from "solid-js";
import { api, type Lead } from "../api";
import { mudou } from "../estado";
import { avisar, Dialogo, tentar } from "../ui";

/** "2026-12-03T10:00" no horário de Brasília para o próximo dia útil às 10h. */
function sugestao(): string {
  const d = new Date(Date.now() - 3 * 3_600_000 + 86_400_000);
  while (d.getUTCDay() === 0 || d.getUTCDay() === 6) d.setUTCDate(d.getUTCDate() + 1);
  return `${d.toISOString().slice(0, 10)}T10:00`;
}

const TIPOS = [
  ["ligacao", "Ligação", 15],
  ["reuniao", "Reunião", 60],
  ["video", "Vídeo", 30],
] as const;

/** Marca ligação, reunião ou vídeo para um lead (escolhido aqui quando não vem pronto). */
export default function Agendar(props: { lead?: Lead; fechar: () => void; feito?: () => void }) {
  const [tipo, setTipo] = createSignal<(typeof TIPOS)[number][0]>("ligacao");
  const [quando, setQuando] = createSignal(sugestao());
  const [busca, setBusca] = createSignal("");
  const [escolhido, setEscolhido] = createSignal<Lead | undefined>(props.lead);
  const [titulo, setTitulo] = createSignal("");
  const [achados] = createResource(busca, (t) => (t.trim().length >= 2 ? api.leads(null, t) : Promise.resolve([] as Lead[])));
  const nomeTipo = () => TIPOS.find((t) => t[0] === tipo())![1];

  async function salvar() {
    const l = escolhido();
    if (!l) return avisar("Escolha o lead.", true);
    const ms = new Date(`${quando()}:00-03:00`).getTime();
    if (Number.isNaN(ms)) return avisar("Data ou hora inválida.", true);
    const t = titulo().trim() || `${nomeTipo()} · ${l.name}`;
    const minutos = TIPOS.find((x) => x[0] === tipo())![2];
    const id = await tentar(() => api.agendar(l.id, tipo(), t, ms, minutos));
    if (id == null) return;
    avisar(`${nomeTipo()} agendada`, false, { texto: t });
    mudou();
    props.feito?.();
    props.fechar();
  }

  return (
    <Dialogo fechar={props.fechar} rotulo="Agendar" largura={480}>
      <div>
        <div class="rot">AGENDA</div>
        <h2>Agendar {nomeTipo().toLowerCase()}</h2>
      </div>
      <div class="radios alto" role="radiogroup" aria-label="Tipo">
        <For each={TIPOS}>{([v, n]) => <button role="radio" aria-checked={tipo() === v} onClick={() => setTipo(v)}>{n}</button>}</For>
      </div>
      <Show
        when={escolhido()}
        fallback={
          <label class="campo">
            Lead
            <input value={busca()} onInput={(e) => setBusca(e.currentTarget.value)} placeholder="Nome da empresa" />
            <For each={(achados() ?? []).slice(0, 5)}>
              {(l) => <button class="opcao" onClick={() => setEscolhido(l)}><b>{l.name}</b><span class="sub">{l.neighborhood ?? l.city}</span></button>}
            </For>
          </label>
        }
      >
        {(l) => (
          <div class="flex"><span class="cresce"><b style={{ "font-weight": 500 }}>{l().name}</b> <span class="sub">{l().phone}</span></span>
            <Show when={!props.lead}><a onClick={() => setEscolhido(undefined)}>Trocar</a></Show>
          </div>
        )}
      </Show>
      <label class="campo">Quando (horário de Brasília)<input type="datetime-local" value={quando()} onInput={(e) => setQuando(e.currentTarget.value)} /></label>
      <label class="campo">Assunto (opcional)<input value={titulo()} onInput={(e) => setTitulo(e.currentTarget.value)} placeholder={`${nomeTipo()} · ${escolhido()?.name ?? "lead"}`} /></label>
      <div class="rodape">
        <button class="bt" onClick={props.fechar}>Cancelar</button>
        <button class="bt vermelho" onClick={salvar}>Agendar</button>
      </div>
    </Dialogo>
  );
}
