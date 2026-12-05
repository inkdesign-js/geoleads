# Marca, logos e ícones

Artboard `Main.dc.html` do canvas [GeoLeads Pro — Redesign](https://claude.ai/artifact/7XfSxyB6gfLVS5Gb94GbvM), 1440×1300 px.
O canvas é a fonte da verdade visual: em caso de dúvida, abra o link.

## Textos da tela

- Marca GeoLeads Pro
- GEOLEADS PRO — IDENTIDADE · CONCEITO “CARTOGRAFIA”
- Do mapa ao cliente,
- com precisão.
- Papel de mapa, tinta e um único vermelho de marcador. A interface se comporta como uma boa carta topográfica: silenciosa, exata, e com o destaque só onde está o lead.
- A — PINO DE CURVAS
- ● RECOMENDADO
- GeoLeads
- Pro
- O pino do mapa desenhado como curvas de nível. Herda o vermelho do ícone atual e ganha um traço de cartógrafo. Funciona a 16 px só com o ponto vermelho.
- B — MARCO GEODÉSICO
- GeoLeads
- PROFESSIONAL
- O marco de triangulação dos topógrafos: o ponto exato de referência. Sóbrio e institucional.
- C — COORDENADA
- geoleads
- 25°25′S 49°16′W
- A mira do seletor de área vira marca. As coordenadas no logotipo mudam por campanha.
- 256 · 64 · 16 px
- Papel
- #F5F3EE
- Tinta
- #191816
- Marcador
- #C8381F
- Mata · sucesso
- #2F5D50
- Ocre · atenção
- #A8741A
- Rio · dados
- #3D5A80
- DISPLAY
- 1.284 leads qualificados
- INTERFACE
- Geist — Iniciar coleta, Exportar, Verificar e-mails
- DADOS
- (41) 3022-1180 · −25.4284, −49.2733 · 42/min
- PROGRESSO
- 0
- 20
- 40
- 60
- 80
- 100%
- Ícones
- TRAÇO 1.5 · 20 PX · TERMINAIS RETOS · SÓ ONDE AJUDAM A LER
- {{i.n}}

## Código original da artboard

Inclui os dados de exemplo e a lógica (bloco `script`). Para ver, salve como `.html`: ele depende do runtime do canvas, então a referência visual continua sendo o link.

````html
<!doctype html>
<html lang="pt-BR">
<head>
<meta charset="utf-8">
<title>Marca GeoLeads Pro</title>
<script src="./support.js"></script>
</head>
<body>
<x-dc>
<helmet>
<link href="https://fonts.googleapis.com/css2?family=Instrument+Serif:ital@0;1&amp;family=Geist:wght@400;500;600&amp;family=Geist+Mono:wght@400;500&amp;display=swap" rel="stylesheet">
<style>
body{margin:0;background:#F5F3EE}
a{color:#C8381F}a:hover{color:#9E2B17}
@keyframes mk-draw{from{stroke-dashoffset:260}to{stroke-dashoffset:0}}
.mk-draw{stroke-dasharray:260;animation:mk-draw 2.4s cubic-bezier(.5,0,.2,1) both}
.mk-ic{display:flex;flex-direction:column;gap:14px;padding:18px 0 0;border-top:1px solid rgba(25,24,22,.12);font-size:12px;color:#57534C}
</style>
</helmet>
<div style="width:1440px;height:1300px;box-sizing:border-box;padding:64px 80px;background:#F5F3EE;color:#191816;font-family:Geist,system-ui,sans-serif;display:flex;flex-direction:column;gap:56px;position:relative;overflow:hidden">

  <svg style="position:absolute;right:-120px;top:-80px" width="760" height="560" viewBox="0 0 760 560" fill="none" stroke="#191816" stroke-opacity=".07" aria-hidden="true"><path d="M380 70c160 0 300 60 300 190s-140 230-300 230S80 400 80 270 220 70 380 70z"/><path d="M390 120c120 0 240 50 240 150s-110 180-240 180-250-70-250-170 130-160 250-160z"/><path d="M400 170c90 0 180 40 180 110s-80 130-180 130-190-50-190-120 100-120 190-120z"/><path d="M410 220c60 0 120 25 120 70s-50 80-120 80-130-30-130-75 70-75 130-75z"/><path d="M418 262c30 0 60 12 60 32s-25 38-60 38-62-15-62-35 32-35 62-35z"/></svg>

  <header style="position:relative;display:grid;grid-template-columns:1fr 360px;gap:48px;align-items:end">
    <div style="display:flex;flex-direction:column;gap:18px">
      <div style="font:500 12px 'Geist Mono',monospace;letter-spacing:.08em;color:#57534C">GEOLEADS PRO — IDENTIDADE · CONCEITO “CARTOGRAFIA”</div>
      <h1 style="margin:0;font:400 76px/1 'Instrument Serif',serif;letter-spacing:-.02em">Do mapa ao cliente,<br><i>com precisão.</i></h1>
    </div>
    <p style="margin:0;color:#57534C;font-size:15px;line-height:1.6">Papel de mapa, tinta e um único vermelho de marcador. A interface se comporta como uma boa carta topográfica: silenciosa, exata, e com o destaque só onde está o lead.</p>
  </header>

  <section style="position:relative;display:grid;grid-template-columns:1.25fr 1fr 1fr;gap:20px">
    <div style="display:flex;flex-direction:column;justify-content:space-between;min-height:300px;padding:32px;background:#FFFFFF;border:1px solid rgba(25,24,22,.10);border-radius:6px">
      <div style="display:flex;justify-content:space-between;font:500 11px 'Geist Mono',monospace;color:#57534C"><span>A — PINO DE CURVAS</span><span style="color:#C8381F">● RECOMENDADO</span></div>
      <div style="display:flex;align-items:center;gap:18px">
        <svg width="76" height="76" viewBox="0 0 64 64" fill="none" aria-hidden="true"><path class="mk-draw" d="M32 5C20.5 5 12 13.8 12 24.8 12 39.5 32 59 32 59s20-19.5 20-34.2C52 13.8 43.5 5 32 5z" stroke="#191816" stroke-width="2.4"/><path class="mk-draw" style="animation-delay:.2s" d="M32 13c-6.9 0-12 5.3-12 12 0 8.6 12 20.5 12 20.5S44 33.6 44 25c0-6.7-5.1-12-12-12z" stroke="#191816" stroke-width="2"/><circle cx="32" cy="25" r="4.6" fill="#C8381F"/></svg>
        <div style="display:flex;align-items:baseline;gap:6px"><span style="font:600 40px Geist,sans-serif;letter-spacing:-.045em">GeoLeads</span><span style="font:400 italic 34px 'Instrument Serif',serif;color:#C8381F">Pro</span></div>
      </div>
      <p style="margin:0;font-size:13px;line-height:1.55;color:#57534C;max-width:420px">O pino do mapa desenhado como curvas de nível. Herda o vermelho do ícone atual e ganha um traço de cartógrafo. Funciona a 16 px só com o ponto vermelho.</p>
    </div>
    <div style="display:flex;flex-direction:column;justify-content:space-between;min-height:300px;padding:32px;background:#191816;color:#F5F3EE;border-radius:6px">
      <div style="font:500 11px 'Geist Mono',monospace;color:#B8B2A7">B — MARCO GEODÉSICO</div>
      <div style="display:flex;align-items:center;gap:16px">
        <svg width="64" height="64" viewBox="0 0 64 64" fill="none" aria-hidden="true"><circle cx="32" cy="32" r="26" stroke="#F5F3EE" stroke-width="2"/><path d="M32 15l15 26H17z" fill="#C8381F"/><circle cx="32" cy="32" r="3" fill="#191816"/></svg>
        <div style="display:flex;flex-direction:column"><span style="font:400 36px/1 'Instrument Serif',serif">GeoLeads</span><span style="font:500 10px 'Geist Mono',monospace;letter-spacing:.4em;color:#B8B2A7;margin-top:6px">PROFESSIONAL</span></div>
      </div>
      <p style="margin:0;font-size:13px;line-height:1.55;color:#B8B2A7">O marco de triangulação dos topógrafos: o ponto exato de referência. Sóbrio e institucional.</p>
    </div>
    <div style="display:flex;flex-direction:column;justify-content:space-between;min-height:300px;padding:32px;background:#EFECE5;border-radius:6px">
      <div style="font:500 11px 'Geist Mono',monospace;color:#57534C">C — COORDENADA</div>
      <div style="display:flex;align-items:center;gap:14px">
        <svg width="56" height="56" viewBox="0 0 64 64" fill="none" stroke="#191816" stroke-width="2.2" stroke-linecap="round" aria-hidden="true"><path d="M32 4v14M32 46v14M4 32h14M46 32h14"/><circle cx="32" cy="32" r="16"/><circle cx="32" cy="32" r="5" fill="#C8381F" stroke="none"/></svg>
        <div style="display:flex;flex-direction:column;gap:4px"><span style="font:600 30px Geist,sans-serif;letter-spacing:-.04em">geoleads</span><span style="font:400 11px 'Geist Mono',monospace;color:#57534C">25°25′S 49°16′W</span></div>
      </div>
      <p style="margin:0;font-size:13px;line-height:1.55;color:#57534C">A mira do seletor de área vira marca. As coordenadas no logotipo mudam por campanha.</p>
    </div>
  </section>

  <section style="position:relative;display:grid;grid-template-columns:1fr 1.25fr;gap:56px">
    <div style="display:flex;flex-direction:column;gap:22px">
      <div style="display:flex;align-items:flex-end;gap:22px">
        <div style="width:104px;height:104px;border-radius:24px;background:#F5F3EE;border:1px solid rgba(25,24,22,.14);box-shadow:0 1px 0 #fff inset,0 12px 24px -16px rgba(25,24,22,.4);display:flex;align-items:center;justify-content:center"><svg width="60" height="60" viewBox="0 0 64 64" fill="none" aria-hidden="true"><path d="M32 5C20.5 5 12 13.8 12 24.8 12 39.5 32 59 32 59s20-19.5 20-34.2C52 13.8 43.5 5 32 5z" stroke="#191816" stroke-width="3"/><path d="M32 13c-6.9 0-12 5.3-12 12 0 8.6 12 20.5 12 20.5S44 33.6 44 25c0-6.7-5.1-12-12-12z" stroke="#191816" stroke-width="2.6"/><circle cx="32" cy="25" r="5" fill="#C8381F"/></svg></div>
        <div style="width:56px;height:56px;border-radius:14px;background:#191816;display:flex;align-items:center;justify-content:center"><svg width="32" height="32" viewBox="0 0 64 64" fill="none" aria-hidden="true"><path d="M32 5C20.5 5 12 13.8 12 24.8 12 39.5 32 59 32 59s20-19.5 20-34.2C52 13.8 43.5 5 32 5z" stroke="#F5F3EE" stroke-width="4"/><circle cx="32" cy="25" r="7" fill="#C8381F"/></svg></div>
        <div style="width:32px;height:32px;border-radius:8px;background:#C8381F;display:flex;align-items:center;justify-content:center"><svg width="18" height="18" viewBox="0 0 64 64" aria-hidden="true"><path d="M32 5C20.5 5 12 13.8 12 24.8 12 39.5 32 59 32 59s20-19.5 20-34.2C52 13.8 43.5 5 32 5z" fill="#FFFFFF"/><circle cx="32" cy="25" r="8" fill="#C8381F"/></svg></div>
        <span style="font:400 11px 'Geist Mono',monospace;color:#57534C;padding-bottom:4px">256 · 64 · 16 px</span>
      </div>
      <div style="display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:1px;background:rgba(25,24,22,.12);border:1px solid rgba(25,24,22,.12);border-radius:6px;overflow:hidden">
        <div style="background:#F5F3EE;padding:14px;display:flex;flex-direction:column;gap:30px"><span style="font-size:12px">Papel</span><span style="font:400 11px 'Geist Mono',monospace;color:#57534C">#F5F3EE</span></div>
        <div style="background:#191816;color:#F5F3EE;padding:14px;display:flex;flex-direction:column;gap:30px"><span style="font-size:12px">Tinta</span><span style="font:400 11px 'Geist Mono',monospace;color:#B8B2A7">#191816</span></div>
        <div style="background:#C8381F;color:#fff;padding:14px;display:flex;flex-direction:column;gap:30px"><span style="font-size:12px">Marcador</span><span style="font:400 11px 'Geist Mono',monospace">#C8381F</span></div>
        <div style="background:#2F5D50;color:#fff;padding:14px;display:flex;flex-direction:column;gap:30px"><span style="font-size:12px">Mata · sucesso</span><span style="font:400 11px 'Geist Mono',monospace">#2F5D50</span></div>
        <div style="background:#A8741A;color:#fff;padding:14px;display:flex;flex-direction:column;gap:30px"><span style="font-size:12px">Ocre · atenção</span><span style="font:400 11px 'Geist Mono',monospace">#A8741A</span></div>
        <div style="background:#3D5A80;color:#fff;padding:14px;display:flex;flex-direction:column;gap:30px"><span style="font-size:12px">Rio · dados</span><span style="font:400 11px 'Geist Mono',monospace">#3D5A80</span></div>
      </div>
    </div>

    <div style="display:flex;flex-direction:column;gap:0">
      <div style="display:grid;grid-template-columns:150px 1fr;align-items:baseline;padding:14px 0;border-top:1px solid rgba(25,24,22,.12)"><span style="font:400 11px 'Geist Mono',monospace;color:#57534C">DISPLAY</span><span style="font:400 44px/1.05 'Instrument Serif',serif">1.284 leads <i style="color:#C8381F">qualificados</i></span></div>
      <div style="display:grid;grid-template-columns:150px 1fr;align-items:baseline;padding:14px 0;border-top:1px solid rgba(25,24,22,.12)"><span style="font:400 11px 'Geist Mono',monospace;color:#57534C">INTERFACE</span><span style="font:500 18px Geist,sans-serif;letter-spacing:-.01em">Geist — Iniciar coleta, Exportar, Verificar e-mails</span></div>
      <div style="display:grid;grid-template-columns:150px 1fr;align-items:baseline;padding:14px 0;border-top:1px solid rgba(25,24,22,.12)"><span style="font:400 11px 'Geist Mono',monospace;color:#57534C">DADOS</span><span style="font:400 15px 'Geist Mono',monospace">(41) 3022-1180 · −25.4284, −49.2733 · 42/min</span></div>
      <div style="display:grid;grid-template-columns:150px 1fr;align-items:center;padding:18px 0;border-top:1px solid rgba(25,24,22,.12);border-bottom:1px solid rgba(25,24,22,.12)"><span style="font:400 11px 'Geist Mono',monospace;color:#57534C">PROGRESSO</span>
        <div style="display:flex;flex-direction:column;gap:6px"><div style="display:flex;height:8px;border:1px solid #191816"><div style="flex:1;background:#191816"></div><div style="flex:1;background:#191816;border-left:1px solid #F5F3EE"></div><div style="flex:1;background:#C8381F"></div><div style="flex:1"></div><div style="flex:1;border-left:1px solid rgba(25,24,22,.3)"></div></div><div style="display:flex;justify-content:space-between;font:400 10px 'Geist Mono',monospace;color:#57534C"><span>0</span><span>20</span><span>40</span><span>60</span><span>80</span><span>100%</span></div></div>
      </div>
    </div>
  </section>

  <section style="position:relative;display:flex;flex-direction:column;gap:18px">
    <div style="display:flex;justify-content:space-between;align-items:baseline"><h2 style="margin:0;font:400 30px 'Instrument Serif',serif">Ícones</h2><span style="font:400 11px 'Geist Mono',monospace;color:#57534C">TRAÇO 1.5 · 20 PX · TERMINAIS RETOS · SÓ ONDE AJUDAM A LER</span></div>
    <div style="display:grid;grid-template-columns:repeat(12,minmax(0,1fr));column-gap:20px;row-gap:22px">
      <sc-for list="{{icons}}" as="i" hint-placeholder-count="12">
        <div class="mk-ic"><svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="#191816" stroke-width="1.5" stroke-linejoin="round" aria-hidden="true"><path d="{{i.d}}"/></svg><span>{{i.n}}</span></div>
      </sc-for>
    </div>
  </section>
</div>
</x-dc>
<script type="text/x-dc" data-dc-script data-props='{"$preview":{"width":1440,"height":1300}}'>
class Component extends DCLogic {
  renderVals() {
    return {
      icons: [
        { n: 'Coleta', d: 'M12 3a9 9 0 1 0 9 9M12 7a5 5 0 1 0 5 5M12 12l8-8' },
        { n: 'Projetos', d: 'M3 6h7l2 2h9v11H3zM3 11h18' },
        { n: 'Painel', d: 'M4 20V10M10 20V4M16 20v-7M22 20H2' },
        { n: 'Ajustes', d: 'M4 7h9M17 7h3M4 17h3M11 17h9M15 5v4M9 15v4' },
        { n: 'Local', d: 'M12 21s-7-6.5-7-11.5a7 7 0 0 1 14 0C19 14.5 12 21 12 21zM12 7.5v4' },
        { n: 'Área', d: 'M3 7V3h4M17 3h4v4M21 17v4h-4M7 21H3v-4M12 9v6M9 12h6' },
        { n: 'Iniciar', d: 'M7 4l13 8-13 8z' },
        { n: 'Pausar', d: 'M7 4v16M17 4v16' },
        { n: 'Exportar', d: 'M12 3v12M7 10l5 5 5-5M4 21h16' },
        { n: 'E-mail', d: 'M3 5h18v14H3zM3 5l9 7 9-7' },
        { n: 'Telefone', d: 'M5 3h4l2 5-3 2a12 12 0 0 0 6 6l2-3 5 2v4a1 1 0 0 1-1 1C10 20 4 14 4 4a1 1 0 0 1 1-1z' },
        { n: 'Site', d: 'M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM3 12h18M12 3c3 3 3 15 0 18M12 3c-3 3-3 15 0 18' },
        { n: 'Avaliação', d: 'M12 3l2.6 5.8 6.4.6-4.8 4.3 1.4 6.3L12 16.8 6.4 20l1.4-6.3L3 9.4l6.4-.6z' },
        { n: 'Filtro', d: 'M3 5h18M6 12h12M10 19h4' },
        { n: 'Enriquecer', d: 'M12 3v4M12 17v4M3 12h4M17 12h4M6 6l2.5 2.5M15.5 15.5L18 18M18 6l-2.5 2.5M8.5 15.5L6 18' },
        { n: 'Empresa', d: 'M4 21V4h10v17M14 9h6v12M2 21h20M8 8h2M8 12h2M8 16h2' },
        { n: 'Camadas', d: 'M12 3l9 5-9 5-9-5zM3 13l9 5 9-5' },
        { n: 'Ritmo', d: 'M3 12h4l3-8 4 16 3-8h4' },
        { n: 'Período', d: 'M3 5h18v16H3zM3 10h18M8 3v4M16 3v4' },
        { n: 'Copiar', d: 'M8 8h13v13H8zM16 8V3H3v13h5' },
        { n: 'Lixeira', d: 'M4 7h16M6 7l1 14h10l1-14M9 7V3h6v4' },
        { n: 'Navegador', d: 'M3 4h18v16H3zM3 9h18M6 6.5h1' },
        { n: 'Comandos', d: 'M4 4h16v16H4zM8 9l3 3-3 3M13 15h3' },
        { n: 'Tema', d: 'M12 3a9 9 0 1 0 9 9c-5 0-9-4-9-9z' }
      ]
    };
  }
}
</script>
</body>
</html>
````
