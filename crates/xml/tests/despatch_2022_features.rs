//! Guía de remisión 2022: autorizaciones especiales del remitente y del
//! transportista (`cac:AgentParty`), contenedores con número y precinto,
//! georreferencia de partida y llegada (`cac:LocationCoordinate`), GTIN del
//! bien (`cac:StandardItemIdentification`) y número MTC opcional. Cada caso se
//! valida con `xmllint` contra el XSD UBL 2.1 de `DespatchAdvice`.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "pruebas: un fallo debe abortar la prueba"
)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::str::FromStr;

use cpeforge_core::Decimal;
use cpeforge_core::model::client::Client;
use cpeforge_core::model::company::{Address, Company};
use cpeforge_core::model::despatch::{
    AdditionalDoc, Autorizacion, Contenedor, ContenedorItem, Despatch, DespatchDetail, Direction,
    Driver, Puerto, Shipment, Transportist, Vehicle,
};
use cpeforge_core::model::sale::DetailAttribute;
use cpeforge_xml::{DespatchBuilder, RenderOptions};

fn s(value: &str) -> Option<String> {
    Some(value.to_owned())
}

fn dec(value: &str) -> Option<Decimal> {
    Some(Decimal::from_str(value).unwrap())
}

fn party(tipo_doc: &str, num_doc: &str, nombre: &str) -> Option<Client> {
    Some(Client {
        tipo_doc: s(tipo_doc),
        num_doc: s(num_doc),
        rzn_social: s(nombre),
        ..Client::default()
    })
}

fn autorizacion(numero: Option<&str>, cod_emisor: Option<&str>) -> Option<Autorizacion> {
    Some(Autorizacion {
        numero: numero.map(str::to_owned),
        cod_emisor: cod_emisor.map(str::to_owned),
    })
}

fn contenedor(numero: &str, precinto: Option<&str>) -> ContenedorItem {
    ContenedorItem::Contenedor(Contenedor {
        numero: s(numero),
        precinto: precinto.map(str::to_owned),
    })
}

fn point(ubigeo: &str, direccion: &str, cod_local: &str, ruc: &str) -> Direction {
    Direction {
        cod_local: s(cod_local),
        ruc: s(ruc),
        ..Direction::new(s(ubigeo), s(direccion))
    }
}

/// Guía remitente (`09`) con todos los grupos de la plantilla 2022 y los
/// contenedores como texto.
fn base() -> Despatch {
    Despatch {
        version: s("2022"),
        tipo_doc: s("09"),
        serie: s("T001"),
        correlativo: s("123"),
        observacion: s("NOTA GUIA"),
        fecha_emision: Some("2026-10-20T09:00:00-05:00[America/Lima]".parse().unwrap()),
        company: Some(Company {
            ruc: s("20000000009"),
            razon_social: s("EMISOR DEMO S.A.C."),
            address: Some(Address::default()),
            ..Company::default()
        }),
        destinatario: party("6", "20000000001", "EMPRESA 1 S.A.C."),
        tercero: party("6", "20000000003", "TERCERO DEMO SA"),
        comprador: party("6", "20000000004", "EMPRESA SAC"),
        add_docs: Some(vec![AdditionalDoc {
            tipo_desc: s("Factura"),
            tipo: s("01"),
            nro: s("F001-1"),
            emisor: s("20111111110"),
        }]),
        envio: Some(Shipment {
            mod_traslado: s("01"),
            cod_traslado: s("01"),
            des_traslado: s("VENTA ÚX"),
            fec_traslado: Some("2026-10-20T11:00:00-05:00[America/Lima]".parse().unwrap()),
            choferes: Some(vec![Driver {
                tipo: s("Principal"),
                tipo_doc: s("01"),
                nro_doc: s("00000011"),
                nombres: s("Juan"),
                apellidos: s("Perez"),
                licencia: s("AAAAA"),
            }]),
            vehiculo: Some(Vehicle {
                placa: s("AAA-111"),
                nro_circulacion: s("1111"),
                nro_autorizacion: s("2222"),
                cod_emisor: s("000001"),
                secundarios: Some(vec![Vehicle {
                    placa: s("BBB-111"),
                    nro_circulacion: s("33333"),
                    nro_autorizacion: s("4444"),
                    cod_emisor: s("000001"),
                    secundarios: None,
                }]),
            }),
            aeropuerto: Some(Puerto {
                codigo: s("02"),
                nombre: s("Aeropuerto 1"),
            }),
            indicadores: Some(vec!["SUNAT_Envio_IndicadorTrasladoVehiculoM1L".to_owned()]),
            peso_total: dec("12.5"),
            und_peso_total: s("KGM"),
            peso_items: dec("10.23"),
            sustento_peso: s("Ninguna"),
            num_bultos: Some(2),
            contenedores: Some(vec!["0000001".into(), "0000002".into()]),
            llegada: Some(point("150101", "AV LIMA", "00001", "20000000001")),
            partida: Some(point("150203", "AV ITALIA", "00002", "20000000002")),
            transportista: Some(Transportist {
                tipo_doc: s("6"),
                num_doc: s("20000000002"),
                rzn_social: s("TRANSPORTES S.A.C"),
                nro_mtc: s("100101"),
                ..Transportist::default()
            }),
            ..Shipment::default()
        }),
        details: Some(vec![
            DespatchDetail {
                cantidad: dec("2"),
                unidad: s("ZZ"),
                descripcion: s("PROD 1"),
                codigo: s("PROD1"),
                cod_prod_sunat: s("P001"),
                ..DespatchDetail::default()
            },
            DespatchDetail {
                cantidad: dec("0.123456789111"),
                unidad: s("KGM"),
                descripcion: s("PROD 2"),
                codigo: s("PROD2"),
                cod_prod_sunat: s("P002"),
                atributos: Some(vec![DetailAttribute {
                    code: s("01"),
                    name: s("CONCEPTO"),
                    value: s("TEST"),
                    ..DetailAttribute::default()
                }]),
                ..DespatchDetail::default()
            },
        ]),
        ..Despatch::default()
    }
}

