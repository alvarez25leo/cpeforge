//! Una plantilla propia lee los datos del comprobante con los mismos nombres
//! que el modelo: contrato, participantes, agente de ventas, incoterm, medio
//! de pago, dirección de destino, atributos del ítem, tramos del transporte de
//! carga, nota con detracción y gratuitas del resumen.

#![allow(
    clippy::unwrap_used,
    clippy::panic,
    reason = "pruebas: un fallo debe abortar la prueba"
)]

use std::fs;

use cpeforge_core::Decimal;
use cpeforge_core::model::client::Client;
use cpeforge_core::model::company::Address;
use cpeforge_core::model::sale::{
    BaseSale, CargoTransport, Contrato, DetailAttribute, Detraction, Invoice, MedioPago, Note,
    SaleDetail, TramoTransporte, VehiculoTransporte,
};
use cpeforge_core::model::summary::{Summary, SummaryDetail, SummaryGratuitas};
use cpeforge_report::{HtmlReport, ReportDocument, ReportOptions, ReportParameters};

fn s(v: &str) -> Option<String> {
    Some(v.to_owned())
}

fn d(value: i64, scale: u32) -> Option<Decimal> {
    Some(Decimal::new(value, scale))
}

fn render(template: &str, doc: &dyn ReportDocument) -> String {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("t.html.twig"), template).unwrap();
    let mut report = HtmlReport::new(ReportOptions::with_template_dir(dir.path()));
    report.set_template("t.html.twig");
    report
        .render_html(doc, &ReportParameters::default())
        .unwrap_or_else(|e| panic!("{e}"))
}

fn client(name: &str, comercial: Option<&str>) -> Client {
    Client {
        tipo_doc: s("6"),
        num_doc: s("20000000002"),
        rzn_social: s(name),
        nombre_comercial: comercial.and_then(s),
        ..Client::default()
    }
}

#[test]
fn invoice_fields_reach_a_custom_template() {
    let invoice = Invoice {
        base: BaseSale {
            client: Some(client("CLIENTE", Some("MARCA"))),
            contrato: Some(Contrato {
                tipo: s("1"),
                numero: s("CT-1"),
                descripcion: s("CONSORCIO"),
                porcentaje: d(25, 0),
            }),
            participantes: Some(vec![client("SOCIO", None)]),
            details: Some(vec![SaleDetail {
                atributos: Some(vec![DetailAttribute {
                    code: s("4000"),
                    cantidad: d(3, 0),
                    unidad: s("NIU"),
                    ..DetailAttribute::default()
                }]),
                transporte_carga: Some(CargoTransport {
                    valor_referencial: d(110, 0),
                    tramos: Some(vec![TramoTransporte {
                        id: s("1"),
                        vehiculos: Some(vec![VehiculoTransporte {
                            configuracion: s("C2"),
                            retorno_vacio: Some(true),
                            ..VehiculoTransporte::default()
                        }]),
                        ..TramoTransporte::default()
                    }]),
                    ..CargoTransport::default()
                }),
                ..SaleDetail::default()
            }]),
            ..BaseSale::default()
        },
        direccion_destino: Some(Address {
            direccion: s("AV. DESTINO 1"),
            ..Address::default()
        }),
        incoterm: s("FOB"),
        agente_ventas: Some(client("AGENTE", None)),
        medio_pago: Some(MedioPago {
            codigo: s("003"),
            autorizacion: s("AUT-1"),
        }),
        ..Invoice::default()
    };
    let template = concat!(
        "{{ doc.client.nombreComercial }}|{{ doc.contrato.numero }}|{{ doc.contrato.porcentaje }}|",
        "{% for p in doc.participantes %}{{ p.rznSocial }}{% endfor %}|",
        "{{ doc.agenteVentas.rznSocial }}|{{ doc.incoterm }}|",
        "{{ doc.medioPago.codigo }}-{{ doc.medioPago.autorizacion }}|{{ doc.direccionDestino.direccion }}|",
        "{% for det in doc.details %}{% for a in det.atributos %}{{ a.cantidad }} {{ a.unidad }}{% endfor %}|",
        "{{ det.transporteCarga.valorReferencial }}|",
        "{% for t in det.transporteCarga.tramos %}{% for v in t.vehiculos %}",
        "{{ v.configuracion }}:{% if v.retornoVacio %}vacío{% endif %}",
        "{% endfor %}{% endfor %}{% endfor %}",
    );
    assert_eq!(
        render(template, &invoice),
        "MARCA|CT-1|25|SOCIO|AGENTE|FOB|003-AUT-1|AV. DESTINO 1|3 NIU|110|C2:vacío"
    );
}

#[test]
fn note_and_summary_fields_reach_a_custom_template() {
    let note = Note {
        detraccion: Some(Detraction {
            cod_bien_detraccion: s("027"),
            ..Detraction::default()
        }),
        ..Note::default()
    };
    assert_eq!(
        render("{{ doc.detraccion.codBienDetraccion }}", &note),
        "027"
    );

    let summary = Summary {
        details: Some(vec![SummaryDetail {
            cliente_nombre: s("ADQUIRENTE"),
            gratuitas: Some(SummaryGratuitas {
                mto_gravadas: d(100, 0),
                mto_igv: d(18, 0),
                ..SummaryGratuitas::default()
            }),
            ..SummaryDetail::default()
        }]),
        ..Summary::default()
    };
    assert_eq!(
        render(
            "{% for det in doc.details %}{{ det.clienteNombre }}:{{ det.gratuitas.mtoGravadas }}/{{ det.gratuitas.mtoIgv }}{% endfor %}",
            &summary
        ),
        "ADQUIRENTE:100/18"
    );
}
