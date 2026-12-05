# Novo · Agenda de reuniões e ligações

Artboard `Agenda.dc.html` do canvas [GeoLeads Pro — Redesign](https://claude.ai/artifact/7XfSxyB6gfLVS5Gb94GbvM), 1440×1000 px.
O canvas é a fonte da verdade visual: em caso de dúvida, abra o link.

## Textos da tela

- Agenda
- {{it.n}}
- 30 NOV – 4 DEZ · 11 LIGAÇÕES · 6 REUNIÕES
- Agenda
- Sincronizada com Google Agenda
- Dia
- Semana
- Lista
- Agendar
- {{d.n}}
- {{d.d}}
- {{h}}
- {{e.t}} · {{e.k}}
- {{e.n}}
- 14:12
- PRÓXIMA LIGAÇÃO · EM 3 MIN
- Barbearia do Zé
- Respondeu e-mail · score 76 · Batel
- (41) 3254-8812
- ROTEIRO
- 1. Citar a nota 4,6 e as 180 avaliações
- 2. Perguntar como chegam clientes novos
- 3. Propor 15 min na quinta
- Ligar agora
- Agendou reunião
- Não atendeu
- Retornar depois
- Sem interesse
- Hoje
- 3 DE 7 FEITAS
- {{t.h}}
- {{t.n}}
- {{t.r}}

## Código original da artboard

Inclui os dados de exemplo e a lógica (bloco `script`). Para ver, salve como `.html`: ele depende do runtime do canvas, então a referência visual continua sendo o link.

````html
<!doctype html>
<html lang="pt-BR">
<head>
<meta charset="utf-8">
<title>Agenda</title>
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
@keyframes ag-ring{0%,100%{transform:rotate(0)}10%,30%{transform:rotate(-14deg)}20%,40%{transform:rotate(14deg)}50%{transform:rotate(0)}}@keyframes ag-pulse{0%{box-shadow:0 0 0 0 rgba(200,56,31,.5)}100%{box-shadow:0 0 0 8px rgba(200,56,31,0)}}@keyframes ag-in{from{opacity:0;transform:scale(.96)}to{opacity:1;transform:none}}
.ag-ring{transform-origin:center;animation:ag-ring 2s ease-in-out infinite}.ag-pulse{animation:ag-pulse 1.4s ease-out infinite}.ag-ev{animation:ag-in .4s ease both}
.ag-mono{font-family:'Geist Mono',monospace}
.ag-out{height:36px;border-radius:5px;border:1px solid rgba(245,243,238,.25);background:transparent;color:#F5F3EE;font:500 12px Geist,sans-serif}
</style>
</helmet>
<div style="min-height:1000px;width:100%;box-sizing:border-box;background:#F5F3EE;color:#191816;font-family:Geist,system-ui,sans-serif;display:flex;flex-wrap:wrap">
  <nav aria-label="Navegação principal (recolhida)" class="sb-c" style="flex:0 0 68px;box-sizing:border-box;padding:20px 12px;background:#EFECE5;border-right:1px solid rgba(25,24,22,.08);display:flex;flex-direction:column;align-items:center;gap:3px">
    <svg width="24" height="24" viewBox="0 0 64 64" fill="none" style="margin:6px 0 24px" aria-hidden="true"><path d="M32 5C20.5 5 12 13.8 12 24.8 12 39.5 32 59 32 59s20-19.5 20-34.2C52 13.8 43.5 5 32 5z" stroke="#191816" stroke-width="4"/><circle cx="32" cy="25" r="7" fill="#C8381F"/></svg>
    <sc-for list="{{nav}}" as="it" hint-placeholder-count="9"><a class="sb-it" href="#" aria-label="{{it.n}}" style="background:{{it.bg}};color:{{it.fg}};box-shadow:{{it.sh}}"><svg class="{{it.a}}" style="animation-delay:{{it.d}}" width="19" height="19" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round" aria-hidden="true"><path d="{{it.p}}"/></svg><span class="sb-tip">{{it.n}}</span></a></sc-for>
  </nav>

  <main style="flex:999 1 600px;min-width:0;box-sizing:border-box;padding:32px 36px;display:flex;flex-direction:column;gap:22px">
    <header style="display:flex;align-items:flex-end;gap:14px;flex-wrap:wrap">
      <div><div class="ag-mono" style="font-size:11px;letter-spacing:.06em;color:#57534C">30 NOV – 4 DEZ · 11 LIGAÇÕES · 6 REUNIÕES</div><h1 style="margin:8px 0 0;font:400 52px/1 'Instrument Serif',serif;letter-spacing:-.02em">Agenda</h1></div>
      <div style="flex:1"></div>
      <span style="font-size:12px;color:#57534C;display:flex;align-items:center;gap:6px"><span style="width:6px;height:6px;border-radius:50%;background:#2F5D50"></span>Sincronizada com Google Agenda</span>
      <div role="radiogroup" aria-label="Visualização" style="display:flex;font-size:12px;border:1px solid rgba(25,24,22,.16);border-radius:6px;overflow:hidden;background:#FFFFFF"><button role="radio" aria-checked="false" style="height:36px;padding:0 12px;border:0;background:transparent;color:#57534C;font:inherit">Dia</button><button role="radio" aria-checked="true" style="height:36px;padding:0 12px;border:0;background:#191816;color:#F5F3EE;font:inherit">Semana</button><button role="radio" aria-checked="false" style="height:36px;padding:0 12px;border:0;background:transparent;color:#57534C;font:inherit">Lista</button></div>
      <button style="height:38px;padding:0 16px;border-radius:6px;border:0;background:#C8381F;color:#FFFFFF;font:500 13px Geist,sans-serif">Agendar</button>
    </header>

    <div style="display:grid;grid-template-columns:minmax(0,1fr) 320px;gap:32px;align-items:start">
      <section aria-label="Semana" style="display:flex;flex-direction:column;min-width:0">
        <div style="display:grid;grid-template-columns:48px repeat(5,minmax(0,1fr));border-bottom:1px solid #191816">
          <span></span>
          <sc-for list="{{days}}" as="d" hint-placeholder-count="5"><div style="padding:0 8px 10px;display:flex;align-items:baseline;gap:6px"><span style="font-size:12px;color:#57534C">{{d.n}}</span><span style="font:400 26px/1 'Instrument Serif',serif;color:{{d.c}}">{{d.d}}</span></div></sc-for>
        </div>
        <div style="position:relative;display:grid;grid-template-columns:48px repeat(5,minmax(0,1fr));height:600px">
          <div style="display:flex;flex-direction:column"><sc-for list="{{hours}}" as="h" hint-placeholder-count="10"><span class="ag-mono" style="height:60px;font-size:10px;color:#736E65;padding-top:2px">{{h}}</span></sc-for></div>
          <sc-for list="{{days}}" as="d" hint-placeholder-count="5">
            <div style="position:relative;border-left:1px solid rgba(25,24,22,.10);background:{{d.bg}};background-image:repeating-linear-gradient(180deg,transparent 0 59px,rgba(25,24,22,.07) 59px 60px)">
              <sc-for list="{{d.ev}}" as="e" hint-placeholder-count="2">
                <div class="ag-ev" style="position:absolute;left:5px;right:5px;top:{{e.top}};height:{{e.h}};box-sizing:border-box;padding:6px 8px;border-radius:4px;background:{{e.bg}};color:{{e.fg}};border-left:3px solid {{e.bc}};overflow:hidden;display:flex;flex-direction:column;gap:2px">
                  <span class="ag-mono" style="font-size:10px;opacity:.75">{{e.t}} · {{e.k}}</span><span style="font-size:12px;font-weight:500;line-height:1.25">{{e.n}}</span>
                </div>
              </sc-for>
            </div>
          </sc-for>
          <div style="position:absolute;left:48px;right:0;top:372px;height:0;border-top:1.5px solid #C8381F"><span style="position:absolute;left:-5px;top:-5px;width:8px;height:8px;border-radius:50%;background:#C8381F"></span><span class="ag-mono" style="position:absolute;right:0;top:-18px;font-size:10px;color:#C8381F">14:12</span></div>
        </div>
      </section>

      <aside style="display:flex;flex-direction:column;gap:22px">
        <section aria-label="Próxima ligação" style="padding:20px;border-radius:6px;background:#191816;color:#F5F3EE;display:flex;flex-direction:column;gap:14px">
          <div style="display:flex;align-items:center;gap:10px"><span class="ag-pulse" style="width:34px;height:34px;border-radius:50%;background:#C8381F;display:flex;align-items:center;justify-content:center"><svg class="ag-ring" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="#FFFFFF" stroke-width="1.8" aria-hidden="true"><path d="M5 3h4l2 5-3 2a12 12 0 0 0 6 6l2-3 5 2v4a1 1 0 0 1-1 1C10 20 4 14 4 4a1 1 0 0 1 1-1z"/></svg></span><span class="ag-mono" style="font-size:11px;letter-spacing:.06em;color:#B8B2A7">PRÓXIMA LIGAÇÃO · EM 3 MIN</span></div>
          <div><div style="font:400 30px/1.05 'Instrument Serif',serif">Barbearia do Zé</div><div style="font-size:12px;color:#B8B2A7;margin-top:4px">Respondeu e-mail · score 76 · Batel</div></div>
          <div class="ag-mono" style="font-size:22px;letter-spacing:.02em">(41) 3254-8812</div>
          <div style="display:flex;flex-direction:column;gap:6px;padding:12px;border-radius:5px;background:rgba(245,243,238,.06);font-size:12px;line-height:1.5;color:#D9D4CA">
            <span class="ag-mono" style="font-size:10px;letter-spacing:.06em;color:#B8B2A7">ROTEIRO</span>
            <span>1. Citar a nota 4,6 e as 180 avaliações</span><span>2. Perguntar como chegam clientes novos</span><span>3. Propor 15 min na quinta</span>
          </div>
          <button style="height:40px;border-radius:5px;border:0;background:#C8381F;color:#FFFFFF;font:500 13px Geist,sans-serif">Ligar agora</button>
          <div style="display:grid;grid-template-columns:1fr 1fr;gap:6px"><button class="ag-out">Agendou reunião</button><button class="ag-out">Não atendeu</button><button class="ag-out">Retornar depois</button><button class="ag-out">Sem interesse</button></div>
        </section>
        <section aria-label="Hoje" style="display:flex;flex-direction:column">
          <div style="display:flex;align-items:baseline;justify-content:space-between;padding-bottom:8px;border-bottom:1px solid #191816"><span style="font:400 24px 'Instrument Serif',serif">Hoje</span><span class="ag-mono" style="font-size:11px;color:#57534C">3 DE 7 FEITAS</span></div>
          <sc-for list="{{today}}" as="t" hint-placeholder-count="4"><div style="display:flex;align-items:center;gap:10px;padding:9px 0;border-bottom:1px solid rgba(25,24,22,.10);font-size:13px;color:{{t.fg}}"><span class="ag-mono" style="font-size:11px;width:40px;color:#736E65">{{t.h}}</span><span style="flex:1;text-decoration:{{t.td}}">{{t.n}}</span><span style="font-size:11px;color:{{t.rc}}">{{t.r}}</span></div></sc-for>
        </section>
      </aside>
    </div>
  </main>
</div>
</x-dc>
<script type="text/x-dc" data-dc-script data-props='{"$preview":{"width":1440,"height":1000}}'>
class Component extends DCLogic {
  renderVals() {
    const items = [['Coleta', 'M12 3a9 9 0 1 0 9 9M12 7a5 5 0 1 0 5 5M12 12l8-8', 'a-spin'], ['Mapa de leads', 'M12 21s-7-6.5-7-11.5a7 7 0 0 1 14 0C19 14.5 12 21 12 21zM12 7.5v4', 'a-bob'], ['Funil', 'M3 4h18l-7 8v7l-4 2v-9z', 'a-pulse'], ['Agenda', 'M3 5h18v16H3zM3 10h18M8 3v4M16 3v4', 'a-swing'], ['Projetos', 'M3 6h7l2 2h9v11H3zM3 11h18', 'a-bob'], ['Base de dados', 'M4 6c0-1.7 3.6-3 8-3s8 1.3 8 3-3.6 3-8 3-8-1.3-8-3zM4 6v12c0 1.7 3.6 3 8 3s8-1.3 8-3V6M4 12c0 1.7 3.6 3 8 3s8-1.3 8-3', 'a-pulse'], ['Automações', 'M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM12 7v5l3 2', 'a-swing'], ['Resultados', 'M4 20V10M10 20V4M16 20v-7M22 20H2', 'a-pulse'], ['Configurações', 'M4 7h9M17 7h3M4 17h3M11 17h9M15 5v4M9 15v4', 'a-swing']];
    const A = 3;
    const call = { k: 'Ligação', bg: '#FFFFFF', fg: '#191816', bc: '#191816' };
    const meet = { k: 'Reunião', bg: '#E6EFEA', fg: '#1F3F36', bc: '#2F5D50' };
    const vid = { k: 'Vídeo', bg: '#E4E9F0', fg: '#253A55', bc: '#3D5A80' };
    const done = { bg: 'rgba(25,24,22,.05)', fg: '#736E65', bc: 'rgba(25,24,22,.25)' };
    const ev = (t, n, base, extra) => { const hh = parseInt(t, 10), mm = parseInt(t.split(':')[1], 10); return Object.assign({}, base, extra || {}, { t, n, top: ((hh - 8) * 60 + mm) + 'px', h: (base === call ? 44 : 76) + 'px' }); };
    const days = [
      ['seg', '30', [ev('09:00', 'Clínica Dental Trindade', call, done), ev('14:00', 'Sorriso Ilha', meet, done)]],
      ['ter', '1', [ev('10:30', 'Imobiliária Lago Sul', vid, done), ev('16:00', 'Old School Barber', call, done)]],
      ['qua', '2', [ev('09:30', 'Barbearia Navalha de Ouro', call, done), ev('11:00', 'Pet Center Água Verde', meet, done), ev('14:15', 'Barbearia do Zé', call), ev('16:30', 'Mundo Pet', call)]],
      ['qui', '3', [ev('10:00', 'Dom Barber Club', meet), ev('15:00', 'Patas & Cia', call)]],
      ['sex', '4', [ev('09:00', 'Barba Negra', call), ev('15:30', 'PetLove Bacacheri', vid)]]
    ];
    return {
      nav: items.map((x, i) => ({ n: x[0], p: x[1], a: x[2], d: (i * 0.15) + 's', bg: i === A ? '#FFFFFF' : 'transparent', fg: i === A ? '#191816' : '#57534C', sh: i === A ? '0 1px 2px rgba(25,24,22,.08)' : 'none' })),
      hours: ['08h', '09h', '10h', '11h', '12h', '13h', '14h', '15h', '16h', '17h'],
      days: days.map((d, i) => ({ n: d[0], d: d[1], ev: d[2], c: i === 2 ? '#C8381F' : '#191816', bg: i === 2 ? 'rgba(200,56,31,.03)' : 'transparent' })),
      today: [
        { h: '09:30', n: 'Barbearia Navalha de Ouro', r: 'atendeu', rc: '#2F5D50', td: 'line-through', fg: '#736E65' },
        { h: '11:00', n: 'Pet Center Água Verde', r: 'reunião feita', rc: '#2F5D50', td: 'line-through', fg: '#736E65' },
        { h: '14:15', n: 'Barbearia do Zé', r: 'em 3 min', rc: '#C8381F', td: 'none', fg: '#191816' },
        { h: '16:30', n: 'Mundo Pet Bigorrilho', r: 'ligação', rc: '#57534C', td: 'none', fg: '#191816' }
      ]
    };
  }
}
</script>
</body>
</html>
````
