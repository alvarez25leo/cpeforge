//! Resumen diario con las reglas SUNAT vigentes desde el 01/01/2027:
//! operaciones gratuitas desagregadas (`InstructionID` 06 a 09 del catálogo
//! 11), bloque de IGV gratuito (tributo 9996 «GRA») con su tasa, y las
//! comprobaciones puras de `SummaryDetail::sunat_2027_issues`. Los documentos
//! completos se validan con `xmllint` contra el XSD UBL fijado.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "pruebas: un fallo debe abortar la prueba"
)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use cpeforge_core::Decimal;
use cpeforge_core::model::company::Company;
use cpeforge_core::model::summary::{Summary, SummaryDetail, SummaryGratuitas, SummaryRuleIssue};
use cpeforge_xml::{RenderOptions, SummaryBuilder};
use roxmltree::{Document, Node};

const CBC: &str = "urn:oasis:names:specification:ubl:schema:xsd:CommonBasicComponents-2";
const CAC: &str = "urn:oasis:names:specification:ubl:schema:xsd:CommonAggregateComponents-2";
const SAC: &str = "urn:sunat:names:specification:ubl:peru:schema:xsd:SunatAggregateComponents-1";

fn s(value: &str) -> Option<String> {
    Some(value.to_owned())
}

fn d(value: i64, scale: u32) -> Option<Decimal> {
    Some(Decimal::new(value, scale))
}

fn lima(text: &str) -> Option<cpeforge_core::Zoned> {
    Some(format!("{text}[America/Lima]").parse().unwrap())
}

/// Boleta con importes cero y la tasa del IGV, lista para completar.
fn boleta(serie_nro: &str) -> SummaryDetail {
    SummaryDetail {
        tipo_doc: s("03"),
        serie_nro: s(serie_nro),
        cliente_tipo: s("1"),
        cliente_nro: s("00000001"),
        estado: s("1"),
        total: d(0, 0),
        mto_igv: d(0, 0),
        porcentaje_igv: d(18, 0),
        ..SummaryDetail::default()
    }
}

fn summary(details: Vec<SummaryDetail>) -> Summary {
    Summary {
        correlativo: s("1"),
        fec_generacion: lima("2027-01-04T10:00:00-05:00"),
        fec_resumen: lima("2027-01-05T08:00:00-05:00"),
        company: Some(Company {
            ruc: s("20000000001"),
            razon_social: s("EMPRESA DEMO S.A.C."),
            ..Company::default()
        }),
        details: Some(details),
        ..Summary::default()
    }
}

fn render(doc: &Summary) -> String {
    SummaryBuilder::new(RenderOptions::default())
        .render(doc)
        .unwrap()
}

fn xsd_dir() -> PathBuf {
    std::env::var_os("CPEFORGE_XSD_DIR").map_or_else(
        || {
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../target/reference/ubl-validator-v2.3.0/src/xsd")
        },
        PathBuf::from,
    )
}

