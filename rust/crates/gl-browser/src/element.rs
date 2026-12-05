//! Um elemento achado por um localizador. Vive no registro da página: some se a página navegar.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::tab::Tab;
use crate::{Error, Result};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    #[serde(rename = "w")]
    pub width: f64,
    #[serde(rename = "h")]
    pub height: f64,
}

impl Rect {
    pub fn center(&self) -> (f64, f64) {
        (self.x + self.width / 2.0, self.y + self.height / 2.0)
    }
}

#[derive(Clone)]
pub struct Element {
    tab: Tab,
    id: u64,
}

impl Element {
    pub(crate) fn new(tab: Tab, id: u64) -> Self {
        Self { tab, id }
    }

    fn me(&self) -> String {
        format!("window.__gl.reg[{}]", self.id)
    }

    async fn on_me(&self, body: &str) -> Result<Value> {
        let me = self.me();
        let v = self
            .tab
            .eval_gl(&format!("(() => {{ const el = {me}; if (!el || !el.isConnected) return {{ gone: true }}; return {{ v: ({body}) }}; }})()"))
            .await?;
        if v.get("gone").is_some() {
            return Err(Error::NotFound("o elemento saiu da página".into()));
        }
        Ok(v.get("v").cloned().unwrap_or(Value::Null))
    }

    /// Texto visível, com espaços normalizados.
    pub async fn text(&self) -> Result<String> {
        Ok(self
            .on_me("window.__gl.text(el)")
            .await?
            .as_str()
            .unwrap_or_default()
            .to_string())
    }

    pub async fn attr(&self, name: &str) -> Result<Option<String>> {
        let name = serde_json::to_string(name).unwrap_or_default();
        Ok(self
            .on_me(&format!("el.getAttribute({name})"))
            .await?
            .as_str()
            .map(str::to_string))
    }

    pub async fn html(&self) -> Result<String> {
        Ok(self
            .on_me("el.outerHTML")
            .await?
            .as_str()
            .unwrap_or_default()
            .to_string())
    }

    /// Posição na janela (rola até o elemento antes de medir).
    pub async fn rect(&self) -> Result<Rect> {
        let v = self
            .on_me("(el.scrollIntoView({block:'center', inline:'center'}), window.__gl.info(el))")
            .await?;
        serde_json::from_value(v).map_err(|e| Error::Script(e.to_string()))
    }

    /// Clique de mouse real no centro do elemento; se ele não tem tamanho, usa `el.click()`.
    pub async fn click(&self) -> Result<()> {
        let r = self.rect().await?;
        if r.width > 0.0 && r.height > 0.0 {
            let (x, y) = r.center();
            self.tab.click_at(x, y).await
        } else {
            self.on_me("el.click()").await.map(|_| ())
        }
    }

    /// Foca e digita (o texto entra como se viesse do teclado).
    pub async fn input(&self, text: &str) -> Result<()> {
        self.on_me("el.focus()").await?;
        self.tab.type_text(text).await
    }

    /// Rola um painel (lista de resultados) até o fim, com a roda do mouse e, por garantia, `scrollTop`.
    pub async fn scroll_to_bottom(&self) -> Result<()> {
        let r = self.rect().await?;
        if r.width > 20.0 && r.height > 20.0 {
            let (x, y) = r.center();
            self.tab.wheel(x, y, 0.0, 640.0).await?;
        }
        self.on_me("(el.scrollTop = el.scrollHeight, el.scrollTop)")
            .await
            .map(|_| ())
    }

    /// Elementos dentro deste.
    pub async fn find_all(&self, locator: &str) -> Result<Vec<Element>> {
        self.tab.find_from(Some(self.id), locator).await
    }

    pub async fn find(&self, locator: &str) -> Result<Option<Element>> {
        Ok(self.find_all(locator).await?.into_iter().next())
    }
}
