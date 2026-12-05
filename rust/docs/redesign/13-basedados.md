# Novo · Base de dados SQLite

Artboard `BaseDados.dc.html` do canvas [GeoLeads Pro — Redesign](https://claude.ai/artifact/7XfSxyB6gfLVS5Gb94GbvM), 1440×1000 px.
O canvas é a fonte da verdade visual: em caso de dúvida, abra o link.

## Textos da tela

- Base de dados
- {{it.n}}
- GEOLEADS.DB · SQLITE · NESTE COMPUTADOR
- Base de dados
- Importar planilha
- Fazer backup agora
- {{s.v}}
- {{s.l}}
- Tabelas
- {{t.n}}
- {{t.c}}
- Fotos ficam em pasta própria; o banco guarda só o caminho.
- Prontos para contato 2.418
- Todos 9.812
- Sem e-mail · Curitiba
- + Nova visão
- score ≥ 75
- e-mail qualificado
- etapa não abordado
- + condição
- SQL
- SELECT
- nome, telefone, email, bairro, score FROM
- empresas
- WHERE
- score >= 75 AND
- email_status = 'qualificado'
- AND
- etapa = 'novo'
- ORDER BY
- score DESC
- ;
- ID NOME BAIRRO TELEFONE SCORE
- {{r.id}} {{r.n}} {{r.b}} {{r.t}} {{r.s}}
- 2.418 linhas · 12 ms
- Salvar visão Exportar resultado
- Duplicados
- 148 PARES
- Dom Barber Club (41) 99812-4410
- coleta nº 25
- Dom Barber (41) 99812-4410
- coleta nº 19
- Mesmo telefone e endereço · 96% parecidos
- Mesclar
- Manter os dois
- Mesclar os 131 com 100% de certeza
- Backups
- diário, guarda 14
- {{b.w}}
- {{b.s}}
- Restaurar
- Integridade verificada hoje · sem erros

## Código original da artboard

Inclui os dados de exemplo e a lógica (bloco `script`). Para ver, salve como `.html`: ele depende do runtime do canvas, então a referência visual continua sendo o link.

````html
<!doctype html>
<html lang="pt-BR">
<head>
<meta charset="utf-8">
<title>Base de dados</title>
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
@keyframes bd-fill{from{transform:scaleX(0)}to{transform:scaleX(1)}}@keyframes bd-caret{50%{opacity:0}}
.bd-fill{transform-origin:left;animation:bd-fill 1s cubic-bezier(.3,.7,.2,1) both}.bd-caret{animation:bd-caret 1s steps(1) infinite}
.bd-mono{font-family:'Geist Mono',monospace}.bd-h{margin:0;font:400 24px 'Instrument Serif',serif}
.bd-tok{display:inline-flex;align-items:center;gap:6px;height:28px;padding:0 9px;border-radius:4px;background:#FFFFFF;border:1px solid rgba(25,24,22,.14);font-size:12px}
</style>
</helmet>
<div style="min-height:1000px;width:100%;box-sizing:border-box;background:#F5F3EE;color:#191816;font-family:Geist,system-ui,sans-serif;display:flex;flex-wrap:wrap">
  <nav aria-label="Navegação principal (recolhida)" class="sb-c" style="flex:0 0 68px;box-sizing:border-box;padding:20px 12px;background:#EFECE5;border-right:1px solid rgba(25,24,22,.08);display:flex;flex-direction:column;align-items:center;gap:3px">
    <svg width="24" height="24" viewBox="0 0 64 64" fill="none" style="margin:6px 0 24px" aria-hidden="true"><path d="M32 5C20.5 5 12 13.8 12 24.8 12 39.5 32 59 32 59s20-19.5 20-34.2C52 13.8 43.5 5 32 5z" stroke="#191816" stroke-width="4"/><circle cx="32" cy="25" r="7" fill="#C8381F"/></svg>
    <sc-for list="{{nav}}" as="it" hint-placeholder-count="9"><a class="sb-it" href="#" aria-label="{{it.n}}" style="background:{{it.bg}};color:{{it.fg}};box-shadow:{{it.sh}}"><svg class="{{it.a}}" style="animation-delay:{{it.d}}" width="19" height="19" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round" aria-hidden="true"><path d="{{it.p}}"/></svg><span class="sb-tip">{{it.n}}</span></a></sc-for>
  </nav>

  <main style="flex:999 1 600px;min-width:0;box-sizing:border-box;padding:32px 36px;display:flex;flex-direction:column;gap:24px">
    <header style="display:flex;align-items:flex-end;gap:14px;flex-wrap:wrap">
      <div><div class="bd-mono" style="font-size:11px;letter-spacing:.06em;color:#57534C">GEOLEADS.DB · SQLITE · NESTE COMPUTADOR</div><h1 style="margin:8px 0 0;font:400 52px/1 'Instrument Serif',serif;letter-spacing:-.02em">Base de <i>dados</i></h1></div>
      <div style="flex:1"></div>
      <button style="height:38px;padding:0 14px;border-radius:6px;border:1px solid rgba(25,24,22,.16);background:transparent;color:#191816;font:500 13px Geist,sans-serif">Importar planilha</button>
      <button style="height:38px;padding:0 16px;border-radius:6px;border:0;background:#191816;color:#F5F3EE;font:500 13px Geist,sans-serif">Fazer backup agora</button>
    </header>

    <dl style="margin:0;display:grid;grid-template-columns:repeat(5,minmax(0,1fr));border-top:1px solid #191816;border-bottom:1px solid rgba(25,24,22,.12)">
      <sc-for list="{{stats}}" as="s" hint-placeholder-count="5"><div style="padding:14px 0;border-right:{{s.br}};padding-left:{{s.pl}}"><dd style="margin:0;font:400 34px/1 'Instrument Serif',serif">{{s.v}}</dd><dt style="margin-top:4px;font-size:12px;color:#57534C">{{s.l}}</dt></div></sc-for>
    </dl>

    <div style="display:grid;grid-template-columns:220px minmax(0,1fr) 300px;gap:32px;align-items:start">
      <section aria-label="Tabelas" style="display:flex;flex-direction:column">
        <h2 class="bd-h" style="padding-bottom:8px">Tabelas</h2>
        <sc-for list="{{tables}}" as="t" hint-placeholder-count="8"><div style="display:flex;flex-direction:column;gap:5px;padding:9px 0;border-top:1px solid rgba(25,24,22,.10)"><div style="display:flex;justify-content:space-between;font-size:13px"><span class="bd-mono" style="font-size:12px;color:{{t.fg}}">{{t.n}}</span><span class="bd-mono" style="font-size:11px;color:#736E65">{{t.c}}</span></div><div style="height:3px;background:rgba(25,24,22,.08)"><div class="bd-fill" style="height:100%;width:{{t.w}};background:#191816;animation-delay:{{t.d}}"></div></div></div></sc-for>
        <p style="margin:12px 0 0;font-size:12px;color:#57534C;line-height:1.5">Fotos ficam em pasta própria; o banco guarda só o caminho.</p>
      </section>

      <section aria-label="Explorador" style="display:flex;flex-direction:column;gap:12px;min-width:0">
        <div style="display:flex;gap:20px;font-size:14px;border-bottom:1px solid #191816;padding-bottom:10px;flex-wrap:wrap">
          <a href="#" style="color:#191816;text-decoration:none;font-weight:500">Prontos para contato <span class="bd-mono" style="font-size:11px;color:#736E65">2.418</span></a>
          <a href="#" style="color:#57534C;text-decoration:none">Todos <span class="bd-mono" style="font-size:11px">9.812</span></a>
          <a href="#" style="color:#57534C;text-decoration:none">Sem e-mail · Curitiba</a>
          <a href="#" style="color:#C8381F;text-decoration:none">+ Nova visão</a>
        </div>
        <div style="display:flex;gap:6px;flex-wrap:wrap;align-items:center"><span class="bd-tok">score <b style="font-weight:500">≥ 75</b></span><span class="bd-tok">e-mail <b style="font-weight:500">qualificado</b></span><span class="bd-tok">etapa <b style="font-weight:500">não abordado</b></span><span class="bd-tok" style="border-style:dashed;color:#57534C">+ condição</span><div style="flex:1"></div><button style="height:28px;padding:0 10px;border-radius:4px;border:0;background:#191816;color:#F5F3EE;font:500 12px 'Geist Mono',monospace">SQL</button></div>
        <div class="bd-mono" style="padding:12px 14px;border-radius:6px;background:#191816;color:#B8B2A7;font-size:12px;line-height:1.6"><span style="color:#E8A598">SELECT</span> nome, telefone, email, bairro, score <span style="color:#E8A598">FROM</span> empresas<br><span style="color:#E8A598">WHERE</span> score &gt;= 75 <span style="color:#E8A598">AND</span> email_status = <span style="color:#A9CDBE">'qualificado'</span><br><span style="color:#E8A598">AND</span> etapa = <span style="color:#A9CDBE">'novo'</span> <span style="color:#E8A598">ORDER BY</span> score <span style="color:#E8A598">DESC</span>;<span class="bd-caret" style="display:inline-block;width:7px;height:13px;background:#C8381F;vertical-align:-2px;margin-left:2px"></span></div>
        <div style="overflow-x:auto">
          <table style="width:100%;min-width:560px;border-collapse:collapse;font-size:13px">
            <thead><tr class="bd-mono" style="text-align:left;font-size:10px;letter-spacing:.06em;color:#736E65"><th style="padding:9px 0;font-weight:400">ID</th><th style="padding:9px 8px;font-weight:400">NOME</th><th style="padding:9px 8px;font-weight:400">BAIRRO</th><th style="padding:9px 8px;font-weight:400">TELEFONE</th><th style="padding:9px 8px;font-weight:400;text-align:right">SCORE</th></tr></thead>
            <tbody><sc-for list="{{rows}}" as="r" hint-placeholder-count="6"><tr style="border-top:1px solid rgba(25,24,22,.08)"><td class="bd-mono" style="padding:9px 0;font-size:11px;color:#736E65">{{r.id}}</td><td style="padding:9px 8px;font-weight:500">{{r.n}}</td><td style="padding:9px 8px;color:#57534C">{{r.b}}</td><td class="bd-mono" style="padding:9px 8px;font-size:12px">{{r.t}}</td><td style="padding:9px 8px;text-align:right;font:400 18px 'Instrument Serif',serif">{{r.s}}</td></tr></sc-for></tbody>
          </table>
        </div>
        <div style="display:flex;align-items:center;gap:10px;font-size:12px;color:#57534C"><span>2.418 linhas · 12 ms</span><div style="flex:1"></div><a href="#">Salvar visão</a><a href="#">Exportar resultado</a></div>
      </section>

      <aside style="display:flex;flex-direction:column;gap:24px">
        <section aria-label="Duplicados" style="display:flex;flex-direction:column;gap:10px">
          <div style="display:flex;align-items:baseline;justify-content:space-between"><h2 class="bd-h">Duplicados</h2><span class="bd-mono" style="font-size:11px;color:#A8741A">148 PARES</span></div>
          <div style="padding:14px;border-radius:6px;background:#FFFFFF;border:1px solid rgba(25,24,22,.10);display:flex;flex-direction:column;gap:10px;font-size:12px">
            <div style="display:grid;grid-template-columns:1fr 1fr;gap:10px"><div><b style="font-weight:500">Dom Barber Club</b><div style="color:#57534C">(41) 99812-4410</div><div style="color:#57534C">coleta nº 25</div></div><div><b style="font-weight:500">Dom Barber</b><div style="color:#57534C">(41) 99812-4410</div><div style="color:#57534C">coleta nº 19</div></div></div>
            <span style="color:#57534C">Mesmo telefone e endereço · 96% parecidos</span>
            <div style="display:flex;gap:6px"><button style="flex:1;height:30px;border-radius:5px;border:0;background:#191816;color:#F5F3EE;font:500 12px Geist,sans-serif">Mesclar</button><button style="height:30px;padding:0 10px;border-radius:5px;border:1px solid rgba(25,24,22,.16);background:transparent;font:500 12px Geist,sans-serif;color:#191816">Manter os dois</button></div>
          </div>
          <a href="#" style="font-size:12px">Mesclar os 131 com 100% de certeza</a>
        </section>
        <section aria-label="Backups" style="display:flex;flex-direction:column">
          <div style="display:flex;align-items:baseline;justify-content:space-between;padding-bottom:8px"><h2 class="bd-h">Backups</h2><span style="font-size:12px;color:#2F5D50">diário, guarda 14</span></div>
          <sc-for list="{{backups}}" as="b" hint-placeholder-count="3"><div style="display:flex;align-items:baseline;gap:10px;padding:8px 0;border-top:1px solid rgba(25,24,22,.10);font-size:13px"><span style="flex:1">{{b.w}}</span><span class="bd-mono" style="font-size:11px;color:#736E65">{{b.s}}</span><a href="#" style="font-size:12px">Restaurar</a></div></sc-for>
          <div style="display:flex;align-items:center;gap:8px;margin-top:10px;font-size:12px;color:#57534C"><span style="width:7px;height:7px;border-radius:50%;background:#2F5D50"></span>Integridade verificada hoje · sem erros</div>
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
    const A = 5;
    const st = [['9.812', 'empresas'], ['41,2 mil', 'avaliações'], ['2.418', 'prontos para contato'], ['182 MB', 'tamanho do arquivo'], ['hoje 07:00', 'último backup']];
    const tb = [['empresas', '9.812', '100%'], ['avaliacoes', '41.200', '86%'], ['fotos', '6.310', '40%'], ['contatos', '14.950', '62%'], ['anotacoes', '1.204', '12%'], ['funil', '2.890', '22%'], ['agenda', '86', '3%'], ['coletas', '25', '2%']];
    return {
      nav: items.map((x, i) => ({ n: x[0], p: x[1], a: x[2], d: (i * 0.15) + 's', bg: i === A ? '#FFFFFF' : 'transparent', fg: i === A ? '#191816' : '#57534C', sh: i === A ? '0 1px 2px rgba(25,24,22,.08)' : 'none' })),
      stats: st.map((s, i) => ({ v: s[0], l: s[1], br: i < 4 ? '1px solid rgba(25,24,22,.12)' : '0', pl: i ? '18px' : '0' })),
      tables: tb.map((t, i) => ({ n: t[0], c: t[1], w: t[2], fg: i === 0 ? '#191816' : '#57534C', d: (i * 70) + 'ms' })),
      rows: [
        { id: '8841', n: 'Sorriso Ilha Odontologia', b: 'Centro', t: '(48) 3222-4180', s: '94' },
        { id: '9203', n: 'Barbearia Navalha de Ouro', b: 'Batel', t: '(41) 3022-1180', s: '96' },
        { id: '8857', n: 'Clínica Dental Trindade', b: 'Trindade', t: '(48) 3334-1102', s: '88' },
        { id: '9216', n: 'Pet Center Água Verde', b: 'Água Verde', t: '(41) 3343-0921', s: '88' },
        { id: '7710', n: 'Imobiliária Lago Sul', b: 'Lago Sul', t: '(61) 3248-7700', s: '86' },
        { id: '9188', n: 'Patas & Cia Banho e Tosa', b: 'Batel', t: '(41) 3029-7733', s: '84' }
      ],
      backups: [{ w: 'Hoje, 07:00', s: '182 MB' }, { w: 'Ontem, 07:00', s: '179 MB' }, { w: '30 nov, 07:00', s: '171 MB' }]
    };
  }
}
</script>
</body>
</html>
````