/// Valida con `xmllint` contra `UBL-SummaryDocuments-2.0.xsd`.
fn assert_valid_xsd(xml: &str, name: &str) {
    let schema = xsd_dir()
        .join("2.0")
        .join("maindoc")
        .join("UBL-SummaryDocuments-2.0.xsd");
    assert!(
        schema.is_file(),
        "faltan los XSD: ejecutar scripts/prepare_ubl_validator_reference.sh"
    );
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("resumen-2027");
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join(format!("{name}.xml"));
    fs::write(&path, xml).unwrap();
    let output = Command::new("xmllint")
        .args(["--noout", "--nonet", "--schema"])
        .arg(&schema)
        .arg(&path)
        .output()
        .expect("xmllint disponible");
    assert!(
        output.status.success(),
        "{name} no valida contra el XSD:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

fn child<'a, 'i>(node: Node<'a, 'i>, ns: &str, name: &str) -> Option<Node<'a, 'i>> {
    node.children().find(|n| n.has_tag_name((ns, name)))
}

fn text<'a>(node: Option<Node<'a, '_>>) -> Option<&'a str> {
    node.and_then(|n| n.text())
}

/// `(InstructionID, PaidAmount)` de cada `BillingPayment`, por línea.
fn billing_payments(xml: &str) -> Vec<Vec<(String, String)>> {
    let doc = Document::parse(xml).unwrap();
    doc.descendants()
        .filter(|n| n.has_tag_name((SAC, "SummaryDocumentsLine")))
        .map(|line| {
            line.children()
                .filter(|n| n.has_tag_name((SAC, "BillingPayment")))
                .map(|p| {
                    (
                        text(child(p, CBC, "InstructionID")).unwrap().to_owned(),
                        text(child(p, CBC, "PaidAmount")).unwrap().to_owned(),
                    )
                })
                .collect()
        })
        .collect()
}

/// `(código de tributo, nombre, TaxAmount, Percent)` de un `TaxTotal`.
type TaxRow = (String, String, String, Option<String>);

/// Filas [`TaxRow`] de cada `TaxTotal`, por línea.
fn tax_totals(xml: &str) -> Vec<Vec<TaxRow>> {
    let doc = Document::parse(xml).unwrap();
    doc.descendants()
        .filter(|n| n.has_tag_name((SAC, "SummaryDocumentsLine")))
        .map(|line| {
            line.children()
                .filter(|n| n.has_tag_name((CAC, "TaxTotal")))
                .map(|total| {
                    let category = child(total, CAC, "TaxSubtotal")
                        .and_then(|sub| child(sub, CAC, "TaxCategory"))
                        .unwrap();
                    let scheme = child(category, CAC, "TaxScheme").unwrap();
                    (
                        text(child(scheme, CBC, "ID")).unwrap().to_owned(),
                        text(child(scheme, CBC, "Name")).unwrap().to_owned(),
                        text(child(total, CBC, "TaxAmount")).unwrap().to_owned(),
                        text(child(category, CBC, "Percent")).map(str::to_owned),
                    )
                })
                .collect()
        })
        .collect()
}

fn pair(code: &str, amount: &str) -> (String, String) {
    (code.to_owned(), amount.to_owned())
}

#[test]
fn gratuitas_desagregadas_usan_los_codigos_06_a_09() {
    let doc = summary(vec![
        SummaryDetail {
            mto_oper_gratuitas_exoneradas: d(4500, 2),
            ..boleta("B001-1")
        },
        SummaryDetail {
            mto_oper_gratuitas_gravadas: d(10000, 2),
            mto_igv_gratuitas: d(1800, 2),
            ..boleta("B001-2")
        },
        SummaryDetail {
            mto_oper_gratuitas_inafectas: d(2000, 2),
            mto_oper_gratuitas_exportacion: d(3000, 2),
            ..boleta("B001-3")
        },
    ]);
    let xml = render(&doc);
    assert_valid_xsd(&xml, "gratuitas-desagregadas");
    assert!(!xml.contains("<cbc:InstructionID>05</cbc:InstructionID>"));
    assert_eq!(
        billing_payments(&xml),
        vec![
            vec![pair("07", "45.00")],
            vec![pair("06", "100.00")],
            vec![pair("08", "20.00"), pair("09", "30.00")],
        ]
    );
    assert!(doc.sunat_2027_issues().is_empty());
}

#[test]
fn igv_gratuito_se_escribe_como_tributo_9996_con_su_tasa() {
    let doc = summary(vec![SummaryDetail {
        mto_oper_gratuitas_gravadas: d(10000, 2),
        mto_igv_gratuitas: d(1800, 2),
        ..boleta("B001-2")
    }]);
    let xml = render(&doc);
    assert_valid_xsd(&xml, "igv-gratuito");
    assert_eq!(
        tax_totals(&xml),
        vec![vec![
            (
                "1000".to_owned(),
                "IGV".to_owned(),
                "0.00".to_owned(),
                Some("18.00".to_owned())
            ),
            (
                "9996".to_owned(),
                "GRA".to_owned(),
                "18.00".to_owned(),
                Some("18.00".to_owned())
            ),
        ]]
    );
}

#[test]
fn sin_gratuitas_gravadas_no_hay_bloque_9996() {
    let doc = summary(vec![SummaryDetail {
        mto_oper_gratuitas_exoneradas: d(4500, 2),
        ..boleta("B001-1")
    }]);
    let xml = render(&doc);
    let names: Vec<String> = tax_totals(&xml)[0]
        .iter()
        .map(|(id, ..)| id.clone())
        .collect();
    assert_eq!(names, vec!["1000".to_owned()]);
}

#[test]
fn el_codigo_05_se_sigue_escribiendo_pero_se_reporta() {
    let detail = SummaryDetail {
        mto_oper_gratuitas: d(4500, 2),
        ..boleta("B001-1")
    };
    let xml = render(&summary(vec![detail.clone()]));
    assert_eq!(billing_payments(&xml), vec![vec![pair("05", "45.00")]]);
    assert_eq!(
        detail.sunat_2027_issues(),
        vec![SummaryRuleIssue::FreeOperationsCode05]
    );
    let mixed = SummaryDetail {
        mto_oper_gratuitas_exoneradas: d(100, 2),
        ..detail
    };
    assert_eq!(
        mixed.sunat_2027_issues(),
        vec![SummaryRuleIssue::MixedFreeOperations]
    );
}

#[test]
fn falta_la_tasa_del_igv() {
    let detail = SummaryDetail {
        porcentaje_igv: None,
        ..boleta("B001-1")
    };
    let issues = detail.sunat_2027_issues();
    assert_eq!(issues, vec![SummaryRuleIssue::MissingIgvPercent]);
    assert_eq!(issues[0].code(), "2992");
    // Con IVAP no se escribe el bloque 1000: la tasa no se exige.
    let ivap = SummaryDetail {
        mto_ivap: d(400, 2),
        ..detail
    };
    assert!(ivap.sunat_2027_issues().is_empty());
}

#[test]
fn igv_de_la_linea_con_tolerancia_de_uno() {
    let ok = SummaryDetail {
        total: d(11900, 2),
        mto_oper_gravadas: d(10000, 2),
        mto_igv: d(1900, 2),
        ..boleta("B001-1")
    };
    assert!(
        ok.sunat_2027_issues().is_empty(),
        "diferencia de 1 admitida"
    );
    let ko = SummaryDetail {
        mto_igv: d(1901, 2),
        ..ok.clone()
    };
    assert_eq!(
        ko.sunat_2027_issues(),
        vec![SummaryRuleIssue::IgvMismatch {
            expected: Decimal::new(1800, 2),
            actual: Decimal::new(1901, 2),
        }]
    );
    let with_isc = SummaryDetail {
        mto_isc: d(1000, 2),
        mto_igv: d(1980, 2),
        ..ok
    };
    assert!(
        with_isc.sunat_2027_issues().is_empty(),
        "la base incluye el ISC"
    );
}

#[test]
fn igv_gratuito_con_tolerancia_de_uno() {
    let ko = SummaryDetail {
        mto_oper_gratuitas_gravadas: d(10000, 2),
        mto_igv_gratuitas: None,
        ..boleta("B001-2")
    };
    let issues = ko.sunat_2027_issues();
    assert_eq!(
        issues,
        vec![SummaryRuleIssue::FreeIgvMismatch {
            expected: Decimal::new(1800, 2),
            actual: Decimal::ZERO,
        }]
    );
    assert_eq!(issues[0].code(), "4019");
    let reduced_rate = SummaryDetail {
        porcentaje_igv: d(15, 0),
        mto_igv_gratuitas: d(1500, 2),
        ..ko
    };
    assert!(reduced_rate.sunat_2027_issues().is_empty(), "tasa del 15 %");
}

#[test]
fn gratuitas_gravadas_sin_igv_no_escriben_9996_y_se_informan() {
    let detail = SummaryDetail {
        mto_oper_gratuitas_gravadas: d(10000, 2),
        mto_igv_gratuitas: None,
        ..boleta("B001-3")
    };
    assert!(!detail.has_free_igv());
    let names: Vec<String> = tax_totals(&render(&summary(vec![detail.clone()])))[0]
        .iter()
        .map(|(id, ..)| id.clone())
        .collect();
    assert_eq!(names, vec!["1000".to_owned()]);
    assert_eq!(detail.sunat_2027_issues()[0].code(), "4019");
}

#[test]
fn las_gratuitas_agrupadas_tienen_prioridad_sobre_los_campos_sueltos() {
    let detail = SummaryDetail {
        mto_oper_gratuitas_gravadas: d(1, 0),
        mto_igv_gratuitas: d(1, 0),
        gratuitas: Some(SummaryGratuitas {
            mto_gravadas: d(10000, 2),
            mto_igv: d(1800, 2),
            ..SummaryGratuitas::default()
        }),
        ..boleta("B001-4")
    };
    let xml = render(&summary(vec![detail.clone()]));
    assert_valid_xsd(&xml, "gratuitas-agrupadas");
    assert_eq!(billing_payments(&xml), vec![vec![pair("06", "100.00")]]);
    assert_eq!(tax_totals(&xml)[0][1].2, "18.00");
    assert!(detail.sunat_2027_issues().is_empty());
}

#[test]
fn issues_del_resumen_indican_el_item() {
    let doc = summary(vec![
        boleta("B001-1"),
        SummaryDetail {
            mto_oper_gratuitas: d(100, 2),
            ..boleta("B001-2")
        },
    ]);
    assert_eq!(
        doc.sunat_2027_issues(),
        vec![(1, SummaryRuleIssue::FreeOperationsCode05)]
    );
}

#[test]
fn contrato_json_de_los_campos_nuevos() {
    let detail: SummaryDetail = serde_json::from_str(
        r#"{"tipoDoc":"03","serieNro":"B001-2","estado":"1","total":0,"mtoIGV":0,
            "porcentajeIgv":18,"mtoOperGratuitasGravadas":100,"mtoOperGratuitasExoneradas":45,
            "mtoOperGratuitasInafectas":20,"mtoOperGratuitasExportacion":30,"mtoIGVGratuitas":18}"#,
    )
    .unwrap();
    assert_eq!(detail.mto_oper_gratuitas_gravadas, d(100, 0));
    assert_eq!(detail.mto_oper_gratuitas_exoneradas, d(45, 0));
    assert_eq!(detail.mto_oper_gratuitas_inafectas, d(20, 0));
    assert_eq!(detail.mto_oper_gratuitas_exportacion, d(30, 0));
    assert_eq!(detail.mto_igv_gratuitas, d(18, 0));
    let json = serde_json::to_value(&detail).unwrap();
    assert_eq!(json["mtoIGVGratuitas"], serde_json::json!("18"));
    // Sin valor, los campos nuevos no aparecen en el JSON.
    let empty = serde_json::to_value(boleta("B001-1")).unwrap();
    for key in [
        "mtoOperGratuitasGravadas",
        "mtoOperGratuitasExoneradas",
        "mtoOperGratuitasInafectas",
        "mtoOperGratuitasExportacion",
        "mtoIGVGratuitas",
    ] {
        assert!(empty.get(key).is_none(), "{key} no debe serializarse vacío");
    }
    assert!(
        empty.get("mtoOperGratuitas").is_some(),
        "el campo 05 se mantiene"
    );
}

#[test]
fn el_igv_calculado_redondea_la_mitad_hacia_arriba() {
    // 0.25 × 18 % = 0.045 → 0.05 (no 0.04 por redondeo bancario).
    let detail = SummaryDetail {
        mto_oper_gravadas: d(25, 2),
        mto_igv: d(-200, 2),
        ..boleta("B001-1")
    };
    assert_eq!(
        detail.sunat_2027_issues(),
        vec![SummaryRuleIssue::IgvMismatch {
            expected: Decimal::new(5, 2),
            actual: Decimal::new(-200, 2),
        }]
    );
}

/// Nombre del adquirente de cada línea (`RegistrationName` del cliente).
fn customer_names(xml: &str) -> Vec<Option<String>> {
    let doc = Document::parse(xml).unwrap();
    doc.descendants()
        .filter(|n| n.has_tag_name((SAC, "SummaryDocumentsLine")))
        .map(|line| {
            child(line, CAC, "AccountingCustomerParty")
                .and_then(|p| child(p, CAC, "Party"))
                .and_then(|p| child(p, CAC, "PartyLegalEntity"))
                .and_then(|p| text(child(p, CBC, "RegistrationName")))
                .map(str::to_owned)
        })
        .collect()
}

#[test]
fn el_nombre_del_adquirente_se_escribe_solo_si_viene() {
    let with_name = SummaryDetail {
        cliente_nombre: s("ANA PÉREZ & HIJOS"),
        ..boleta("B001-1")
    };
    let empty = SummaryDetail {
        cliente_nombre: s(""),
        ..boleta("B001-2")
    };
    let doc = summary(vec![with_name, empty, boleta("B001-3")]);
    let xml = render(&doc);
    assert_eq!(
        customer_names(&xml),
        vec![Some("ANA PÉREZ & HIJOS".to_owned()), None, None]
    );
    assert!(xml.contains("<![CDATA[ANA PÉREZ & HIJOS]]>"));
    assert!(doc.sunat_2027_issues().is_empty());
    assert_valid_xsd(&xml, "resumen-nombre-adquirente");
}

#[test]
fn el_nombre_del_adquirente_fuera_de_regla_se_reporta() {
    for name in ["AB", "   ", "ANA\tPÉREZ", "ANA\nPÉREZ", &"X".repeat(251)] {
        let detail = SummaryDetail {
            cliente_nombre: s(name),
            ..boleta("B001-1")
        };
        assert_eq!(
            detail.sunat_2027_issues(),
            vec![SummaryRuleIssue::InvalidCustomerName],
            "{name:?}"
        );
        assert_eq!(SummaryRuleIssue::InvalidCustomerName.code(), "2022");
    }
    let ok = SummaryDetail {
        cliente_nombre: s(&"Ñ".repeat(250)),
        ..boleta("B001-1")
    };
    assert!(ok.sunat_2027_issues().is_empty());
}

#[test]
fn el_nombre_del_adquirente_va_y_vuelve_en_json() {
    let detail = SummaryDetail {
        cliente_nombre: s("ANA PÉREZ"),
        ..boleta("B001-1")
    };
    let json = serde_json::to_value(&detail).unwrap();
    assert_eq!(json["clienteNombre"], serde_json::json!("ANA PÉREZ"));
    let back: SummaryDetail = serde_json::from_value(json).unwrap();
    assert_eq!(back, detail);
    // Como el resto de propiedades, sin valor se serializa `null`.
    let empty = serde_json::to_value(boleta("B001-1")).unwrap();
    assert!(empty["clienteNombre"].is_null());
}