/// La guía base con cada elemento nuevo: autorizaciones, contenedores con
/// número y precinto, georreferencia y GTIN.
fn with_features() -> Despatch {
    let mut doc = base();
    let envio = doc.envio.as_mut().unwrap();
    envio.autorizacion = autorizacion(Some("AUT-REM-2026-01"), Some("06"));
    envio.contenedores = Some(vec![
        contenedor("MSKU1234567", Some("PE45879")),
        contenedor("TGHU7654321", None),
    ]);
    envio.transportista.as_mut().unwrap().autorizacion =
        autorizacion(Some("AUT-TRA-77"), Some("10"));
    let partida = envio.partida.as_mut().unwrap();
    partida.latitud = dec("-12.04637");
    partida.longitud = dec("-77.04279412");
    let llegada = envio.llegada.as_mut().unwrap();
    llegada.latitud = dec("-16.409047");
    llegada.longitud = dec("-71.537451");
    doc.details.as_mut().unwrap()[0].cod_prod_gs1 = s("7750182000014");
    doc
}

fn render(doc: &Despatch) -> String {
    DespatchBuilder::new(RenderOptions::default())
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

/// Valida con `xmllint` (con un nodo en `ExtensionContent`, como el resto de
/// pruebas de esquema, porque la firma aún no está).
fn assert_valid_xsd(xml: &str, name: &str) {
    let schema = xsd_dir().join("2.1/maindoc/UBL-DespatchAdvice-2.1.xsd");
    assert!(
        schema.is_file(),
        "faltan los XSD: ejecutar scripts/prepare_ubl_validator_reference.sh"
    );
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("despatch-2022-features");
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join(format!("{name}.xml"));
    fs::write(
        &path,
        xml.replacen(
            "<ext:ExtensionContent/>",
            "<ext:ExtensionContent><cbc:AccountID>1</cbc:AccountID></ext:ExtensionContent>",
            1,
        ),
    )
    .unwrap();
    let output = Command::new("xmllint")
        .args(["--noout", "--nonet", "--schema"])
        .arg(&schema)
        .arg(&path)
        .output()
        .expect("xmllint");
    assert!(
        output.status.success(),
        "{name}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

/// Texto desde `<cac:Shipment>` hasta el final del documento.
fn tail(xml: &str) -> &str {
    &xml[xml.find("<cac:Shipment>").unwrap()..]
}

/// Primer fragmento de `xml` entre `open` y el `close` que le sigue, incluidos.
fn fragment<'a>(xml: &'a str, open: &str, close: &str) -> &'a str {
    let start = xml.find(open).unwrap();
    let end = start + xml[start..].find(close).unwrap() + close.len();
    &xml[start..end]
}

/// Salida esperada desde `<cac:Shipment>` para [`with_features`].
const EXPECTED_TAIL: &str = concat!(
    r#"<cac:Shipment><cbc:ID>SUNAT_Envio</cbc:ID><cbc:HandlingCode listAgencyName="PE:SUNAT" listName="Motivo de traslado" listURI="urn:pe:gob:sunat:cpe:see:gem:catalogos:catalogo20">01</cbc:HandlingCode><cbc:HandlingInstructions>VENTA ÚX</cbc:HandlingInstructions><cbc:Information>Ninguna</cbc:Information><cbc:GrossWeightMeasure unitCode="KGM">12.500</cbc:GrossWeightMeasure><cbc:NetWeightMeasure unitCode="KGM">10.230</cbc:NetWeightMeasure><cbc:TotalTransportHandlingUnitQuantity>2</cbc:TotalTransportHandlingUnitQuantity><cbc:SpecialInstructions>SUNAT_Envio_IndicadorTrasladoVehiculoM1L</cbc:SpecialInstructions>"#,
    r#"<cac:ShipmentStage><cbc:TransportModeCode listName="Modalidad de traslado" listAgencyName="PE:SUNAT" listURI="urn:pe:gob:sunat:cpe:see:gem:catalogos:catalogo18">01</cbc:TransportModeCode><cac:TransitPeriod><cbc:StartDate>2026-10-20</cbc:StartDate></cac:TransitPeriod>"#,
    r#"<cac:CarrierParty><cac:PartyIdentification><cbc:ID schemeID="6">20000000002</cbc:ID></cac:PartyIdentification><cac:PartyLegalEntity><cbc:RegistrationName><![CDATA[TRANSPORTES S.A.C]]></cbc:RegistrationName><cbc:CompanyID>100101</cbc:CompanyID></cac:PartyLegalEntity>"#,
    r#"<cac:AgentParty><cac:PartyLegalEntity><cbc:CompanyID schemeID="10" schemeName="Entidad Autorizadora" schemeAgencyName="PE:SUNAT">AUT-TRA-77</cbc:CompanyID></cac:PartyLegalEntity></cac:AgentParty></cac:CarrierParty>"#,
    r#"<cac:DriverPerson><cbc:ID schemeID="01" schemeName="Documento de Identidad" schemeAgencyName="PE:SUNAT" schemeURI="urn:pe:gob:sunat:cpe:see:gem:catalogos:catalogo06">00000011</cbc:ID><cbc:FirstName>Juan</cbc:FirstName><cbc:FamilyName>Perez</cbc:FamilyName><cbc:JobTitle>Principal</cbc:JobTitle><cac:IdentityDocumentReference><cbc:ID>AAAAA</cbc:ID></cac:IdentityDocumentReference></cac:DriverPerson></cac:ShipmentStage>"#,
    r#"<cac:Delivery>"#,
    r#"<cac:DeliveryAddress><cbc:ID schemeAgencyName="PE:INEI" schemeName="Ubigeos">150101</cbc:ID><cbc:AddressTypeCode listID="20000000001">00001</cbc:AddressTypeCode><cac:AddressLine><cbc:Line>AV LIMA</cbc:Line></cac:AddressLine>"#,
    r#"<cac:LocationCoordinate><cbc:LatitudeDegreesMeasure unitCode="DD">-16.409047</cbc:LatitudeDegreesMeasure><cbc:LongitudeDegreesMeasure unitCode="DD">-71.537451</cbc:LongitudeDegreesMeasure></cac:LocationCoordinate></cac:DeliveryAddress>"#,
    r#"<cac:Despatch><cac:DespatchAddress><cbc:ID schemeAgencyName="PE:INEI" schemeName="Ubigeos">150203</cbc:ID><cbc:AddressTypeCode listID="20000000002">00002</cbc:AddressTypeCode><cac:AddressLine><cbc:Line>AV ITALIA</cbc:Line></cac:AddressLine>"#,
    r#"<cac:LocationCoordinate><cbc:LatitudeDegreesMeasure unitCode="DD">-12.04637</cbc:LatitudeDegreesMeasure><cbc:LongitudeDegreesMeasure unitCode="DD">-77.04279412</cbc:LongitudeDegreesMeasure></cac:LocationCoordinate></cac:DespatchAddress>"#,
    r#"<cac:DespatchParty>"#,
    r#"<cac:AgentParty><cac:PartyLegalEntity><cbc:CompanyID schemeID="06" schemeName="Entidad Autorizadora" schemeAgencyName="PE:SUNAT">AUT-REM-2026-01</cbc:CompanyID></cac:PartyLegalEntity></cac:AgentParty></cac:DespatchParty></cac:Despatch></cac:Delivery>"#,
    r#"<cac:TransportHandlingUnit><cac:Package><cbc:ID>MSKU1234567</cbc:ID><cbc:TraceID>PE45879</cbc:TraceID></cac:Package></cac:TransportHandlingUnit>"#,
    r#"<cac:TransportHandlingUnit><cac:Package><cbc:ID>TGHU7654321</cbc:ID></cac:Package></cac:TransportHandlingUnit>"#,
    r#"<cac:TransportHandlingUnit><cac:TransportEquipment><cbc:ID>AAA-111</cbc:ID><cac:ApplicableTransportMeans><cbc:RegistrationNationalityID>1111</cbc:RegistrationNationalityID></cac:ApplicableTransportMeans><cac:AttachedTransportEquipment><cbc:ID>BBB-111</cbc:ID><cac:ApplicableTransportMeans><cbc:RegistrationNationalityID>33333</cbc:RegistrationNationalityID></cac:ApplicableTransportMeans><cac:ShipmentDocumentReference><cbc:ID schemeID="000001" schemeName="Entidad Autorizadora" schemeAgencyName="PE:SUNAT">4444</cbc:ID></cac:ShipmentDocumentReference></cac:AttachedTransportEquipment><cac:ShipmentDocumentReference><cbc:ID schemeID="000001" schemeName="Entidad Autorizadora" schemeAgencyName="PE:SUNAT">2222</cbc:ID></cac:ShipmentDocumentReference></cac:TransportEquipment></cac:TransportHandlingUnit>"#,
    r#"<cac:FirstArrivalPortLocation><cbc:ID schemeAgencyName="PE:SUNAT" schemeName="Aeropuertos" schemeURI="urn:pe:gob:sunat:cpe:see:gem:catalogos:catalogo64">02</cbc:ID><cbc:LocationTypeCode>2</cbc:LocationTypeCode><cbc:Name>Aeropuerto 1</cbc:Name></cac:FirstArrivalPortLocation></cac:Shipment>"#,
    r#"<cac:DespatchLine><cbc:ID>1</cbc:ID><cbc:DeliveredQuantity unitCode="ZZ">2</cbc:DeliveredQuantity><cac:OrderLineReference><cbc:LineID>1</cbc:LineID></cac:OrderLineReference>"#,
    r#"<cac:Item><cbc:Description><![CDATA[PROD 1]]></cbc:Description><cac:SellersItemIdentification><cbc:ID>PROD1</cbc:ID></cac:SellersItemIdentification>"#,
    r#"<cac:StandardItemIdentification><cbc:ID schemeID="GTIN-13">7750182000014</cbc:ID></cac:StandardItemIdentification>"#,
    r#"<cac:CommodityClassification><cbc:ItemClassificationCode listID="UNSPSC" listAgencyName="GS1 US" listName="Item Classification">P001</cbc:ItemClassificationCode></cac:CommodityClassification></cac:Item></cac:DespatchLine>"#,
    r#"<cac:DespatchLine><cbc:ID>2</cbc:ID><cbc:DeliveredQuantity unitCode="KGM">0.1234567891</cbc:DeliveredQuantity><cac:OrderLineReference><cbc:LineID>2</cbc:LineID></cac:OrderLineReference>"#,
    r#"<cac:Item><cbc:Description><![CDATA[PROD 2]]></cbc:Description><cac:SellersItemIdentification><cbc:ID>PROD2</cbc:ID></cac:SellersItemIdentification>"#,
    r#"<cac:CommodityClassification><cbc:ItemClassificationCode listID="UNSPSC" listAgencyName="GS1 US" listName="Item Classification">P002</cbc:ItemClassificationCode></cac:CommodityClassification>"#,
    r#"<cac:AdditionalItemProperty ><cbc:Name>CONCEPTO</cbc:Name><cbc:NameCode>01</cbc:NameCode><cbc:Value>TEST</cbc:Value></cac:AdditionalItemProperty></cac:Item></cac:DespatchLine>"#,
    r#"</DespatchAdvice>"#,
);

#[test]
fn every_new_element_matches_the_expected_output() {
    let xml = render(&with_features());
    assert_eq!(tail(&xml), EXPECTED_TAIL);
    assert_valid_xsd(&xml, "features");
}

#[test]
fn without_new_data_the_output_is_unchanged() {
    let xml = render(&base());
    for absent in [
        "<cac:LocationCoordinate>",
        "<cac:StandardItemIdentification>",
        "<cac:AgentParty>",
        "<cac:DespatchParty>",
    ] {
        assert!(!xml.contains(absent), "{absent}");
    }
    assert!(xml.contains("<cbc:CompanyID>100101</cbc:CompanyID>"));
    // Contenedores como texto: posición en cbc:ID y el texto como precinto.
    assert!(xml.contains(concat!(
        "<cac:TransportHandlingUnit><cac:Package><cbc:ID>1</cbc:ID><cbc:TraceID>0000001</cbc:TraceID></cac:Package></cac:TransportHandlingUnit>",
        "<cac:TransportHandlingUnit><cac:Package><cbc:ID>2</cbc:ID><cbc:TraceID>0000002</cbc:TraceID></cac:Package></cac:TransportHandlingUnit>",
    )));
    assert_valid_xsd(&xml, "base");
}

#[test]
fn mixed_containers_keep_the_list_position_for_text_entries() {
    let mut doc = base();
    doc.envio.as_mut().unwrap().contenedores = Some(vec![
        contenedor("MSKU1234567", Some("0")),
        "PREC-2".into(),
        ContenedorItem::Contenedor(Contenedor::default()),
    ]);
    let xml = render(&doc);
    assert!(xml.contains(concat!(
        "<cac:TransportHandlingUnit><cac:Package><cbc:ID>MSKU1234567</cbc:ID></cac:Package></cac:TransportHandlingUnit>",
        "<cac:TransportHandlingUnit><cac:Package><cbc:ID>2</cbc:ID><cbc:TraceID>PREC-2</cbc:TraceID></cac:Package></cac:TransportHandlingUnit>",
        "<cac:TransportHandlingUnit><cac:Package><cbc:ID></cbc:ID></cac:Package></cac:TransportHandlingUnit>",
    )));
}

#[test]
fn gtin_scheme_only_for_valid_lengths() {
    let mut doc = base();
    let details = doc.details.as_mut().unwrap();
    details[0].cod_prod_gs1 = s("1234567");
    details[1].cod_prod_gs1 = s("12345678");
    let xml = render(&doc);
    assert!(xml.contains(concat!(
        "<cac:SellersItemIdentification><cbc:ID>PROD1</cbc:ID></cac:SellersItemIdentification>",
        "<cac:StandardItemIdentification><cbc:ID>1234567</cbc:ID></cac:StandardItemIdentification>",
        "<cac:CommodityClassification>",
    )));
    assert!(xml.contains(
        r#"<cac:StandardItemIdentification><cbc:ID schemeID="GTIN-8">12345678</cbc:ID></cac:StandardItemIdentification>"#
    ));
    assert_valid_xsd(&xml, "gtin");

    for (code, scheme) in [
        ("123456789012", Some("GTIN-12")),
        ("12345678901234", Some("GTIN-14")),
        ("123456789", None),
        // La longitud se cuenta en caracteres, no en bytes.
        ("ÁÉÍÓÚÑ12", Some("GTIN-8")),
    ] {
        let mut doc = base();
        doc.details.as_mut().unwrap()[0].cod_prod_gs1 = s(code);
        let xml = render(&doc);
        let expected = scheme.map_or_else(
            || format!("<cbc:ID>{code}</cbc:ID>"),
            |scheme| format!(r#"<cbc:ID schemeID="{scheme}">{code}</cbc:ID>"#),
        );
        assert_eq!(
            fragment(
                &xml,
                "<cac:StandardItemIdentification>",
                "</cac:StandardItemIdentification>"
            ),
            format!("<cac:StandardItemIdentification>{expected}</cac:StandardItemIdentification>"),
            "{code}"
        );
    }
    for falsy in ["", "0"] {
        let mut doc = base();
        doc.details.as_mut().unwrap()[0].cod_prod_gs1 = s(falsy);
        assert!(!render(&doc).contains("<cac:StandardItemIdentification>"));
    }
}

#[test]
fn empty_mtc_is_not_written_but_the_authorization_is() {
    let mut doc = with_features();
    let transportista = doc.envio.as_mut().unwrap().transportista.as_mut().unwrap();
    transportista.nro_mtc = None;
    let xml = render(&doc);
    assert_eq!(
        fragment(&xml, "<cac:CarrierParty>", "</cac:CarrierParty>"),
        concat!(
            r#"<cac:CarrierParty><cac:PartyIdentification><cbc:ID schemeID="6">20000000002</cbc:ID></cac:PartyIdentification>"#,
            "<cac:PartyLegalEntity><cbc:RegistrationName><![CDATA[TRANSPORTES S.A.C]]></cbc:RegistrationName></cac:PartyLegalEntity>",
            r#"<cac:AgentParty><cac:PartyLegalEntity><cbc:CompanyID schemeID="10" schemeName="Entidad Autorizadora" schemeAgencyName="PE:SUNAT">AUT-TRA-77</cbc:CompanyID></cac:PartyLegalEntity></cac:AgentParty>"#,
            "</cac:CarrierParty>",
        )
    );
    assert_valid_xsd(&xml, "sin-mtc");

    for falsy in ["", "0"] {
        let mut doc = base();
        doc.envio
            .as_mut()
            .unwrap()
            .transportista
            .as_mut()
            .unwrap()
            .nro_mtc = s(falsy);
        assert!(!render(&doc).contains("<cbc:CompanyID>"), "{falsy:?}");
    }
}

#[test]
fn authorization_without_number_is_not_written() {
    let mut doc = base();
    let envio = doc.envio.as_mut().unwrap();
    // Presente sin número: el DespatchParty queda vacío.
    envio.autorizacion = autorizacion(Some(""), Some("06"));
    envio.transportista.as_mut().unwrap().autorizacion = autorizacion(Some("0"), Some("10"));
    let xml = render(&doc);
    assert!(
        xml.contains(
            "</cac:DespatchAddress><cac:DespatchParty></cac:DespatchParty></cac:Despatch>"
        )
    );
    assert!(!xml.contains("<cac:AgentParty>"));
    assert_valid_xsd(&xml, "autorizacion-vacia");

    // Sin entidad emisora el schemeID se escribe vacío.
    let mut doc = base();
    doc.envio.as_mut().unwrap().autorizacion = autorizacion(Some("AUT-1"), None);
    assert!(render(&doc).contains(
        r#"<cac:DespatchParty><cac:AgentParty><cac:PartyLegalEntity><cbc:CompanyID schemeID="" schemeName="Entidad Autorizadora" schemeAgencyName="PE:SUNAT">AUT-1</cbc:CompanyID></cac:PartyLegalEntity></cac:AgentParty></cac:DespatchParty>"#
    ));
}

#[test]
fn coordinates_write_each_measure_that_is_present() {
    let mut doc = base();
    let envio = doc.envio.as_mut().unwrap();
    envio.partida.as_mut().unwrap().latitud = dec("0");
    envio.llegada.as_mut().unwrap().longitud = dec("-71.123456789");
    let xml = render(&doc);
    assert!(xml.contains(concat!(
        "<cac:AddressLine><cbc:Line>AV ITALIA</cbc:Line></cac:AddressLine>",
        r#"<cac:LocationCoordinate><cbc:LatitudeDegreesMeasure unitCode="DD">0</cbc:LatitudeDegreesMeasure></cac:LocationCoordinate>"#,
        "</cac:DespatchAddress>",
    )));
    // Más de 8 decimales: redondeo a 8.
    assert!(xml.contains(concat!(
        "<cac:AddressLine><cbc:Line>AV LIMA</cbc:Line></cac:AddressLine>",
        r#"<cac:LocationCoordinate><cbc:LongitudeDegreesMeasure unitCode="DD">-71.12345679</cbc:LongitudeDegreesMeasure></cac:LocationCoordinate>"#,
        "</cac:DeliveryAddress>",
    )));
    assert_valid_xsd(&xml, "coordenadas");
}

/// Guía transportista (`31`): la autorización del remitente va en el mismo
/// `DespatchParty` que lo identifica y la del transportista emisor en su
/// `CarrierParty`, con o sin número MTC.
#[test]
fn carrier_despatch_places_both_authorizations() {
    let mut doc = with_features();
    doc.tipo_doc = s("31");
    doc.remitente = party("6", "20000000002", "REMITENTE DEMO S.A.C.");
    let envio = doc.envio.as_mut().unwrap();
    envio.transportista = Some(Transportist {
        nro_mtc: s("0001"),
        autorizacion: autorizacion(Some("AUT-TRA-77"), Some("10")),
        ..Transportist::default()
    });
    envio.aeropuerto = None;
    let xml = render(&doc);
    assert_eq!(xml.matches("<cac:DespatchParty>").count(), 1);
    assert_eq!(
        fragment(&xml, "<cac:DespatchParty>", "</cac:DespatchParty>"),
        concat!(
            r#"<cac:DespatchParty><cac:PartyIdentification><cbc:ID schemeID="6" schemeName="Documento de Identidad" schemeAgencyName="PE:SUNAT" schemeURI="urn:pe:gob:sunat:cpe:see:gem:catalogos:catalogo06">20000000002</cbc:ID></cac:PartyIdentification>"#,
            "<cac:PartyLegalEntity><cbc:RegistrationName><![CDATA[REMITENTE DEMO S.A.C.]]></cbc:RegistrationName></cac:PartyLegalEntity>",
            r#"<cac:AgentParty><cac:PartyLegalEntity><cbc:CompanyID schemeID="06" schemeName="Entidad Autorizadora" schemeAgencyName="PE:SUNAT">AUT-REM-2026-01</cbc:CompanyID></cac:PartyLegalEntity></cac:AgentParty>"#,
            "</cac:DespatchParty>",
        )
    );
    assert_eq!(
        fragment(&xml, "<cac:CarrierParty>", "</cac:CarrierParty>"),
        concat!(
            "<cac:CarrierParty><cac:PartyLegalEntity><cbc:CompanyID>0001</cbc:CompanyID></cac:PartyLegalEntity>",
            r#"<cac:AgentParty><cac:PartyLegalEntity><cbc:CompanyID schemeID="10" schemeName="Entidad Autorizadora" schemeAgencyName="PE:SUNAT">AUT-TRA-77</cbc:CompanyID></cac:PartyLegalEntity></cac:AgentParty>"#,
            "</cac:CarrierParty>",
        )
    );
    assert_valid_xsd(&xml, "transportista");

    // Sin MTC: CarrierParty solo con la autorización; sin ninguno, no se escribe.
    let transportista = doc.envio.as_mut().unwrap().transportista.as_mut().unwrap();
    transportista.nro_mtc = None;
    let xml = render(&doc);
    assert!(xml.contains(
        r#"<cac:CarrierParty><cac:AgentParty><cac:PartyLegalEntity><cbc:CompanyID schemeID="10" schemeName="Entidad Autorizadora" schemeAgencyName="PE:SUNAT">AUT-TRA-77</cbc:CompanyID></cac:PartyLegalEntity></cac:AgentParty></cac:CarrierParty>"#
    ));
    assert_valid_xsd(&xml, "transportista-sin-mtc");
    doc.envio
        .as_mut()
        .unwrap()
        .transportista
        .as_mut()
        .unwrap()
        .autorizacion = autorizacion(Some(""), Some("10"));
    assert!(!render(&doc).contains("<cac:CarrierParty>"));
}
