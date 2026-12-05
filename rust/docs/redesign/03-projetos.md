# Projetos

Artboard `Projetos.dc.html` do canvas [GeoLeads Pro — Redesign](https://claude.ai/artifact/7XfSxyB6gfLVS5Gb94GbvM), 1440×940 px.
O canvas é a fonte da verdade visual: em caso de dúvida, abra o link.

## Textos da tela

- Projetos
- GeoLeads
- Pro
- Coleta
- Projetos 24
- Painel
- Configurações
- Projetos
- 24 coletas · 9.812 empresas mapeadas desde março
- Importar planilha
- Nova coleta
- EM ANDAMENTO · HOJE 19:58
- Barbearia e pet shop, Curitiba
- Batel · Água Verde · Centro
- 412
- empresas
- 94%
- com telefone
- 56%
- com e-mail
- 68%
- ≈ 6 min
- Acompanhar ao vivo
- Pausar
- Todos 24
- Concluídos 17
- Pausados 4
- Com falha 2
- PROJETO ESTADO EMPRESAS E-MAILS QUALIFICADOS DATA
- {{p.title}}
- {{p.place}}
- {{p.state}}
- {{p.leads}}
- {{p.q}}
- {{p.date}}
- Exportar
- {{p.cta}}

## Código original da artboard

Inclui os dados de exemplo e a lógica (bloco `script`). Para ver, salve como `.html`: ele depende do runtime do canvas, então a referência visual continua sendo o link.

````html
<!doctype html>
<html lang="pt-BR">
<head>
<meta charset="utf-8">
<title>Projetos</title>
<script src="./support.js"></script>
</head>
<body>
<x-dc>
<helmet>
<link href="https://fonts.googleapis.com/css2?family=Instrument+Serif:ital@0;1&amp;family=Geist:wght@400;500;600&amp;family=Geist+Mono:wght@400;500&amp;display=swap" rel="stylesheet">
<style>
body{margin:0;background:#F5F3EE}
a{color:#C8381F}a:hover{color:#9E2B17}
@keyframes pr-fill{from{transform:scaleX(0)}to{transform:scaleX(1)}}
@keyframes pr-in{from{opacity:0;transform:translateY(6px)}to{opacity:1;transform:none}}
@keyframes pr-tick{0%,100%{opacity:1}50%{opacity:.25}}
.pr-fill{transform-origin:left;animation:pr-fill .9s cubic-bezier(.3,.7,.2,1) both}
.pr-row{animation:pr-in .45s ease both;transition:background .15s}
.pr-row:hover{background:#FBFAF7}
.pr-row:hover .pr-act{opacity:1}
.pr-act{opacity:.0;transition:opacity .15s}
.pr-tick{animation:pr-tick 1.2s ease-in-out infinite}
.pr-mono{font-family:'Geist Mono',monospace}
.pr-nav{display:flex;align-items:center;gap:12px;height:36px;padding:0 10px;border-radius:6px;color:#57534C;font-size:14px;text-decoration:none}
</style>
</helmet>
<div style="min-height:940px;width:100%;box-sizing:border-box;background:#F5F3EE;color:#191816;font-family:Geist,system-ui,sans-serif;display:flex;flex-wrap:wrap">
  <nav aria-label="Navegação principal" style="flex:1 1 220px;max-width:232px;box-sizing:border-box;padding:22px 14px;background:#EFECE5;border-right:1px solid rgba(25,24,22,.08);display:flex;flex-direction:column;gap:4px">
    <div style="display:flex;align-items:center;gap:8px;padding:0 10px 26px"><svg width="24" height="24" viewBox="0 0 64 64" fill="none" aria-hidden="true"><path d="M32 5C20.5 5 12 13.8 12 24.8 12 39.5 32 59 32 59s20-19.5 20-34.2C52 13.8 43.5 5 32 5z" stroke="#191816" stroke-width="4"/><circle cx="32" cy="25" r="7" fill="#C8381F"/></svg><span style="font:600 17px Geist,sans-serif;letter-spacing:-.04em">GeoLeads</span><span style="font:400 italic 17px 'Instrument Serif',serif;color:#C8381F">Pro</span></div>
    <a class="pr-nav" href="#"><svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" aria-hidden="true"><path d="M12 3a9 9 0 1 0 9 9M12 7a5 5 0 1 0 5 5M12 12l8-8"/></svg>Coleta<span class="pr-tick" style="margin-left:auto;width:6px;height:6px;border-radius:50%;background:#C8381F"></span></a>
    <a class="pr-nav" href="#" style="background:#FFFFFF;color:#191816;box-shadow:0 1px 2px rgba(25,24,22,.08);font-weight:500"><svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" aria-hidden="true"><path d="M3 6h7l2 2h9v11H3zM3 11h18"/></svg>Projetos<span class="pr-mono" style="margin-left:auto;font-size:11px;color:#736E65">24</span></a>
    <a class="pr-nav" href="#"><svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" aria-hidden="true"><path d="M4 20V10M10 20V4M16 20v-7M22 20H2"/></svg>Painel</a>
    <a class="pr-nav" href="#"><svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" aria-hidden="true"><path d="M4 7h9M17 7h3M4 17h3M11 17h9M15 5v4M9 15v4"/></svg>Configurações</a>
  </nav>

  <main style="flex:999 1 600px;min-width:0;box-sizing:border-box;padding:36px 40px;display:flex;flex-direction:column;gap:30px">
    <header style="display:flex;align-items:flex-end;gap:16px;flex-wrap:wrap">
      <div><h1 style="margin:0;font:400 56px/1 'Instrument Serif',serif;letter-spacing:-.02em">Projetos</h1><p style="margin:10px 0 0;color:#57534C;font-size:14px">24 coletas · 9.812 empresas mapeadas desde março</p></div>
      <div style="flex:1"></div>
      <button style="height:38px;padding:0 14px;border-radius:6px;border:1px solid rgba(25,24,22,.16);background:transparent;color:#191816;font:500 13px Geist,sans-serif">Importar planilha</button>
      <button style="height:38px;padding:0 16px;border-radius:6px;border:0;background:#C8381F;color:#FFFFFF;font:500 13px Geist,sans-serif">Nova coleta</button>
    </header>

    <article aria-label="Coleta em andamento" style="display:grid;grid-template-columns:minmax(0,1fr) 280px;background:#FFFFFF;border:1px solid rgba(25,24,22,.10);border-radius:6px;overflow:hidden">
      <div style="padding:24px 28px;display:flex;flex-direction:column;gap:16px">
        <div style="display:flex;align-items:center;gap:8px;font-size:12px;color:#57534C"><span class="pr-tick" style="width:6px;height:6px;border-radius:50%;background:#C8381F"></span><span class="pr-mono" style="letter-spacing:.06em">EM ANDAMENTO · HOJE 19:58</span></div>
        <div style="display:flex;align-items:baseline;gap:18px;flex-wrap:wrap"><h2 style="margin:0;font:400 36px/1.05 'Instrument Serif',serif">Barbearia e pet shop, <i>Curitiba</i></h2><span style="color:#57534C;font-size:13px">Batel · Água Verde · Centro</span></div>
        <div style="display:flex;gap:36px;flex-wrap:wrap">
          <div><div style="font:400 34px/1 'Instrument Serif',serif">412</div><div style="font-size:12px;color:#57534C;margin-top:4px">empresas</div></div>
          <div><div style="font:400 34px/1 'Instrument Serif',serif">94%</div><div style="font-size:12px;color:#57534C;margin-top:4px">com telefone</div></div>
          <div><div style="font:400 34px/1 'Instrument Serif',serif">56%</div><div style="font-size:12px;color:#57534C;margin-top:4px">com e-mail</div></div>
          <div style="flex:1 1 220px;display:flex;flex-direction:column;justify-content:flex-end;gap:5px"><div style="display:flex;height:8px;border:1px solid #191816"><div class="pr-fill" style="width:68%;background:#191816"></div><div style="width:4%;background:#C8381F"></div></div><div class="pr-mono" style="display:flex;justify-content:space-between;font-size:10px;color:#736E65"><span>68%</span><span>≈ 6 min</span></div></div>
        </div>
        <div style="display:flex;gap:8px"><button style="height:36px;padding:0 14px;border-radius:6px;border:0;background:#191816;color:#F5F3EE;font:500 13px Geist,sans-serif">Acompanhar ao vivo</button><button style="height:36px;padding:0 14px;border-radius:6px;border:1px solid rgba(25,24,22,.16);background:transparent;color:#191816;font:500 13px Geist,sans-serif">Pausar</button></div>
      </div>
      <div style="position:relative;background:#ECE8DF;border-left:1px solid rgba(25,24,22,.10)">
        <svg width="100%" height="100%" viewBox="0 0 280 240" preserveAspectRatio="xMidYMid slice" fill="none" aria-hidden="true"><g stroke="#191816" stroke-opacity=".1"><path d="M-10 50C60 30 120 80 180 60S260 20 290 40"/><path d="M-10 100C70 80 130 130 190 110S260 70 290 90"/><path d="M-10 150C80 130 140 180 200 160S260 120 290 140"/><path d="M-10 200C90 180 150 230 210 210S260 170 290 190"/></g><path d="M0 140L280 90M100 0L130 240" stroke="#fff" stroke-width="6"/><g fill="#191816"><circle cx="60" cy="150" r="3.5"/><circle cx="95" cy="110" r="3.5"/><circle cx="140" cy="135" r="3.5"/><circle cx="170" cy="95" r="3.5"/><circle cx="205" cy="120" r="3.5"/><circle cx="120" cy="170" r="3.5"/><circle cx="230" cy="70" r="3.5"/></g><circle cx="190" cy="150" r="5" fill="#C8381F"/><circle cx="190" cy="150" r="11" stroke="#C8381F" stroke-opacity=".4"/></svg>
      </div>
    </article>

    <section aria-label="Todos os projetos" style="display:flex;flex-direction:column">
      <div style="display:flex;align-items:center;gap:22px;padding-bottom:12px;border-bottom:1px solid #191816;font-size:14px;flex-wrap:wrap">
        <a href="#" style="color:#191816;font-weight:500;text-decoration:none;box-shadow:0 13px 0 -11px #191816">Todos <span class="pr-mono" style="font-size:11px;color:#736E65">24</span></a>
        <a href="#" style="color:#57534C;text-decoration:none">Concluídos <span class="pr-mono" style="font-size:11px">17</span></a>
        <a href="#" style="color:#57534C;text-decoration:none">Pausados <span class="pr-mono" style="font-size:11px">4</span></a>
        <a href="#" style="color:#57534C;text-decoration:none">Com falha <span class="pr-mono" style="font-size:11px">2</span></a>
        <div style="flex:1"></div>
        <label style="display:flex;align-items:center;gap:8px;width:240px;height:34px;padding:0 10px;border-radius:6px;border:1px solid rgba(25,24,22,.14);background:#FBFAF7"><svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="#736E65" stroke-width="2" aria-hidden="true"><circle cx="11" cy="11" r="7"/><path d="M20 20l-4-4"/></svg><input aria-label="Buscar projeto" placeholder="Buscar projeto" style="flex:1;min-width:0;border:0;background:transparent;font:inherit;font-size:13px;color:#191816;outline:none"></label>
      </div>
      <div style="overflow-x:auto">
        <table style="width:100%;min-width:860px;border-collapse:collapse;font-size:13px">
          <thead><tr class="pr-mono" style="text-align:left;font-size:10px;letter-spacing:.06em;color:#736E65"><th style="padding:12px 0;font-weight:400">PROJETO</th><th style="padding:12px 8px;font-weight:400">ESTADO</th><th style="padding:12px 8px;font-weight:400;text-align:right">EMPRESAS</th><th style="padding:12px 8px;font-weight:400;width:180px">E-MAILS QUALIFICADOS</th><th style="padding:12px 8px;font-weight:400">DATA</th><th style="padding:12px 0"></th></tr></thead>
          <tbody>
            <sc-for list="{{projects}}" as="p" hint-placeholder-count="5">
              <tr class="pr-row" style="border-top:1px solid rgba(25,24,22,.10);animation-delay:{{p.delay}}">
                <td style="padding:14px 0"><div style="font:400 21px/1.1 'Instrument Serif',serif">{{p.title}}</div><div style="font-size:12px;color:#57534C;margin-top:3px">{{p.place}}</div></td>
                <td style="padding:14px 8px"><span style="display:inline-flex;align-items:center;gap:7px;font-size:13px"><span style="width:7px;height:7px;border-radius:{{p.shape}};background:{{p.c}}"></span>{{p.state}}</span></td>
                <td class="pr-mono" style="padding:14px 8px;text-align:right">{{p.leads}}</td>
                <td style="padding:14px 8px"><div style="display:flex;align-items:center;gap:10px"><div style="flex:1;height:4px;background:rgba(25,24,22,.08)"><div class="pr-fill" style="height:100%;width:{{p.q}};background:#2F5D50;animation-delay:{{p.delay}}"></div></div><span class="pr-mono" style="font-size:11px;color:#57534C;width:30px">{{p.q}}</span></div></td>
                <td style="padding:14px 8px;color:#57534C">{{p.date}}</td>
                <td style="padding:14px 0;text-align:right;white-space:nowrap"><span class="pr-act"><button style="height:32px;padding:0 12px;border-radius:6px;border:1px solid rgba(25,24,22,.16);background:#FFFFFF;color:#191816;font:500 12px Geist,sans-serif">Exportar</button> </span><button style="height:32px;padding:0 12px;border-radius:6px;border:0;background:{{p.ctaBg}};color:{{p.ctaFg}};font:500 12px Geist,sans-serif">{{p.cta}}</button></td>
              </tr>
            </sc-for>
          </tbody>
        </table>
      </div>
    </section>
  </main>
</div>
</x-dc>
<script type="text/x-dc" data-dc-script data-props='{"$preview":{"width":1440,"height":940}}'>
class Component extends DCLogic {
  renderVals() {
    const st = {
      done: { state: 'Concluído', c: '#2F5D50', shape: '50%', cta: 'Abrir', ctaBg: 'rgba(25,24,22,.06)', ctaFg: '#191816' },
      pause: { state: 'Pausado', c: '#A8741A', shape: '1px', cta: 'Retomar', ctaBg: '#191816', ctaFg: '#F5F3EE' },
      fail: { state: 'Falhou', c: '#C8381F', shape: '1px', cta: 'Ver log', ctaBg: 'rgba(25,24,22,.06)', ctaFg: '#191816' }
    };
    const rows = [
      ['done', 'Clínicas odontológicas', 'Florianópolis, SC', '1.284', '71%', '28 nov'],
      ['pause', 'Academias e crossfit', 'Porto Alegre, RS', '356', '42%', '26 nov'],
      ['done', 'Imobiliárias', 'Brasília, DF · 12 regiões', '2.031', '63%', '21 nov'],
      ['fail', 'Restaurantes japoneses', 'São Paulo, SP', '88', '12%', '19 nov'],
      ['done', 'Escritórios de contabilidade', 'Belo Horizonte, MG', '944', '58%', '14 nov']
    ];
    return { projects: rows.map((r, i) => Object.assign({}, st[r[0]], { title: r[1], place: r[2], leads: r[3], q: r[4], date: r[5], delay: (i * 60) + 'ms' })) };
  }
}
</script>
</body>
</html>
````
