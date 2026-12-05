import { createSignal, For, onCleanup, onMount, Show } from "solid-js";
import { api, fmt, ouvir, type ContagemEmails, type EventoVerificacao, type Projeto } from "../api";
import { avisar, Dialogo, tentar } from "../ui";
import { mudou } from "../estado";

const ETAPAS = ["Sintaxe", "Domínio", "MX", "Riscos"];
const X = [14, 157, 300, 442];
const ZERO: ContagemEmails = { qualificados: 0, inconclusivos: 0, invalidos: 0, erros: 0, sem_email: 0, do_cache: 0 };

/** Modal "Conferindo e-mails": sintaxe, domínio, MX e riscos, sem enviar nada. */
export default function Verificar(props: { projeto: Projeto; refazer?: boolean; fechar: () => void }) {
  const [job, setJob] = createSignal<number | null>(null);
  const [fase, setFase] = createSignal<"abrindo" | "rodando" | "fim">("abrindo");
  const [emails, setEmails] = createSignal(0);
  const [conferidos, setConferidos] = createSignal(0);
  const [conta, setConta] = createSignal<ContagemEmails>(ZERO);
  const [parado, setParado] = createSignal(false);
  let inicio = Date.now();

  onMount(async () => {
    const solta = await ouvir<EventoVerificacao>("verificacao", (e) => {
      if (job() != null && e.job !== job()) return;
      setConta(e.contagem ?? ZERO);
      if (e.tipo === "inicio") {
        inicio = Date.now();
        setEmails(e.emails ?? 0);
        setFase("rodando");
      } else if (e.tipo === "lead") {
        setConferidos(e.conferidos ?? 0);
      } else {
        setFase("fim");
        setParado(!!e.parado);
        setConferidos((c) => (e.parado ? c : emails()));
        mudou();
        if (e.erro) avisar("A verificação parou", true, { texto: e.erro });
      }
    });
    onCleanup(solta);
    const id = await tentar(() => api.verificarEmails(props.projeto.id, props.refazer ?? false));
    if (id == null) props.fechar();
    else setJob(id);
  });

  const pct = () => (fase() === "fim" ? (parado() ? (emails() ? conferidos() / emails() : 0) : 1) : emails() ? conferidos() / emails() : 0);
  // Etapa acesa: a sintaxe é conferida antes de tudo; domínio e MX em seguida, e os riscos no fim.
  const atual = () => (fase() === "fim" ? 4 : fase() === "abrindo" ? 0 : pct() < 0.5 ? 1 : 2);
  const fimLinha = () => (fase() === "fim" ? X[3] : X[0] + (X[2] - X[0]) * (fase() === "abrindo" ? 0 : 0.5 + pct() / 2));
  const eta = () => {
    if (fase() !== "rodando" || conferidos() < 3) return "";
    const ms = ((Date.now() - inicio) / conferidos()) * (emails() - conferidos());
    const min = Math.max(1, Math.round(ms / 60000));
    return ` · ≈ ${min} min`;
  };
  const parar = () => {
    const j = job();
    if (j != null) tentar(() => api.parar(j));
  };

  const ITENS: { k: keyof ContagemEmails; nome: string; cor?: string }[] = [
    { k: "qualificados", nome: "Qualificados", cor: "var(--mata)" },
    { k: "inconclusivos", nome: "Inconclusivos", cor: "var(--ocre)" },
    { k: "invalidos", nome: "Inválidos", cor: "var(--marcador)" },
    { k: "erros", nome: "Erros" },
    { k: "sem_email", nome: "Sem e-mail" },
    { k: "do_cache", nome: "Do cache" },
  ];

  return (
    <Dialogo fechar={() => fase() !== "rodando" && props.fechar()} rotulo="Verificação de e-mails" largura={520}>
      <div>
        <div class="rot">VERIFICAÇÃO DE E-MAILS · {props.refazer ? "TODOS" : "PENDENTES"}</div>
        <h2 style={{ "font-size": "40px", "line-height": 1 }}>
          {fase() === "fim" ? (parado() ? "Verificação parada" : "E-mails conferidos") : <>Conferindo <i>{fmt.num(emails())}</i> e-mails</>}
        </h2>
        <p class="sub" style={{ margin: "10px 0 0", "font-size": "13px" }}>Nenhuma mensagem é enviada. Resultados válidos do cache são reaproveitados.</p>
      </div>
      <svg class="etapas-v" width="100%" height="64" viewBox="0 0 456 64" role="img" aria-label={`Etapa: ${ETAPAS[Math.min(atual(), 3)]}`}>
        <path d="M14 22H442" stroke="rgba(25,24,22,.18)" stroke-width="4" stroke-linecap="round" />
        <path d={`M14 22H${fimLinha()}`} stroke="#191816" stroke-width="4" stroke-linecap="round" style={{ transition: "d .4s ease" }} />
        <For each={X}>
          {(x, i) => (
            <Show
              when={i() === atual()}
              fallback={<circle cx={x} cy="22" r="7" fill="#FBFAF7" stroke={i() < atual() ? "#191816" : "rgba(25,24,22,.3)"} stroke-width="3" />}
            >
              <circle class="ping" cx={x} cy="22" r="7" fill="#C8381F" />
              <circle cx={x} cy="22" r="7" fill="#C8381F" />
            </Show>
          )}
        </For>
        <For each={ETAPAS}>
          {(n, i) => (
            <text x={X[i()] - (i() === 3 ? 28 : i() === 0 ? 14 : 20)} y="56" font-weight={i() === atual() ? 600 : 400} fill={i() === atual() ? "#C8381F" : i() > atual() ? "#736E65" : "#191816"}>{n}</text>
          )}
        </For>
      </svg>
      <div>
        <div class="flex" style={{ "align-items": "baseline", "justify-content": "space-between" }}>
          <span class="serif" style={{ "font-size": "54px", "line-height": 1 }}>{Math.round(pct() * 100)}<span style={{ "font-size": "30px" }}>%</span></span>
          <span class="mono sub">{fmt.num(conferidos())} / {fmt.num(emails())}{eta()}</span>
        </div>
        <div class="hachura" role="progressbar" aria-valuenow={Math.round(pct() * 100)} aria-valuemin="0" aria-valuemax="100" style={{ "margin-top": "12px" }}>
          <div style={{ width: `${pct() * 100}%`, "animation-play-state": fase() === "rodando" ? "running" : "paused" }} />
        </div>
      </div>
      <dl class="contagens">
        <For each={ITENS}>
          {(it) => (
            <div>
              <dd style={{ color: it.cor }}>{fmt.num(conta()[it.k])}</dd>
              <dt>{it.nome}</dt>
            </div>
          )}
        </For>
      </dl>
      <div class="rodape" style={{ "border-top": "1px solid var(--linha-10)", "padding-top": "16px" }}>
        <span class="sub cresce">{fase() === "fim" ? "Os resultados já estão nos leads e na exportação." : "Parar preserva o que já foi conferido."}</span>
        <Show when={fase() !== "fim"} fallback={<button class="bt escuro" onClick={props.fechar}>Fechar</button>}>
          <button class="bt" disabled={job() == null} onClick={parar}>Parar verificação</button>
        </Show>
      </div>
    </Dialogo>
  );
}
