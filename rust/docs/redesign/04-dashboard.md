# Dashboard do projeto

Artboard `Dashboard.dc.html` do canvas [GeoLeads Pro — Redesign](https://claude.ai/artifact/7XfSxyB6gfLVS5Gb94GbvM), 1440×1080 px.
O canvas é a fonte da verdade visual: em caso de dúvida, abra o link.

## Textos da tela

- Dashboard do projeto
- PROJETOS / FLORIANÓPOLIS · 26–28 NOV · CONCLUÍDO
- Clínicas odontológicas, Florianópolis
- Enriquecer leads
- Verificar 58 e-mails
- Exportar
- 641
- prontos
- para contato
- Clínicas com telefone e e-mail qualificado, metade das 1.284 encontradas. Avaliação média de 4,6 em 9.800 avaliações.
- {{s.l}}
- {{s.v}}
- {{s.d}}
- Ritmo da coleta
- LEADS / HORA · PICO 128
- 26 NOV
- 27 NOV
- 28 NOV
- Qualidade dos e-mails
- Qualificados
- 641 · 50%
- Arriscados
- 253 · 20%
- Inválidos
- 58 · 5%
- Sem e-mail
- 332 · 25%
- Onde estão
- Centro
- 286
- Trindade
- 198
- Agronômica
- 164
- Leads
- E-mail qualificado ✕
- Avaliação ≥ 4,5 ✕
- SCORE CLÍNICA AVALIAÇÃO TELEFONE E-MAIL BAIRRO
- {{r.score}}
- {{r.name}} ★ {{r.rate}} ({{r.n}})
- {{r.phone}}
- {{r.email}}
- {{r.area}}

## Código original da artboard

Inclui os dados de exemplo e a lógica (bloco `script`). Para ver, salve como `.html`: ele depende do runtime do canvas, então a referência visual continua sendo o link.

````html
<!doctype html>
<html lang="pt-BR">
<head>
<meta charset="utf-8">
<title>Dashboard do projeto</title>
<script src="./support.js"></script>
</head>
<body>
<x-dc>
<helmet>
<link href="https://fonts.googleapis.com/css2?family=Instrument+Serif:ital@0;1&amp;family=Geist:wght@400;500;600&amp;family=Geist+Mono:wght@400;500&amp;display=swap" rel="stylesheet">
<style>
body{margin:0;background:#F5F3EE}
a{color:#C8381F}a:hover{color:#9E2B17}
@keyframes db-up{from{transform:scaleY(0)}to{transform:scaleY(1)}}
@keyframes db-fill{from{transform:scaleX(0)}to{transform:scaleX(1)}}
@keyframes db-pop{from{transform:scale(0)}to{transform:scale(1)}}
.db-up{transform-origin:bottom;animation:db-up .8s cubic-bezier(.3,.7,.2,1) both}
.db-fill{transform-origin:left;animation:db-fill 1s cubic-bezier(.3,.7,.2,1) both}
.db-pop{transform-box:fill-box;transform-origin:center;animation:db-pop .6s cubic-bezier(.3,1.5,.5,1) both}
.db-mono{font-family:'Geist Mono',monospace}
.db-h{margin:0;font:400 24px 'Instrument Serif',serif}
</style>
</helmet>
<div style="min-height:1080px;width:100%;box-sizing:border-box;background:#F5F3EE;color:#191816;font-family:Geist,system-ui,sans-serif;padding:36px 48px 44px;display:flex;flex-direction:column;gap:34px">

  <header style="display:flex;align-items:flex-end;gap:18px;flex-wrap:wrap">
    <div style="display:flex;flex-direction:column;gap:12px">
      <div class="db-mono" style="font-size:11px;letter-spacing:.06em;color:#57534C"><a href="#" style="color:#57534C;text-decoration:none">PROJETOS</a> / FLORIANÓPOLIS · 26–28 NOV · CONCLUÍDO</div>
      <h1 style="margin:0;font:400 54px/1 'Instrument Serif',serif;letter-spacing:-.02em">Clínicas odontológicas, <i>Florianópolis</i></h1>
    </div>
    <div style="flex:1"></div>
    <button style="height:38px;padding:0 14px;border-radius:6px;border:1px solid rgba(25,24,22,.16);background:transparent;color:#191816;font:500 13px Geist,sans-serif">Enriquecer leads</button>
    <button style="height:38px;padding:0 14px;border-radius:6px;border:1px solid rgba(25,24,22,.16);background:transparent;color:#191816;font:500 13px Geist,sans-serif">Verificar 58 e-mails</button>
    <button style="height:38px;padding:0 16px;border-radius:6px;border:0;background:#C8381F;color:#FFFFFF;font:500 13px Geist,sans-serif">Exportar</button>
  </header>

  <section style="display:grid;grid-template-columns:minmax(0,1.1fr) minmax(0,1fr);gap:48px;border-top:1px solid #191816;padding-top:26px">
    <div style="display:flex;flex-direction:column;gap:14px">
      <div style="display:flex;align-items:baseline;gap:14px"><span style="font:400 132px/0.85 'Instrument Serif',serif;letter-spacing:-.04em">641</span><span style="font:400 italic 30px/1.1 'Instrument Serif',serif;color:#C8381F">prontos<br>para contato</span></div>
      <p style="margin:0;color:#57534C;font-size:14px;line-height:1.6;max-width:460px">Clínicas com telefone e e-mail qualificado, metade das 1.284 encontradas. Avaliação média de 4,6 em 9.800 avaliações.</p>
    </div>
    <dl style="margin:0;display:grid;grid-template-columns:repeat(2,minmax(0,1fr));column-gap:32px">
      <sc-for list="{{stats}}" as="s" hint-placeholder-count="6">
        <div style="display:flex;justify-content:space-between;align-items:baseline;padding:13px 0;border-bottom:1px solid rgba(25,24,22,.12)"><dt style="font-size:13px;color:#57534C">{{s.l}}</dt><dd style="margin:0;display:flex;align-items:baseline;gap:8px"><span style="font:400 28px 'Instrument Serif',serif">{{s.v}}</span><span class="db-mono" style="font-size:11px;color:{{s.c}}">{{s.d}}</span></dd></div>
      </sc-for>
    </dl>
  </section>

  <section style="display:grid;grid-template-columns:minmax(0,1.3fr) minmax(0,1fr) minmax(0,1fr);gap:40px">
    <div style="display:flex;flex-direction:column;gap:14px">
      <div style="display:flex;justify-content:space-between;align-items:baseline"><h2 class="db-h">Ritmo da coleta</h2><span class="db-mono" style="font-size:11px;color:#57534C">LEADS / HORA · PICO 128</span></div>
      <div role="img" aria-label="Barras de leads por hora ao longo de 3 dias, pico de 128 na última hora" style="height:150px;display:flex;align-items:flex-end;gap:5px;border-bottom:1px solid #191816">
        <sc-for list="{{bars}}" as="b" hint-placeholder-count="24"><div class="db-up" style="flex:1;height:{{b.h}};background:{{b.c}};animation-delay:{{b.d}}"></div></sc-for>
      </div>
      <div class="db-mono" style="display:flex;justify-content:space-between;font-size:10px;color:#736E65"><span>26 NOV</span><span>27 NOV</span><span>28 NOV</span></div>
    </div>

    <div style="display:flex;flex-direction:column;gap:14px">
      <h2 class="db-h">Qualidade dos e-mails</h2>
      <div role="img" aria-label="50% qualificados, 20% arriscados, 5% inválidos, 25% sem e-mail" style="display:flex;height:34px;gap:2px">
        <div class="db-fill" style="width:50%;background:#2F5D50"></div><div class="db-fill" style="width:20%;background:#A8741A;animation-delay:.15s"></div><div class="db-fill" style="width:5%;background:#C8381F;animation-delay:.3s"></div><div class="db-fill" style="width:25%;background:repeating-linear-gradient(135deg,rgba(25,24,22,.18) 0 1px,transparent 1px 6px);animation-delay:.45s"></div>
      </div>
      <dl style="margin:0;display:flex;flex-direction:column;gap:8px;font-size:13px">
        <div style="display:flex;align-items:center;gap:8px"><span style="width:10px;height:10px;background:#2F5D50"></span><dt style="flex:1;color:#57534C">Qualificados</dt><dd class="db-mono" style="margin:0">641 · 50%</dd></div>
        <div style="display:flex;align-items:center;gap:8px"><span style="width:10px;height:10px;background:#A8741A"></span><dt style="flex:1;color:#57534C">Arriscados</dt><dd class="db-mono" style="margin:0">253 · 20%</dd></div>
        <div style="display:flex;align-items:center;gap:8px"><span style="width:10px;height:10px;background:#C8381F"></span><dt style="flex:1;color:#57534C">Inválidos</dt><dd class="db-mono" style="margin:0">58 · 5%</dd></div>
        <div style="display:flex;align-items:center;gap:8px"><span style="width:10px;height:10px;border:1px solid rgba(25,24,22,.4);box-sizing:border-box"></span><dt style="flex:1;color:#57534C">Sem e-mail</dt><dd class="db-mono" style="margin:0">332 · 25%</dd></div>
      </dl>
    </div>

    <div style="display:flex;flex-direction:column;gap:14px">
      <h2 class="db-h">Onde estão</h2>
      <div style="position:relative;height:120px;background:#ECE8DF;border-radius:4px;overflow:hidden">
        <svg width="100%" height="100%" viewBox="0 0 300 120" preserveAspectRatio="xMidYMid slice" fill="none" aria-hidden="true"><path d="M150 0C130 30 160 50 140 80S150 110 170 120H300V0z" fill="#DCE3E6"/><g stroke="#191816" stroke-opacity=".1"><path d="M0 30C40 20 80 45 120 35"/><path d="M0 60C40 50 80 75 125 65"/><path d="M0 90C40 80 80 105 130 95"/></g><g fill="#191816" fill-opacity=".85"><circle class="db-pop" cx="95" cy="55" r="13"/><circle class="db-pop" style="animation-delay:.1s" cx="198" cy="48" r="10"/><circle class="db-pop" style="animation-delay:.2s" cx="182" cy="82" r="8.5"/><circle class="db-pop" style="animation-delay:.3s" cx="60" cy="80" r="7.5"/><circle class="db-pop" style="animation-delay:.4s" cx="248" cy="22" r="6"/></g><circle cx="95" cy="55" r="3" fill="#C8381F"/></svg>
      </div>
      <ol style="margin:0;padding:0;list-style:none;display:flex;flex-direction:column;font-size:13px">
        <li style="display:flex;justify-content:space-between;padding:5px 0;border-bottom:1px solid rgba(25,24,22,.1)"><span>Centro</span><span class="db-mono">286</span></li>
        <li style="display:flex;justify-content:space-between;padding:5px 0;border-bottom:1px solid rgba(25,24,22,.1)"><span>Trindade</span><span class="db-mono">198</span></li>
        <li style="display:flex;justify-content:space-between;padding:5px 0"><span>Agronômica</span><span class="db-mono">164</span></li>
      </ol>
    </div>
  </section>

  <section aria-label="Leads" style="display:flex;flex-direction:column">
    <div style="display:flex;align-items:center;gap:14px;padding-bottom:10px;border-bottom:1px solid #191816;flex-wrap:wrap">
      <h2 class="db-h">Leads</h2>
      <span style="padding:4px 9px;border-radius:4px;background:rgba(47,93,80,.1);color:#2F5D50;font-size:12px">E-mail qualificado ✕</span>
      <span style="padding:4px 9px;border-radius:4px;background:rgba(25,24,22,.06);color:#57534C;font-size:12px">Avaliação ≥ 4,5 ✕</span>
      <div style="flex:1"></div>
      <label style="display:flex;align-items:center;gap:8px;width:300px;height:34px;padding:0 10px;border-radius:6px;border:1px solid rgba(25,24,22,.14);background:#FBFAF7"><svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="#736E65" stroke-width="2" aria-hidden="true"><circle cx="11" cy="11" r="7"/><path d="M20 20l-4-4"/></svg><input aria-label="Buscar leads" placeholder="Nome, telefone, e-mail ou site" style="flex:1;min-width:0;border:0;background:transparent;font:inherit;font-size:13px;color:#191816;outline:none"></label>
    </div>
    <div style="overflow-x:auto">
      <table style="width:100%;min-width:860px;border-collapse:collapse;font-size:13px">
        <thead><tr class="db-mono" style="text-align:left;font-size:10px;letter-spacing:.06em;color:#736E65"><th style="padding:11px 0;font-weight:400">SCORE</th><th style="padding:11px 8px;font-weight:400">CLÍNICA</th><th style="padding:11px 8px;font-weight:400">AVALIAÇÃO</th><th style="padding:11px 8px;font-weight:400">TELEFONE</th><th style="padding:11px 8px;font-weight:400">E-MAIL</th><th style="padding:11px 8px;font-weight:400">BAIRRO</th></tr></thead>
        <tbody>
          <sc-for list="{{rows}}" as="r" hint-placeholder-count="4">
            <tr style="border-top:1px solid rgba(25,24,22,.10)"><td style="padding:12px 0;width:70px"><span style="font:400 24px 'Instrument Serif',serif">{{r.score}}</span></td><td style="padding:12px 8px;font-weight:500">{{r.name}}</td><td style="padding:12px 8px">★ {{r.rate}} <span style="color:#736E65">({{r.n}})</span></td><td class="db-mono" style="padding:12px 8px;font-size:12px">{{r.phone}}</td><td style="padding:12px 8px"><span style="display:inline-flex;align-items:center;gap:6px"><span style="width:6px;height:6px;border-radius:50%;background:{{r.ec}}"></span>{{r.email}}</span></td><td style="padding:12px 8px;color:#57534C">{{r.area}}</td></tr>
          </sc-for>
        </tbody>
      </table>
    </div>
  </section>
</div>
</x-dc>
<script type="text/x-dc" data-dc-script data-props='{"$preview":{"width":1440,"height":1080}}'>
class Component extends DCLogic {
  renderVals() {
    const v = [22, 30, 26, 41, 48, 39, 55, 61, 44, 38, 52, 66, 72, 58, 64, 81, 77, 69, 88, 94, 86, 102, 115, 128];
    return {
      bars: v.map((x, i) => ({ h: Math.round(x / 128 * 100) + '%', c: i === v.length - 1 ? '#C8381F' : '#191816', d: (i * 30) + 'ms' })),
      stats: [
        { l: 'Empresas encontradas', v: '1.284', d: '+212 hoje', c: '#2F5D50' },
        { l: 'Com telefone', v: '96%', d: '1.231', c: '#57534C' },
        { l: 'Com e-mail', v: '71%', d: '912', c: '#57534C' },
        { l: 'Com site', v: '82%', d: '1.053', c: '#57534C' },
        { l: 'E-mails inválidos', v: '58', d: '4,5%', c: '#C8381F' },
        { l: 'Duração', v: '3h12', d: '4 processos', c: '#57534C' }
      ],
      rows: [
        { score: '94', name: 'Sorriso Ilha Odontologia', rate: '4,9', n: '412', phone: '(48) 3222-4180', email: 'contato@exemplo.com.br', ec: '#2F5D50', area: 'Centro' },
        { score: '88', name: 'Clínica Dental Trindade', rate: '4,8', n: '287', phone: '(48) 3334-1102', email: 'agenda@exemplo.com.br', ec: '#2F5D50', area: 'Trindade' },
        { score: '81', name: 'OdontoMar Estreito', rate: '4,7', n: '154', phone: '(48) 99104-2231', email: 'odontomar@exemplo.com.br', ec: '#A8741A', area: 'Estreito' },
        { score: '79', name: 'Instituto Sorrir', rate: '4,6', n: '98', phone: '(48) 3025-8890', email: 'ola@exemplo.com.br', ec: '#2F5D50', area: 'Agronômica' }
      ]
    };
  }
}
</script>
</body>
</html>
````
