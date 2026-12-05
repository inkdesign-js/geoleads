# Novo · Automações e integrações

Artboard `Automacoes.dc.html` do canvas [GeoLeads Pro — Redesign](https://claude.ai/artifact/7XfSxyB6gfLVS5Gb94GbvM), 1440×1040 px.
O canvas é a fonte da verdade visual: em caso de dúvida, abra o link.

## Textos da tela

- Automações e integrações
- {{it.n}}
- 3 ROTINAS ATIVAS · PRÓXIMA SEGUNDA, 07:00
- Automações
- Nova automação
- Coletas recorrentes
- rodam sozinhas e trazem só empresas novas
- {{r.n}}
- {{r.f}}
- PRÓXIMA
- {{r.next}}
- ÚLTIMA
- {{r.last}}
- Regras
- quando acontecer, faça
- QUANDO UM LEAD
- tiver score ≥ 80
- e e-mail qualificado
- e WhatsApp
- ENTÃO
- mover para Funil › Novos
- iniciar sequência
- avisar no celular
- Rodou 38 vezes nesta semana.
- Novas no mapa
- Ver todas
- Empresas que apareceram nos seus territórios desde a última coleta. Novas empresas costumam estar procurando fornecedores.
- {{n.n}}
- {{n.w}}
- {{n.m}}
- + Funil
- Integrações
- envie leads para onde sua equipe já trabalha
- {{i.m}}
- {{i.n}}
- {{i.d}}
- {{i.s}}
- Modelo de mensagem
- 3 modelos
- WHATSAPP · 1º CONTATO
- Olá, equipe do [empresa] ! Vi que vocês têm nota [avaliação] em [bairro] e queria apresentar uma ideia rápida…
- Preenchido com os dados de cada lead. Envio pelo WhatsApp do seu celular, um a um.

## Código original da artboard

Inclui os dados de exemplo e a lógica (bloco `script`). Para ver, salve como `.html`: ele depende do runtime do canvas, então a referência visual continua sendo o link.

````html
<!doctype html>
<html lang="pt-BR">
<head>
<meta charset="utf-8">
<title>Automações e integrações</title>
<script src="./support.js"></script>
</head>
<body>
<x-dc>
<helmet>
<link href="https://fonts.googleapis.com/css2?family=Instrument+Serif:ital@0;1&amp;family=Geist:wght@400;500;600&amp;family=Geist+Mono:wght@400;500&amp;display=swap" rel="stylesheet">
<style>
body{margin:0;background:#F5F3EE}
a{color:#C8381F}a:hover{color:#9E2B17}
@keyframes sb-spin{to{transform:rotate(360deg)}}@keyframes sb-bob{0%,100%{transform:translateY(0)}50%{transform:translateY(-3px)}}@keyframes sb-pulse{0%,100%{transform:scale(1)}50%{transform:scale(1.18)}}@keyframes sb-swing{0%,100%{transform:rotate(0)}50%{transform:rotate(-16deg)}}
.sb-c svg{transform-origin:center;transform-box:fill-box}.sb-c .a-spin{animation:sb-spin 3.5s linear infinite}.sb-c .a-bob{animation:sb-bob 1.4s ease-in-out infinite}.sb-c .a-pulse{animation:sb-pulse 1.6s ease-in-out infinite}.sb-c .a-swing{animation:sb-swing 1.8s ease-in-out infinite}
.sb-it{position:relative;display:flex;align-items:center;justify-content:center;width:44px;height:40px;border-radius:6px;color:#57534C}.sb-it:hover{background:rgba(25,24,22,.05)}.sb-tip{position:absolute;left:52px;padding:4px 8px;border-radius:4px;background:#191816;color:#F5F3EE;font-size:12px;white-space:nowrap;opacity:0;pointer-events:none;z-index:5}.sb-it:hover .sb-tip{opacity:1}
@keyframes au-new{0%{background:rgba(200,56,31,.10)}100%{background:transparent}}@keyframes au-flow{to{stroke-dashoffset:-16}}@keyframes au-tick{0%,100%{opacity:1}50%{opacity:.25}}
.au-new{animation:au-new 2.4s ease-out infinite alternate}.au-flow{animation:au-flow .8s linear infinite}.au-tick{animation:au-tick 1.2s ease-in-out infinite}
.au-mono{font-family:'Geist Mono',monospace}.au-h{margin:0;font:400 26px 'Instrument Serif',serif}
.au-tok{display:inline-flex;align-items:center;height:28px;padding:0 10px;border-radius:4px;font-size:13px}
</style>
</helmet>
<div style="min-height:1040px;width:100%;box-sizing:border-box;background:#F5F3EE;color:#191816;font-family:Geist,system-ui,sans-serif;display:flex;flex-wrap:wrap">
  <nav aria-label="Navegação principal (recolhida)" class="sb-c" style="flex:0 0 68px;box-sizing:border-box;padding:20px 12px;background:#EFECE5;border-right:1px solid rgba(25,24,22,.08);display:flex;flex-direction:column;align-items:center;gap:3px">
    <svg width="24" height="24" viewBox="0 0 64 64" fill="none" style="margin:6px 0 24px" aria-hidden="true"><path d="M32 5C20.5 5 12 13.8 12 24.8 12 39.5 32 59 32 59s20-19.5 20-34.2C52 13.8 43.5 5 32 5z" stroke="#191816" stroke-width="4"/><circle cx="32" cy="25" r="7" fill="#C8381F"/></svg>
    <sc-for list="{{nav}}" as="it" hint-placeholder-count="7"><a class="sb-it" href="#" aria-label="{{it.n}}" style="background:{{it.bg}};color:{{it.fg}};box-shadow:{{it.sh}}"><svg class="{{it.a}}" style="animation-delay:{{it.d}}" width="19" height="19" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round" aria-hidden="true"><path d="{{it.p}}"/></svg><span class="sb-tip">{{it.n}}</span></a></sc-for>
  </nav>

  <main style="flex:999 1 600px;min-width:0;box-sizing:border-box;padding:32px 40px;display:flex;flex-direction:column;gap:30px">
    <header style="display:flex;align-items:flex-end;gap:14px;flex-wrap:wrap">
      <div><div class="au-mono" style="font-size:11px;letter-spacing:.06em;color:#57534C">3 ROTINAS ATIVAS · PRÓXIMA SEGUNDA, 07:00</div><h1 style="margin:8px 0 0;font:400 52px/1 'Instrument Serif',serif;letter-spacing:-.02em">Automações</h1></div>
      <div style="flex:1"></div>
      <button style="height:38px;padding:0 16px;border-radius:6px;border:0;background:#191816;color:#F5F3EE;font:500 13px Geist,sans-serif">Nova automação</button>
    </header>

    <div style="display:grid;grid-template-columns:minmax(0,1.6fr) minmax(0,1fr);gap:40px">
      <div style="display:flex;flex-direction:column;gap:28px;min-width:0">
        <section aria-label="Coletas recorrentes">
          <div style="display:flex;align-items:baseline;gap:12px;padding-bottom:10px;border-bottom:1px solid #191816"><h2 class="au-h">Coletas recorrentes</h2><span style="font-size:12px;color:#57534C">rodam sozinhas e trazem só empresas novas</span></div>
          <table style="width:100%;border-collapse:collapse;font-size:13px">
            <tbody>
              <sc-for list="{{recs}}" as="r" hint-placeholder-count="3">
                <tr style="border-bottom:1px solid rgba(25,24,22,.10)">
                  <td style="padding:12px 0"><div style="font:400 19px/1.1 'Instrument Serif',serif">{{r.n}}</div><div style="font-size:12px;color:#57534C;margin-top:2px">{{r.f}}</div></td>
                  <td style="padding:12px 8px;color:#57534C"><span class="au-mono" style="font-size:11px">PRÓXIMA</span><br><span style="color:#191816">{{r.next}}</span></td>
                  <td style="padding:12px 8px;color:#57534C"><span class="au-mono" style="font-size:11px">ÚLTIMA</span><br><span style="color:{{r.lc}}">{{r.last}}</span></td>
                  <td style="padding:12px 0;text-align:right"><span role="switch" aria-checked="{{r.on}}" aria-label="Ativar rotina" style="display:inline-block;width:36px;height:20px;border-radius:999px;background:{{r.bg}};position:relative;vertical-align:middle"><span style="position:absolute;top:2px;left:{{r.k}};width:16px;height:16px;border-radius:50%;background:#FFFFFF"></span></span></td>
                </tr>
              </sc-for>
            </tbody>
          </table>
        </section>

        <section aria-label="Regra">
          <div style="display:flex;align-items:baseline;gap:12px;padding-bottom:10px;border-bottom:1px solid #191816"><h2 class="au-h">Regras</h2><span style="font-size:12px;color:#57534C">quando acontecer, faça</span></div>
          <div style="margin-top:14px;padding:18px;border-radius:6px;background:#FFFFFF;border:1px solid rgba(25,24,22,.10);display:grid;grid-template-columns:minmax(0,1fr) 60px minmax(0,1fr);gap:8px;align-items:center">
            <div style="display:flex;flex-direction:column;gap:8px"><span class="au-mono" style="font-size:10px;letter-spacing:.06em;color:#736E65">QUANDO UM LEAD</span><div style="display:flex;flex-wrap:wrap;gap:6px"><span class="au-tok" style="background:rgba(25,24,22,.06)">tiver score ≥ 80</span><span class="au-tok" style="background:rgba(25,24,22,.06)">e e-mail qualificado</span><span class="au-tok" style="background:rgba(25,24,22,.06)">e WhatsApp</span></div></div>
            <svg width="60" height="20" viewBox="0 0 60 20" fill="none" aria-hidden="true"><path class="au-flow" d="M2 10H52" stroke="#191816" stroke-width="1.5" stroke-dasharray="4 4"/><path d="M48 5l6 5-6 5" stroke="#191816" stroke-width="1.5"/></svg>
            <div style="display:flex;flex-direction:column;gap:8px"><span class="au-mono" style="font-size:10px;letter-spacing:.06em;color:#736E65">ENTÃO</span><div style="display:flex;flex-wrap:wrap;gap:6px"><span class="au-tok" style="background:#191816;color:#F5F3EE">mover para Funil › Novos</span><span class="au-tok" style="background:#191816;color:#F5F3EE">iniciar sequência</span><span class="au-tok" style="background:rgba(200,56,31,.1);color:#9E2B17">avisar no celular</span></div></div>
          </div>
          <p style="margin:10px 0 0;font-size:12px;color:#57534C">Rodou 38 vezes nesta semana.</p>
        </section>
      </div>

      <section aria-label="Monitor de novas empresas" style="display:flex;flex-direction:column">
        <div style="display:flex;align-items:baseline;gap:10px;padding-bottom:10px;border-bottom:1px solid #191816"><h2 class="au-h">Novas no mapa</h2><span class="au-tick" style="width:6px;height:6px;border-radius:50%;background:#C8381F"></span><div style="flex:1"></div><a href="#" style="font-size:13px">Ver todas</a></div>
        <p style="margin:12px 0 4px;font-size:13px;color:#57534C;line-height:1.5">Empresas que apareceram nos seus territórios desde a última coleta. Novas empresas costumam estar procurando fornecedores.</p>
        <sc-for list="{{news}}" as="n" hint-placeholder-count="4">
          <div class="{{n.cls}}" style="display:grid;grid-template-columns:1fr auto;gap:4px 12px;padding:12px 8px;margin:0 -8px;border-bottom:1px solid rgba(25,24,22,.10);border-radius:4px">
            <span style="font-size:14px;font-weight:500">{{n.n}}</span><span class="au-mono" style="font-size:11px;color:#736E65">{{n.w}}</span>
            <span style="font-size:12px;color:#57534C">{{n.m}}</span><a href="#" style="font-size:12px;text-align:right">+ Funil</a>
          </div>
        </sc-for>
      </section>
    </div>

    <div style="display:grid;grid-template-columns:minmax(0,1.6fr) minmax(0,1fr);gap:40px">
      <section aria-label="Integrações">
        <div style="display:flex;align-items:baseline;gap:12px;padding-bottom:10px;border-bottom:1px solid #191816"><h2 class="au-h">Integrações</h2><span style="font-size:12px;color:#57534C">envie leads para onde sua equipe já trabalha</span></div>
        <div style="margin-top:14px;display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:1px;background:rgba(25,24,22,.10);border:1px solid rgba(25,24,22,.10);border-radius:6px;overflow:hidden">
          <sc-for list="{{ints}}" as="i" hint-placeholder-count="6">
            <div style="background:#FBFAF7;padding:16px;display:flex;flex-direction:column;gap:10px">
              <div style="display:flex;align-items:center;gap:10px"><span style="width:32px;height:32px;border-radius:6px;background:{{i.bg}};color:{{i.fg}};display:flex;align-items:center;justify-content:center;font:600 12px Geist,sans-serif">{{i.m}}</span><span style="font-size:14px;font-weight:500">{{i.n}}</span></div>
              <span style="font-size:12px;color:#57534C;line-height:1.4">{{i.d}}</span>
              <span style="font-size:12px;color:{{i.sc}};display:flex;align-items:center;gap:6px"><span style="width:6px;height:6px;border-radius:50%;background:{{i.sc}}"></span>{{i.s}}</span>
            </div>
          </sc-for>
        </div>
      </section>

      <section aria-label="Modelo de mensagem">
        <div style="display:flex;align-items:baseline;gap:12px;padding-bottom:10px;border-bottom:1px solid #191816"><h2 class="au-h">Modelo de mensagem</h2><div style="flex:1"></div><a href="#" style="font-size:13px">3 modelos</a></div>
        <div style="margin-top:14px;padding:16px;border-radius:6px;background:#E6EFEA;display:flex;flex-direction:column;gap:10px">
          <span class="au-mono" style="font-size:10px;letter-spacing:.06em;color:#2F5D50">WHATSAPP · 1º CONTATO</span>
          <p style="margin:0;font-size:14px;line-height:1.6">Olá, equipe do <mark style="background:#FFFFFF;padding:1px 4px;border-radius:3px">[empresa]</mark>! Vi que vocês têm nota <mark style="background:#FFFFFF;padding:1px 4px;border-radius:3px">[avaliação]</mark> em <mark style="background:#FFFFFF;padding:1px 4px;border-radius:3px">[bairro]</mark> e queria apresentar uma ideia rápida…</p>
          <span style="font-size:12px;color:#57534C">Preenchido com os dados de cada lead. Envio pelo WhatsApp do seu celular, um a um.</span>
        </div>
      </section>
    </div>
  </main>
</div>
</x-dc>
<script type="text/x-dc" data-dc-script data-props='{"$preview":{"width":1440,"height":1040}}'>
class Component extends DCLogic {
  renderVals() {
    const items = [['Coleta', 'M12 3a9 9 0 1 0 9 9M12 7a5 5 0 1 0 5 5M12 12l8-8', 'a-spin'], ['Mapa de leads', 'M12 21s-7-6.5-7-11.5a7 7 0 0 1 14 0C19 14.5 12 21 12 21zM12 7.5v4', 'a-bob'], ['Funil', 'M3 4h18l-7 8v7l-4 2v-9z', 'a-pulse'], ['Projetos', 'M3 6h7l2 2h9v11H3zM3 11h18', 'a-bob'], ['Automações', 'M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM12 7v5l3 2', 'a-swing'], ['Painel', 'M4 20V10M10 20V4M16 20v-7M22 20H2', 'a-pulse'], ['Configurações', 'M4 7h9M17 7h3M4 17h3M11 17h9M15 5v4M9 15v4', 'a-swing']];
    const on = (b) => b ? { on: 'true', bg: '#191816', k: '18px' } : { on: 'false', bg: 'rgba(25,24,22,.18)', k: '2px' };
    return {
      nav: items.map((x, i) => ({ n: x[0], p: x[1], a: x[2], d: (i * 0.15) + 's', bg: i === 4 ? '#FFFFFF' : 'transparent', fg: i === 4 ? '#191816' : '#57534C', sh: i === 4 ? '0 1px 2px rgba(25,24,22,.08)' : 'none' })),
      recs: [
        Object.assign({ n: 'Barbearias e pet shops, Curitiba', f: 'Toda segunda, 07:00 · 3 locais', next: 'seg, 7 dez', last: '+38 novas', lc: '#2F5D50' }, on(true)),
        Object.assign({ n: 'Clínicas odontológicas, Floripa', f: 'Dia 1 de cada mês', next: '1 jan', last: '+12 novas', lc: '#2F5D50' }, on(true)),
        Object.assign({ n: 'Academias, Porto Alegre', f: 'A cada 15 dias', next: 'pausada', last: 'falhou · captcha', lc: '#C8381F' }, on(false))
      ],
      news: [
        { n: 'Barbearia Alfaiataria do Corte', m: 'Barbearia · Batel · aberta há 9 dias · sem avaliações ainda', w: 'hoje', cls: 'au-new' },
        { n: 'Pet Spa Mercês', m: 'Pet shop · Mercês · 4 avaliações', w: 'ontem', cls: '' },
        { n: 'Clínica Sorriso Novo', m: 'Dentista · Trindade · 2 avaliações', w: '28 nov', cls: '' },
        { n: 'Box Crossfit Moinhos', m: 'Academia · Porto Alegre · 11 avaliações', w: '27 nov', cls: '' }
      ],
      ints: [
        { m: 'GS', n: 'Google Sheets', d: 'Uma linha por lead, em tempo real.', s: 'Conectado', sc: '#2F5D50', bg: '#E6EFEA', fg: '#2F5D50' },
        { m: 'HS', n: 'HubSpot', d: 'Cria contato e empresa no CRM.', s: 'Conectar', sc: '#736E65', bg: '#EFECE5', fg: '#191816' },
        { m: 'RD', n: 'RD Station', d: 'Envia como lead com tags.', s: 'Conectar', sc: '#736E65', bg: '#EFECE5', fg: '#191816' },
        { m: 'PD', n: 'Pipedrive', d: 'Abre negócio na etapa escolhida.', s: 'Conectar', sc: '#736E65', bg: '#EFECE5', fg: '#191816' },
        { m: '{ }', n: 'Webhook', d: 'POST em JSON para seu sistema.', s: 'Conectado', sc: '#2F5D50', bg: '#191816', fg: '#F5F3EE' },
        { m: 'IA', n: 'Agentes de IA (MCP)', d: 'Claude e outros consultam e controlam coletas.', s: 'Conectado', sc: '#2F5D50', bg: '#FBEDEA', fg: '#C8381F' }
      ]
    };
  }
}
</script>
</body>
</html>
````
