//! Resúmenes diarios.

use crate::document::join_parts;
use crate::model::company::Company;
use crate::model::sale::RelatedDocument;
use crate::time::{format_ymd, to_peru_time};
use crate::{CoreError, Decimal, Document, Zoned};

/// Resumen diario de boletas y notas (RC).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(default, rename_all = "camelCase", deny_unknown_fields)
)]
pub struct Summary {
    /// Correlativo del resumen.
    pub correlativo: Option<String>,
    /// Fecha de generación de los comprobantes.
    #[cfg_attr(feature = "serde", serde(with = "crate::serde_util::zoned_option"))]
    pub fec_generacion: Option<Zoned>,
    /// Fecha del resumen; determina el identificador en hora de Perú.
    #[cfg_attr(feature = "serde", serde(with = "crate::serde_util::zoned_option"))]
    pub fec_resumen: Option<Zoned>,
    /// Moneda; por defecto `PEN`.
    pub moneda: Option<String>,
    /// Emisor.
    pub company: Option<Company>,
    /// Comprobantes resumidos, en orden.
    pub details: Option<Vec<SummaryDetail>>,
}

impl Default for Summary {
    fn default() -> Self {
        Self {
            correlativo: None,
            fec_generacion: None,
            fec_resumen: None,
            moneda: Some("PEN".to_owned()),
            company: None,
            details: None,
        }
    }
}

