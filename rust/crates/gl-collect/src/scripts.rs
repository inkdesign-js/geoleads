//! Scripts e listas que preparam a aba para o Maps (vindos do BrowserHost do app atual).

/// Fecha sozinho o convite de login do Maps e o banner de consentimento, sem tocar em modais
/// legítimos (Compartilhar, Horários). Roda antes dos scripts da página.
pub const MAPS_GUARD: &str = r#"(function () {
  if (window.__geoLeadsMapsGuard) return;
  window.__geoLeadsMapsGuard = true;
  try {
    var host = (location && location.hostname || '').toLowerCase();
    if (!/(^|\.)google\./.test(host)) return;
  } catch (e) { return; }

  var LOGIN_RE = /fa[çc]a login|fazer login|sign in|inicie a sess|aproveitar o google maps ao m[aá]ximo|get the most out of google maps|conta do google/i;
  var DISMISS_RE = /^(dispensar|dismiss|cancelar|cancel|agora n[ãa]o|not now|n[ãa]o,?\s*obrigad[oa]|no thanks|fechar|close|talvez mais tarde|maybe later|pular|skip|descartar)$/i;
  var STRICT_DISMISS_RE = /^(dispensar|dismiss|agora n[ãa]o|not now|n[ãa]o,?\s*obrigad[oa]|no thanks|talvez mais tarde|maybe later)$/i;
  var SIGNIN_BTN_RE = /^(fazer login|fa[çc]a login|sign in|iniciar sess[ãa]o|entrar)$/i;
  var CONSENT_BTN_RE = /^(aceitar tudo|accept all|concordo|i agree|tout accepter|aceptar todo|alle akzeptieren|accetta tutto)$/i;

  function containerNotHidden(el) {
    if (!el) return false;
    try {
      var st = getComputedStyle(el);
      return !!(st && st.display !== 'none' && st.visibility !== 'hidden' && parseFloat(st.opacity) !== 0);
    } catch (e) { return false; }
  }

  function buttonVisible(el) {
    if (!containerNotHidden(el)) return false;
    try {
      var r = el.getBoundingClientRect();
      return r.width > 10 && r.height > 10;
    } catch (e) { return false; }
  }

  function clickSafe(btn, isLogin) {
    try {
      btn.click();
      if (isLogin) window.__geoLeadsLoginDismissedCount = (window.__geoLeadsLoginDismissedCount || 0) + 1;
      return true;
    } catch (e) { return false; }
  }

  function sweep() {
    try {
      var h = (location && location.hostname || '').toLowerCase();
      if (h.indexOf('consent.google.') >= 0) {
        var cBtns = Array.from(document.querySelectorAll("form[action*='consent.google.'] button, button"));
        for (var i = 0; i < cBtns.length; i++) {
          var cb = cBtns[i];
          if (!buttonVisible(cb)) continue;
          var label = (cb.innerText || cb.getAttribute('aria-label') || '').trim();
          if (CONSENT_BTN_RE.test(label)) { clickSafe(cb, false); return; }
        }
        return;
      }
      var dialogs = Array.from(document.querySelectorAll("[role='dialog'], [aria-modal='true']"));
      for (var d = 0; d < dialogs.length; d++) {
        var dlg = dialogs[d];
        if (!containerNotHidden(dlg)) continue;
        var text = (dlg.innerText || '').trim();
        if (!text || !LOGIN_RE.test(text)) continue;
        var btns = Array.from(dlg.querySelectorAll("button, [role='button']")).filter(buttonVisible);
        if (!btns.length) continue;
        var dismiss = btns.find(function (b) {
          var t = (b.innerText || '').trim();
          var a = (b.getAttribute('aria-label') || '').trim();
          return DISMISS_RE.test(t) || DISMISS_RE.test(a);
        });
        if (!dismiss && /aproveitar o google maps ao m[aá]ximo|get the most out of google maps/i.test(text)) {
          dismiss = btns.find(function (b) {
            var t = (b.innerText || b.getAttribute('aria-label') || '').trim();
            return t.length > 0 && !SIGNIN_BTN_RE.test(t);
          });
        }
        if (dismiss && clickSafe(dismiss, true)) return;
      }
      var allBtns = Array.from(document.querySelectorAll("button, [role='button']"));
      for (var j = 0; j < allBtns.length; j++) {
        var b = allBtns[j];
        if (!buttonVisible(b)) continue;
        var bt = (b.innerText || '').trim();
        var ba = (b.getAttribute('aria-label') || '').trim();
        if (!STRICT_DISMISS_RE.test(bt) && !STRICT_DISMISS_RE.test(ba)) continue;
        var p = b.parentElement;
        for (var depth = 0; p && depth < 8; depth++, p = p.parentElement) {
          if (LOGIN_RE.test(p.innerText || '')) {
            clickSafe(b, true);
            return;
          }
        }
      }
    } catch (e) { }
  }

  var scheduled = false;
  function schedule() {
    if (scheduled) return;
    scheduled = true;
    setTimeout(function () { scheduled = false; sweep(); }, 80);
  }

  function arm() {
    sweep();
    if (!document.documentElement) return;
    try {
      var obs = new MutationObserver(schedule);
      obs.observe(document.documentElement, { childList: true, subtree: true, attributes: true, attributeFilter: ['style', 'class', 'aria-hidden'] });
    } catch (e) { }
    try {
      setInterval(sweep, 400);
    } catch (e) { }
  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', arm, { once: true });
  } else {
    arm();
  }
})();"#;

/// Anúncios, rastreadores e vídeos: nada disso traz dado e tudo gasta banda e memória.
pub const BLOCKED_URLS: &[&str] = &[
    "*doubleclick.net*",
    "*google-analytics.com*",
    "*googletagmanager.com*",
    "*googlesyndication.com*",
    "*googleadservices.com*",
    "*play.google.com/log*",
    "*connect.facebook.net/*/fbevents.js*",
    "*.mp4",
    "*.webm",
    "*.avi",
];

/// Bloqueios extras quando as fotos estão desligadas: os ladrilhos do mapa e o Street View.
pub const BLOCKED_URLS_NO_IMAGES: &[&str] = &[
    "*maps.googleapis.com/maps/vt*",
    "*khms*.googleapis.com*",
    "*streetviewpixels-pa.googleapis.com*",
];

/// Respostas do Maps que trazem dados: ficha, lista, avaliações e fotos.
pub const LISTEN_TARGETS: &[&str] = &[
    "/maps/preview/place",
    "tbm=map",
    "listugcposts",
    "listentitiesreviews",
    "listentitiesphotos",
];
