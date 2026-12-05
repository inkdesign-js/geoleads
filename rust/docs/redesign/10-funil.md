# Novo · Funil de abordagem

Artboard `Funil.dc.html` do canvas [GeoLeads Pro — Redesign](https://claude.ai/artifact/7XfSxyB6gfLVS5Gb94GbvM), 1440×960 px.
O canvas é a fonte da verdade visual: em caso de dúvida, abra o link.

## Textos da tela

- Funil de abordagem
- {{it.n}}
- BARBEARIA E PET SHOP · CURITIBA
- Funil de abordagem
- Sequência: 1º contato por WhatsApp
- Abordar 24 selecionados
- {{c.n}}
- {{c.v}}
- {{c.r}}
- {{c.n}}
- {{c.v}}
- {{k.n}}
- {{k.s}}
- {{k.m}}
- {{k.ch}}
- {{k.l}}
- {{c.more}}

## Código original da artboard

Inclui os dados de exemplo e a lógica (bloco `script`). Para ver, salve como `.html`: ele depende do runtime do canvas, então a referência visual continua sendo o link.

````html
<!doctype html>
<html lang="pt-BR">
<head>
<meta charset="utf-8">
<title>Funil de abordagem</title>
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
@keyframes fn-in{from{opacity:0;transform:translateY(8px)}to{opacity:1;transform:none}}@keyframes fn-drag{0%,100%{transform:rotate(2deg) translate(0,0)}50%{transform:rotate(3deg) translate(6px,-4px)}}@keyframes fn-fill{from{transform:scaleX(0)}to{transform:scaleX(1)}}
.fn-card{animation:fn-in .4s ease both;transition:transform .15s,box-shadow .15s}.fn-card:hover{transform:translateY(-2px);box-shadow:0 10px 20px -12px rgba(25,24,22,.35)}
.fn-drag{animation:fn-drag 2.4s ease-in-out infinite}.fn-fill{transform-origin:left;animation:fn-fill 1s cubic-bezier(.3,.7,.2,1) both}
.fn-mono{font-family:'Geist Mono',monospace}
</style>
</helmet>
<div style="min-height:960px;width:100%;box-sizing:border-box;background:#F5F3EE;color:#191816;font-family:Geist,system-ui,sans-serif;display:flex;flex-wrap:wrap">
  <nav aria-label="Navegação principal (recolhida)" class="sb-c" style="flex:0 0 68px;box-sizing:border-box;padding:20px 12px;background:#EFECE5;border-right:1px solid rgba(25,24,22,.08);display:flex;flex-direction:column;align-items:center;gap:3px">
    <svg width="24" height="24" viewBox="0 0 64 64" fill="none" style="margin:6px 0 24px" aria-hidden="true"><path d="M32 5C20.5 5 12 13.8 12 24.8 12 39.5 32 59 32 59s20-19.5 20-34.2C52 13.8 43.5 5 32 5z" stroke="#191816" stroke-width="4"/><circle cx="32" cy="25" r="7" fill="#C8381F"/></svg>
    <sc-for list="{{nav}}" as="it" hint-placeholder-count="7"><a class="sb-it" href="#" aria-label="{{it.n}}" style="background:{{it.bg}};color:{{it.fg}};box-shadow:{{it.sh}}"><svg class="{{it.a}}" style="animation-delay:{{it.d}}" width="19" height="19" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round" aria-hidden="true"><path d="{{it.p}}"/></svg><span class="sb-tip">{{it.n}}</span></a></sc-for>
  </nav>

  <main style="flex:999 1 600px;min-width:0;box-sizing:border-box;padding:32px 36px;display:flex;flex-direction:column;gap:24px">
    <header style="display:flex;align-items:flex-end;gap:14px;flex-wrap:wrap">
      <div><div class="fn-mono" style="font-size:11px;letter-spacing:.06em;color:#57534C">BARBEARIA E PET SHOP · CURITIBA</div><h1 style="margin:8px 0 0;font:400 52px/1 'Instrument Serif',serif;letter-spacing:-.02em">Funil de <i>abordagem</i></h1></div>
      <div style="flex:1"></div>
      <button style="height:38px;padding:0 14px;border-radius:6px;border:1px solid rgba(25,24,22,.16);background:transparent;color:#191816;font:500 13px Geist,sans-serif">Sequência: 1º contato por WhatsApp</button>
      <button style="height:38px;padding:0 16px;border-radius:6px;border:0;background:#191816;color:#F5F3EE;font:500 13px Geist,sans-serif">Abordar 24 selecionados</button>
    </header>

    <div style="display:grid;grid-template-columns:repeat(5,minmax(0,1fr));border-top:1px solid #191816">
      <sc-for list="{{cols}}" as="c" hint-placeholder-count="5">
        <div style="padding:14px 16px 14px 0;display:flex;flex-direction:column;gap:6px;border-right:{{c.br}};padding-left:{{c.pl}}">
          <span style="font-size:12px;color:#57534C">{{c.n}}</span>
          <div style="display:flex;align-items:baseline;gap:8px"><span style="font:400 40px/1 'Instrument Serif',serif">{{c.v}}</span><span class="fn-mono" style="font-size:11px;color:{{c.rc}}">{{c.r}}</span></div>
          <div style="height:3px;background:rgba(25,24,22,.08)"><div class="fn-fill" style="height:100%;width:{{c.w}};background:{{c.c}}"></div></div>
        </div>
      </sc-for>
    </div>

    <div style="display:grid;grid-template-columns:repeat(5,minmax(0,1fr));gap:14px;align-items:start">
      <sc-for list="{{cols}}" as="c" hint-placeholder-count="5">
        <section aria-label="{{c.n}}" style="display:flex;flex-direction:column;gap:10px;padding:10px;border-radius:6px;background:{{c.bg}};min-height:560px">
          <div style="display:flex;align-items:center;gap:8px;padding:2px 4px"><span style="width:8px;height:8px;border-radius:{{c.sh}};background:{{c.c}}"></span><span style="font-size:13px;font-weight:500">{{c.n}}</span><span class="fn-mono" style="margin-left:auto;font-size:11px;color:#736E65">{{c.v}}</span></div>
          <sc-for list="{{c.cards}}" as="k" hint-placeholder-count="3">
            <article class="{{k.cls}}" style="padding:12px;border-radius:5px;background:#FFFFFF;border:1px solid rgba(25,24,22,.10);display:flex;flex-direction:column;gap:8px;box-shadow:{{k.shadow}};animation-delay:{{k.d}}">
              <div style="display:flex;justify-content:space-between;gap:8px"><span style="font-size:13px;font-weight:500;line-height:1.3">{{k.n}}</span><span style="font:400 20px/1 'Instrument Serif',serif;color:{{k.sc}}">{{k.s}}</span></div>
              <span style="font-size:11px;color:#57534C">{{k.m}}</span>
              <div style="display:flex;align-items:center;gap:6px;font-size:11px"><span style="padding:2px 6px;border-radius:3px;background:rgba(25,24,22,.06);color:#57534C">{{k.ch}}</span><span style="margin-left:auto;color:{{k.lc}}">{{k.l}}</span></div>
            </article>
          </sc-for>
          <button style="height:32px;border-radius:5px;border:1px dashed rgba(25,24,22,.2);background:transparent;color:#736E65;font:500 12px Geist,sans-serif">{{c.more}}</button>
        </section>
      </sc-for>
    </div>
  </main>
</div>
</x-dc>
<script type="text/x-dc" data-dc-script data-props='{"$preview":{"width":1440,"height":960}}'>
class Component extends DCLogic {
  renderVals() {
    const items = [['Coleta', 'M12 3a9 9 0 1 0 9 9M12 7a5 5 0 1 0 5 5M12 12l8-8', 'a-spin'], ['Mapa de leads', 'M12 21s-7-6.5-7-11.5a7 7 0 0 1 14 0C19 14.5 12 21 12 21zM12 7.5v4', 'a-bob'], ['Funil', 'M3 4h18l-7 8v7l-4 2v-9z', 'a-pulse'], ['Projetos', 'M3 6h7l2 2h9v11H3zM3 11h18', 'a-bob'], ['Automações', 'M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM12 7v5l3 2', 'a-swing'], ['Painel', 'M4 20V10M10 20V4M16 20v-7M22 20H2', 'a-pulse'], ['Configurações', 'M4 7h9M17 7h3M4 17h3M11 17h9M15 5v4M9 15v4', 'a-swing']];
    const card = (n, s, m, ch, l, lc, extra) => Object.assign({ n, s, m, ch, l, lc: lc || '#736E65', sc: Number(s) >= 85 ? '#2F5D50' : '#191816', cls: 'fn-card', shadow: 'none' }, extra || {});
    const raw = [
      ['Novos', '641', '100%', '#191816', '50%', 'transparent', [card('Old School Barber', '84', 'Barbearia · Batel · ★ 4,7', 'Telefone', 'coletado hoje'), card('Mundo Pet Bigorrilho', '72', 'Pet shop · Bigorrilho · ★ 4,5', 'E-mail', 'coletado hoje'), card('Corte Fino', '68', 'Barbearia · Batel · ★ 4,4', 'WhatsApp', 'coletado hoje')], '+ 638 leads'],
      ['Contatados', '212', '33%', '#3D5A80', '50%', 'rgba(25,24,22,.035)', [card('Barbearia Navalha de Ouro', '96', 'Barbearia · Batel', 'WhatsApp', 'há 2 dias', '#A8741A'), card('Patas & Cia Banho e Tosa', '84', 'Pet shop · Batel', 'E-mail', 'há 3 dias', '#A8741A', { cls: 'fn-drag', shadow: '0 20px 34px -14px rgba(25,24,22,.45)' }), card('Barba Negra', '71', 'Barbearia · Bigorrilho', 'WhatsApp', 'hoje')], '+ 209 leads'],
      ['Responderam', '74', '35%', '#A8741A', '1px', 'rgba(25,24,22,.035)', [card('Pet Center Água Verde', '88', 'Pet shop · Água Verde', 'WhatsApp', 'responder hoje', '#C8381F'), card('Barbearia do Zé', '76', 'Barbearia · Batel', 'E-mail', 'há 1 dia')], '+ 72 leads'],
      ['Reunião', '21', '28%', '#2F5D50', '50%', 'rgba(25,24,22,.035)', [card('Dom Barber Club', '81', 'Barbearia · Centro', 'Ligação', 'qui, 10:00', '#191816'), card('PetLove Bacacheri', '79', 'Pet shop · Bacacheri', 'Vídeo', 'sex, 15:30', '#191816')], '+ 19 leads'],
      ['Clientes', '9', '43%', '#C8381F', '50%', 'rgba(25,24,22,.035)', [card('Studio Barba & Café', '92', 'Barbearia · Mercês', 'Contrato', 'ganho em 28 nov', '#2F5D50')], '+ 8 leads']
    ];
    const widths = ['100%', '33%', '12%', '3,3%', '1,4%'];
    return {
      nav: items.map((x, i) => ({ n: x[0], p: x[1], a: x[2], d: (i * 0.15) + 's', bg: i === 2 ? '#FFFFFF' : 'transparent', fg: i === 2 ? '#191816' : '#57534C', sh: i === 2 ? '0 1px 2px rgba(25,24,22,.08)' : 'none' })),
      cols: raw.map((r, i) => ({ n: r[0], v: r[1], r: i ? r[2] + ' da etapa anterior' : 'no funil', rc: '#57534C', c: r[3], sh: r[4], bg: r[5], cards: r[6].map((k, j) => Object.assign(k, { d: (i * 80 + j * 60) + 'ms' })), more: r[7], w: ['100%', '33%', '11.5%', '3.3%', '1.4%'][i], br: i < 4 ? '1px solid rgba(25,24,22,.12)' : '0', pl: i ? '16px' : '0' }))
    };
  }
}
</script>
</body>
</html>
````