/// Comprobante incluido en un resumen diario.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(default, rename_all = "camelCase", deny_unknown_fields)
)]
pub struct SummaryDetail {
    /// Tipo de comprobante.
    pub tipo_doc: Option<String>,
    /// Serie y número.
    pub serie_nro: Option<String>,
    /// Tipo de documento del cliente.
    pub cliente_tipo: Option<String>,
    /// Número de documento del cliente.
    pub cliente_nro: Option<String>,
    /// Nombre o razón social del adquirente (campo 10.3 del resumen, an..250,
    /// opcional desde 2027). Vacío o `None` no se escribe; si se informa debe
    /// tener entre 3 y 250 caracteres, sin tabulaciones ni saltos de línea
    /// (ERR-2022).
    pub cliente_nombre: Option<String>,
    /// Documento de referencia (notas).
    pub doc_referencia: Option<RelatedDocument>,
    /// Percepción.
    pub percepcion: Option<SummaryPerception>,
    /// Estado del ítem (catálogo 19).
    pub estado: Option<String>,
    /// Importe total.
    #[cfg_attr(feature = "serde", serde(with = "crate::serde_util::decimal_option"))]
    pub total: Option<Decimal>,
    /// Porcentaje de IGV.
    #[cfg_attr(feature = "serde", serde(with = "crate::serde_util::decimal_option"))]
    pub porcentaje_igv: Option<Decimal>,
    /// Operaciones gravadas.
    #[cfg_attr(feature = "serde", serde(with = "crate::serde_util::decimal_option"))]
    pub mto_oper_gravadas: Option<Decimal>,
    /// Operaciones inafectas.
    #[cfg_attr(feature = "serde", serde(with = "crate::serde_util::decimal_option"))]
    pub mto_oper_inafectas: Option<Decimal>,
    /// Operaciones exoneradas.
    #[cfg_attr(feature = "serde", serde(with = "crate::serde_util::decimal_option"))]
    pub mto_oper_exoneradas: Option<Decimal>,
    /// Operaciones de exportación.
    #[cfg_attr(feature = "serde", serde(with = "crate::serde_util::decimal_option"))]
    pub mto_oper_exportacion: Option<Decimal>,
    /// Operaciones gratuitas sin desagregar: `InstructionID` 05 del catálogo 11.
    ///
    /// SUNAT da de baja el código 05 desde el 01/01/2027. Desde esa fecha se
    /// informan las gratuitas desagregadas en [`Self::gratuitas`] y este campo
    /// queda para resúmenes anteriores.
    #[cfg_attr(feature = "serde", serde(with = "crate::serde_util::decimal_option"))]
    pub mto_oper_gratuitas: Option<Decimal>,
    /// Operaciones gratuitas desagregadas (catálogo 11: 06 a 09) e IGV
    /// gratuito (tributo 9996). Tiene prioridad sobre los campos planos
    /// `mto_oper_gratuitas_*` y `mto_igv_gratuitas`, que se mantienen por
    /// compatibilidad y no se serializan si no tienen valor.
    pub gratuitas: Option<SummaryGratuitas>,
    /// Operaciones gratuitas gravadas: `InstructionID` 06 del catálogo 11.
    /// Forma plana de [`SummaryGratuitas::mto_gravadas`].
    #[cfg_attr(
        feature = "serde",
        serde(
            with = "crate::serde_util::decimal_option",
            skip_serializing_if = "Option::is_none"
        )
    )]
    pub mto_oper_gratuitas_gravadas: Option<Decimal>,
    /// Operaciones gratuitas exoneradas: `InstructionID` 07 del catálogo 11.
    /// Forma plana de [`SummaryGratuitas::mto_exoneradas`].
    #[cfg_attr(
        feature = "serde",
        serde(
            with = "crate::serde_util::decimal_option",
            skip_serializing_if = "Option::is_none"
        )
    )]
    pub mto_oper_gratuitas_exoneradas: Option<Decimal>,
    /// Operaciones gratuitas inafectas: `InstructionID` 08 del catálogo 11.
    /// Forma plana de [`SummaryGratuitas::mto_inafectas`].
    #[cfg_attr(
        feature = "serde",
        serde(
            with = "crate::serde_util::decimal_option",
            skip_serializing_if = "Option::is_none"
        )
    )]
    pub mto_oper_gratuitas_inafectas: Option<Decimal>,
    /// Operaciones gratuitas de exportación: `InstructionID` 09 del catálogo 11.
    /// Forma plana de [`SummaryGratuitas::mto_exportacion`].
    #[cfg_attr(
        feature = "serde",
        serde(
            with = "crate::serde_util::decimal_option",
            skip_serializing_if = "Option::is_none"
        )
    )]
    pub mto_oper_gratuitas_exportacion: Option<Decimal>,
    /// IGV de las operaciones gratuitas gravadas (tributo 9996 «GRA»):
    /// gratuitas gravadas × `porcentaje_igv`. Forma plana de
    /// [`SummaryGratuitas::mto_igv`].
    #[cfg_attr(feature = "serde", serde(rename = "mtoIGVGratuitas"))]
    #[cfg_attr(
        feature = "serde",
        serde(
            with = "crate::serde_util::decimal_option",
            skip_serializing_if = "Option::is_none"
        )
    )]
    pub mto_igv_gratuitas: Option<Decimal>,
    /// Otros cargos.
    #[cfg_attr(feature = "serde", serde(with = "crate::serde_util::decimal_option"))]
    pub mto_otros_cargos: Option<Decimal>,
    /// IGV.
    #[cfg_attr(feature = "serde", serde(rename = "mtoIGV"))]
    #[cfg_attr(feature = "serde", serde(with = "crate::serde_util::decimal_option"))]
    pub mto_igv: Option<Decimal>,
    /// IVAP.
    #[cfg_attr(feature = "serde", serde(with = "crate::serde_util::decimal_option"))]
    pub mto_ivap: Option<Decimal>,
    /// ISC.
    #[cfg_attr(feature = "serde", serde(rename = "mtoISC"))]
    #[cfg_attr(feature = "serde", serde(with = "crate::serde_util::decimal_option"))]
    pub mto_isc: Option<Decimal>,
    /// Otros tributos.
    #[cfg_attr(feature = "serde", serde(with = "crate::serde_util::decimal_option"))]
    pub mto_otros_tributos: Option<Decimal>,
    /// ICBPER.
    #[cfg_attr(feature = "serde", serde(with = "crate::serde_util::decimal_option"))]
    pub mto_icbper: Option<Decimal>,
}

