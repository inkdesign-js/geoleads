# Novo · Mapa de leads

Artboard `Mapa.dc.html` do canvas [GeoLeads Pro — Redesign](https://claude.ai/artifact/7XfSxyB6gfLVS5Gb94GbvM), 1440×960 px.
O canvas é a fonte da verdade visual: em caso de dúvida, abra o link.

## Textos da tela

- Mapa de leads
- {{it.n}}
- {{k.n}}
- Dom Barber Club
- 81
- Barbearia · Centro · ★ 4,8 (231)
- (41) 99812-4410
- Telefone
- Site
- Sem e-mail
- Abrir ficha
- WhatsApp
- + Funil
- Área nova · ainda não coletada
- Coletar aqui
- CURITIBA · TODOS OS PROJETOS
- Mapa de leads
- 1.912
- leads nesta área do mapa
- Categoria
- Barbearia
- Pet shop
- Clínica
- Academia
- + 6
- Avaliação mínima
- 4,5 ★
- Tem contato por
- Telefone
- E-mail
- WhatsApp
- Site
- Etapa no funil
- Ainda não abordado
- Contatado
- Cliente
- Territórios salvos
- + Novo
- {{a.n}}
- {{a.v}}
- Mover
- Desenhar área
- Raio
- Medir
- Agrupado
- Calor
- Por etapa
- 0 · 1 · 2 km · −25.43, −49.27

## Código original da artboard

Inclui os dados de exemplo e a lógica (bloco `script`). Para ver, salve como `.html`: ele depende do runtime do canvas, então a referência visual continua sendo o link.

````html
<!doctype html>
<html lang="pt-BR">
<head>
<meta charset="utf-8">
<title>Mapa de leads</title>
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
@keyframes mp-pop{from{transform:scale(0)}to{transform:scale(1)}}@keyframes mp-ring{0%{transform:scale(1);opacity:.5}100%{transform:scale(2.2);opacity:0}}@keyframes mp-dash{to{stroke-dashoffset:-24}}
.mp-pop{animation:mp-pop .5s cubic-bezier(.3,1.5,.5,1) both}.mp-ring{animation:mp-ring 1.8s ease-out infinite}.mp-dash{animation:mp-dash 1.2s linear infinite}
.mp-mono{font-family:'Geist Mono',monospace}
.mp-chip{display:inline-flex;align-items:center;height:28px;padding:0 10px;border-radius:4px;border:1px solid rgba(25,24,22,.16);font-size:12px;color:#57534C;background:#FFFFFF}
.mp-on{background:#191816;color:#F5F3EE;border-color:#191816}
</style>
</helmet>
<div style="min-height:960px;width:100%;box-sizing:border-box;background:#F5F3EE;color:#191816;font-family:Geist,system-ui,sans-serif;display:flex;flex-wrap:wrap">
  <nav aria-label="Navegação principal (recolhida)" class="sb-c" style="flex:0 0 68px;box-sizing:border-box;padding:20px 12px;background:#EFECE5;border-right:1px solid rgba(25,24,22,.08);display:flex;flex-direction:column;align-items:center;gap:3px">
    <svg width="24" height="24" viewBox="0 0 64 64" fill="none" style="margin:6px 0 24px" aria-hidden="true"><path d="M32 5C20.5 5 12 13.8 12 24.8 12 39.5 32 59 32 59s20-19.5 20-34.2C52 13.8 43.5 5 32 5z" stroke="#191816" stroke-width="4"/><circle cx="32" cy="25" r="7" fill="#C8381F"/></svg>
    <sc-for list="{{nav}}" as="it" hint-placeholder-count="7"><a class="sb-it" href="#" aria-label="{{it.n}}" style="background:{{it.bg}};color:{{it.fg}};box-shadow:{{it.sh}}"><svg class="{{it.a}}" style="animation-delay:{{it.d}}" width="19" height="19" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round" aria-hidden="true"><path d="{{it.p}}"/></svg><span class="sb-tip">{{it.n}}</span></a></sc-for>
  </nav>

  <main style="flex:999 1 600px;min-width:0;position:relative;min-height:960px;overflow:hidden;background:#ECE8DF">
    <svg style="position:absolute;inset:0" width="100%" height="100%" viewBox="0 0 1372 960" preserveAspectRatio="xMidYMid slice" fill="none" aria-hidden="true">
      <path d="M1000 0C960 140 1060 240 1020 380S1120 620 1372 680V0z" fill="#DCE3E6"/>
      <g stroke="#191816" stroke-opacity=".07"><path d="M-20 140C200 90 420 220 640 160S940 60 1100 120"/><path d="M-20 260C210 210 430 340 650 280S950 180 1100 240"/><path d="M-20 380C220 330 440 460 660 400S960 300 1100 360"/><path d="M-20 500C230 450 450 580 670 520S970 420 1100 480"/><path d="M-20 620C240 570 460 700 680 640S980 540 1100 600"/><path d="M-20 740C250 690 470 820 690 760S990 660 1100 720"/><path d="M-20 860C260 810 480 940 700 880S1000 780 1100 840"/></g>
      <g stroke="#FFFFFF" stroke-width="12"><path d="M0 520L1372 400M560 0L640 960"/></g>
      <g stroke="#FFFFFF" stroke-width="5"><path d="M0 240L1372 300M360 0L420 960M820 0L780 960M0 760L1372 700M980 960L1060 0"/></g>
      <g stroke="#FFFFFF" stroke-width="2"><path d="M0 380L1372 340M460 0L500 960M700 0L720 960M0 640L1372 560M900 0L880 960"/></g>
      <path class="mp-dash" d="M700 590L860 560 900 700 760 760 690 700z" stroke="#C8381F" stroke-width="2" stroke-dasharray="8 6" fill="rgba(200,56,31,.07)"/>
    </svg>

    <sc-for list="{{clusters}}" as="k" hint-placeholder-count="8">
      <div class="mp-pop" style="position:absolute;left:{{k.x}};top:{{k.y}};width:{{k.s}};height:{{k.s}};margin:{{k.m}};border-radius:50%;background:rgba(25,24,22,.86);color:#F5F3EE;display:flex;align-items:center;justify-content:center;font:500 12px 'Geist Mono',monospace;box-shadow:0 0 0 4px rgba(245,243,238,.7);animation-delay:{{k.d}}">{{k.n}}</div>
    </sc-for>

    <div style="position:absolute;left:51%;top:44%">
      <span class="mp-ring" style="position:absolute;left:-9px;top:-9px;width:18px;height:18px;border-radius:50%;background:#C8381F"></span>
      <span style="position:absolute;left:-7px;top:-7px;width:14px;height:14px;border-radius:50%;background:#C8381F;border:2px solid #fff;box-sizing:border-box"></span>
      <div style="position:absolute;left:18px;top:-30px;width:270px;background:#FBFAF7;border-radius:6px;box-shadow:0 18px 40px -16px rgba(25,24,22,.45),0 0 0 1px rgba(25,24,22,.08);padding:16px;display:flex;flex-direction:column;gap:10px">
        <div style="display:flex;justify-content:space-between;align-items:baseline"><span style="font:400 22px/1.1 'Instrument Serif',serif">Dom Barber Club</span><span style="font:400 22px 'Instrument Serif',serif;color:#2F5D50">81</span></div>
        <span style="font-size:12px;color:#57534C">Barbearia · Centro · ★ 4,8 (231)</span>
        <div class="mp-mono" style="font-size:12px">(41) 99812-4410</div>
        <div style="display:flex;gap:6px;font-size:11px"><span style="padding:2px 7px;border-radius:3px;background:rgba(47,93,80,.12);color:#2F5D50">Telefone</span><span style="padding:2px 7px;border-radius:3px;background:rgba(47,93,80,.12);color:#2F5D50">Site</span><span style="padding:2px 7px;border-radius:3px;background:rgba(25,24,22,.06);color:#57534C">Sem e-mail</span></div>
        <div style="display:flex;gap:6px"><button style="flex:1;height:32px;border-radius:5px;border:0;background:#191816;color:#F5F3EE;font:500 12px Geist,sans-serif">Abrir ficha</button><button style="height:32px;padding:0 10px;border-radius:5px;border:1px solid rgba(25,24,22,.16);background:#FFFFFF;font:500 12px Geist,sans-serif;color:#191816">WhatsApp</button><button style="height:32px;padding:0 10px;border-radius:5px;border:1px solid rgba(25,24,22,.16);background:#FFFFFF;font:500 12px Geist,sans-serif;color:#191816">+ Funil</button></div>
      </div>
    </div>

    <div style="position:absolute;left:46%;top:79%;padding:8px 12px;border-radius:5px;background:#C8381F;color:#FFFFFF;font-size:12px;display:flex;align-items:center;gap:10px;box-shadow:0 10px 24px -12px rgba(200,56,31,.8)"><span><b style="font-weight:600">Área nova</b> · ainda não coletada</span><button style="height:26px;padding:0 9px;border-radius:4px;border:0;background:#FFFFFF;color:#C8381F;font:600 12px Geist,sans-serif">Coletar aqui</button></div>

    <aside aria-label="Filtros" style="position:absolute;left:20px;top:20px;bottom:20px;width:330px;box-sizing:border-box;background:#FBFAF7;border-radius:6px;box-shadow:0 18px 40px -20px rgba(25,24,22,.4),0 0 0 1px rgba(25,24,22,.08);padding:24px;display:flex;flex-direction:column;gap:18px;overflow:hidden">
      <div><div class="mp-mono" style="font-size:11px;letter-spacing:.06em;color:#57534C">CURITIBA · TODOS OS PROJETOS</div><h1 style="margin:8px 0 0;font:400 40px/1 'Instrument Serif',serif">Mapa de <i>leads</i></h1></div>
      <div style="display:flex;align-items:baseline;gap:8px;padding:12px 0;border-top:1px solid #191816;border-bottom:1px solid rgba(25,24,22,.12)"><span style="font:400 40px/1 'Instrument Serif',serif">1.912</span><span style="font-size:13px;color:#57534C">leads nesta área do mapa</span></div>
      <div style="display:flex;flex-direction:column;gap:8px"><span style="font-size:12px;color:#57534C">Categoria</span><div style="display:flex;flex-wrap:wrap;gap:6px"><span class="mp-chip mp-on">Barbearia</span><span class="mp-chip mp-on">Pet shop</span><span class="mp-chip">Clínica</span><span class="mp-chip">Academia</span><span class="mp-chip">+ 6</span></div></div>
      <div style="display:flex;flex-direction:column;gap:8px"><div style="display:flex;justify-content:space-between;font-size:12px"><span style="color:#57534C">Avaliação mínima</span><span class="mp-mono">4,5 ★</span></div><div style="position:relative;height:16px"><div style="position:absolute;left:0;right:0;top:7px;height:2px;background:rgba(25,24,22,.15)"></div><div style="position:absolute;left:90%;right:0;top:7px;height:2px;background:#191816"></div><span style="position:absolute;left:90%;top:0;width:16px;height:16px;margin-left:-8px;border-radius:50%;background:#FFFFFF;border:2px solid #191816;box-sizing:border-box"></span></div></div>
      <div style="display:flex;flex-direction:column;gap:8px"><span style="font-size:12px;color:#57534C">Tem contato por</span><div style="display:flex;gap:6px"><span class="mp-chip mp-on">Telefone</span><span class="mp-chip">E-mail</span><span class="mp-chip mp-on">WhatsApp</span><span class="mp-chip">Site</span></div></div>
      <div style="display:flex;flex-direction:column;gap:8px"><span style="font-size:12px;color:#57534C">Etapa no funil</span><div style="display:flex;gap:6px;flex-wrap:wrap"><span class="mp-chip mp-on">Ainda não abordado</span><span class="mp-chip">Contatado</span><span class="mp-chip">Cliente</span></div></div>
      <div style="display:flex;flex-direction:column;gap:2px;margin-top:4px"><div style="display:flex;justify-content:space-between;align-items:baseline;padding-bottom:6px"><span style="font:400 20px 'Instrument Serif',serif">Territórios salvos</span><a href="#" style="font-size:12px">+ Novo</a></div>
        <sc-for list="{{areas}}" as="a" hint-placeholder-count="3"><div style="display:flex;align-items:center;gap:10px;padding:8px 0;border-top:1px solid rgba(25,24,22,.10);font-size:13px"><span style="width:10px;height:10px;border:1.5px solid {{a.c}};border-radius:2px"></span><span style="flex:1">{{a.n}}</span><span class="mp-mono" style="font-size:11px;color:#57534C">{{a.v}}</span></div></sc-for>
      </div>
    </aside>

    <div role="toolbar" aria-label="Ferramentas do mapa" style="position:absolute;left:50%;top:20px;transform:translateX(-10%);display:flex;gap:2px;padding:4px;border-radius:6px;background:#FBFAF7;box-shadow:0 8px 20px -12px rgba(25,24,22,.4),0 0 0 1px rgba(25,24,22,.08);font-size:12px">
      <button style="height:32px;padding:0 10px;border:0;border-radius:4px;background:transparent;color:#57534C;font:inherit">Mover</button><button style="height:32px;padding:0 10px;border:0;border-radius:4px;background:#191816;color:#F5F3EE;font:inherit">Desenhar área</button><button style="height:32px;padding:0 10px;border:0;border-radius:4px;background:transparent;color:#57534C;font:inherit">Raio</button><button style="height:32px;padding:0 10px;border:0;border-radius:4px;background:transparent;color:#57534C;font:inherit">Medir</button>
    </div>
    <div role="radiogroup" aria-label="Camada" style="position:absolute;right:20px;top:20px;display:flex;flex-direction:column;border-radius:6px;overflow:hidden;background:#FBFAF7;box-shadow:0 8px 20px -12px rgba(25,24,22,.4),0 0 0 1px rgba(25,24,22,.08);font-size:12px">
      <button role="radio" aria-checked="true" style="height:34px;padding:0 14px;border:0;background:#191816;color:#F5F3EE;font:inherit;text-align:left">Agrupado</button><button role="radio" aria-checked="false" style="height:34px;padding:0 14px;border:0;background:transparent;color:#57534C;font:inherit;text-align:left">Calor</button><button role="radio" aria-checked="false" style="height:34px;padding:0 14px;border:0;background:transparent;color:#57534C;font:inherit;text-align:left">Por etapa</button>
    </div>
    <div style="position:absolute;right:20px;bottom:20px;display:flex;flex-direction:column;gap:5px;padding:10px 12px;border-radius:6px;background:rgba(251,250,247,.92)"><div style="display:flex;width:140px;height:5px;border:1px solid #191816"><div style="flex:1;background:#191816"></div><div style="flex:1"></div><div style="flex:1;background:#191816"></div><div style="flex:1"></div></div><span class="mp-mono" style="font-size:10px;color:#57534C">0 · 1 · 2 km · −25.43, −49.27</span></div>
  </main>
</div>
</x-dc>
<script type="text/x-dc" data-dc-script data-props='{"$preview":{"width":1440,"height":960}}'>
class Component extends DCLogic {
  renderVals() {
    const items = [['Coleta', 'M12 3a9 9 0 1 0 9 9M12 7a5 5 0 1 0 5 5M12 12l8-8', 'a-spin'], ['Mapa de leads', 'M12 21s-7-6.5-7-11.5a7 7 0 0 1 14 0C19 14.5 12 21 12 21zM12 7.5v4', 'a-bob'], ['Funil', 'M3 4h18l-7 8v7l-4 2v-9z', 'a-pulse'], ['Projetos', 'M3 6h7l2 2h9v11H3zM3 11h18', 'a-bob'], ['Automações', 'M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM12 7v5l3 2', 'a-swing'], ['Painel', 'M4 20V10M10 20V4M16 20v-7M22 20H2', 'a-pulse'], ['Configurações', 'M4 7h9M17 7h3M4 17h3M11 17h9M15 5v4M9 15v4', 'a-swing']];
    const active = 1;
    const cl = [['412', 34, 56, 64], ['286', 44, 34, 56], ['198', 62, 22, 50], ['164', 72, 60, 46], ['97', 40, 70, 40], ['54', 84, 40, 36], ['31', 30, 86, 32], ['18', 88, 82, 30]];
    return {
      nav: items.map((x, i) => ({ n: x[0], p: x[1], a: x[2], d: (i * 0.15) + 's', bg: i === active ? '#FFFFFF' : 'transparent', fg: i === active ? '#191816' : '#57534C', sh: i === active ? '0 1px 2px rgba(25,24,22,.08)' : 'none' })),
      clusters: cl.map((c, i) => ({ n: c[0], x: c[1] + '%', y: c[2] + '%', s: c[3] + 'px', m: '-' + (c[3] / 2) + 'px 0 0 -' + (c[3] / 2) + 'px', d: (i * 80) + 'ms' })),
      areas: [{ n: 'Centro expandido', v: '412 leads', c: '#191816' }, { n: 'Batel e Bigorrilho', v: '286 leads', c: '#191816' }, { n: 'Área nova · sul', v: 'não coletada', c: '#C8381F' }]
    };
  }
}
</script>
</body>
</html>
````
