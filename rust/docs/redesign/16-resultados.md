# Novo · Resultados e metas

Artboard `Resultados.dc.html` do canvas [GeoLeads Pro — Redesign](https://claude.ai/artifact/7XfSxyB6gfLVS5Gb94GbvM), 1440×1000 px.
O canvas é a fonte da verdade visual: em caso de dúvida, abra o link.

## Textos da tela

- Resultados
- {{it.n}}
- DEZEMBRO · DIA 2 DE 31
- Resultados
- Semana
- Mês
- Trimestre
- Relatório em PDF
- Em negociação agora
- R$ 25,2 mil
- 21 reuniões × ticket médio de R$ 1.200, que você define em Configurações. Já fechado no mês: R$ 10,8 mil em 9 clientes.
- Metas do mês
- Editar metas
- {{g.n}}
- {{g.v}}
- ritmo esperado para hoje
- Do lead ao cliente
- {{f.n}}
- {{f.v}}
- {{f.p}}
- Onde rende mais
- SEGMENTO
- RESPOSTA
- CLIENTES
- {{s.n}}
- {{s.r}}
- {{s.k}}
- Melhor hora para ligar
- seg
- ter
- qua
- qui
- sex
- {{h.t}}
- Taxa de atendimento das suas ligações. Terça e quinta às 10h atendem mais.

## Código original da artboard

Inclui os dados de exemplo e a lógica (bloco `script`). Para ver, salve como `.html`: ele depende do runtime do canvas, então a referência visual continua sendo o link.

````html
<!doctype html>
<html lang="pt-BR">
<head>
<meta charset="utf-8">
<title>Resultados</title>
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
@keyframes rs-fill{from{transform:scaleX(0)}to{transform:scaleX(1)}}@keyframes rs-pop{from{opacity:0;transform:scale(.6)}to{opacity:1;transform:none}}
.rs-fill{transform-origin:left;animation:rs-fill 1.2s cubic-bezier(.3,.7,.2,1) both}.rs-pop{animation:rs-pop .4s ease both}
.rs-mono{font-family:'Geist Mono',monospace}.rs-h{margin:0;font:400 26px 'Instrument Serif',serif}
</style>
</helmet>
<div style="min-height:1000px;width:100%;box-sizing:border-box;background:#F5F3EE;color:#191816;font-family:Geist,system-ui,sans-serif;display:flex;flex-wrap:wrap">
  <nav aria-label="Navegação principal (recolhida)" class="sb-c" style="flex:0 0 68px;box-sizing:border-box;padding:20px 12px;background:#EFECE5;border-right:1px solid rgba(25,24,22,.08);display:flex;flex-direction:column;align-items:center;gap:3px">
    <svg width="24" height="24" viewBox="0 0 64 64" fill="none" style="margin:6px 0 24px" aria-hidden="true"><path d="M32 5C20.5 5 12 13.8 12 24.8 12 39.5 32 59 32 59s20-19.5 20-34.2C52 13.8 43.5 5 32 5z" stroke="#191816" stroke-width="4"/><circle cx="32" cy="25" r="7" fill="#C8381F"/></svg>
    <sc-for list="{{nav}}" as="it" hint-placeholder-count="9"><a class="sb-it" href="#" aria-label="{{it.n}}" style="background:{{it.bg}};color:{{it.fg}};box-shadow:{{it.sh}}"><svg class="{{it.a}}" style="animation-delay:{{it.d}}" width="19" height="19" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round" aria-hidden="true"><path d="{{it.p}}"/></svg><span class="sb-tip">{{it.n}}</span></a></sc-for>
  </nav>

  <main style="flex:999 1 600px;min-width:0;box-sizing:border-box;padding:32px 40px;display:flex;flex-direction:column;gap:30px">
    <header style="display:flex;align-items:flex-end;gap:14px;flex-wrap:wrap">
      <div><div class="rs-mono" style="font-size:11px;letter-spacing:.06em;color:#57534C">DEZEMBRO · DIA 2 DE 31</div><h1 style="margin:8px 0 0;font:400 52px/1 'Instrument Serif',serif;letter-spacing:-.02em">Resultados</h1></div>
      <div style="flex:1"></div>
      <div role="radiogroup" aria-label="Período" style="display:flex;font-size:12px;border:1px solid rgba(25,24,22,.16);border-radius:6px;overflow:hidden;background:#FFFFFF"><button role="radio" aria-checked="false" style="height:36px;padding:0 12px;border:0;background:transparent;color:#57534C;font:inherit">Semana</button><button role="radio" aria-checked="true" style="height:36px;padding:0 12px;border:0;background:#191816;color:#F5F3EE;font:inherit">Mês</button><button role="radio" aria-checked="false" style="height:36px;padding:0 12px;border:0;background:transparent;color:#57534C;font:inherit">Trimestre</button></div>
      <button style="height:38px;padding:0 14px;border-radius:6px;border:1px solid rgba(25,24,22,.16);background:transparent;color:#191816;font:500 13px Geist,sans-serif">Relatório em PDF</button>
    </header>

    <section style="display:grid;grid-template-columns:minmax(0,1fr) minmax(0,1.2fr);gap:56px;border-top:1px solid #191816;padding-top:24px">
      <div style="display:flex;flex-direction:column;gap:12px">
        <span style="font-size:13px;color:#57534C">Em negociação agora</span>
        <span style="font:400 104px/0.85 'Instrument Serif',serif;letter-spacing:-.04em">R$ 25,2<span style="font-size:52px"> mil</span></span>
        <p style="margin:0;font-size:13px;color:#57534C;line-height:1.6;max-width:420px">21 reuniões × ticket médio de R$ 1.200, que você define em Configurações. Já fechado no mês: <b style="color:#2F5D50;font-weight:500">R$ 10,8 mil</b> em 9 clientes.</p>
      </div>
      <div style="display:flex;flex-direction:column;gap:16px">
        <div style="display:flex;align-items:baseline;justify-content:space-between"><h2 class="rs-h">Metas do mês</h2><a href="#" style="font-size:12px">Editar metas</a></div>
        <sc-for list="{{goals}}" as="g" hint-placeholder-count="4">
          <div style="display:grid;grid-template-columns:150px 1fr 90px;gap:14px;align-items:center;font-size:13px">
            <span>{{g.n}}</span>
            <div style="display:flex;height:9px;border:1px solid #191816;position:relative"><div class="rs-fill" style="width:{{g.w}};background:{{g.c}};animation-delay:{{g.d}}"></div><span style="position:absolute;left:{{g.pace}};top:-5px;bottom:-5px;width:1.5px;background:#C8381F"></span></div>
            <span class="rs-mono" style="font-size:12px;text-align:right">{{g.v}}</span>
          </div>
        </sc-for>
        <span style="font-size:12px;color:#57534C;display:flex;align-items:center;gap:6px"><span style="width:1.5px;height:12px;background:#C8381F"></span>ritmo esperado para hoje</span>
      </div>
    </section>

    <div style="display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:40px">
      <section style="display:flex;flex-direction:column;gap:12px">
        <div style="padding-bottom:8px;border-bottom:1px solid #191816"><h2 class="rs-h">Do lead ao cliente</h2></div>
        <sc-for list="{{funnel}}" as="f" hint-placeholder-count="5">
          <div style="display:flex;flex-direction:column;gap:4px"><div style="display:flex;justify-content:space-between;font-size:13px"><span>{{f.n}}</span><span><span style="font:400 18px 'Instrument Serif',serif">{{f.v}}</span> <span class="rs-mono" style="font-size:11px;color:#57534C">{{f.p}}</span></span></div><div style="height:14px;background:rgba(25,24,22,.06)"><div class="rs-fill" style="height:100%;width:{{f.w}};background:{{f.c}};animation-delay:{{f.d}}"></div></div></div>
        </sc-for>
      </section>
      <section style="display:flex;flex-direction:column">
        <div style="padding-bottom:8px;border-bottom:1px solid #191816"><h2 class="rs-h">Onde rende mais</h2></div>
        <div class="rs-mono" style="display:grid;grid-template-columns:1fr 60px 60px;gap:8px;padding:10px 0 6px;font-size:10px;letter-spacing:.06em;color:#736E65"><span>SEGMENTO</span><span style="text-align:right">RESPOSTA</span><span style="text-align:right">CLIENTES</span></div>
        <sc-for list="{{segs}}" as="s" hint-placeholder-count="5"><div style="display:grid;grid-template-columns:1fr 60px 60px;gap:8px;padding:9px 0;border-top:1px solid rgba(25,24,22,.10);font-size:13px"><span>{{s.n}}</span><span class="rs-mono" style="text-align:right;color:{{s.c}}">{{s.r}}</span><span class="rs-mono" style="text-align:right">{{s.k}}</span></div></sc-for>
      </section>
      <section style="display:flex;flex-direction:column;gap:10px">
        <div style="padding-bottom:8px;border-bottom:1px solid #191816"><h2 class="rs-h">Melhor hora para ligar</h2></div>
        <div style="display:grid;grid-template-columns:44px repeat(5,minmax(0,1fr));gap:4px;font-size:11px;color:#57534C">
          <span></span><span style="text-align:center">seg</span><span style="text-align:center">ter</span><span style="text-align:center">qua</span><span style="text-align:center">qui</span><span style="text-align:center">sex</span>
          <sc-for list="{{heat}}" as="h" hint-placeholder-count="30"><span class="rs-pop" style="height:{{h.hh}};border-radius:3px;background:{{h.bg}};color:{{h.fg}};display:flex;align-items:center;font-size:11px;justify-content:{{h.j}};animation-delay:{{h.d}}">{{h.t}}</span></sc-for>
        </div>
        <p style="margin:4px 0 0;font-size:12px;color:#57534C;line-height:1.5">Taxa de atendimento das suas ligações. Terça e quinta às 10h atendem mais.</p>
      </section>
    </div>
  </main>
</div>
</x-dc>
<script type="text/x-dc" data-dc-script data-props='{"$preview":{"width":1440,"height":1000}}'>
class Component extends DCLogic {
  renderVals() {
    const items = [['Coleta', 'M12 3a9 9 0 1 0 9 9M12 7a5 5 0 1 0 5 5M12 12l8-8', 'a-spin'], ['Mapa de leads', 'M12 21s-7-6.5-7-11.5a7 7 0 0 1 14 0C19 14.5 12 21 12 21zM12 7.5v4', 'a-bob'], ['Funil', 'M3 4h18l-7 8v7l-4 2v-9z', 'a-pulse'], ['Agenda', 'M3 5h18v16H3zM3 10h18M8 3v4M16 3v4', 'a-swing'], ['Projetos', 'M3 6h7l2 2h9v11H3zM3 11h18', 'a-bob'], ['Base de dados', 'M4 6c0-1.7 3.6-3 8-3s8 1.3 8 3-3.6 3-8 3-8-1.3-8-3zM4 6v12c0 1.7 3.6 3 8 3s8-1.3 8-3V6M4 12c0 1.7 3.6 3 8 3s8-1.3 8-3', 'a-pulse'], ['Automações', 'M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM12 7v5l3 2', 'a-swing'], ['Resultados', 'M4 20V10M10 20V4M16 20v-7M22 20H2', 'a-pulse'], ['Configurações', 'M4 7h9M17 7h3M4 17h3M11 17h9M15 5v4M9 15v4', 'a-swing']];
    const A = 7;
    const g = [['Leads coletados', 2418, 3000, '#191816'], ['Contatos feitos', 212, 300, '#191816'], ['Reuniões', 21, 30, '#191816'], ['Clientes', 9, 10, '#2F5D50']];
    const fn = [['Leads', '2.418', '', 100, '#191816'], ['Contatados', '212', '9%', 9, '#3D5A80'], ['Responderam', '74', '35%', 3.1, '#A8741A'], ['Reunião', '21', '28%', 0.9, '#2F5D50'], ['Clientes', '9', '43%', 0.4, '#C8381F']];
    const rates = [[22, 41, 30, 44, 18], [15, 24, 20, 26, 12], [9, 12, 10, 14, 8], [28, 31, 33, 35, 20], [19, 22, 25, 27, 11]];
    const hours = ['09h', '11h', '13h', '15h', '17h'];
    const heat = [];
    rates.forEach((row, r) => { heat.push({ t: hours[r], bg: 'transparent', fg: '#57534C', hh: '30px', j: 'flex-start', d: '0ms' }); row.forEach((v, c) => { const a = v / 44; heat.push({ t: v + '%', bg: 'rgba(25,24,22,' + (0.08 + a * 0.85).toFixed(2) + ')', fg: a > 0.5 ? '#F5F3EE' : '#191816', hh: '30px', j: 'center', d: ((r * 5 + c) * 25) + 'ms' }); }); });
    return {
      nav: items.map((x, i) => ({ n: x[0], p: x[1], a: x[2], d: (i * 0.15) + 's', bg: i === A ? '#FFFFFF' : 'transparent', fg: i === A ? '#191816' : '#57534C', sh: i === A ? '0 1px 2px rgba(25,24,22,.08)' : 'none' })),
      goals: g.map((x, i) => ({ n: x[0], v: x[1].toLocaleString('pt-BR') + ' / ' + x[2].toLocaleString('pt-BR'), w: Math.round(x[1] / x[2] * 100) + '%', c: x[3], pace: '6.5%', d: (i * 120) + 'ms' })),
      funnel: fn.map((x, i) => ({ n: x[0], v: x[1], p: x[2], w: Math.max(x[3], 1.5) + '%', c: x[4], d: (i * 120) + 'ms' })),
      segs: [{ n: 'Pet shop · Curitiba', r: '41%', k: '4', c: '#2F5D50' }, { n: 'Clínicas · Florianópolis', r: '33%', k: '3', c: '#2F5D50' }, { n: 'Barbearia · Curitiba', r: '29%', k: '2', c: '#191816' }, { n: 'Imobiliária · Brasília', r: '18%', k: '0', c: '#57534C' }, { n: 'Academia · Porto Alegre', r: '9%', k: '0', c: '#C8381F' }],
      heat
    };
  }
}
</script>
</body>
</html>
````
