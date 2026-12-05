# Configurações e paleta de comandos

Artboard `Configuracoes.dc.html` do canvas [GeoLeads Pro — Redesign](https://claude.ai/artifact/7XfSxyB6gfLVS5Gb94GbvM), 1440×900 px.
O canvas é a fonte da verdade visual: em caso de dúvida, abra o link.

## Textos da tela

- Configurações e paleta
- Aparência
- Perfis
- Coleta de dados
- Busca no mapa
- Filtros
- Avaliações
- Fotos
- Avançado
- Integrações
- Configurações
- 2 alterações
- Salvar
- Coleta de dados
- Vale para as próximas coletas.
- Coletar e-mail e redes sociais
- Visita o site de cada empresa e procura a página de contato.
- Páginas do site por empresa
- Mais páginas encontram mais e-mails, mas demoram mais.
- −
- 5
- +
- Consultar CNPJ na Receita
- Completa razão social e situação cadastral.
- Regra de contatos
- Quais empresas entram no projeto.
- Todas
- Completas primeiro
- Só completas
- Limite total de empresas
- A coleta termina ao atingir este número.
- Completar com OpenStreetMap
- Preenche endereço e coordenadas que faltarem.
- PALETA DE COMANDOS · CTRL K
- expor
- AÇÕES
- Expor tar projeto atual
- Enter
- Expor tar só e-mails qualificados
- PROJETOS
- Clínicas odontológicas Florianópolis
- ↑↓ navegar
- Enter executar
- Esc fechar
- AVISOS
- Exportação concluída
- 641 leads em odonto-floripa.xlsx
- Abrir pasta
- Coleta pausada
- Retome em Projetos quando quiser.
- Retomar

## Código original da artboard

Inclui os dados de exemplo e a lógica (bloco `script`). Para ver, salve como `.html`: ele depende do runtime do canvas, então a referência visual continua sendo o link.

````html
<!doctype html>
<html lang="pt-BR">
<head>
<meta charset="utf-8">
<title>Configurações e paleta</title>
<script src="./support.js"></script>
</head>
<body>
<x-dc>
<helmet>
<link href="https://fonts.googleapis.com/css2?family=Instrument+Serif:ital@0;1&amp;family=Geist:wght@400;500;600&amp;family=Geist+Mono:wght@400;500&amp;display=swap" rel="stylesheet">
<style>
body{margin:0}
a{color:#C8381F}a:hover{color:#9E2B17}
@keyframes cf-rise{from{opacity:0;transform:translateY(-10px)}to{opacity:1;transform:none}}
@keyframes cf-slide{from{opacity:0;transform:translateX(24px)}to{opacity:1;transform:none}}
@keyframes cf-caret{0%,100%{opacity:1}50%{opacity:0}}
.cf-rise{animation:cf-rise .4s ease both}
.cf-slide{animation:cf-slide .5s cubic-bezier(.2,.8,.2,1) both}
.cf-caret{animation:cf-caret 1s steps(1) infinite}
.cf-mono{font-family:'Geist Mono',monospace}
.cf-row{display:grid;grid-template-columns:minmax(0,1fr) auto;gap:24px;align-items:center;padding:16px 0;border-bottom:1px solid rgba(25,24,22,.10)}
.cf-sw{width:36px;height:20px;border-radius:999px;position:relative;flex:0 0 auto}
</style>
</helmet>
<div style="width:1440px;height:900px;box-sizing:border-box;background:#F5F3EE;color:#191816;font-family:Geist,system-ui,sans-serif;display:flex">

  <div style="width:940px;box-sizing:border-box;padding:40px 48px;display:grid;grid-template-columns:190px minmax(0,1fr);gap:44px">
    <nav aria-label="Seções" style="display:flex;flex-direction:column;gap:2px;font-size:14px;padding-top:86px">
      <a href="#" style="color:#57534C;text-decoration:none;padding:6px 0">Aparência</a>
      <a href="#" style="color:#57534C;text-decoration:none;padding:6px 0">Perfis</a>
      <a href="#" style="color:#191816;text-decoration:none;padding:6px 0;font-weight:500;display:flex;align-items:center;gap:8px"><span style="width:14px;height:1.5px;background:#C8381F"></span>Coleta de dados</a>
      <a href="#" style="color:#57534C;text-decoration:none;padding:6px 0">Busca no mapa</a>
      <a href="#" style="color:#57534C;text-decoration:none;padding:6px 0">Filtros</a>
      <a href="#" style="color:#57534C;text-decoration:none;padding:6px 0">Avaliações</a>
      <a href="#" style="color:#57534C;text-decoration:none;padding:6px 0">Fotos</a>
      <a href="#" style="color:#57534C;text-decoration:none;padding:6px 0">Avançado</a>
      <a href="#" style="color:#57534C;text-decoration:none;padding:6px 0">Integrações</a>
    </nav>
    <main style="display:flex;flex-direction:column">
      <div style="display:flex;align-items:flex-end;gap:12px;padding-bottom:20px">
        <h1 style="margin:0;font:400 52px/1 'Instrument Serif',serif;letter-spacing:-.02em">Configurações</h1>
        <div style="flex:1"></div>
        <span style="font-size:12px;color:#A8741A;display:flex;align-items:center;gap:6px"><span style="width:6px;height:6px;border-radius:50%;background:#A8741A"></span>2 alterações</span>
        <button style="height:36px;padding:0 14px;border-radius:6px;border:0;background:#191816;color:#F5F3EE;font:500 13px Geist,sans-serif">Salvar</button>
      </div>
      <h2 style="margin:0;padding:18px 0 4px;border-top:1px solid #191816;font:400 28px 'Instrument Serif',serif">Coleta de dados</h2>
      <p style="margin:0 0 6px;font-size:13px;color:#57534C">Vale para as próximas coletas.</p>
      <div class="cf-row"><div><div style="font-size:14px;font-weight:500">Coletar e-mail e redes sociais</div><div style="font-size:12px;color:#57534C;margin-top:3px">Visita o site de cada empresa e procura a página de contato.</div></div><span class="cf-sw" role="switch" aria-checked="true" aria-label="Coletar e-mail e redes sociais" style="background:#191816"><span style="position:absolute;right:2px;top:2px;width:16px;height:16px;border-radius:50%;background:#F5F3EE"></span></span></div>
      <div class="cf-row"><div><div style="font-size:14px;font-weight:500">Páginas do site por empresa</div><div style="font-size:12px;color:#57534C;margin-top:3px">Mais páginas encontram mais e-mails, mas demoram mais.</div></div><div style="display:flex;align-items:center;border:1px solid rgba(25,24,22,.16);border-radius:6px;background:#FFFFFF"><button aria-label="Menos" style="width:32px;height:32px;border:0;background:transparent;color:#57534C">−</button><span class="cf-mono" style="width:28px;text-align:center;font-size:13px">5</span><button aria-label="Mais" style="width:32px;height:32px;border:0;background:transparent;color:#57534C">+</button></div></div>
      <div class="cf-row"><div><div style="font-size:14px;font-weight:500">Consultar CNPJ na Receita</div><div style="font-size:12px;color:#57534C;margin-top:3px">Completa razão social e situação cadastral.</div></div><span class="cf-sw" role="switch" aria-checked="true" aria-label="Consultar CNPJ" style="background:#191816"><span style="position:absolute;right:2px;top:2px;width:16px;height:16px;border-radius:50%;background:#F5F3EE"></span></span></div>
      <div class="cf-row"><div><div style="font-size:14px;font-weight:500">Regra de contatos</div><div style="font-size:12px;color:#57534C;margin-top:3px">Quais empresas entram no projeto.</div></div><div role="radiogroup" aria-label="Regra de contatos" style="display:flex;font-size:12px;border:1px solid rgba(25,24,22,.16);border-radius:6px;overflow:hidden;background:#FFFFFF"><button role="radio" aria-checked="false" style="height:32px;padding:0 10px;border:0;background:transparent;color:#57534C;font:inherit">Todas</button><button role="radio" aria-checked="true" style="height:32px;padding:0 10px;border:0;background:#191816;color:#F5F3EE;font:inherit">Completas primeiro</button><button role="radio" aria-checked="false" style="height:32px;padding:0 10px;border:0;background:transparent;color:#57534C;font:inherit">Só completas</button></div></div>
      <div class="cf-row"><div><div style="font-size:14px;font-weight:500">Limite total de empresas</div><div style="font-size:12px;color:#57534C;margin-top:3px">A coleta termina ao atingir este número.</div></div><input aria-label="Limite total de empresas" value="10.000" class="cf-mono" style="width:96px;height:32px;padding:0 10px;text-align:right;border-radius:6px;border:1px solid rgba(25,24,22,.16);background:#FFFFFF;font-size:13px;color:#191816"></div>
      <div class="cf-row" style="border-bottom:0"><div><div style="font-size:14px;font-weight:500">Completar com OpenStreetMap</div><div style="font-size:12px;color:#57534C;margin-top:3px">Preenche endereço e coordenadas que faltarem.</div></div><span class="cf-sw" role="switch" aria-checked="false" aria-label="Completar com OpenStreetMap" style="background:rgba(25,24,22,.18)"><span style="position:absolute;left:2px;top:2px;width:16px;height:16px;border-radius:50%;background:#FFFFFF"></span></span></div>
    </main>
  </div>

  <aside style="flex:1;position:relative;background:#2A2824;padding:40px 36px;display:flex;flex-direction:column;gap:24px;overflow:hidden">
    <span class="cf-mono" style="font-size:11px;letter-spacing:.06em;color:#B8B2A7">PALETA DE COMANDOS · CTRL K</span>
    <section role="dialog" aria-label="Paleta de comandos" class="cf-rise" style="background:#FBFAF7;border-radius:8px;box-shadow:0 30px 60px -20px rgba(0,0,0,.6);overflow:hidden">
      <div style="display:flex;align-items:center;gap:10px;padding:16px 18px;border-bottom:1px solid rgba(25,24,22,.10)"><svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="#191816" stroke-width="1.75" aria-hidden="true"><circle cx="11" cy="11" r="7"/><path d="M20 20l-4-4"/></svg><span style="font-size:16px">expor<span class="cf-caret" style="display:inline-block;width:1.5px;height:18px;background:#C8381F;vertical-align:-3px"></span></span></div>
      <div style="padding:8px">
        <div class="cf-mono" style="font-size:10px;letter-spacing:.06em;color:#736E65;padding:8px 10px 4px">AÇÕES</div>
        <div style="display:flex;align-items:center;gap:10px;padding:10px;border-radius:5px;background:#191816;color:#F5F3EE;font-size:14px"><svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" aria-hidden="true"><path d="M12 3v12M7 10l5 5 5-5M4 21h16"/></svg><span><b style="font-weight:600">Expor</b>tar projeto atual</span><span class="cf-mono" style="margin-left:auto;font-size:11px;color:#B8B2A7">Enter</span></div>
        <div style="display:flex;align-items:center;gap:10px;padding:10px;font-size:14px"><svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="#57534C" stroke-width="1.5" aria-hidden="true"><path d="M12 3v12M7 10l5 5 5-5M4 21h16"/></svg><span><b style="font-weight:600">Expor</b>tar só e-mails qualificados</span></div>
        <div class="cf-mono" style="font-size:10px;letter-spacing:.06em;color:#736E65;padding:12px 10px 4px">PROJETOS</div>
        <div style="display:flex;align-items:center;gap:10px;padding:10px;font-size:14px"><span style="width:7px;height:7px;border-radius:50%;background:#2F5D50"></span>Clínicas odontológicas<span style="margin-left:auto;font-size:12px;color:#736E65">Florianópolis</span></div>
      </div>
      <div class="cf-mono" style="display:flex;gap:14px;padding:10px 18px;border-top:1px solid rgba(25,24,22,.10);font-size:11px;color:#736E65"><span>↑↓ navegar</span><span>Enter executar</span><span>Esc fechar</span></div>
    </section>

    <span class="cf-mono" style="font-size:11px;letter-spacing:.06em;color:#B8B2A7;margin-top:8px">AVISOS</span>
    <div role="status" class="cf-slide" style="display:flex;align-items:flex-start;gap:12px;padding:14px 16px;border-radius:8px;background:#FBFAF7;box-shadow:0 16px 30px -14px rgba(0,0,0,.6)">
      <span style="width:8px;height:8px;margin-top:6px;border-radius:50%;background:#2F5D50;flex:0 0 auto"></span>
      <div style="flex:1"><div style="font-size:14px;font-weight:500">Exportação concluída</div><div style="font-size:12px;color:#57534C;margin-top:2px">641 leads em odonto-floripa.xlsx</div></div>
      <a href="#" style="font-size:13px;white-space:nowrap">Abrir pasta</a>
    </div>
    <div role="status" class="cf-slide" style="animation-delay:.15s;display:flex;align-items:flex-start;gap:12px;padding:14px 16px;border-radius:8px;background:#FBFAF7;box-shadow:0 16px 30px -14px rgba(0,0,0,.6)">
      <span style="width:8px;height:8px;margin-top:6px;background:#A8741A;flex:0 0 auto"></span>
      <div style="flex:1"><div style="font-size:14px;font-weight:500">Coleta pausada</div><div style="font-size:12px;color:#57534C;margin-top:2px">Retome em Projetos quando quiser.</div></div>
      <a href="#" style="font-size:13px;white-space:nowrap">Retomar</a>
    </div>
  </aside>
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
