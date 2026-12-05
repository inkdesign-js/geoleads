# Modais: Exportar e Verificar e-mails

Artboard `ModaisA.dc.html` do canvas [GeoLeads Pro — Redesign](https://claude.ai/artifact/7XfSxyB6gfLVS5Gb94GbvM), 1440×900 px.
O canvas é a fonte da verdade visual: em caso de dúvida, abra o link.

## Textos da tela

- Modais Exportar e Verificar
- EXPORTAR · 641 LEADS SELECIONADOS
- Levar os leads para onde?
- ✕
- Excel
- .xlsx com abas e filtros
- CSV
- para CRMs e importações
- JSON
- para integrações
- Salvar como
- D:\Leads\
- .xlsx
- Alterar pasta
- ✓
- Só leads com e-mail qualificado
- Incluir e-mails arriscados
- Colunas
- 12 / 18
- Prospecção ▾
- {{c.mark}}
- {{c.n}}
- Se o arquivo existir, um número é adicionado ao nome.
- Cancelar
- Exportar 641 leads
- VERIFICAÇÃO DE E-MAILS · PENDENTES
- Conferindo 912 e-mails
- Nenhuma mensagem é enviada. Resultados válidos do cache são reaproveitados.
- 45 %
- 412 / 912 · ≈ 2 min
- 301
- Qualificados
- 64
- Inconclusivos
- 31
- Inválidos
- 16
- Erros
- 372
- Sem e-mail
- 124
- Do cache
- Parar preserva o que já foi conferido.
- Parar verificação

## Código original da artboard

Inclui os dados de exemplo e a lógica (bloco `script`). Para ver, salve como `.html`: ele depende do runtime do canvas, então a referência visual continua sendo o link.

````html
<!doctype html>
<html lang="pt-BR">
<head>
<meta charset="utf-8">
<title>Modais Exportar e Verificar</title>
<script src="./support.js"></script>
</head>
<body>
<x-dc>
<helmet>
<link href="https://fonts.googleapis.com/css2?family=Instrument+Serif:ital@0;1&amp;family=Geist:wght@400;500;600&amp;family=Geist+Mono:wght@400;500&amp;display=swap" rel="stylesheet">
<style>
body{margin:0}
a{color:#C8381F}a:hover{color:#9E2B17}
@keyframes ma-rise{from{opacity:0;transform:translateY(18px)}to{opacity:1;transform:none}}
@keyframes ma-ping{0%{r:7;opacity:.6}100%{r:16;opacity:0}}
@keyframes ma-move{from{background-position:0 0}to{background-position:24px 0}}
.ma-rise{animation:ma-rise .5s cubic-bezier(.2,.8,.2,1) both}
.ma-ping{animation:ma-ping 1.4s ease-out infinite}
.ma-hatch{background:repeating-linear-gradient(90deg,#191816 0 12px,#F5F3EE 12px 24px);animation:ma-move .9s linear infinite}
.ma-mono{font-family:'Geist Mono',monospace}
.ma-ck{display:flex;align-items:center;gap:9px;font-size:13px;padding:7px 0;border-bottom:1px solid rgba(25,24,22,.08)}
.ma-box{width:15px;height:15px;border:1.5px solid #191816;border-radius:3px;box-sizing:border-box;display:flex;align-items:center;justify-content:center;font-size:10px;line-height:1}
</style>
</helmet>
<div style="width:1440px;height:900px;box-sizing:border-box;padding:56px;background:#D9D5CC;color:#191816;font-family:Geist,system-ui,sans-serif;display:flex;gap:36px;justify-content:center;align-items:flex-start;position:relative;overflow:hidden">
  <svg style="position:absolute;inset:0" width="1440" height="900" fill="none" stroke="#191816" stroke-opacity=".06" aria-hidden="true"><path d="M-40 200C300 120 600 300 900 200S1300 80 1480 160"/><path d="M-40 320C300 240 620 420 920 320S1300 200 1480 280"/><path d="M-40 440C300 360 640 540 940 440S1300 320 1480 400"/><path d="M-40 560C300 480 660 660 960 560S1300 440 1480 520"/><path d="M-40 680C300 600 680 780 980 680S1300 560 1480 640"/></svg>

  <section role="dialog" aria-label="Exportar resultados" class="ma-rise" style="position:relative;width:700px;background:#FBFAF7;border-radius:8px;box-shadow:0 1px 0 rgba(255,255,255,.6) inset,0 30px 60px -20px rgba(25,24,22,.35),0 0 0 1px rgba(25,24,22,.08)">
    <div style="display:flex;align-items:flex-start;padding:28px 32px 0">
      <div style="flex:1"><div class="ma-mono" style="font-size:11px;letter-spacing:.06em;color:#57534C">EXPORTAR · 641 LEADS SELECIONADOS</div><h2 style="margin:8px 0 0;font:400 40px/1 'Instrument Serif',serif">Levar os leads <i>para onde?</i></h2></div>
      <button aria-label="Fechar" style="width:34px;height:34px;border-radius:6px;border:0;background:transparent;color:#57534C;font-size:18px">✕</button>
    </div>
    <div style="display:grid;grid-template-columns:200px minmax(0,1fr);gap:32px;padding:26px 32px 24px">
      <div role="radiogroup" aria-label="Formato" style="display:flex;flex-direction:column">
        <button role="radio" aria-checked="true" style="text-align:left;padding:12px 0;border:0;border-top:1px solid #191816;background:transparent;color:#191816;font:inherit;display:flex;flex-direction:column;gap:2px;cursor:pointer"><span style="display:flex;justify-content:space-between;align-items:center;font:400 26px 'Instrument Serif',serif">Excel<span style="width:10px;height:10px;border-radius:50%;background:#C8381F"></span></span><span style="font-size:12px;color:#57534C">.xlsx com abas e filtros</span></button>
        <button role="radio" aria-checked="false" style="text-align:left;padding:12px 0;border:0;border-top:1px solid rgba(25,24,22,.15);background:transparent;color:#736E65;font:inherit;display:flex;flex-direction:column;gap:2px;cursor:pointer"><span style="font:400 26px 'Instrument Serif',serif">CSV</span><span style="font-size:12px">para CRMs e importações</span></button>
        <button role="radio" aria-checked="false" style="text-align:left;padding:12px 0;border:0;border-top:1px solid rgba(25,24,22,.15);border-bottom:1px solid rgba(25,24,22,.15);background:transparent;color:#736E65;font:inherit;display:flex;flex-direction:column;gap:2px;cursor:pointer"><span style="font:400 26px 'Instrument Serif',serif">JSON</span><span style="font-size:12px">para integrações</span></button>
      </div>
      <div style="display:flex;flex-direction:column;gap:18px">
        <label style="display:flex;flex-direction:column;gap:6px;font-size:12px;color:#57534C">Salvar como
          <span style="display:flex;align-items:center;height:42px;border-bottom:1.5px solid #191816;gap:8px"><span class="ma-mono" style="font-size:13px;color:#736E65">D:\Leads\</span><input value="odonto-floripa" style="flex:1;min-width:0;border:0;background:transparent;font:500 15px Geist,sans-serif;color:#191816;outline:none"><span class="ma-mono" style="font-size:13px;color:#736E65">.xlsx</span><button style="height:30px;padding:0 10px;border-radius:5px;border:1px solid rgba(25,24,22,.16);background:transparent;font:500 12px Geist,sans-serif;color:#191816">Alterar pasta</button></span>
        </label>
        <div style="display:flex;flex-direction:column;gap:2px">
          <label style="display:flex;align-items:center;gap:10px;font-size:13px;padding:6px 0"><span class="ma-box" style="background:#191816;color:#F5F3EE">✓</span>Só leads com e-mail qualificado</label>
          <label style="display:flex;align-items:center;gap:10px;font-size:13px;padding:6px 0;color:#57534C"><span class="ma-box"></span>Incluir e-mails arriscados</label>
        </div>
        <div>
          <div style="display:flex;align-items:baseline;gap:10px;margin-bottom:4px"><span style="font:400 20px 'Instrument Serif',serif">Colunas</span><span class="ma-mono" style="font-size:11px;color:#736E65">12 / 18</span><div style="flex:1"></div><a href="#" style="font-size:12px">Prospecção ▾</a></div>
          <div style="display:grid;grid-template-columns:repeat(3,minmax(0,1fr));column-gap:18px">
            <sc-for list="{{cols}}" as="c" hint-placeholder-count="18"><div class="ma-ck" style="color:{{c.fg}}"><span class="ma-box" style="background:{{c.bg}};color:#F5F3EE;border-color:{{c.bc}}">{{c.mark}}</span>{{c.n}}</div></sc-for>
          </div>
        </div>
      </div>
    </div>
    <div style="display:flex;align-items:center;gap:10px;padding:16px 32px;border-top:1px solid rgba(25,24,22,.10)">
      <span style="font-size:12px;color:#57534C">Se o arquivo existir, um número é adicionado ao nome.</span>
      <div style="flex:1"></div>
      <button style="height:40px;padding:0 16px;border-radius:6px;border:0;background:transparent;color:#57534C;font:500 14px Geist,sans-serif">Cancelar</button>
      <button style="height:40px;padding:0 20px;border-radius:6px;border:0;background:#191816;color:#F5F3EE;font:500 14px Geist,sans-serif">Exportar 641 leads</button>
    </div>
  </section>

  <section role="dialog" aria-label="Verificação de e-mails" class="ma-rise" style="animation-delay:.12s;position:relative;width:520px;background:#FBFAF7;border-radius:8px;box-shadow:0 30px 60px -20px rgba(25,24,22,.35),0 0 0 1px rgba(25,24,22,.08)">
    <div style="padding:28px 32px 0">
      <div class="ma-mono" style="font-size:11px;letter-spacing:.06em;color:#57534C">VERIFICAÇÃO DE E-MAILS · PENDENTES</div>
      <h2 style="margin:8px 0 0;font:400 40px/1 'Instrument Serif',serif">Conferindo <i>912</i> e-mails</h2>
      <p style="margin:10px 0 0;font-size:13px;color:#57534C;line-height:1.5">Nenhuma mensagem é enviada. Resultados válidos do cache são reaproveitados.</p>
    </div>
    <div style="padding:24px 32px;display:flex;flex-direction:column;gap:24px">
      <svg width="100%" height="64" viewBox="0 0 456 64" role="img" aria-label="Etapas: sintaxe e domínio concluídas, MX em andamento, riscos a seguir">
        <path d="M14 22H442" stroke="rgba(25,24,22,.18)" stroke-width="4" stroke-linecap="round"/>
        <path d="M14 22H300" stroke="#191816" stroke-width="4" stroke-linecap="round"/>
        <circle cx="14" cy="22" r="7" fill="#FBFAF7" stroke="#191816" stroke-width="3"/>
        <circle cx="157" cy="22" r="7" fill="#FBFAF7" stroke="#191816" stroke-width="3"/>
        <circle class="ma-ping" cx="300" cy="22" r="7" fill="#C8381F"/>
        <circle cx="300" cy="22" r="7" fill="#C8381F"/>
        <circle cx="442" cy="22" r="7" fill="#FBFAF7" stroke="rgba(25,24,22,.3)" stroke-width="3"/>
        <g font-family="Geist" font-size="12" fill="#191816"><text x="0" y="56">Sintaxe</text><text x="137" y="56">Domínio</text><text x="286" y="56" font-weight="600" fill="#C8381F">MX</text><text x="414" y="56" fill="#736E65">Riscos</text></g>
      </svg>
      <div>
        <div style="display:flex;align-items:baseline;justify-content:space-between"><span style="font:400 54px/1 'Instrument Serif',serif">45<span style="font-size:30px">%</span></span><span class="ma-mono" style="font-size:12px;color:#57534C">412 / 912 · ≈ 2 min</span></div>
        <div role="progressbar" aria-valuenow="45" aria-valuemin="0" aria-valuemax="100" style="margin-top:12px;height:8px;border:1px solid #191816;display:flex"><div class="ma-hatch" style="width:45%"></div></div>
      </div>
      <dl style="margin:0;display:grid;grid-template-columns:repeat(3,minmax(0,1fr));border-top:1px solid rgba(25,24,22,.12)">
        <div style="padding:12px 0;border-bottom:1px solid rgba(25,24,22,.12)"><dd style="margin:0;font:400 30px 'Instrument Serif',serif;color:#2F5D50">301</dd><dt style="font-size:12px;color:#57534C">Qualificados</dt></div>
        <div style="padding:12px 0;border-bottom:1px solid rgba(25,24,22,.12)"><dd style="margin:0;font:400 30px 'Instrument Serif',serif;color:#A8741A">64</dd><dt style="font-size:12px;color:#57534C">Inconclusivos</dt></div>
        <div style="padding:12px 0;border-bottom:1px solid rgba(25,24,22,.12)"><dd style="margin:0;font:400 30px 'Instrument Serif',serif;color:#C8381F">31</dd><dt style="font-size:12px;color:#57534C">Inválidos</dt></div>
        <div style="padding:12px 0"><dd style="margin:0;font:400 30px 'Instrument Serif',serif">16</dd><dt style="font-size:12px;color:#57534C">Erros</dt></div>
        <div style="padding:12px 0"><dd style="margin:0;font:400 30px 'Instrument Serif',serif">372</dd><dt style="font-size:12px;color:#57534C">Sem e-mail</dt></div>
        <div style="padding:12px 0"><dd style="margin:0;font:400 30px 'Instrument Serif',serif">124</dd><dt style="font-size:12px;color:#57534C">Do cache</dt></div>
      </dl>
    </div>
    <div style="display:flex;align-items:center;gap:10px;padding:16px 32px;border-top:1px solid rgba(25,24,22,.10)">
      <span style="font-size:12px;color:#57534C">Parar preserva o que já foi conferido.</span>
      <div style="flex:1"></div>
      <button style="height:40px;padding:0 16px;border-radius:6px;border:1px solid rgba(25,24,22,.16);background:transparent;color:#191816;font:500 14px Geist,sans-serif">Parar verificação</button>
    </div>
  </section>
</div>
</x-dc>
<script type="text/x-dc" data-dc-script data-props='{"$preview":{"width":1440,"height":900}}'>
class Component extends DCLogic {
  renderVals() {
    const on = ['Nome', 'Telefone', 'E-mail', 'Site', 'Endereço', 'Categoria', 'Avaliação', 'Nº avaliações', 'Instagram', 'Facebook', 'Score', 'Anotações'];
    const off = ['Plus Code', 'Latitude', 'Longitude', 'Faixa de preço', 'Busca', 'Data/Hora'];
    return {
      cols: on.map((n) => ({ n, mark: '✓', bg: '#191816', bc: '#191816', fg: '#191816' }))
        .concat(off.map((n) => ({ n, mark: '', bg: 'transparent', bc: 'rgba(25,24,22,.35)', fg: '#736E65' })))
    };
  }
}
</script>
</body>
</html>
````
