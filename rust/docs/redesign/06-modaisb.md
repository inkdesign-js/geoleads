# Modais: Local, Categorias, Atualização, Diálogo

Artboard `ModaisB.dc.html` do canvas [GeoLeads Pro — Redesign](https://claude.ai/artifact/7XfSxyB6gfLVS5Gb94GbvM), 1440×900 px.
O canvas é a fonte da verdade visual: em caso de dúvida, abra o link.

## Textos da tela

- Modais Local, Categorias e Diálogos
- LOCAL E ÁREA
- Onde buscar?
- Locais
- Curitiba, PR
- Batel
- Água Verde
- Enter ou ; separam locais. Vírgula faz parte do nome.
- Ou pela lista do IBGE
- PR
- + Adicionar cidade
- Centro
- −25.4372, −49.2864
- Zoom
- 14 · ≈ 4,2 km²
- +
- −
- 0 · 500 m · 1 km
- Limpar área
- Cancelar
- Usar 3 locais e esta área
- Categorias
- 2 MARCADAS
- ANIMAIS
- ✓
- Pet shop
- ✓
- Banho e tosa pet
- Clínica veterinária
- COMÉRCIO
- Loja de rações
- Aquário e pet s
- Hotel para pet s
- Adicionar
- Substituir
- Cancelar
- Usar 2 categorias
- NOVA VERSÃO
- 1.40
- Seus projetos e configurações são mantidos.
- Baixar
- Agora não
- Mover “Restaurantes japoneses” para a lixeira?
- Os 88 leads continuam recuperáveis até você esvaziar a lixeira.
- Manter
- Mover

## Código original da artboard

Inclui os dados de exemplo e a lógica (bloco `script`). Para ver, salve como `.html`: ele depende do runtime do canvas, então a referência visual continua sendo o link.

````html
<!doctype html>
<html lang="pt-BR">
<head>
<meta charset="utf-8">
<title>Modais Local, Categorias e Diálogos</title>
<script src="./support.js"></script>
</head>
<body>
<x-dc>
<helmet>
<link href="https://fonts.googleapis.com/css2?family=Instrument+Serif:ital@0;1&amp;family=Geist:wght@400;500;600&amp;family=Geist+Mono:wght@400;500&amp;display=swap" rel="stylesheet">
<style>
body{margin:0}
a{color:#C8381F}a:hover{color:#9E2B17}
@keyframes mb-rise{from{opacity:0;transform:translateY(18px)}to{opacity:1;transform:none}}
@keyframes mb-breathe{0%,100%{transform:scale(1)}50%{transform:scale(1.04)}}
@keyframes mb-dash{to{stroke-dashoffset:-20}}
.mb-rise{animation:mb-rise .5s cubic-bezier(.2,.8,.2,1) both}
.mb-area{animation:mb-dash 1s linear infinite}
.mb-breathe{transform-origin:center;animation:mb-breathe 3s ease-in-out infinite}
.mb-mono{font-family:'Geist Mono',monospace}
.mb-dlg{position:relative;background:#FBFAF7;border-radius:8px;box-shadow:0 30px 60px -20px rgba(25,24,22,.35),0 0 0 1px rgba(25,24,22,.08)}
.mb-row{display:flex;align-items:center;gap:10px;padding:8px 0;border-bottom:1px solid rgba(25,24,22,.08);font-size:13px}
</style>
</helmet>
<div style="width:1440px;height:900px;box-sizing:border-box;padding:56px;background:#D9D5CC;color:#191816;font-family:Geist,system-ui,sans-serif;display:flex;gap:32px;align-items:flex-start">

  <section role="dialog" aria-label="Local e área da busca" class="mb-dlg mb-rise" style="width:740px;overflow:hidden">
    <div style="display:grid;grid-template-columns:270px minmax(0,1fr)">
      <div style="padding:28px;display:flex;flex-direction:column;gap:20px;border-right:1px solid rgba(25,24,22,.10)">
        <div><div class="mb-mono" style="font-size:11px;letter-spacing:.06em;color:#57534C">LOCAL E ÁREA</div><h2 style="margin:8px 0 0;font:400 36px/1 'Instrument Serif',serif">Onde <i>buscar?</i></h2></div>
        <label style="display:flex;flex-direction:column;gap:6px;font-size:12px;color:#57534C">Locais
          <textarea rows="3" style="resize:none;padding:10px;border-radius:6px;border:1px solid rgba(25,24,22,.16);background:#FFFFFF;font:400 14px/1.5 Geist,sans-serif;color:#191816">Curitiba, PR&#10;Batel&#10;Água Verde</textarea>
          <span style="font-size:11px;color:#736E65">Enter ou ; separam locais. Vírgula faz parte do nome.</span>
        </label>
        <div style="display:flex;flex-direction:column;gap:8px">
          <span style="font-size:12px;color:#57534C">Ou pela lista do IBGE</span>
          <div style="display:flex;gap:6px"><select aria-label="Estado" style="width:70px;height:36px;border-radius:6px;border:1px solid rgba(25,24,22,.16);background:#FFFFFF;font:inherit;font-size:13px;color:#191816"><option>PR</option></select><input aria-label="Cidade" value="Londrina" style="flex:1;min-width:0;height:34px;padding:0 10px;border-radius:6px;border:1px solid rgba(25,24,22,.16);background:#FFFFFF;font:inherit;font-size:13px;color:#191816"></div>
          <button style="height:34px;border-radius:6px;border:1px dashed rgba(25,24,22,.3);background:transparent;font:500 13px Geist,sans-serif;color:#191816">+ Adicionar cidade</button>
        </div>
        <div style="flex:1"></div>
        <dl style="margin:0;font-size:12px">
          <div style="display:flex;justify-content:space-between;padding:7px 0;border-top:1px solid rgba(25,24,22,.12)"><dt style="color:#57534C">Centro</dt><dd class="mb-mono" style="margin:0">−25.4372, −49.2864</dd></div>
          <div style="display:flex;justify-content:space-between;padding:7px 0;border-top:1px solid rgba(25,24,22,.12)"><dt style="color:#57534C">Zoom</dt><dd class="mb-mono" style="margin:0">14 · ≈ 4,2 km²</dd></div>
        </dl>
      </div>
      <div style="position:relative;min-height:540px;background:#ECE8DF">
        <svg width="100%" height="100%" viewBox="0 0 470 540" preserveAspectRatio="xMidYMid slice" fill="none" aria-hidden="true" style="position:absolute;inset:0">
          <g stroke="#191816" stroke-opacity=".08"><path d="M-10 90C100 60 200 140 300 100S430 40 480 70"/><path d="M-10 170C110 140 210 220 310 180S430 120 480 150"/><path d="M-10 250C120 220 220 300 320 260S430 200 480 230"/><path d="M-10 330C130 300 230 380 330 340S430 280 480 310"/><path d="M-10 410C140 380 240 460 340 420S430 360 480 390"/><path d="M-10 490C150 460 250 540 350 500S430 440 480 470"/></g>
          <path d="M320 0C300 80 360 140 340 220S380 360 470 380V0z" fill="#DCE3E6"/>
          <g stroke="#FFFFFF" stroke-width="8"><path d="M0 300L470 230M180 0L240 540"/></g>
          <g stroke="#FFFFFF" stroke-width="3.5"><path d="M0 140L470 190M80 0L120 540M0 440L470 400M300 540L380 0"/></g>
          <rect class="mb-area" x="105" y="150" width="250" height="230" rx="4" stroke="#C8381F" stroke-width="2" stroke-dasharray="8 6" fill="rgba(200,56,31,.06)"/>
        </svg>
        <svg class="mb-breathe" style="position:absolute;left:50%;top:49%;margin:-18px 0 0 -18px" width="36" height="36" viewBox="0 0 36 36" fill="none" stroke="#191816" stroke-width="1.5" aria-hidden="true"><circle cx="18" cy="18" r="10"/><path d="M18 2v8M18 26v8M2 18h8M26 18h8"/><circle cx="18" cy="18" r="2.5" fill="#C8381F" stroke="none"/></svg>
        <div style="position:absolute;right:14px;top:14px;display:flex;flex-direction:column;border-radius:6px;overflow:hidden;box-shadow:0 1px 3px rgba(25,24,22,.2)"><button aria-label="Aproximar" style="width:34px;height:34px;border:0;border-bottom:1px solid rgba(25,24,22,.1);background:#FFFFFF;font-size:16px;color:#191816">+</button><button aria-label="Afastar" style="width:34px;height:34px;border:0;background:#FFFFFF;font-size:16px;color:#191816">−</button></div>
        <div style="position:absolute;left:14px;bottom:14px;display:flex;flex-direction:column;gap:3px"><div style="display:flex;width:120px;height:5px;border:1px solid #191816"><div style="flex:1;background:#191816"></div><div style="flex:1"></div><div style="flex:1;background:#191816"></div><div style="flex:1"></div></div><span class="mb-mono" style="font-size:10px;color:#57534C">0 · 500 m · 1 km</span></div>
      </div>
    </div>
    <div style="display:flex;align-items:center;gap:10px;padding:14px 24px;border-top:1px solid rgba(25,24,22,.10)">
      <button style="height:38px;padding:0 12px;border-radius:6px;border:0;background:transparent;color:#57534C;font:500 13px Geist,sans-serif">Limpar área</button>
      <div style="flex:1"></div>
      <button style="height:38px;padding:0 16px;border-radius:6px;border:0;background:transparent;color:#57534C;font:500 14px Geist,sans-serif">Cancelar</button>
      <button style="height:38px;padding:0 18px;border-radius:6px;border:0;background:#191816;color:#F5F3EE;font:500 14px Geist,sans-serif">Usar 3 locais e esta área</button>
    </div>
  </section>

  <div style="flex:1;display:flex;flex-direction:column;gap:28px;min-width:0">
    <section role="dialog" aria-label="Escolher categorias" class="mb-dlg mb-rise" style="animation-delay:.1s;padding:26px 28px;display:flex;flex-direction:column;gap:14px">
      <div style="display:flex;align-items:baseline;gap:12px"><h2 style="margin:0;font:400 32px/1 'Instrument Serif',serif">Categorias</h2><span class="mb-mono" style="font-size:11px;color:#736E65">2 MARCADAS</span></div>
      <label style="display:flex;align-items:center;gap:8px;height:40px;border-bottom:1.5px solid #191816"><svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="#191816" stroke-width="1.75" aria-hidden="true"><circle cx="11" cy="11" r="7"/><path d="M20 20l-4-4"/></svg><input aria-label="Buscar categoria" value="pet" style="flex:1;min-width:0;border:0;background:transparent;font:400 15px Geist,sans-serif;color:#191816;outline:none"></label>
      <div style="display:grid;grid-template-columns:repeat(2,minmax(0,1fr));column-gap:24px">
        <div><div class="mb-mono" style="font-size:10px;letter-spacing:.06em;color:#736E65;padding:6px 0">ANIMAIS</div>
          <div class="mb-row"><span style="width:15px;height:15px;border-radius:3px;background:#191816;color:#F5F3EE;font-size:10px;display:flex;align-items:center;justify-content:center">✓</span><b style="font-weight:500">Pet</b> shop</div>
          <div class="mb-row"><span style="width:15px;height:15px;border-radius:3px;background:#191816;color:#F5F3EE;font-size:10px;display:flex;align-items:center;justify-content:center">✓</span>Banho e tosa <b style="font-weight:500">pet</b></div>
          <div class="mb-row"><span style="width:15px;height:15px;border-radius:3px;border:1.5px solid rgba(25,24,22,.35);box-sizing:border-box"></span>Clínica veterinária</div>
        </div>
        <div><div class="mb-mono" style="font-size:10px;letter-spacing:.06em;color:#736E65;padding:6px 0">COMÉRCIO</div>
          <div class="mb-row"><span style="width:15px;height:15px;border-radius:3px;border:1.5px solid rgba(25,24,22,.35);box-sizing:border-box"></span>Loja de rações</div>
          <div class="mb-row"><span style="width:15px;height:15px;border-radius:3px;border:1.5px solid rgba(25,24,22,.35);box-sizing:border-box"></span>Aquário e <b style="font-weight:500">pet</b>s</div>
          <div class="mb-row"><span style="width:15px;height:15px;border-radius:3px;border:1.5px solid rgba(25,24,22,.35);box-sizing:border-box"></span>Hotel para <b style="font-weight:500">pet</b>s</div>
        </div>
      </div>
      <div style="display:flex;align-items:center;gap:10px;padding-top:6px">
        <div role="radiogroup" aria-label="Como usar" style="display:flex;font-size:12px;border:1px solid rgba(25,24,22,.16);border-radius:6px;overflow:hidden"><button role="radio" aria-checked="true" style="height:32px;padding:0 10px;border:0;background:#191816;color:#F5F3EE;font:inherit">Adicionar</button><button role="radio" aria-checked="false" style="height:32px;padding:0 10px;border:0;background:transparent;color:#57534C;font:inherit">Substituir</button></div>
        <div style="flex:1"></div>
        <button style="height:36px;padding:0 12px;border-radius:6px;border:0;background:transparent;color:#57534C;font:500 13px Geist,sans-serif">Cancelar</button>
        <button style="height:36px;padding:0 14px;border-radius:6px;border:0;background:#191816;color:#F5F3EE;font:500 13px Geist,sans-serif">Usar 2 categorias</button>
      </div>
    </section>

    <div style="display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:20px">
      <section role="dialog" aria-label="Atualização disponível" class="mb-dlg mb-rise" style="animation-delay:.2s;overflow:hidden">
        <div style="background:#191816;color:#F5F3EE;padding:22px 22px 18px;position:relative;overflow:hidden">
          <svg style="position:absolute;right:-30px;top:-20px" width="160" height="120" fill="none" stroke="#F5F3EE" stroke-opacity=".12" aria-hidden="true"><circle cx="90" cy="60" r="20"/><circle cx="90" cy="60" r="38"/><circle cx="90" cy="60" r="56"/></svg>
          <div class="mb-mono" style="font-size:10px;letter-spacing:.06em;color:#B8B2A7">NOVA VERSÃO</div>
          <div style="font:400 40px/1 'Instrument Serif',serif;margin-top:6px">1.40</div>
        </div>
        <div style="padding:16px 22px 20px;display:flex;flex-direction:column;gap:12px">
          <p style="margin:0;font-size:13px;line-height:1.5;color:#57534C">Seus projetos e configurações são mantidos.</p>
          <div style="display:flex;gap:8px"><button style="flex:1;height:36px;border-radius:6px;border:0;background:#C8381F;color:#FFFFFF;font:500 13px Geist,sans-serif">Baixar</button><button style="height:36px;padding:0 12px;border-radius:6px;border:1px solid rgba(25,24,22,.16);background:transparent;color:#191816;font:500 13px Geist,sans-serif">Agora não</button></div>
        </div>
      </section>
      <section role="alertdialog" aria-label="Mover para a lixeira" class="mb-dlg mb-rise" style="animation-delay:.3s;padding:22px;display:flex;flex-direction:column;gap:12px">
        <div style="width:36px;height:36px;border-radius:50%;border:1.5px solid #C8381F;color:#C8381F;display:flex;align-items:center;justify-content:center"><svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" aria-hidden="true"><path d="M4 7h16M6 7l1 14h10l1-14M9 7V3h6v4"/></svg></div>
        <h3 style="margin:0;font:400 24px/1.1 'Instrument Serif',serif">Mover “Restaurantes japoneses” para a lixeira?</h3>
        <p style="margin:0;font-size:13px;line-height:1.5;color:#57534C">Os 88 leads continuam recuperáveis até você esvaziar a lixeira.</p>
        <div style="display:flex;gap:8px;margin-top:4px"><button style="flex:1;height:36px;border-radius:6px;border:1px solid rgba(25,24,22,.16);background:transparent;color:#191816;font:500 13px Geist,sans-serif">Manter</button><button style="flex:1;height:36px;border-radius:6px;border:0;background:#C8381F;color:#FFFFFF;font:500 13px Geist,sans-serif">Mover</button></div>
      </section>
    </div>
  </div>
</div>
</x-dc>
<script type="text/x-dc" data-dc-script data-props='{"$preview":{"width":1440,"height":900}}'>
class Component extends DCLogic {
  renderVals() { return {}; }
}
</script>
</body>
</html>
````