/// Operaciones gratuitas de un ítem del resumen, desagregadas por tipo
/// (catálogo 11) desde el 01/01/2027.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(default, rename_all = "camelCase", deny_unknown_fields)
)]
pub struct SummaryGratuitas {
    /// Gratuitas gravadas: `InstructionID` 06.
    #[cfg_attr(feature = "serde", serde(with = "crate::serde_util::decimal_option"))]
    pub mto_gravadas: Option<Decimal>,
    /// Gratuitas exoneradas: `InstructionID` 07.
    #[cfg_attr(feature = "serde", serde(with = "crate::serde_util::decimal_option"))]
    pub mto_exoneradas: Option<Decimal>,
    /// Gratuitas inafectas: `InstructionID` 08.
    #[cfg_attr(feature = "serde", serde(with = "crate::serde_util::decimal_option"))]
    pub mto_inafectas: Option<Decimal>,
    /// Gratuitas de exportación: `InstructionID` 09.
    #[cfg_attr(feature = "serde", serde(with = "crate::serde_util::decimal_option"))]
    pub mto_exportacion: Option<Decimal>,
    /// IGV de las gratuitas gravadas (tributo 9996 «GRA»).
    #[cfg_attr(feature = "serde", serde(with = "crate::serde_util::decimal_option"))]
    pub mto_igv: Option<Decimal>,
}

/// Percepción de un ítem del resumen.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(default, rename_all = "camelCase", deny_unknown_fields)
)]
pub struct SummaryPerception {
    /// Régimen de percepción.
    pub cod_reg: Option<String>,
    /// Tasa.
    #[cfg_attr(feature = "serde", serde(with = "crate::serde_util::decimal_option"))]
    pub tasa: Option<Decimal>,
    /// Base imponible.
    #[cfg_attr(feature = "serde", serde(with = "crate::serde_util::decimal_option"))]
    pub mto_base: Option<Decimal>,
    /// Monto de la percepción.
    #[cfg_attr(feature = "serde", serde(with = "crate::serde_util::decimal_option"))]
    pub mto: Option<Decimal>,
    /// Monto total incluida la percepción.
    #[cfg_attr(feature = "serde", serde(with = "crate::serde_util::decimal_option"))]
    pub mto_total: Option<Decimal>,
}

impl Summary {
    /// Identificador `RC-AAAAMMDD-CORRELATIVO`, con la fecha de `fecResumen`
    /// convertida a la hora de Perú (`getXmlId()`).
    ///
    /// # Errors
    ///
    /// [`CoreError::MissingField`] sin `fecResumen`; [`CoreError::TimeZone`]
    /// si la zona de Perú no está disponible.
    pub fn xml_id(&self) -> Result<String, CoreError> {
        let date = self
            .fec_resumen
            .as_ref()
            .ok_or(CoreError::missing("Summary", "fecResumen"))?;
        let date = format_ymd(to_peru_time(date)?.date());
        Ok(join_parts(&[
            Some("RC"),
            Some(&date),
            self.correlativo.as_deref(),
        ]))
    }
}

/// Incumplimiento de un ítem del resumen diario frente a las reglas de
/// validación SUNAT vigentes desde el 01/01/2027.
///
/// Son comprobaciones puras sobre el modelo: no consultan la tasa vigente del
/// emisor (18 % general o 15 % del régimen MYPE de restaurantes y hoteles),
/// que el llamador debe contrastar con `porcentaje_igv` (ERR-3504).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum SummaryRuleIssue {
    /// Informa `mto_oper_gratuitas` (`InstructionID` 05), código que SUNAT
    /// da de baja en el catálogo 11.
    FreeOperationsCode05,
    /// Mezcla el código 05 con los códigos desagregados 06 a 09.
    MixedFreeOperations,
    /// Falta la tasa del tributo 1000 o 9996 (ERR-2992).
    MissingIgvPercent,
    /// El IGV no es (gravadas + ISC) × tasa con tolerancia de ±1 (OBS-4019).
    IgvMismatch {
        /// IGV calculado, redondeado a dos decimales.
        expected: Decimal,
        /// IGV informado.
        actual: Decimal,
    },
    /// El IGV gratuito no es gratuitas gravadas × tasa con tolerancia de ±1
    /// (OBS-4019).
    FreeIgvMismatch {
        /// IGV gratuito calculado, redondeado a dos decimales.
        expected: Decimal,
        /// IGV gratuito informado.
        actual: Decimal,
    },
    /// El nombre del adquirente no tiene entre 3 y 250 caracteres, es solo
    /// espacios o contiene tabulaciones o saltos de línea (ERR-2022).
    InvalidCustomerName,
}

