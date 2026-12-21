//! Opciones de render: escape automático, modo estricto y reloj.

use jiff::Timestamp;

/// Escape automático de los valores impresos (`autoescape` de Twig).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum Autoescape {
    /// Estrategia `html` (valor por defecto de los builders y de las fachadas
    /// `See` y `Api`): `& < > " '` se escriben como `&amp;`, `&lt;`, `&gt;`,
    /// `&quot;` y `&#039;`. Los valores con `|raw` (dentro de `CDATA`) no se
    /// escapan.
    #[default]
    Html,
    /// `autoescape => false`. Los valores se insertan tal cual: un `&` o `<`
    /// produce XML mal formado, igual que en la referencia. Solo para textos
    /// que ya llegan escapados; las fachadas lo usan únicamente si se pide
    /// de forma explícita.
    Disabled,
}

/// Opciones de render.
///
/// `Default` reproduce `new InvoiceBuilder()` sin opciones: escape `html`,
/// `strict_variables` desactivado y reloj del sistema.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[non_exhaustive]
pub struct RenderOptions {
    /// Escape automático de los valores.
    pub autoescape: Autoescape,
    /// `strict_variables` de Twig: leer un atributo de un objeto nulo es un
    /// error en lugar de una cadena vacía.
    pub strict_variables: bool,
    /// Instante que se usa cuando una fecha impresa es nula. El filtro `date`
    /// de Twig imprime la hora actual en ese caso; `None` usa el reloj del
    /// sistema.
    pub now: Option<Timestamp>,
}

impl RenderOptions {
    /// Opciones de las fachadas `See` y `Api` del crate `cpeforge`: escape
    /// `html`, `strict_variables` desactivado y reloj del sistema (hoy
    /// coinciden con [`RenderOptions::default`]).
    ///
    /// En `cpeforge-xml` 0.7.0 y anteriores este preset desactivaba el escape. Para
    /// recuperar ese comportamiento, fijar `Autoescape::Disabled` con
    /// [`RenderOptions::with_autoescape`] o con las opciones de la fachada.
    #[must_use]
    pub fn cpeforge() -> Self {
        Self {
            autoescape: Autoescape::Html,
            ..Self::default()
        }
    }

    /// Opciones de las pruebas de referencia: `strict_variables` y sin escape.
    #[must_use]
    pub fn strict() -> Self {
        Self {
            autoescape: Autoescape::Disabled,
            strict_variables: true,
            now: None,
        }
    }

    /// Fija el escape automático.
    #[must_use]
    pub fn with_autoescape(mut self, autoescape: Autoescape) -> Self {
        self.autoescape = autoescape;
        self
    }

    /// Activa o desactiva `strict_variables`.
    #[must_use]
    pub fn with_strict_variables(mut self, strict: bool) -> Self {
        self.strict_variables = strict;
        self
    }

    /// Fija el instante de las fechas nulas (reloj inyectable).
    #[must_use]
    pub fn with_now(mut self, now: Timestamp) -> Self {
        self.now = Some(now);
        self
    }

    pub(crate) fn current_time(&self) -> Timestamp {
        self.now.unwrap_or_else(Timestamp::now)
    }
}
