# Coleta ao vivo

Artboard `Coleta.dc.html` do canvas [GeoLeads Pro — Redesign](https://claude.ai/artifact/7XfSxyB6gfLVS5Gb94GbvM), 1440×1240 px.
O canvas é a fonte da verdade visual: em caso de dúvida, abra o link.

## Textos da tela

- Coleta ao vivo
- GeoLeads
- Pro
- {{it.n}}
- {{it.b}}
- {{it.n}}
- Recolher menu
- Ctrl B
- COLETA Nº 25
- ·
- Em andamento há 14 min
- Cancelar
- Pausar
- Procurando barbearia, pet shop
- em Curitiba · Batel · Água Verde
- .
- Idioma Português (Brasil)
- Processos 4
- Navegador Chrome, dentro do app
- Editar busca
- Estúdio ao vivo
- 3 navegadores na tela · 1 etapa sem navegador
- Mosaico
- Foco
- Lista
- 1 google.com/maps/search/barbearia+batel
- Buscando
- {{r.n}}
- ★ {{r.s}} · {{r.c}}
- 2 google.com/maps/place/Dom+Barber+Club
- Lendo detalhes
- Dom Barber Club
- ★ 4,8 · 231 avaliações · Barbearia
- R. Cel. Dulcídio, 1180
- (41) 99812-4410
- site…
- CAMPOS LIDOS
- 3 navalhadeouro.com.br/contato
- E-mail encontrado
- Navalha de Ouro
- Fale com a gente
- contato@exemplo.com.br
- capturado
- @navalhadeouro
- facebook
- 4 sem janela · requisições HTTP
- Segundo plano
- {{l.t}}
- {{l.k}}
- {{l.m}}
- 186
- consultas de CNPJ e MX nesta coleta
- 68 %
- lendo detalhes
- das empresas
- 0
- 25
- 50
- 75
- 100
- Ritmo
- 42 / min
- Tempo restante
- ≈ 6 min
- Na fila
- 118
- {{k.label}}
- {{k.v}}
- AO TERMINAR
- ✓
- Verificar e-mails
- ✓
- Enviar leads para o Funil
- Notificar no celular
- Leads desta coleta
- 412 · ATUALIZA SOZINHO
- Todos Completos 231 Sem e-mail 181
- {{r.t}}
- {{r.name}}
- {{r.cat}} · {{r.area}}
- ★ {{r.rate}}
- {{r.phone}}
- {{r.email}}
- Linha do tempo
- Log completo
- {{e.t}}
- {{e.m}}
- {{e.s}}

## Código original da artboard

Inclui os dados de exemplo e a lógica (bloco `script`). Para ver, salve como `.html`: ele depende do runtime do canvas, então a referência visual continua sendo o link.

````html
<!doctype html>
<html lang="pt-BR">
<head>
<meta charset="utf-8">
<title>Coleta ao vivo</title>
<script src="./support.js"></script>
</head>
<body>
<x-dc>
<helmet>
<link href="https://fonts.googleapis.com/css2?family=Instrument+Serif:ital@0;1&amp;family=Geist:wght@400;500;600&amp;family=Geist+Mono:wght@400;500&amp;display=swap" rel="stylesheet">
<style>
body{margin:0;background:#F5F3EE}
a{color:#C8381F}a:hover{color:#9E2B17}
@keyframes co-fill{from{transform:scaleX(0)}to{transform:scaleX(1)}}@keyframes co-tick{0%,100%{opacity:1}50%{opacity:.25}}
@keyframes co-scroll{0%,15%{transform:translateY(0)}45%,60%{transform:translateY(-58px)}90%,100%{transform:translateY(-116px)}}
@keyframes co-cursor{0%,100%{transform:translate(40px,30px)}30%{transform:translate(120px,60px)}55%{transform:translate(90px,110px)}80%{transform:translate(160px,80px)}}
@keyframes co-scan{0%{top:12%}100%{top:88%}}@keyframes co-found{0%,40%{box-shadow:0 0 0 0 rgba(200,56,31,0)}60%,100%{box-shadow:0 0 0 2px #C8381F}}@keyframes co-log{to{transform:translateY(-50%)}}
@keyframes sb-spin{to{transform:rotate(360deg)}}@keyframes sb-bob{0%,100%{transform:translateY(0)}50%{transform:translateY(-3px)}}@keyframes sb-pulse{0%,100%{transform:scale(1)}50%{transform:scale(1.18)}}@keyframes sb-swing{0%,100%{transform:rotate(0)}50%{transform:rotate(-16deg)}}
.co-fill{transform-origin:left;animation:co-fill .6s ease-out both}.co-tick{animation:co-tick 1.2s ease-in-out infinite}.co-scroll{animation:co-scroll 6s cubic-bezier(.6,0,.3,1) infinite}.co-cursor{animation:co-cursor 7s ease-in-out infinite}.co-scan{animation:co-scan 2.8s ease-in-out infinite alternate}.co-found{animation:co-found 3s ease infinite alternate}.co-log{animation:co-log 9s linear infinite}
.sb{transition:flex-basis .35s cubic-bezier(.3,.7,.2,1),width .35s cubic-bezier(.3,.7,.2,1)}.sb svg{transform-origin:center;transform-box:fill-box}
.sb-c .a-spin,.sb-it:hover .a-spin{animation:sb-spin 3.5s linear infinite}.sb-c .a-bob,.sb-it:hover .a-bob{animation:sb-bob 1.4s ease-in-out infinite}.sb-c .a-pulse,.sb-it:hover .a-pulse{animation:sb-pulse 1.6s ease-in-out infinite}.sb-c .a-swing,.sb-it:hover .a-swing{animation:sb-swing 1.8s ease-in-out infinite}
.sb-it{position:relative;display:flex;align-items:center;gap:12px;height:38px;padding:0 11px;border-radius:6px;color:#57534C;font-size:14px;text-decoration:none;white-space:nowrap}.sb-it:hover{background:rgba(25,24,22,.05);color:#191816}
.sb-tip{position:absolute;left:58px;padding:4px 8px;border-radius:4px;background:#191816;color:#F5F3EE;font-size:12px;opacity:0;pointer-events:none;transition:opacity .15s;z-index:5}.sb-it:hover .sb-tip{opacity:1}
.co-mono{font-family:'Geist Mono',monospace}
.co-win{display:flex;flex-direction:column;height:236px;border-radius:6px;overflow:hidden;background:#FFFFFF;border:1px solid rgba(25,24,22,.14);box-shadow:0 1px 2px rgba(25,24,22,.06)}
.co-bar{display:flex;align-items:center;gap:8px;height:30px;padding:0 10px;background:#EFECE5;border-bottom:1px solid rgba(25,24,22,.10);font-size:11px}.co-url{flex:1;min-width:0;height:20px;padding:0 8px;border-radius:4px;background:#FFFFFF;display:flex;align-items:center;font-family:'Geist Mono',monospace;font-size:10px;color:#57534C;white-space:nowrap;overflow:hidden}.co-ln{height:6px;border-radius:2px;background:rgba(25,24,22,.12)}
.co-ic{width:30px;height:30px;border-radius:5px;border:1px solid rgba(25,24,22,.14);background:#FFFFFF;color:#191816;display:inline-flex;align-items:center;justify-content:center;cursor:pointer}
</style>
</helmet>
<div style="min-height:1240px;width:100%;box-sizing:border-box;background:#F5F3EE;color:#191816;font-family:Geist,system-ui,sans-serif;display:flex;flex-wrap:wrap">

  <nav aria-label="Navegação principal" class="sb {{sbCls}}" style="flex:0 0 {{sbW}};width:{{sbW}};box-sizing:border-box;padding:20px 12px;background:#EFECE5;border-right:1px solid rgba(25,24,22,.08);display:flex;flex-direction:column;gap:3px;overflow:visible">
    <div style="display:flex;align-items:center;gap:8px;height:36px;padding:0 9px;margin-bottom:18px">
      <svg width="24" height="24" viewBox="0 0 64 64" fill="none" style="flex:0 0 auto" aria-hidden="true"><path d="M32 5C20.5 5 12 13.8 12 24.8 12 39.5 32 59 32 59s20-19.5 20-34.2C52 13.8 43.5 5 32 5z" stroke="#191816" stroke-width="4"/><circle cx="32" cy="25" r="7" fill="#C8381F"/></svg>
      <sc-if value="{{expanded}}" hint-placeholder-val="{{ true }}"><span style="font:600 17px Geist,sans-serif;letter-spacing:-.04em">GeoLeads</span><span style="font:400 italic 17px 'Instrument Serif',serif;color:#C8381F">Pro</span></sc-if>
    </div>
    <sc-for list="{{nav}}" as="it" hint-placeholder-count="7">
      <a class="sb-it" href="#" aria-label="{{it.n}}" style="background:{{it.bg}};color:{{it.fg}};box-shadow:{{it.sh}}">
        <svg class="{{it.a}}" style="flex:0 0 auto;animation-delay:{{it.d}}" width="19" height="19" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round" aria-hidden="true"><path d="{{it.p}}"/></svg>
        <sc-if value="{{expanded}}" hint-placeholder-val="{{ true }}"><span style="flex:1">{{it.n}}</span><span class="co-mono" style="font-size:11px;color:{{it.bc}}">{{it.b}}</span></sc-if>
        <sc-if value="{{collapsed}}" hint-placeholder-val="{{ false }}"><span class="sb-tip">{{it.n}}</span><sc-if value="{{it.live}}" hint-placeholder-val="{{ false }}"><span class="co-tick" style="position:absolute;right:7px;top:8px;width:6px;height:6px;border-radius:50%;background:#C8381F"></span></sc-if></sc-if>
      </a>
    </sc-for>
    <div style="flex:1;min-height:30px"></div>
    <button onClick="{{toggle}}" aria-label="{{toggleLabel}}" style="display:flex;align-items:center;gap:10px;height:38px;padding:0 10px;border:1px solid rgba(25,24,22,.12);border-radius:6px;background:transparent;color:#57534C;font:inherit;font-size:13px;cursor:pointer;white-space:nowrap">
      <svg style="flex:0 0 auto;transform:{{chev}};transition:transform .35s" width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" aria-hidden="true"><path d="M4 4h16v16H4zM9 4v16M15 10l-2 2 2 2"/></svg>
      <sc-if value="{{expanded}}" hint-placeholder-val="{{ true }}"><span>Recolher menu</span><span class="co-mono" style="margin-left:auto;font-size:11px">Ctrl B</span></sc-if>
    </button>
  </nav>

  <main style="flex:999 1 600px;min-width:0;box-sizing:border-box;padding:28px 36px 36px;display:flex;flex-direction:column;gap:24px">
    <div style="display:flex;align-items:center;gap:12px;font-size:13px;color:#57534C;flex-wrap:wrap">
      <span class="co-mono" style="font-size:11px;letter-spacing:.06em">COLETA Nº 25</span><span>·</span><span style="display:flex;align-items:center;gap:6px;color:#191816"><span class="co-tick" style="width:6px;height:6px;border-radius:50%;background:#C8381F"></span>Em andamento há 14 min</span>
      <div style="flex:1"></div>
      <button style="height:36px;padding:0 14px;border-radius:6px;border:1px solid rgba(25,24,22,.16);background:transparent;color:#57534C;font:500 13px Geist,sans-serif;cursor:pointer">Cancelar</button>
      <button style="height:36px;padding:0 16px;border-radius:6px;border:0;background:#191816;color:#F5F3EE;font:500 13px Geist,sans-serif;display:flex;align-items:center;gap:8px;cursor:pointer"><svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" aria-hidden="true"><path d="M7 4v16M17 4v16"/></svg>Pausar</button>
    </div>

    <section aria-label="Busca" style="display:flex;flex-direction:column;gap:12px">
      <p style="margin:0;font:400 40px/1.15 'Instrument Serif',serif;letter-spacing:-.015em">Procurando <span style="border-bottom:1.5px solid #191816"><i>barbearia, pet shop</i></span> em <span style="border-bottom:1.5px solid #191816"><i>Curitiba · Batel · Água Verde</i></span>.</p>
      <div style="display:flex;gap:22px;font-size:13px;color:#57534C;flex-wrap:wrap"><span>Idioma <b style="color:#191816;font-weight:500">Português (Brasil)</b></span><span>Processos <b class="co-mono" style="color:#191816;font-weight:500">4</b></span><span>Navegador <b style="color:#191816;font-weight:500">Chrome, dentro do app</b></span><a href="#" style="margin-left:auto">Editar busca</a></div>
    </section>

    <div style="display:flex;gap:28px;flex-wrap:wrap;align-items:flex-start">
      <section aria-label="Estúdio ao vivo" style="flex:999 1 560px;min-width:0;display:flex;flex-direction:column;gap:12px">
        <div style="display:flex;align-items:baseline;gap:14px;flex-wrap:wrap">
          <h2 style="margin:0;font:400 26px 'Instrument Serif',serif">Estúdio ao vivo</h2>
          <span style="font-size:12px;color:#57534C">3 navegadores na tela · 1 etapa sem navegador</span>
          <div style="flex:1"></div>
          <div role="radiogroup" aria-label="Modo do estúdio" style="display:flex;font-size:12px;border:1px solid rgba(25,24,22,.16);border-radius:6px;overflow:hidden;background:#FFFFFF"><button role="radio" aria-checked="true" style="height:30px;padding:0 10px;border:0;background:#191816;color:#F5F3EE;font:inherit">Mosaico</button><button role="radio" aria-checked="false" style="height:30px;padding:0 10px;border:0;background:transparent;color:#57534C;font:inherit">Foco</button><button role="radio" aria-checked="false" style="height:30px;padding:0 10px;border:0;background:transparent;color:#57534C;font:inherit">Lista</button></div>
        </div>
        <div style="display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:12px">
          <div class="co-win" style="border-color:#191816;box-shadow:0 0 0 1px #191816">
            <div class="co-bar"><b style="font-weight:600">1</b><span class="co-url">google.com/maps/search/barbearia+batel</span><span style="display:flex;align-items:center;gap:5px;color:#C8381F"><span class="co-tick" style="width:6px;height:6px;border-radius:50%;background:#C8381F"></span>Buscando</span></div>
            <div style="flex:1;display:flex;min-height:0;position:relative">
              <div style="width:40%;overflow:hidden;border-right:1px solid rgba(25,24,22,.08)"><div class="co-scroll" style="display:flex;flex-direction:column"><sc-for list="{{results}}" as="r" hint-placeholder-count="6"><div style="height:58px;box-sizing:border-box;padding:9px 10px;border-bottom:1px solid rgba(25,24,22,.06);display:flex;flex-direction:column;gap:5px;background:{{r.bg}}"><span style="font-size:11px;font-weight:600;white-space:nowrap;overflow:hidden;text-overflow:ellipsis">{{r.n}}</span><span style="font-size:10px;color:#A8741A">★ {{r.s}} <span style="color:#736E65">· {{r.c}}</span></span><div class="co-ln" style="width:70%"></div></div></sc-for></div></div>
              <div style="flex:1;position:relative;background:#ECE8DF;overflow:hidden"><svg width="100%" height="100%" viewBox="0 0 240 206" preserveAspectRatio="xMidYMid slice" fill="none" aria-hidden="true"><path d="M0 130L240 90M90 0L120 206" stroke="#fff" stroke-width="7"/><path d="M0 50L240 70M190 0L170 206M0 180L240 170" stroke="#fff" stroke-width="3"/><g fill="#191816"><circle cx="60" cy="100" r="4"/><circle cx="140" cy="60" r="4"/><circle cx="160" cy="140" r="4"/><circle cx="200" cy="100" r="4"/></g><circle cx="108" cy="118" r="5.5" fill="#C8381F"/></svg><svg class="co-cursor" style="position:absolute;left:0;top:0" width="14" height="18" viewBox="0 0 14 18" aria-hidden="true"><path d="M1 1l11 9-5 1 3 6-2 1-3-6-4 3z" fill="#191816" stroke="#fff" stroke-width="1"/></svg></div>
            </div>
          </div>
          <div class="co-win">
            <div class="co-bar"><b style="font-weight:600">2</b><span class="co-url">google.com/maps/place/Dom+Barber+Club</span><span style="color:#2F5D50">Lendo detalhes</span></div>
            <div style="flex:1;display:flex;min-height:0">
              <div style="width:52%;padding:12px;display:flex;flex-direction:column;gap:8px;border-right:1px solid rgba(25,24,22,.08)"><div style="height:58px;border-radius:4px;background:#D8D2C6;overflow:hidden"><svg width="100%" height="100%" viewBox="0 0 120 58" preserveAspectRatio="none" aria-hidden="true"><path d="M0 58L35 25 60 45 85 15 120 50V58z" fill="#C4BCAE"/></svg></div><span style="font-size:13px;font-weight:600">Dom Barber Club</span><span style="font-size:10px;color:#A8741A">★ 4,8 <span style="color:#736E65">· 231 avaliações · Barbearia</span></span><div style="display:flex;flex-direction:column;gap:5px"><div style="display:flex;align-items:center;gap:6px;font-size:10px"><span style="width:10px;height:10px;border-radius:50%;background:#2F5D50"></span>R. Cel. Dulcídio, 1180</div><div style="display:flex;align-items:center;gap:6px;font-size:10px"><span style="width:10px;height:10px;border-radius:50%;background:#2F5D50"></span>(41) 99812-4410</div><div style="display:flex;align-items:center;gap:6px;font-size:10px;color:#736E65"><span style="width:10px;height:10px;border-radius:50%;border:1px solid rgba(25,24,22,.3);box-sizing:border-box"></span>site…</div></div></div>
              <div style="flex:1;padding:12px;display:flex;flex-direction:column;gap:8px;position:relative;overflow:hidden"><span class="co-mono" style="font-size:9px;color:#736E65">CAMPOS LIDOS</span><div class="co-ln" style="width:90%"></div><div class="co-ln" style="width:70%"></div><div class="co-ln" style="width:80%"></div><div class="co-ln" style="width:55%"></div><div class="co-ln" style="width:75%"></div><div class="co-scan" style="position:absolute;left:0;right:0;height:1px;background:#C8381F"></div></div>
            </div>
          </div>
          <div class="co-win">
            <div class="co-bar"><b style="font-weight:600">3</b><span class="co-url">navalhadeouro.com.br/contato</span><span style="color:#2F5D50">E-mail encontrado</span></div>
            <div style="flex:1;padding:14px 16px;display:flex;flex-direction:column;gap:9px;min-height:0"><div style="display:flex;align-items:center;gap:10px"><span style="font:400 italic 18px 'Instrument Serif',serif">Navalha de Ouro</span><div style="flex:1"></div><div class="co-ln" style="width:30px"></div><div class="co-ln" style="width:30px"></div></div><span style="font:400 22px 'Instrument Serif',serif">Fale com a gente</span><div class="co-ln" style="width:85%"></div><div class="co-ln" style="width:60%"></div><div style="display:flex;align-items:center;gap:10px;margin-top:4px"><span class="co-found co-mono" style="padding:4px 8px;border-radius:3px;font-size:11px;background:#FBEDEA">contato@exemplo.com.br</span><span style="font-size:10px;color:#C8381F">capturado</span></div><div style="display:flex;gap:8px;font-size:10px;color:#57534C"><span style="padding:2px 6px;border:1px solid rgba(25,24,22,.15);border-radius:3px">@navalhadeouro</span><span style="padding:2px 6px;border:1px solid rgba(25,24,22,.15);border-radius:3px">facebook</span></div></div>
          </div>
          <div class="co-win" style="background:#191816;border-color:#191816">
            <div class="co-bar" style="background:#24221F;border-color:rgba(245,243,238,.08);color:#F5F3EE"><b style="font-weight:600">4</b><span class="co-url" style="background:#191816;color:#B8B2A7">sem janela · requisições HTTP</span><span style="color:#B8B2A7">Segundo plano</span></div>
            <div style="flex:1;display:flex;min-height:0"><div style="flex:1;padding:12px 14px;overflow:hidden"><div class="co-log co-mono" style="display:flex;flex-direction:column;gap:7px;font-size:10px;color:#B8B2A7"><sc-for list="{{logs}}" as="l" hint-placeholder-count="12"><div style="white-space:nowrap"><span style="color:#736E65">{{l.t}}</span> <span style="color:{{l.c}}">{{l.k}}</span> {{l.m}}</div></sc-for></div></div><div style="width:120px;padding:12px;border-left:1px solid rgba(245,243,238,.08);display:flex;flex-direction:column;justify-content:center;gap:8px;color:#F5F3EE"><span style="font:400 34px/1 'Instrument Serif',serif">186</span><span style="font-size:10px;color:#B8B2A7">consultas de CNPJ e MX nesta coleta</span></div></div>
          </div>
        </div>
      </section>

      <aside aria-label="Andamento" style="flex:1 1 280px;max-width:320px;display:flex;flex-direction:column;gap:20px">
        <div>
          <div style="display:flex;align-items:baseline;justify-content:space-between"><span style="font:400 80px/0.9 'Instrument Serif',serif;letter-spacing:-.03em">68<span style="font-size:40px">%</span></span><span style="font-size:12px;color:#57534C;text-align:right">lendo detalhes<br>das empresas</span></div>
          <div role="progressbar" aria-valuenow="68" aria-valuemin="0" aria-valuemax="100" style="margin-top:16px;display:flex;height:10px;border:1px solid #191816"><sc-for list="{{seg}}" as="s" hint-placeholder-count="10"><div style="flex:1;border-left:{{s.bl}};position:relative"><div class="co-fill" style="position:absolute;top:0;bottom:0;left:0;width:{{s.w}};background:{{s.bg}};animation-delay:{{s.d}}"></div></div></sc-for></div>
          <div class="co-mono" style="display:flex;justify-content:space-between;margin-top:5px;font-size:10px;color:#736E65"><span>0</span><span>25</span><span>50</span><span>75</span><span>100</span></div>
        </div>
        <dl style="margin:0;display:flex;flex-direction:column;font-size:13px">
          <div style="display:flex;justify-content:space-between;padding:9px 0;border-top:1px solid rgba(25,24,22,.12)"><dt style="color:#57534C">Ritmo</dt><dd class="co-mono" style="margin:0">42 / min</dd></div>
          <div style="display:flex;justify-content:space-between;padding:9px 0;border-top:1px solid rgba(25,24,22,.12)"><dt style="color:#57534C">Tempo restante</dt><dd class="co-mono" style="margin:0">≈ 6 min</dd></div>
          <div style="display:flex;justify-content:space-between;padding:9px 0;border-top:1px solid rgba(25,24,22,.12);border-bottom:1px solid rgba(25,24,22,.12)"><dt style="color:#57534C">Na fila</dt><dd class="co-mono" style="margin:0">118</dd></div>
        </dl>
        <div style="display:flex;flex-direction:column;gap:12px"><sc-for list="{{counts}}" as="k" hint-placeholder-count="4"><div style="display:grid;grid-template-columns:70px 1fr 48px;align-items:center;gap:12px;font-size:13px"><span style="color:#57534C">{{k.label}}</span><div style="height:4px;background:rgba(25,24,22,.08)"><div class="co-fill" style="height:100%;width:{{k.pct}};background:{{k.c}}"></div></div><span class="co-mono" style="text-align:right">{{k.v}}</span></div></sc-for></div>
        <div style="padding:14px;border:1px solid rgba(25,24,22,.12);border-radius:6px;background:#FBFAF7;display:flex;flex-direction:column;gap:8px">
          <span class="co-mono" style="font-size:10px;letter-spacing:.06em;color:#736E65">AO TERMINAR</span>
          <label style="display:flex;align-items:center;gap:8px;font-size:13px"><span style="width:14px;height:14px;border-radius:3px;background:#191816;color:#F5F3EE;font-size:9px;display:flex;align-items:center;justify-content:center">✓</span>Verificar e-mails</label>
          <label style="display:flex;align-items:center;gap:8px;font-size:13px"><span style="width:14px;height:14px;border-radius:3px;background:#191816;color:#F5F3EE;font-size:9px;display:flex;align-items:center;justify-content:center">✓</span>Enviar leads para o Funil</label>
          <label style="display:flex;align-items:center;gap:8px;font-size:13px;color:#57534C"><span style="width:14px;height:14px;border-radius:3px;border:1.5px solid rgba(25,24,22,.35);box-sizing:border-box"></span>Notificar no celular</label>
        </div>
      </aside>
    </div>

    <section aria-label="Leads e atividade" style="display:flex;gap:28px;flex-wrap:wrap;align-items:flex-start">
      <div style="flex:999 1 560px;min-width:0;display:flex;flex-direction:column">
        <div style="display:flex;align-items:baseline;gap:18px;padding-bottom:10px;border-bottom:1px solid #191816;flex-wrap:wrap">
          <h2 style="margin:0;font:400 26px 'Instrument Serif',serif">Leads desta coleta</h2>
          <span class="co-mono" style="font-size:11px;color:#57534C">412 · ATUALIZA SOZINHO</span>
          <div style="flex:1"></div>
          <a href="#" style="font-size:13px;color:#191816;text-decoration:none;font-weight:500">Todos</a><a href="#" style="font-size:13px;color:#57534C;text-decoration:none">Completos 231</a><a href="#" style="font-size:13px;color:#57534C;text-decoration:none">Sem e-mail 181</a>
        </div>
        <div style="overflow-x:auto">
          <table style="width:100%;min-width:720px;border-collapse:collapse;font-size:13px">
            <tbody>
              <sc-for list="{{rows}}" as="r" hint-placeholder-count="6">
                <tr style="border-bottom:1px solid rgba(25,24,22,.08)">
                  <td class="co-mono" style="padding:10px 0;width:48px;font-size:11px;color:#736E65">{{r.t}}</td>
                  <td style="padding:10px 8px"><div style="font-weight:500">{{r.name}}</div><div style="font-size:12px;color:#57534C">{{r.cat}} · {{r.area}}</div></td>
                  <td style="padding:10px 8px;white-space:nowrap">★ {{r.rate}}</td>
                  <td class="co-mono" style="padding:10px 8px;font-size:12px;color:#57534C;white-space:nowrap">{{r.phone}}</td>
                  <td style="padding:10px 8px"><span style="display:inline-flex;align-items:center;gap:6px;font-size:12px;color:{{r.ef}}"><span style="width:6px;height:6px;border-radius:50%;background:{{r.ec}}"></span>{{r.email}}</span></td>
                  <td style="padding:10px 0;text-align:right;white-space:nowrap"><span style="display:inline-flex;gap:6px"><button class="co-ic" aria-label="Abrir WhatsApp"><svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" aria-hidden="true"><path d="M4 20l1.3-4A8 8 0 1 1 8 18.7z"/></svg></button><button class="co-ic" aria-label="Copiar contato"><svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" aria-hidden="true"><path d="M8 8h13v13H8zM16 8V3H3v13h5"/></svg></button><button class="co-ic" aria-label="Enviar para o Funil"><svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" aria-hidden="true"><path d="M3 4h18l-7 8v7l-4 2v-9z"/></svg></button></span></td>
                </tr>
              </sc-for>
            </tbody>
          </table>
        </div>
      </div>
      <div style="flex:1 1 280px;max-width:320px;display:flex;flex-direction:column">
        <div style="display:flex;align-items:baseline;gap:10px;padding-bottom:10px;border-bottom:1px solid #191816"><h2 style="margin:0;font:400 26px 'Instrument Serif',serif">Linha do tempo</h2><div style="flex:1"></div><a href="#" style="font-size:13px">Log completo</a></div>
        <ol style="margin:0;padding:14px 0 0;list-style:none;display:flex;flex-direction:column">
          <sc-for list="{{events}}" as="e" hint-placeholder-count="6">
            <li style="display:grid;grid-template-columns:44px 14px 1fr;gap:10px;font-size:13px"><span class="co-mono" style="font-size:11px;color:#736E65;padding-top:1px">{{e.t}}</span><span style="display:flex;flex-direction:column;align-items:center"><span style="width:9px;height:9px;margin-top:4px;border-radius:{{e.r}};background:{{e.c}}"></span><span style="flex:1;width:1px;background:rgba(25,24,22,.15);min-height:22px"></span></span><span style="padding-bottom:14px"><span style="color:#191816">{{e.m}}</span><br><span style="font-size:12px;color:#57534C">{{e.s}}</span></span></li>
          </sc-for>
        </ol>
      </div>
    </section>
  </main>
</div>
</x-dc>
<script type="text/x-dc" data-dc-script data-props='{"$preview":{"width":1440,"height":1240}}'>
class Component extends DCLogic {
  constructor(p) { super(p); this.state = { collapsed: false }; }
  renderVals() {
    const c = this.state.collapsed;
    const items = [
      ['Coleta', 'M12 3a9 9 0 1 0 9 9M12 7a5 5 0 1 0 5 5M12 12l8-8', 'a-spin', '', true],
      ['Mapa de leads', 'M12 21s-7-6.5-7-11.5a7 7 0 0 1 14 0C19 14.5 12 21 12 21zM12 7.5v4', 'a-bob', '', false],
      ['Funil', 'M3 4h18l-7 8v7l-4 2v-9z', 'a-pulse', '38', false],
      ['Projetos', 'M3 6h7l2 2h9v11H3zM3 11h18', 'a-bob', '24', false],
      ['Automações', 'M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM12 7v5l3 2', 'a-swing', '3', false],
      ['Painel', 'M4 20V10M10 20V4M16 20v-7M22 20H2', 'a-pulse', '', false],
      ['Configurações', 'M4 7h9M17 7h3M4 17h3M11 17h9M15 5v4M9 15v4', 'a-swing', '', false]
    ];
    const seg = [];
    for (let i = 0; i < 10; i++) seg.push({ bl: i ? '1px solid ' + (i < 7 ? '#F5F3EE' : 'rgba(25,24,22,.25)') : '0', w: i < 6 ? '100%' : (i === 6 ? '80%' : '0%'), bg: i < 6 ? '#191816' : '#C8381F', d: (i * 120) + 'ms' });
    const lg = [['20:14:02', 'CNPJ', 'Navalha de Ouro · ativa', '#7FB5A4'], ['20:14:02', 'MX', 'petcenterav.com.br · aceita', '#7FB5A4'], ['20:14:03', 'DIR', 'TeleListas · 2 telefones', '#B8B2A7'], ['20:14:03', 'MX', 'gmail.com · aceita', '#7FB5A4'], ['20:14:04', 'CNPJ', 'Dom Barber · não encontrado', '#D9A441'], ['20:14:05', 'HTTP', 'patasecia.com.br/contato', '#B8B2A7']];
    return {
      collapsed: c, expanded: !c, sbCls: c ? 'sb-c' : '', sbW: c ? '68px' : '232px', chev: c ? 'scaleX(-1)' : 'none',
      toggleLabel: c ? 'Expandir menu' : 'Recolher menu',
      toggle: () => this.setState({ collapsed: !c }),
      nav: items.map((x, i) => ({ n: x[0], p: x[1], a: x[2], b: x[3], live: x[4], d: (i * 0.15) + 's', bg: i === 0 ? '#FFFFFF' : 'transparent', fg: i === 0 ? '#191816' : '#57534C', sh: i === 0 ? '0 1px 2px rgba(25,24,22,.08)' : 'none', bc: '#736E65' })),
      seg, logs: lg.concat(lg).map((x) => ({ t: x[0], k: x[1], m: x[2], c: x[3] })),
      results: [{ n: 'Barbearia Navalha de Ouro', s: '4,9', c: 'Batel', bg: 'transparent' }, { n: 'Dom Barber Club', s: '4,8', c: 'Centro', bg: '#FBEDEA' }, { n: 'Barbearia do Zé', s: '4,6', c: 'Batel', bg: 'transparent' }, { n: 'Old School Barber', s: '4,7', c: 'Batel', bg: 'transparent' }, { n: 'Barba Negra', s: '4,5', c: 'Bigorrilho', bg: 'transparent' }, { n: 'Corte Fino', s: '4,4', c: 'Batel', bg: 'transparent' }],
      counts: [{ label: 'Leads', v: '412', pct: '68%', c: '#191816' }, { label: 'Telefone', v: '94%', pct: '94%', c: '#2F5D50' }, { label: 'Site', v: '77%', pct: '77%', c: '#3D5A80' }, { label: 'E-mail', v: '56%', pct: '56%', c: '#C8381F' }],
      rows: [
        { t: '20:14', name: 'Barbearia Navalha de Ouro', cat: 'Barbearia', area: 'Batel', rate: '4,9', phone: '(41) 3022-1180', email: 'contato@exemplo.com.br', ec: '#2F5D50', ef: '#191816' },
        { t: '20:14', name: 'Pet Center Água Verde', cat: 'Pet shop', area: 'Água Verde', rate: '4,7', phone: '(41) 3343-0921', email: 'ola@exemplo.com.br', ec: '#2F5D50', ef: '#191816' },
        { t: '20:13', name: 'Dom Barber Club', cat: 'Barbearia', area: 'Centro', rate: '4,8', phone: '(41) 99812-4410', email: 'procurando no site…', ec: '#A8741A', ef: '#57534C' },
        { t: '20:13', name: 'Patas & Cia Banho e Tosa', cat: 'Pet shop', area: 'Batel', rate: '4,6', phone: '(41) 3029-7733', email: 'agenda@exemplo.com.br', ec: '#2F5D50', ef: '#191816' },
        { t: '20:12', name: 'Old School Barber', cat: 'Barbearia', area: 'Batel', rate: '4,7', phone: '(41) 3018-5521', email: 'sem e-mail', ec: 'rgba(25,24,22,.25)', ef: '#57534C' },
        { t: '20:12', name: 'Mundo Pet Bigorrilho', cat: 'Pet shop', area: 'Bigorrilho', rate: '4,5', phone: '(41) 3335-6610', email: 'mundopet@exemplo.com.br', ec: '#A8741A', ef: '#191816' }
      ],
      events: [
        { t: '20:14', m: '400 leads alcançados', s: 'Ritmo estável em 42/min', c: '#191816', r: '50%' },
        { t: '20:11', m: 'Água Verde concluído', s: '138 empresas · 2º de 3 locais', c: '#2F5D50', r: '50%' },
        { t: '20:06', m: 'Captcha resolvido no processo 3', s: 'Retomado sem perder dados', c: '#A8741A', r: '1px' },
        { t: '20:02', m: 'Batel concluído', s: '164 empresas', c: '#2F5D50', r: '50%' },
        { t: '19:58', m: 'Coleta iniciada', s: '4 processos · Chrome dentro do app', c: '#191816', r: '50%' }
      ]
    };
  }
}
</script>
</body>
</html>
````