impl SummaryRuleIssue {
    /// Código de la regla SUNAT, o `CAT11-05` para el código de catálogo dado
    /// de baja.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::FreeOperationsCode05 | Self::MixedFreeOperations => "CAT11-05",
            Self::MissingIgvPercent => "2992",
            Self::IgvMismatch { .. } | Self::FreeIgvMismatch { .. } => "4019",
            Self::InvalidCustomerName => "2022",
        }
    }
}

impl std::fmt::Display for SummaryRuleIssue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::FreeOperationsCode05 => f.write_str(
                "las operaciones gratuitas se informan desagregadas (códigos 06 a 09); el código 05 ya no es válido",
            ),
            Self::MixedFreeOperations => f.write_str(
                "no se puede informar el código 05 junto con los códigos desagregados 06 a 09",
            ),
            Self::MissingIgvPercent => f.write_str("falta la tasa del IGV (cbc:Percent)"),
            Self::IgvMismatch { expected, actual } => write!(
                f,
                "el IGV {actual} no corresponde a (gravadas + ISC) × tasa = {expected} (tolerancia ±1)"
            ),
            Self::FreeIgvMismatch { expected, actual } => write!(
                f,
                "el IGV gratuito {actual} no corresponde a gratuitas gravadas × tasa = {expected} (tolerancia ±1)"
            ),
            Self::InvalidCustomerName => f.write_str(
                "el nombre del adquirente debe tener entre 3 y 250 caracteres, sin tabulaciones ni saltos de línea",
            ),
        }
    }
}

/// Nombre del adquirente que SUNAT acepta en el resumen (ERR-2022): entre 3 y
/// 250 caracteres, no solo espacios y sin tabulaciones ni saltos de línea.
#[must_use]
pub fn is_valid_customer_name(name: &str) -> bool {
    let chars = name.chars().count();
    (3..=250).contains(&chars)
        && !name.trim().is_empty()
        && !name.chars().any(|c| matches!(c, '\t' | '\n' | '\r'))
}

fn non_zero(value: Option<Decimal>) -> bool {
    value.is_some_and(|v| !v.is_zero())
}

/// El cálculo `base × tasa` redondeado si `actual` se aparta de él en más de 1.
fn outside_tolerance(base: Decimal, percent: Decimal, actual: Decimal) -> Option<Decimal> {
    let expected = (base * percent / Decimal::ONE_HUNDRED)
        .round_dp_with_strategy(2, rust_decimal::RoundingStrategy::MidpointAwayFromZero);
    ((expected - actual).abs() > Decimal::ONE).then_some(expected)
}

impl SummaryDetail {
    /// `true` si la plantilla escribe el bloque de IGV gratuito (tributo
    /// 9996): hay IGV gratuito distinto de cero. Unas gratuitas gravadas sin
    /// IGV no escriben el bloque; [`Self::sunat_2027_issues`] lo informa.
    #[must_use]
    pub fn has_free_igv(&self) -> bool {
        non_zero(self.free_operations().mto_igv)
    }

    /// Gratuitas desagregadas que escribe la plantilla: [`Self::gratuitas`] si
    /// viene; si no, los campos planos.
    #[must_use]
    pub fn free_operations(&self) -> SummaryGratuitas {
        self.gratuitas.clone().unwrap_or(SummaryGratuitas {
            mto_gravadas: self.mto_oper_gratuitas_gravadas,
            mto_exoneradas: self.mto_oper_gratuitas_exoneradas,
            mto_inafectas: self.mto_oper_gratuitas_inafectas,
            mto_exportacion: self.mto_oper_gratuitas_exportacion,
            mto_igv: self.mto_igv_gratuitas,
        })
    }

