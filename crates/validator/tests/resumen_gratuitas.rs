//! Gratuitas del resumen diario: las agrupadas (`SummaryGratuitas`) y las
//! planas de `SummaryDetail`, que se escriben en el XML cuando no vienen las
//! agrupadas, no admiten importes negativos.

#![allow(
    clippy::unwrap_used,
    reason = "pruebas: un fallo debe abortar la prueba"
)]

use cpeforge_core::Decimal;
use cpeforge_core::model::summary::{SummaryDetail, SummaryGratuitas};
use cpeforge_validator::{Validator, Violation};

fn d(value: i64, scale: u32) -> Option<Decimal> {
    Some(Decimal::new(value, scale))
}

fn detail() -> SummaryDetail {
    SummaryDetail {
        tipo_doc: Some("03".to_owned()),
        serie_nro: Some("B001-1".to_owned()),
        estado: Some("1".to_owned()),
        total: d(0, 0),
        ..SummaryDetail::default()
    }
}

fn negative_paths(detail: &SummaryDetail) -> Vec<String> {
    let mut validator = Validator::new();
    validator.set_version(Some("2.1"));
    validator
        .validate_model(detail)
        .unwrap()
        .into_iter()
        .filter(|v: &Violation| {
            v.parameters.get("{{ compared_value }}").map(String::as_str) == Some("0")
        })
        .map(|v| v.path)
        .collect()
}

#[test]
fn gratuitas_planas_negativas_se_informan_con_su_ruta() {
    let flat = SummaryDetail {
        mto_oper_gratuitas_gravadas: d(-5, 0),
        mto_oper_gratuitas_exportacion: d(10, 0),
        mto_igv_gratuitas: d(-90, 2),
        ..detail()
    };
    assert_eq!(
        negative_paths(&flat),
        ["mtoOperGratuitasGravadas", "mtoIGVGratuitas"]
    );
}

#[test]
fn con_gratuitas_agrupadas_solo_se_validan_las_agrupadas() {
    let grouped = SummaryDetail {
        mto_oper_gratuitas_gravadas: d(-5, 0),
        gratuitas: Some(SummaryGratuitas {
            mto_inafectas: d(-1, 0),
            mto_igv: d(0, 0),
            ..SummaryGratuitas::default()
        }),
        ..detail()
    };
    assert_eq!(negative_paths(&grouped), ["gratuitas.mtoInafectas"]);
}
