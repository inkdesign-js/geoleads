# Novo · Ficha do lead

Artboard `Lead.dc.html` do canvas [GeoLeads Pro — Redesign](https://claude.ai/artifact/7XfSxyB6gfLVS5Gb94GbvM), 1440×980 px.
O canvas é a fonte da verdade visual: em caso de dúvida, abra o link.

## Textos da tela

- Ficha do lead
- {{it.n}}
- FUNIL / RESPONDERAM / 2 DE 74
- ↑
- ↓
- Pet Center Água Verde
- Pet shop e banho e tosa · ★ 4,7 · 518 avaliações
- Respondeu
- quente
- 2 unidades
- Responder no WhatsApp
- Ligar
- Telefone
- (41) 3343-0921
- ⧉
- WhatsApp
- (41) 99654-2210
- ⧉
- E-mail
- ola@exemplo.com.br
- ⧉
- Site
- petcenterav.com.br
- Instagram
- @petcenterav 8,2 mil
- Endereço
- Av. República Argentina, 2120 · Água Verde
- DADOS DA EMPRESA · RECEITA
- CNPJ
- [CNPJ]
- Situação
- Ativa
- Abertura
- [DATA]
- Porte
- [PORTE]
- Histórico Avaliações 518
- Fotos 42
- Concorrentes
- Nova anotação
- Modelos: Proposta · Follow-up · Agradecimento
- Salvar
- {{e.t}}
- {{e.w}}
- {{e.q}}
- {{e.s}}
- Score
- 88
- {{s.l}}
- {{s.v}}
- PRÓXIMO PASSO
- Enviar proposta com o plano para 2 unidades
- Amanhã, 10:00 · lembrete no app
- Feito
- Adiar
- Concorrentes a 1 km
- {{c.n}}
- ★ {{c.r}}
- {{c.k}}

## Código original da artboard

Inclui os dados de exemplo e a lógica (bloco `script`). Para ver, salve como `.html`: ele depende do runtime do canvas, então a referência visual continua sendo o link.

````html
<!doctype html>
<html lang="pt-BR">
<head>
<meta charset="utf-8">
<title>Ficha do lead</title>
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
@keyframes ld-fill{from{transform:scaleX(0)}to{transform:scaleX(1)}}@keyframes ld-in{from{opacity:0;transform:translateX(-6px)}to{opacity:1;transform:none}}
.ld-fill{transform-origin:left;animation:ld-fill 1s cubic-bezier(.3,.7,.2,1) both}.ld-in{animation:ld-in .4s ease both}
.ld-mono{font-family:'Geist Mono',monospace}
.ld-row{display:grid;grid-template-columns:84px 1fr auto;gap:10px;align-items:center;padding:10px 0;border-top:1px solid rgba(25,24,22,.10);font-size:13px}
.ld-cp{width:28px;height:28px;border-radius:5px;border:1px solid rgba(25,24,22,.14);background:#FFFFFF;color:#57534C;display:inline-flex;align-items:center;justify-content:center;font-size:12px}
</style>
</helmet>
<div style="min-height:980px;width:100%;box-sizing:border-box;background:#F5F3EE;color:#191816;font-family:Geist,system-ui,sans-serif;display:flex;flex-wrap:wrap">
  <nav aria-label="Navegação principal (recolhida)" class="sb-c" style="flex:0 0 68px;box-sizing:border-box;padding:20px 12px;background:#EFECE5;border-right:1px solid rgba(25,24,22,.08);display:flex;flex-direction:column;align-items:center;gap:3px">
    <svg width="24" height="24" viewBox="0 0 64 64" fill="none" style="margin:6px 0 24px" aria-hidden="true"><path d="M32 5C20.5 5 12 13.8 12 24.8 12 39.5 32 59 32 59s20-19.5 20-34.2C52 13.8 43.5 5 32 5z" stroke="#191816" stroke-width="4"/><circle cx="32" cy="25" r="7" fill="#C8381F"/></svg>
    <sc-for list="{{nav}}" as="it" hint-placeholder-count="7"><a class="sb-it" href="#" aria-label="{{it.n}}" style="background:{{it.bg}};color:{{it.fg}};box-shadow:{{it.sh}}"><svg class="{{it.a}}" style="animation-delay:{{it.d}}" width="19" height="19" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round" aria-hidden="true"><path d="{{it.p}}"/></svg><span class="sb-tip">{{it.n}}</span></a></sc-for>
  </nav>

  <main style="flex:999 1 600px;min-width:0;box-sizing:border-box;padding:32px 36px;display:flex;flex-direction:column;gap:22px">
    <div style="display:flex;align-items:center;gap:10px;flex-wrap:wrap">
      <span class="ld-mono" style="font-size:11px;letter-spacing:.06em;color:#57534C"><a href="#" style="color:#57534C;text-decoration:none">FUNIL</a> / RESPONDERAM / 2 DE 74</span>
      <div style="flex:1"></div>
      <button aria-label="Lead anterior" style="width:34px;height:34px;border-radius:6px;border:1px solid rgba(25,24,22,.16);background:transparent;color:#191816">↑</button><button aria-label="Próximo lead" style="width:34px;height:34px;border-radius:6px;border:1px solid rgba(25,24,22,.16);background:transparent;color:#191816">↓</button>
    </div>

    <div style="display:grid;grid-template-columns:330px minmax(0,1fr) 290px;gap:36px;align-items:start">
      <section aria-label="Contato" style="display:flex;flex-direction:column;gap:16px">
        <div><h1 style="margin:0;font:400 46px/1 'Instrument Serif',serif;letter-spacing:-.02em">Pet Center <i>Água Verde</i></h1><p style="margin:10px 0 0;font-size:13px;color:#57534C">Pet shop e banho e tosa · ★ 4,7 · 518 avaliações</p></div>
        <div style="display:flex;gap:8px;flex-wrap:wrap"><span style="display:inline-flex;align-items:center;gap:6px;padding:4px 10px;border-radius:4px;background:rgba(168,116,26,.12);color:#7A5410;font-size:12px"><span style="width:7px;height:7px;background:#A8741A"></span>Respondeu</span><span style="padding:4px 10px;border-radius:4px;background:rgba(25,24,22,.06);color:#57534C;font-size:12px">quente</span><span style="padding:4px 10px;border-radius:4px;background:rgba(25,24,22,.06);color:#57534C;font-size:12px">2 unidades</span></div>
        <div style="display:flex;gap:8px"><button style="flex:1;height:40px;border-radius:6px;border:0;background:#191816;color:#F5F3EE;font:500 13px Geist,sans-serif">Responder no WhatsApp</button><button style="height:40px;padding:0 14px;border-radius:6px;border:1px solid rgba(25,24,22,.16);background:transparent;color:#191816;font:500 13px Geist,sans-serif">Ligar</button></div>
        <div style="display:flex;flex-direction:column">
          <div class="ld-row"><span style="color:#57534C">Telefone</span><span class="ld-mono" style="font-size:12px">(41) 3343-0921</span><button class="ld-cp" aria-label="Copiar telefone">⧉</button></div>
          <div class="ld-row"><span style="color:#57534C">WhatsApp</span><span class="ld-mono" style="font-size:12px">(41) 99654-2210</span><button class="ld-cp" aria-label="Copiar WhatsApp">⧉</button></div>
          <div class="ld-row"><span style="color:#57534C">E-mail</span><span style="font-size:12px;display:flex;align-items:center;gap:6px"><span style="width:6px;height:6px;border-radius:50%;background:#2F5D50"></span>ola@exemplo.com.br</span><button class="ld-cp" aria-label="Copiar e-mail">⧉</button></div>
          <div class="ld-row"><span style="color:#57534C">Site</span><a href="#" style="font-size:12px">petcenterav.com.br</a><span></span></div>
          <div class="ld-row"><span style="color:#57534C">Instagram</span><a href="#" style="font-size:12px">@petcenterav</a><span class="ld-mono" style="font-size:11px;color:#736E65">8,2 mil</span></div>
          <div class="ld-row"><span style="color:#57534C">Endereço</span><span style="font-size:12px">Av. República Argentina, 2120 · Água Verde</span><span></span></div>
        </div>
        <div style="padding:14px;border-radius:6px;background:#EFECE5;display:flex;flex-direction:column;gap:6px;font-size:12px">
          <span class="ld-mono" style="font-size:10px;letter-spacing:.06em;color:#57534C">DADOS DA EMPRESA · RECEITA</span>
          <div style="display:flex;justify-content:space-between"><span style="color:#57534C">CNPJ</span><span class="ld-mono">[CNPJ]</span></div>
          <div style="display:flex;justify-content:space-between"><span style="color:#57534C">Situação</span><span>Ativa</span></div>
          <div style="display:flex;justify-content:space-between"><span style="color:#57534C">Abertura</span><span>[DATA]</span></div>
          <div style="display:flex;justify-content:space-between"><span style="color:#57534C">Porte</span><span>[PORTE]</span></div>
        </div>
      </section>

      <section aria-label="Histórico" style="display:flex;flex-direction:column;gap:16px;min-width:0">
        <div style="display:flex;gap:22px;font-size:14px;border-bottom:1px solid #191816;padding-bottom:10px"><a href="#" style="color:#191816;text-decoration:none;font-weight:500">Histórico</a><a href="#" style="color:#57534C;text-decoration:none">Avaliações <span class="ld-mono" style="font-size:11px">518</span></a><a href="#" style="color:#57534C;text-decoration:none">Fotos <span class="ld-mono" style="font-size:11px">42</span></a><a href="#" style="color:#57534C;text-decoration:none">Concorrentes</a></div>
        <label style="display:flex;flex-direction:column;gap:8px;padding:12px 14px;border-radius:6px;border:1px solid rgba(25,24,22,.16);background:#FFFFFF"><span style="position:absolute;left:-9999px">Nova anotação</span><textarea rows="2" placeholder="Escreva uma anotação, combine o próximo passo…" style="resize:none;border:0;outline:none;font:400 14px/1.5 Geist,sans-serif;color:#191816;background:transparent"></textarea><span style="display:flex;gap:8px;align-items:center"><span style="font-size:12px;color:#736E65">Modelos: Proposta · Follow-up · Agradecimento</span><button style="margin-left:auto;height:30px;padding:0 12px;border-radius:5px;border:0;background:#191816;color:#F5F3EE;font:500 12px Geist,sans-serif">Salvar</button></span></label>
        <ol style="margin:0;padding:0;list-style:none;display:flex;flex-direction:column">
          <sc-for list="{{events}}" as="e" hint-placeholder-count="5">
            <li class="ld-in" style="display:grid;grid-template-columns:16px 1fr;gap:14px;animation-delay:{{e.d}}">
              <span style="display:flex;flex-direction:column;align-items:center"><span style="width:10px;height:10px;margin-top:5px;border-radius:{{e.r}};background:{{e.c}}"></span><span style="flex:1;width:1px;background:rgba(25,24,22,.15)"></span></span>
              <div style="padding-bottom:20px;display:flex;flex-direction:column;gap:6px">
                <div style="display:flex;gap:10px;align-items:baseline"><span style="font-size:14px;font-weight:500">{{e.t}}</span><span class="ld-mono" style="font-size:11px;color:#736E65">{{e.w}}</span></div>
                <sc-if value="{{e.hasQuote}}" hint-placeholder-val="{{ false }}"><div style="padding:10px 12px;border-radius:6px;background:{{e.qbg}};font-size:13px;line-height:1.5;color:#191816;max-width:520px">{{e.q}}</div></sc-if>
                <span style="font-size:12px;color:#57534C">{{e.s}}</span>
              </div>
            </li>
          </sc-for>
        </ol>
      </section>

      <aside aria-label="Score e próximos passos" style="display:flex;flex-direction:column;gap:22px">
        <div style="display:flex;flex-direction:column;gap:12px">
          <div style="display:flex;align-items:baseline;justify-content:space-between;border-top:1px solid #191816;padding-top:12px"><span style="font:400 24px 'Instrument Serif',serif">Score</span><span style="font:400 64px/0.9 'Instrument Serif',serif;color:#2F5D50">88</span></div>
          <sc-for list="{{score}}" as="s" hint-placeholder-count="5"><div style="display:grid;grid-template-columns:1fr 70px 26px;gap:10px;align-items:center;font-size:12px"><span style="color:#57534C">{{s.l}}</span><div style="height:4px;background:rgba(25,24,22,.08)"><div class="ld-fill" style="height:100%;width:{{s.w}};background:#191816;animation-delay:{{s.d}}"></div></div><span class="ld-mono" style="text-align:right">{{s.v}}</span></div></sc-for>
        </div>
        <div style="padding:16px;border-radius:6px;background:#191816;color:#F5F3EE;display:flex;flex-direction:column;gap:10px">
          <span class="ld-mono" style="font-size:10px;letter-spacing:.06em;color:#B8B2A7">PRÓXIMO PASSO</span>
          <span style="font:400 24px/1.15 'Instrument Serif',serif">Enviar proposta com o plano para 2 unidades</span>
          <span style="font-size:12px;color:#B8B2A7">Amanhã, 10:00 · lembrete no app</span>
          <div style="display:flex;gap:8px"><button style="flex:1;height:34px;border-radius:5px;border:0;background:#C8381F;color:#FFFFFF;font:500 12px Geist,sans-serif">Feito</button><button style="height:34px;padding:0 10px;border-radius:5px;border:1px solid rgba(245,243,238,.25);background:transparent;color:#F5F3EE;font:500 12px Geist,sans-serif">Adiar</button></div>
        </div>
        <div style="display:flex;flex-direction:column">
          <span style="font:400 20px 'Instrument Serif',serif;padding-bottom:8px">Concorrentes a 1 km</span>
          <sc-for list="{{comp}}" as="c" hint-placeholder-count="3"><div style="display:flex;align-items:baseline;gap:10px;padding:8px 0;border-top:1px solid rgba(25,24,22,.10);font-size:13px"><span style="flex:1">{{c.n}}</span><span style="font-size:12px;color:#57534C">★ {{c.r}}</span><span class="ld-mono" style="font-size:11px;color:#736E65;width:48px;text-align:right">{{c.k}}</span></div></sc-for>
        </div>
      </aside>
    </div>
  </main>
</div>
</x-dc>
<script type="text/x-dc" data-dc-script data-props='{"$preview":{"width":1440,"height":980}}'>
class Component extends DCLogic {
  renderVals() {
    const items = [['Coleta', 'M12 3a9 9 0 1 0 9 9M12 7a5 5 0 1 0 5 5M12 12l8-8', 'a-spin'], ['Mapa de leads', 'M12 21s-7-6.5-7-11.5a7 7 0 0 1 14 0C19 14.5 12 21 12 21zM12 7.5v4', 'a-bob'], ['Funil', 'M3 4h18l-7 8v7l-4 2v-9z', 'a-pulse'], ['Projetos', 'M3 6h7l2 2h9v11H3zM3 11h18', 'a-bob'], ['Automações', 'M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM12 7v5l3 2', 'a-swing'], ['Painel', 'M4 20V10M10 20V4M16 20v-7M22 20H2', 'a-pulse'], ['Configurações', 'M4 7h9M17 7h3M4 17h3M11 17h9M15 5v4M9 15v4', 'a-swing']];
    return {
      nav: items.map((x, i) => ({ n: x[0], p: x[1], a: x[2], d: (i * 0.15) + 's', bg: i === 2 ? '#FFFFFF' : 'transparent', fg: i === 2 ? '#191816' : '#57534C', sh: i === 2 ? '0 1px 2px rgba(25,24,22,.08)' : 'none' })),
      events: [
        { t: 'Respondeu no WhatsApp', w: 'hoje, 18:42', s: 'Movido para Responderam automaticamente', q: 'Oi! Temos interesse sim, somos 2 unidades. Pode mandar os valores?', hasQuote: true, qbg: '#E6EFEA', c: '#A8741A', r: '1px', d: '0ms' },
        { t: 'Mensagem enviada', w: 'ontem, 09:15', s: 'Sequência “1º contato por WhatsApp” · passo 1 de 3', q: 'Olá, equipe do Pet Center Água Verde! Vi que vocês têm ótimas avaliações em Curitiba…', hasQuote: true, qbg: '#FFFFFF', c: '#3D5A80', r: '50%', d: '80ms' },
        { t: 'E-mail verificado', w: '29 nov', s: 'Domínio aceita e-mail · qualidade preferencial', hasQuote: false, c: '#2F5D50', r: '50%', d: '160ms' },
        { t: 'Enriquecido', w: '29 nov', s: 'CNPJ, Instagram e WhatsApp encontrados', hasQuote: false, c: '#191816', r: '50%', d: '240ms' },
        { t: 'Coletado', w: '29 nov, 20:14', s: 'Coleta nº 25 · barbearia e pet shop, Curitiba', hasQuote: false, c: '#191816', r: '50%', d: '320ms' }
      ],
      score: [
        { l: 'Contatos completos', w: '100%', v: '30', d: '0ms' },
        { l: 'Avaliação', w: '94%', v: '19', d: '100ms' },
        { l: 'Volume de avaliações', w: '86%', v: '17', d: '200ms' },
        { l: 'Presença digital', w: '80%', v: '12', d: '300ms' },
        { l: 'Engajamento', w: '67%', v: '10', d: '400ms' }
      ],
      comp: [{ n: 'PetLove Água Verde', r: '4,6', k: '350 m' }, { n: 'Mundo Animal', r: '4,3', k: '620 m' }, { n: 'Bicho Chique', r: '4,8', k: '940 m' }]
    };
  }
}
</script>
</body>
</html>
````
