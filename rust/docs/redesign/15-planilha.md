# Novo · Exportação de planilha formatada

Artboard `Planilha.dc.html` do canvas [GeoLeads Pro — Redesign](https://claude.ai/artifact/7XfSxyB6gfLVS5Gb94GbvM), 1440×1000 px.
O canvas é a fonte da verdade visual: em caso de dúvida, abra o link.

## Textos da tela

- Exportação de planilha
- EXPORTAR · EXCEL
- Planilha pronta para usar
- Sai do GeoLeads já formatada: cabeçalho fixo, filtros, cores por score, links clicáveis e uma aba de resumo.
- Modelo Prospecção comercial
- Abas
- ✓
- {{t.n}}
- {{t.d}}
- Formatação
- ✓
- {{f}}
- Exportar 641 leads em 5 abas
- X
- odonto-floripa.xlsx · prévia
- B4
- fx
- Sorriso Ilha Odontologia
- A B C D E F G
- 1 Clínicas odontológicas · Florianópolis · exportado em 2 dez 2026 · 641 leads
- 2
- 3 Score ▾ Nome ▾ Bairro ▾ Telefone E-mail Nota Etapa ▾
- {{r.i}} {{r.s}} {{r.n}} {{r.b}} {{r.t}} {{r.e}} {{r.nt}} {{r.et}}
- {{s.n}}
- ABA “RESUMO”
- 641
- qualificados
- 4,6
- nota média
- 71%
- com e-mail
- {{b.n}}
- {{b.v}}

## Código original da artboard

Inclui os dados de exemplo e a lógica (bloco `script`). Para ver, salve como `.html`: ele depende do runtime do canvas, então a referência visual continua sendo o link.

````html
<!doctype html>
<html lang="pt-BR">
<head>
<meta charset="utf-8">
<title>Exportação de planilha</title>
<script src="./support.js"></script>
</head>
<body>
<x-dc>
<helmet>
<link href="https://fonts.googleapis.com/css2?family=Instrument+Serif:ital@0;1&amp;family=Geist:wght@400;500;600&amp;family=Geist+Mono:wght@400;500&amp;display=swap" rel="stylesheet">
<style>
body{margin:0}
a{color:#C8381F}a:hover{color:#9E2B17}
@keyframes pl-row{from{opacity:0;transform:translateY(4px)}to{opacity:1;transform:none}}@keyframes pl-rise{from{opacity:0;transform:translateY(14px)}to{opacity:1;transform:none}}
.pl-row{animation:pl-row .35s ease both}.pl-rise{animation:pl-rise .5s cubic-bezier(.2,.8,.2,1) both}
.pl-mono{font-family:'Geist Mono',monospace}
.pl-ck{display:flex;align-items:center;gap:10px;padding:8px 0;border-top:1px solid rgba(25,24,22,.10);font-size:13px}
.pl-bx{width:15px;height:15px;border-radius:3px;background:#191816;color:#F5F3EE;font-size:10px;display:flex;align-items:center;justify-content:center;flex:0 0 auto}
.pl-c{padding:0 8px;height:26px;border-right:1px solid #E1E1E1;border-bottom:1px solid #E1E1E1;font:12px Calibri,Carlito,Arial,sans-serif;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;vertical-align:middle}
</style>
</helmet>
<div style="width:1440px;height:1000px;box-sizing:border-box;padding:48px 56px;background:#F5F3EE;color:#191816;font-family:Geist,system-ui,sans-serif;display:grid;grid-template-columns:330px minmax(0,1fr);gap:44px">
  <section aria-label="Opções da planilha" style="display:flex;flex-direction:column;gap:20px">
    <div><div class="pl-mono" style="font-size:11px;letter-spacing:.06em;color:#57534C">EXPORTAR · EXCEL</div><h1 style="margin:8px 0 0;font:400 46px/1 'Instrument Serif',serif;letter-spacing:-.02em">Planilha <i>pronta para usar</i></h1><p style="margin:12px 0 0;font-size:13px;color:#57534C;line-height:1.55">Sai do GeoLeads já formatada: cabeçalho fixo, filtros, cores por score, links clicáveis e uma aba de resumo.</p></div>
    <label style="display:flex;flex-direction:column;gap:6px;font-size:12px;color:#57534C">Modelo<select style="height:40px;padding:0 10px;border-radius:6px;border:1px solid rgba(25,24,22,.16);background:#FFFFFF;font:500 14px Geist,sans-serif;color:#191816"><option>Prospecção comercial</option></select></label>
    <div><span style="font:400 20px 'Instrument Serif',serif">Abas</span>
      <div style="margin-top:6px"><sc-for list="{{tabs}}" as="t" hint-placeholder-count="5"><div class="pl-ck"><span class="pl-bx">✓</span><span style="flex:1">{{t.n}}</span><span style="font-size:11px;color:#736E65">{{t.d}}</span></div></sc-for></div>
    </div>
    <div><span style="font:400 20px 'Instrument Serif',serif">Formatação</span>
      <div style="margin-top:6px"><sc-for list="{{fmt}}" as="f" hint-placeholder-count="6"><div class="pl-ck"><span class="pl-bx">✓</span>{{f}}</div></sc-for></div>
    </div>
    <div style="flex:1"></div>
    <button style="height:44px;border-radius:6px;border:0;background:#191816;color:#F5F3EE;font:500 14px Geist,sans-serif">Exportar 641 leads em 5 abas</button>
  </section>

  <section aria-label="Prévia da planilha" class="pl-rise" style="position:relative;display:flex;flex-direction:column;border-radius:8px;overflow:hidden;background:#FFFFFF;box-shadow:0 30px 60px -24px rgba(25,24,22,.35),0 0 0 1px rgba(25,24,22,.12);min-width:0">
    <div style="display:flex;align-items:center;gap:10px;height:38px;padding:0 14px;background:#EFECE5;border-bottom:1px solid rgba(25,24,22,.10);font-size:12px"><span style="width:20px;height:20px;border-radius:4px;background:#1E6B45;color:#fff;font:700 10px Geist,sans-serif;display:flex;align-items:center;justify-content:center">X</span><b style="font-weight:500">odonto-floripa.xlsx</b><span style="color:#736E65">· prévia</span></div>
    <div style="display:flex;align-items:center;gap:10px;height:30px;padding:0 10px;border-bottom:1px solid #E1E1E1;font:12px Calibri,Carlito,Arial,sans-serif;color:#444"><span style="width:40px;color:#888">B4</span><span style="color:#888">fx</span><span>Sorriso Ilha Odontologia</span></div>
    <div style="flex:1;overflow:hidden">
      <table style="border-collapse:collapse;width:100%;table-layout:fixed">
        <colgroup><col style="width:34px"><col style="width:46px"><col style="width:200px"><col style="width:110px"><col style="width:120px"><col style="width:200px"><col style="width:70px"><col style="width:100px"></colgroup>
        <tr style="background:#F3F3F3;color:#666;text-align:center"><td class="pl-c"></td><td class="pl-c">A</td><td class="pl-c">B</td><td class="pl-c">C</td><td class="pl-c">D</td><td class="pl-c">E</td><td class="pl-c">F</td><td class="pl-c">G</td></tr>
        <tr><td class="pl-c" style="background:#F3F3F3;color:#666;text-align:center">1</td><td class="pl-c" colspan="7" style="height:40px;font:600 18px Calibri,Carlito,Arial,sans-serif;color:#191816">Clínicas odontológicas · Florianópolis <span style="font-weight:400;font-size:12px;color:#777">· exportado em 2 dez 2026 · 641 leads</span></td></tr>
        <tr><td class="pl-c" style="background:#F3F3F3;color:#666;text-align:center">2</td><td class="pl-c" colspan="7" style="height:10px"></td></tr>
        <tr style="background:#191816;color:#FFFFFF;font-weight:700"><td class="pl-c" style="background:#F3F3F3;color:#666;text-align:center;font-weight:400">3</td><td class="pl-c" style="font-weight:700">Score ▾</td><td class="pl-c" style="font-weight:700">Nome ▾</td><td class="pl-c" style="font-weight:700">Bairro ▾</td><td class="pl-c" style="font-weight:700">Telefone</td><td class="pl-c" style="font-weight:700">E-mail</td><td class="pl-c" style="font-weight:700">Nota</td><td class="pl-c" style="font-weight:700">Etapa ▾</td></tr>
        <sc-for list="{{rows}}" as="r" hint-placeholder-count="14">
          <tr class="pl-row" style="background:{{r.zebra}};animation-delay:{{r.d}}"><td class="pl-c" style="background:#F3F3F3;color:#666;text-align:center">{{r.i}}</td><td class="pl-c" style="background:{{r.sb}};color:{{r.sf}};font-weight:700;text-align:center">{{r.s}}</td><td class="pl-c">{{r.n}}</td><td class="pl-c">{{r.b}}</td><td class="pl-c">{{r.t}}</td><td class="pl-c" style="color:#1155CC;text-decoration:underline">{{r.e}}</td><td class="pl-c" style="text-align:right">{{r.nt}}</td><td class="pl-c"><span style="padding:1px 6px;border-radius:2px;background:{{r.eb}};color:{{r.ef}}">{{r.et}}</span></td></tr>
        </sc-for>
      </table>
    </div>
    <div style="display:flex;align-items:stretch;height:32px;background:#F3F3F3;border-top:1px solid #D6D6D6;font:12px Calibri,Carlito,Arial,sans-serif">
      <sc-for list="{{sheets}}" as="s" hint-placeholder-count="5"><span style="display:flex;align-items:center;padding:0 16px;background:{{s.bg}};color:{{s.fg}};font-weight:{{s.w}};border-right:1px solid #D6D6D6;border-bottom:{{s.bb}}">{{s.n}}</span></sc-for>
    </div>

    <div class="pl-rise" style="animation-delay:.3s;position:absolute;right:24px;bottom:58px;width:300px;padding:16px;border-radius:6px;background:#FFFFFF;box-shadow:0 20px 40px -16px rgba(25,24,22,.45),0 0 0 1px rgba(25,24,22,.12);display:flex;flex-direction:column;gap:10px;font-family:Calibri,Carlito,Arial,sans-serif">
      <span class="pl-mono" style="font-size:10px;letter-spacing:.06em;color:#736E65">ABA “RESUMO”</span>
      <div style="display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:8px"><div><div style="font:700 20px Calibri,Carlito,Arial,sans-serif">641</div><div style="font-size:11px;color:#666">qualificados</div></div><div><div style="font:700 20px Calibri,Carlito,Arial,sans-serif">4,6</div><div style="font-size:11px;color:#666">nota média</div></div><div><div style="font:700 20px Calibri,Carlito,Arial,sans-serif">71%</div><div style="font-size:11px;color:#666">com e-mail</div></div></div>
      <div style="display:flex;flex-direction:column;gap:5px;font-size:11px"><sc-for list="{{bars}}" as="b" hint-placeholder-count="4"><div style="display:grid;grid-template-columns:70px 1fr 30px;gap:6px;align-items:center"><span>{{b.n}}</span><div style="height:9px;background:#2F5D50;width:{{b.w}}"></div><span style="text-align:right">{{b.v}}</span></div></sc-for></div>
    </div>
  </section>
</div>
</x-dc>
<script type="text/x-dc" data-dc-script data-props='{"$preview":{"width":1440,"height":1000}}'>
class Component extends DCLogic {
  renderVals() {
    const data = [
      [94, 'Sorriso Ilha Odontologia', 'Centro', '(48) 3222-4180', 'contato@exemplo.com.br', '4,9', 'Novo'],
      [91, 'Odonto Beira-Mar', 'Agronômica', '(48) 3028-1144', 'agenda@exemplo.com.br', '4,8', 'Contatado'],
      [88, 'Clínica Dental Trindade', 'Trindade', '(48) 3334-1102', 'agenda@exemplo.com.br', '4,8', 'Reunião'],
      [86, 'Implante & Cia', 'Centro', '(48) 3024-5560', 'ola@exemplo.com.br', '4,7', 'Novo'],
      [84, 'Sorrir Mais Estreito', 'Estreito', '(48) 3248-0091', 'sorrirmais@exemplo.com.br', '4,7', 'Novo'],
      [81, 'OdontoMar Estreito', 'Estreito', '(48) 99104-2231', 'odontomar@exemplo.com.br', '4,7', 'Contatado'],
      [79, 'Instituto Sorrir', 'Agronômica', '(48) 3025-8890', 'ola@exemplo.com.br', '4,6', 'Novo'],
      [77, 'Clínica Lagoa Dental', 'Lagoa', '(48) 3232-7714', 'lagoadental@exemplo.com.br', '4,6', 'Novo'],
      [74, 'Dentista Ingleses', 'Ingleses', '(48) 3269-4410', 'contato@exemplo.com.br', '4,5', 'Novo'],
      [72, 'Odonto Saco Grande', 'Saco Grande', '(48) 3238-9902', 'sacogrande@exemplo.com.br', '4,5', 'Novo'],
      [69, 'Clínica Santa Mônica', 'Santa Mônica', '(48) 3234-6620', 'clinicasm@exemplo.com.br', '4,4', 'Novo'],
      [66, 'Sorriso Campeche', 'Campeche', '(48) 3338-1209', 'campeche@exemplo.com.br', '4,4', 'Novo'],
      [63, 'Odonto Coqueiros', 'Coqueiros', '(48) 3348-5571', 'coqueiros@exemplo.com.br', '4,3', 'Novo'],
      [61, 'Clínica Canasvieiras', 'Canasvieiras', '(48) 3266-0034', 'canas@exemplo.com.br', '4,3', 'Novo']
    ];
    const etapa = { Novo: ['#EEF0F3', '#3D5A80'], Contatado: ['#FFF4DD', '#7A5410'], 'Reunião': ['#E2F0E8', '#1F5A3E'] };
    const sc = (s) => s >= 85 ? ['#C6E7D3', '#14532D'] : s >= 75 ? ['#E3F2E8', '#1F5A3E'] : ['#FFF2CC', '#7A5410'];
    return {
      tabs: [{ n: 'Resumo', d: 'números e gráfico' }, { n: 'Leads', d: '641 linhas' }, { n: 'Por bairro', d: 'tabela dinâmica' }, { n: 'Para ligar', d: 'ordem de prioridade' }, { n: 'Avaliações', d: 'texto completo' }],
      fmt: ['Cabeçalho fixo e filtros em cada coluna', 'Cores por score (verde a amarelo)', 'E-mail, site e WhatsApp clicáveis', 'Telefones no formato brasileiro', 'Larguras de coluna ajustadas', 'Ordenado por score, do maior ao menor'],
      rows: data.map((r, i) => ({ i: i + 4, s: r[0], n: r[1], b: r[2], t: r[3], e: r[4], nt: r[5], et: r[6], eb: etapa[r[6]][0], ef: etapa[r[6]][1], sb: sc(r[0])[0], sf: sc(r[0])[1], zebra: i % 2 ? '#FAFAFA' : '#FFFFFF', d: (i * 40) + 'ms' })),
      sheets: [{ n: 'Resumo' }, { n: 'Leads', a: 1 }, { n: 'Por bairro' }, { n: 'Para ligar' }, { n: 'Avaliações' }].map((s) => ({ n: s.n, bg: s.a ? '#FFFFFF' : 'transparent', fg: s.a ? '#1E6B45' : '#444', w: s.a ? 700 : 400, bb: s.a ? '2px solid #1E6B45' : '0' })),
      bars: [{ n: 'Centro', w: '100%', v: '286' }, { n: 'Trindade', w: '69%', v: '198' }, { n: 'Agronômica', w: '57%', v: '164' }, { n: 'Estreito', w: '46%', v: '131' }]
    };
  }
}
</script>
</body>
</html>
````