    /// Nombre del adquirente que la plantilla escribe: el informado si no está
    /// vacío.
    #[must_use]
    pub fn customer_name(&self) -> Option<&str> {
        self.cliente_nombre
            .as_deref()
            .filter(|name| !name.is_empty())
    }

    /// Reglas SUNAT del resumen diario vigentes desde el 01/01/2027 que el
    /// ítem incumple, en orden: nombre del adquirente (ERR-2022), catálogo 11,
    /// tasa (ERR-2992) e importes (OBS-4019). Vacío si el ítem cumple.
    #[must_use]
    pub fn sunat_2027_issues(&self) -> Vec<SummaryRuleIssue> {
        let mut issues = Vec::new();
        if self
            .customer_name()
            .is_some_and(|name| !is_valid_customer_name(name))
        {
            issues.push(SummaryRuleIssue::InvalidCustomerName);
        }
        let free = self.free_operations();
        let split = [
            free.mto_gravadas,
            free.mto_exoneradas,
            free.mto_inafectas,
            free.mto_exportacion,
        ]
        .into_iter()
        .any(non_zero);
        if non_zero(self.mto_oper_gratuitas) {
            issues.push(if split {
                SummaryRuleIssue::MixedFreeOperations
            } else {
                SummaryRuleIssue::FreeOperationsCode05
            });
        }
        // Sin IVAP la plantilla siempre escribe el bloque del IGV (1000).
        let igv_block = !non_zero(self.mto_ivap);
        // El IGV gratuito se contrasta también si hay gratuitas gravadas sin
        // él: SUNAT espera gravadas × tasa (4019).
        let free_block = non_zero(free.mto_igv) || non_zero(free.mto_gravadas);
        let Some(percent) = self.porcentaje_igv else {
            if igv_block || free_block {
                issues.push(SummaryRuleIssue::MissingIgvPercent);
            }
            return issues;
        };
        if igv_block {
            let base =
                self.mto_oper_gravadas.unwrap_or_default() + self.mto_isc.unwrap_or_default();
            let actual = self.mto_igv.unwrap_or_default();
            if let Some(expected) = outside_tolerance(base, percent, actual) {
                issues.push(SummaryRuleIssue::IgvMismatch { expected, actual });
            }
        }
        if free_block {
            let base = free.mto_gravadas.unwrap_or_default();
            let actual = free.mto_igv.unwrap_or_default();
            if let Some(expected) = outside_tolerance(base, percent, actual) {
                issues.push(SummaryRuleIssue::FreeIgvMismatch { expected, actual });
            }
        }
        issues
    }
}

impl Summary {
    /// Incumplimientos de [`SummaryDetail::sunat_2027_issues`] por ítem,
    /// con el índice del ítem (desde 0) en `details`.
    #[must_use]
    pub fn sunat_2027_issues(&self) -> Vec<(usize, SummaryRuleIssue)> {
        self.details
            .iter()
            .flatten()
            .enumerate()
            .flat_map(|(index, detail)| {
                detail
                    .sunat_2027_issues()
                    .into_iter()
                    .map(move |issue| (index, issue))
            })
            .collect()
    }
}

impl Document for Summary {
    /// `RUC-RC-AAAAMMDD-CORRELATIVO`. Se comprueba el emisor antes que la
    /// fecha, en el mismo orden en que la referencia evalúa la expresión.
    fn name(&self) -> Result<String, CoreError> {
        let company = self
            .company
            .as_ref()
            .ok_or(CoreError::missing("Summary", "company"))?;
        let ruc = company.ruc.as_deref().unwrap_or_default();
        Ok(format!("{ruc}-{}", self.xml_id()?))
    }
}
