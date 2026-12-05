# Barras de progresso animadas

Artboard `Progresso.dc.html` do canvas [GeoLeads Pro — Redesign](https://claude.ai/artifact/7XfSxyB6gfLVS5Gb94GbvM), 1440×900 px.
O canvas é a fonte da verdade visual: em caso de dúvida, abra o link.

## Textos da tela

- Barras de progresso
- PROGRESSO · CINCO FORMAS, UMA LINGUAGEM
- Andamento como cartografia
- {{pct}} %
- {{playLabel}}
- Reiniciar
- Escala
- COLETA · PADRÃO
- 0
- 25
- 50
- 75
- 100
- A régua de escala dos mapas. Cada segmento completo vira tinta; o segmento atual se preenche em vermelho.
- Rota
- PROGRESSO DA BUSCA
- O pino percorre a rota entre os locais buscados. Ideal para o cabeçalho do Estúdio ao vivo.
- Bússola
- SUBSTITUI O ANEL
- {{pct}}
- {{eta}}
- Sessenta marcas como um mostrador. Lê de longe, sem brilho nem gradiente.
- Linha fina com marcador
- CARDS E TABELAS
- {{pct}}%
- {{m.l}}
- {{m.w}}
- Inicialização
- ABRINDO NAVEGADORES
- ✓
- {{b.l}}
- {{b.s}}
- Interromper
- Na primeira execução pode levar alguns segundos.

## Código original da artboard

Inclui os dados de exemplo e a lógica (bloco `script`). Para ver, salve como `.html`: ele depende do runtime do canvas, então a referência visual continua sendo o link.

````html
<!doctype html>
<html lang="pt-BR">
<head>
<meta charset="utf-8">
<title>Barras de progresso</title>
<script src="./support.js"></script>
</head>
<body>
<x-dc>
<helmet>
<link href="https://fonts.googleapis.com/css2?family=Instrument+Serif:ital@0;1&amp;family=Geist:wght@400;500;600&amp;family=Geist+Mono:wght@400;500&amp;display=swap" rel="stylesheet">
<style>
body{margin:0;background:#F5F3EE}
a{color:#C8381F}a:hover{color:#9E2B17}
@keyframes pg-spin{to{transform:rotate(360deg)}}
.pg-spin{animation:pg-spin 1.4s linear infinite}
.pg-mono{font-family:'Geist Mono',monospace}
.pg-card{display:flex;flex-direction:column;gap:18px;padding:28px;background:#FFFFFF;border:1px solid rgba(25,24,22,.10);border-radius:6px}
.pg-lab{display:flex;justify-content:space-between;align-items:baseline}
</style>
</helmet>
<div style="width:1440px;height:900px;box-sizing:border-box;padding:56px 64px;background:#F5F3EE;color:#191816;font-family:Geist,system-ui,sans-serif;display:flex;flex-direction:column;gap:32px">
  <header style="display:flex;align-items:flex-end;gap:20px">
    <div><div class="pg-mono" style="font-size:11px;letter-spacing:.06em;color:#57534C">PROGRESSO · CINCO FORMAS, UMA LINGUAGEM</div><h1 style="margin:8px 0 0;font:400 52px/1 'Instrument Serif',serif;letter-spacing:-.02em">Andamento como <i>cartografia</i></h1></div>
    <div style="flex:1"></div>
    <span style="font:400 64px/0.9 'Instrument Serif',serif;width:150px;text-align:right">{{pct}}<span style="font-size:32px">%</span></span>
    <button onClick="{{toggle}}" style="height:40px;padding:0 16px;border-radius:6px;border:0;background:#191816;color:#F5F3EE;font:500 13px Geist,sans-serif;cursor:pointer">{{playLabel}}</button>
    <button onClick="{{restart}}" style="height:40px;padding:0 14px;border-radius:6px;border:1px solid rgba(25,24,22,.16);background:transparent;color:#191816;font:500 13px Geist,sans-serif;cursor:pointer">Reiniciar</button>
  </header>

  <div style="display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:20px">
    <section class="pg-card">
      <div class="pg-lab"><h2 style="margin:0;font:400 24px 'Instrument Serif',serif">Escala</h2><span class="pg-mono" style="font-size:11px;color:#57534C">COLETA · PADRÃO</span></div>
      <div role="progressbar" aria-valuenow="{{pct}}" aria-valuemin="0" aria-valuemax="100" aria-label="Escala" style="display:flex;height:12px;border:1px solid #191816">
        <sc-for list="{{segs}}" as="s" hint-placeholder-count="10"><div style="flex:1;position:relative;border-left:{{s.bl}}"><div style="position:absolute;top:0;bottom:0;left:0;width:{{s.w}};background:{{s.c}}"></div></div></sc-for>
      </div>
      <div class="pg-mono" style="display:flex;justify-content:space-between;font-size:10px;color:#736E65"><span>0</span><span>25</span><span>50</span><span>75</span><span>100</span></div>
      <p style="margin:0;font-size:13px;color:#57534C;line-height:1.5">A régua de escala dos mapas. Cada segmento completo vira tinta; o segmento atual se preenche em vermelho.</p>
    </section>

    <section class="pg-card">
      <div class="pg-lab"><h2 style="margin:0;font:400 24px 'Instrument Serif',serif">Rota</h2><span class="pg-mono" style="font-size:11px;color:#57534C">PROGRESSO DA BUSCA</span></div>
      <div style="position:relative;width:352px;height:96px;margin:0 auto">
        <svg width="352" height="96" viewBox="0 0 352 96" fill="none" aria-hidden="true"><path d="M8 78C60 78 70 20 130 26S200 80 250 64 320 14 344 18" stroke="rgba(25,24,22,.2)" stroke-width="2" stroke-dasharray="3 5" pathLength="100"/><path d="M8 78C60 78 70 20 130 26S200 80 250 64 320 14 344 18" stroke="#191816" stroke-width="2.5" stroke-linecap="round" pathLength="100" stroke-dasharray="100" stroke-dashoffset="{{routeOff}}"/><circle cx="8" cy="78" r="4" fill="#191816"/><circle cx="344" cy="18" r="5" fill="none" stroke="#191816" stroke-width="1.5"/></svg>
        <svg style="position:absolute;left:0;top:0;offset-path:path('M8 78C60 78 70 20 130 26S200 80 250 64 320 14 344 18');offset-distance:{{pctStr}};offset-rotate:0deg;offset-anchor:50% 100%" width="18" height="24" viewBox="0 0 24 32" aria-hidden="true"><path d="M12 31s10-9.6 10-17.5A10 10 0 0 0 2 13.5C2 21.4 12 31 12 31z" fill="#C8381F"/><circle cx="12" cy="13" r="3.6" fill="#FFFFFF"/></svg>
      </div>
      <p style="margin:0;font-size:13px;color:#57534C;line-height:1.5">O pino percorre a rota entre os locais buscados. Ideal para o cabeçalho do Estúdio ao vivo.</p>
    </section>

    <section class="pg-card">
      <div class="pg-lab"><h2 style="margin:0;font:400 24px 'Instrument Serif',serif">Bússola</h2><span class="pg-mono" style="font-size:11px;color:#57534C">SUBSTITUI O ANEL</span></div>
      <div style="position:relative;width:150px;height:150px;margin:0 auto">
        <sc-for list="{{ticks}}" as="t" hint-placeholder-count="60"><div aria-hidden="true" style="position:absolute;left:74px;top:6px;width:2px;height:{{t.h}};background:{{t.c}};transform-origin:1px 69px;transform:{{t.tr}}"></div></sc-for>
        <div style="position:absolute;inset:0;display:flex;flex-direction:column;align-items:center;justify-content:center"><span style="font:400 40px/1 'Instrument Serif',serif">{{pct}}</span><span class="pg-mono" style="font-size:10px;color:#57534C">{{eta}}</span></div>
      </div>
      <p style="margin:0;font-size:13px;color:#57534C;line-height:1.5">Sessenta marcas como um mostrador. Lê de longe, sem brilho nem gradiente.</p>
    </section>
  </div>

  <div style="display:grid;grid-template-columns:minmax(0,1fr) minmax(0,1fr);gap:20px">
    <section class="pg-card">
      <div class="pg-lab"><h2 style="margin:0;font:400 24px 'Instrument Serif',serif">Linha fina com marcador</h2><span class="pg-mono" style="font-size:11px;color:#57534C">CARDS E TABELAS</span></div>
      <div style="position:relative;height:30px">
        <div style="position:absolute;left:0;right:0;top:20px;height:1px;background:rgba(25,24,22,.2)"></div>
        <div style="position:absolute;left:0;top:19px;height:3px;width:{{pctStr}};background:#191816"></div>
        <div style="position:absolute;top:0;left:{{pctStr}};transform:translateX(-50%);display:flex;flex-direction:column;align-items:center"><span class="pg-mono" style="font-size:10px;padding:1px 5px;background:#191816;color:#F5F3EE;border-radius:3px">{{pct}}%</span><span style="width:1px;height:8px;background:#191816"></span></div>
      </div>
      <div style="display:flex;flex-direction:column;gap:10px">
        <sc-for list="{{mini}}" as="m" hint-placeholder-count="3"><div style="display:grid;grid-template-columns:110px 1fr 44px;gap:12px;align-items:center;font-size:13px"><span style="color:#57534C">{{m.l}}</span><div style="height:4px;background:rgba(25,24,22,.08)"><div style="height:100%;width:{{m.w}};background:{{m.c}}"></div></div><span class="pg-mono" style="font-size:11px;text-align:right">{{m.w}}</span></div></sc-for>
      </div>
    </section>

    <section class="pg-card" style="background:#191816;color:#F5F3EE;border-color:#191816">
      <div class="pg-lab"><h2 style="margin:0;font:400 24px 'Instrument Serif',serif">Inicialização</h2><span class="pg-mono" style="font-size:11px;color:#B8B2A7">ABRINDO NAVEGADORES</span></div>
      <div style="display:flex;flex-direction:column;gap:12px">
        <sc-for list="{{boot}}" as="b" hint-placeholder-count="4">
          <div style="display:grid;grid-template-columns:22px 120px 1fr 70px;gap:12px;align-items:center;font-size:13px">
            <sc-if value="{{b.done}}" hint-placeholder-val="{{ false }}"><span style="width:16px;height:16px;border-radius:50%;background:#F5F3EE;color:#191816;font-size:10px;display:flex;align-items:center;justify-content:center">✓</span></sc-if>
            <sc-if value="{{b.running}}" hint-placeholder-val="{{ false }}"><span class="pg-spin" style="width:12px;height:12px;margin-left:2px;border-radius:50%;border:1.5px solid #C8381F;border-top-color:transparent"></span></sc-if>
            <sc-if value="{{b.waiting}}" hint-placeholder-val="{{ true }}"><span style="width:12px;height:12px;margin-left:2px;border-radius:50%;border:1.5px solid rgba(245,243,238,.3)"></span></sc-if>
            <span>{{b.l}}</span>
            <div style="height:2px;background:rgba(245,243,238,.15)"><div style="height:100%;width:{{b.w}};background:{{b.c}}"></div></div>
            <span class="pg-mono" style="font-size:11px;color:#B8B2A7;text-align:right">{{b.s}}</span>
          </div>
        </sc-for>
      </div>
      <div style="display:flex;gap:8px;margin-top:2px"><button style="height:34px;padding:0 12px;border-radius:6px;border:1px solid rgba(245,243,238,.25);background:transparent;color:#F5F3EE;font:500 12px Geist,sans-serif">Interromper</button><span style="font-size:12px;color:#B8B2A7;align-self:center">Na primeira execução pode levar alguns segundos.</span></div>
    </section>
  </div>
</div>
</x-dc>
<script type="text/x-dc" data-dc-script data-props='{"$preview":{"width":1440,"height":900}}'>
class Component extends DCLogic {
  constructor(p) { super(p); this.state = { p: 0, playing: true }; }
  componentDidMount() {
    this.t = setInterval(() => {
      if (!this.state.playing) return;
      const n = this.state.p + 0.35;
      this.setState({ p: n > 112 ? 0 : n });
    }, 50);
  }
  componentWillUnmount() { clearInterval(this.t); }
  renderVals() {
    const p = Math.min(100, this.state.p);
    const segs = [];
    for (let i = 0; i < 10; i++) {
      const f = Math.max(0, Math.min(1, (p - i * 10) / 10));
      segs.push({ w: (f * 100) + '%', c: f >= 1 ? '#191816' : '#C8381F', bl: i ? '1px solid ' + (f >= 1 ? '#F5F3EE' : 'rgba(25,24,22,.25)') : '0' });
    }
    const ticks = [];
    for (let i = 0; i < 60; i++) {
      const on = i / 60 * 100 < p;
      const cur = on && (i + 1) / 60 * 100 >= p;
      ticks.push({ tr: 'rotate(' + (i * 6) + 'deg)', h: (i % 5 === 0 ? 14 : 9) + 'px', c: cur ? '#C8381F' : (on ? '#191816' : 'rgba(25,24,22,.15)') });
    }
    const stage = (a, b) => Math.max(0, Math.min(1, (p - a) / (b - a)));
    const boot = [['Preparando perfil', 0, 20], ['Navegador 1', 15, 45], ['Navegador 2', 35, 70], ['Navegadores 3 e 4', 60, 100]].map((r) => {
      const f = stage(r[1], r[2]);
      return { l: r[0], w: (f * 100) + '%', c: f >= 1 ? '#F5F3EE' : '#C8381F', done: f >= 1, running: f > 0 && f < 1, waiting: f === 0, s: f >= 1 ? 'pronto' : (f > 0 ? Math.round(f * 100) + '%' : 'aguarda') };
    });
    const left = Math.max(0, Math.round((100 - p) * 0.06 * 60));
    return {
      pct: Math.round(p), pctStr: p + '%', routeOff: 100 - p, segs, ticks, boot,
      eta: p >= 100 ? 'concluído' : '≈ ' + Math.floor(left / 60) + ':' + String(left % 60).padStart(2, '0'),
      mini: [
        { l: 'Telefone', w: Math.round(p * 0.94) + '%', c: '#2F5D50' },
        { l: 'Site', w: Math.round(p * 0.77) + '%', c: '#3D5A80' },
        { l: 'E-mail', w: Math.round(p * 0.56) + '%', c: '#C8381F' }
      ],
      playLabel: this.state.playing ? 'Pausar' : 'Continuar',
      toggle: () => this.setState({ playing: !this.state.playing }),
      restart: () => this.setState({ p: 0, playing: true })
    };
  }
}
</script>
</body>
</html>
````
