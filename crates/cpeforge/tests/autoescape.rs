//! `See` y `Api` escapan como HTML, por defecto, los textos que el XML
//! escribe fuera de `CDATA`; con el escape desactivado de forma explícita se
//! insertan tal cual. Sin red.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "pruebas: un fallo debe abortar la prueba"
)]

use std::sync::atomic::{AtomicUsize, Ordering};

use cpeforge::{Api, BuilderOptionsPatch, CpeForgeError, DocumentRef, See};
use cpeforge_core::model::client::Client;
use cpeforge_core::model::company::{Address, Company};
use cpeforge_core::model::sale::{BaseSale, Invoice, SaleDetail};
use cpeforge_gre_api::{Configuration, HttpRequest, HttpResponse, HttpTransport, TransportError};
use cpeforge_ws::api::{ApiFactory, InMemoryStore, SystemClock};
use cpeforge_xml::Autoescape;
use cpeforge_xmldsig::sunat::SignedXml;

const TEXT: &str = "A & <B>";
const ESCAPED: &str = "<cbc:CitySubdivisionName>A &amp; &lt;B&gt;</cbc:CitySubdivisionName>";
const RAW: &str = "<cbc:CitySubdivisionName>A & <B></cbc:CitySubdivisionName>";

/// PEM efímero: clave RSA y certificado autofirmado generados con el
/// `openssl` del sistema. Se borra del disco al leerlo.
fn ephemeral_pem() -> String {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!(
        "cpeforge-autoescape-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::SeqCst)
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let (key, cert) = (dir.join("k.pem"), dir.join("c.pem"));
    let status = std::process::Command::new("openssl")
        .args([
            "req", "-x509", "-newkey", "rsa:2048", "-nodes", "-days", "1",
        ])
        .args(["-subj", "/CN=20000000001", "-keyout"])
        .arg(&key)
        .arg("-out")
        .arg(&cert)
        .stderr(std::process::Stdio::null())
        .status()
        .expect("openssl disponible");
    assert!(status.success());
    let pem = std::fs::read_to_string(&key).unwrap() + &std::fs::read_to_string(&cert).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    pem
}

/// Factura 2.1 con la urbanización del emisor (texto fuera de `CDATA`).
fn invoice() -> Invoice {
    Invoice {
        base: BaseSale {
            ubl_version: Some("2.1".into()),
            tipo_doc: Some("01".into()),
            serie: Some("F001".into()),
            correlativo: Some("1".into()),
            fecha_emision: Some("2024-01-31T23:30:00-05:00[America/Lima]".parse().unwrap()),
            company: Some(Company {
                ruc: Some("20000000001".into()),
                razon_social: Some("EMISOR SINTETICO".into()),
                address: Some(Address {
                    ubigueo: Some("150101".into()),
                    urbanizacion: Some(TEXT.into()),
                    direccion: Some("AV. SINTETICA 123".into()),
                    ..Address::default()
                }),
                ..Company::default()
            }),
            client: Some(Client {
                tipo_doc: Some("6".into()),
                num_doc: Some("20000000002".into()),
                rzn_social: Some("CLIENTE SINTETICO".into()),
                ..Client::default()
            }),
            details: Some(vec![SaleDetail {
                descripcion: Some("PRODUCTO".into()),
                ..SaleDetail::default()
            }]),
            ..BaseSale::default()
        },
        ..Invoice::default()
    }
}

/// Transporte que no debe usarse.
#[derive(Clone)]
struct NoNetwork;

impl HttpTransport for NoNetwork {
    async fn send(&self, _: HttpRequest) -> Result<HttpResponse, TransportError> {
        panic!("la prueba no debe enviar solicitudes")
    }
}

fn disabled() -> BuilderOptionsPatch {
    let mut patch = BuilderOptionsPatch::default();
    patch.autoescape = Some(Autoescape::Disabled);
    patch
}

fn api(pem: &str) -> Api<NoNetwork, InMemoryStore, SystemClock> {
    let mut signer = SignedXml::new();
    signer.set_certificate(pem);
    let mut api = Api::new(ApiFactory::new(
        NoNetwork,
        Configuration::auth().with_host("http://127.0.0.1:9/auth"),
        "http://127.0.0.1:9/cpe",
        InMemoryStore::default(),
        SystemClock,
    ));
    api.set_signer(signer);
    api
}

#[test]
fn see_escapes_by_default() {
    let pem = ephemeral_pem();
    let mut see = See::new(NoNetwork);
    see.set_certificate(&pem).unwrap();
    let doc = invoice();
    // La firma parsea el XML: firmarlo ya exige que esté bien formado.
    let signed = see
        .get_xml_signed(DocumentRef::Invoice(&doc))
        .unwrap()
        .to_owned();
    assert!(signed.contains(ESCAPED), "{signed}");
    assert!(!signed.contains(RAW));
    let mut verifier = SignedXml::new();
    assert!(verifier.verify_xml(&signed).unwrap());
}

#[test]
fn see_allows_disabling_autoescape() {
    let pem = ephemeral_pem();
    let mut see = See::new(NoNetwork);
    see.set_certificate(&pem).unwrap();
    see.set_builder_options(disabled());
    let doc = invoice();
    // Sin escape el XML queda mal formado y la firma lo rechaza.
    assert!(see.get_xml_signed(DocumentRef::Invoice(&doc)).is_err());
    assert!(see.factory_ref().last_xml().is_none());
    let built = see
        .factory_ref()
        .builder()
        .unwrap()
        .build(DocumentRef::Invoice(&doc))
        .unwrap();
    assert!(built.contains(RAW), "{built}");
}

#[tokio::test]
async fn api_escapes_by_default() {
    let pem = ephemeral_pem();
    let mut api = api(&pem);
    let doc = invoice();
    // Sin credenciales el envío falla antes de la red, pero después de firmar.
    assert!(matches!(
        api.send(DocumentRef::Invoice(&doc)).await,
        Err(CpeForgeError::Missing("client_id"))
    ));
    let signed = api.last_xml().unwrap();
    assert!(signed.contains(ESCAPED), "{signed}");
    assert!(!signed.contains(RAW));
}

#[tokio::test]
async fn api_allows_disabling_autoescape() {
    let pem = ephemeral_pem();
    let mut api = api(&pem);
    api.set_builder_options(disabled());
    let doc = invoice();
    // Sin escape el XML queda mal formado: la firma falla y no hay `lastXml`.
    let result = api.send(DocumentRef::Invoice(&doc)).await;
    assert!(
        !matches!(result, Ok(_) | Err(CpeForgeError::Missing(_))),
        "{result:?}"
    );
    assert!(api.last_xml().is_none());
}
