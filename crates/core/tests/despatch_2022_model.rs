//! JSON de los datos nuevos de la guía 2022: contenedores como texto u
//! objeto, autorizaciones especiales, georreferencia y GTIN.

#![cfg(feature = "serde")]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "pruebas: un fallo debe abortar la prueba"
)]

use std::str::FromStr;

use cpeforge_core::Decimal;
use cpeforge_core::model::despatch::{
    Autorizacion, Contenedor, ContenedorItem, DespatchDetail, Direction, Shipment, Transportist,
};
use serde_json::json;

#[test]
fn containers_accept_text_and_objects_in_the_same_list() {
    let shipment: Shipment = serde_json::from_value(json!({
        "contenedores": [
            "0000001",
            {"numero": "MSKU1234567", "precinto": "PE45879"},
            {"numero": "TGHU7654321"}
        ]
    }))
    .unwrap();
    assert_eq!(
        shipment.contenedores,
        Some(vec![
            ContenedorItem::Precinto("0000001".into()),
            ContenedorItem::Contenedor(Contenedor {
                numero: Some("MSKU1234567".into()),
                precinto: Some("PE45879".into()),
            }),
            ContenedorItem::Contenedor(Contenedor {
                numero: Some("TGHU7654321".into()),
                precinto: None,
            }),
        ])
    );
    // El texto se serializa como texto, igual que antes.
    let value = serde_json::to_value(&shipment).unwrap();
    assert_eq!(value["contenedores"][0], json!("0000001"));
    assert_eq!(
        value["contenedores"][1],
        json!({"numero": "MSKU1234567", "precinto": "PE45879"})
    );
    let again: Shipment = serde_json::from_value(value).unwrap();
    assert_eq!(again, shipment);
}

#[test]
fn container_objects_reject_unknown_fields_and_other_types() {
    for invalid in [
        json!({"contenedores": [{"numero": "X", "sello": "Y"}]}),
        json!({"contenedores": [1]}),
        json!({"contenedores": [null]}),
    ] {
        assert!(
            serde_json::from_value::<Shipment>(invalid.clone()).is_err(),
            "{invalid}"
        );
    }
}

#[test]
fn conversions_build_container_items() {
    assert_eq!(
        ContenedorItem::from("A"),
        ContenedorItem::Precinto("A".into())
    );
    assert_eq!(
        ContenedorItem::from(String::from("B")),
        ContenedorItem::Precinto("B".into())
    );
    assert_eq!(
        ContenedorItem::from(Contenedor::default()),
        ContenedorItem::Contenedor(Contenedor::default())
    );
}

#[test]
fn authorizations_coordinates_and_gtin_use_model_names() {
    let shipment: Shipment = serde_json::from_value(json!({
        "autorizacion": {"numero": "AUT-REM-2026-01", "codEmisor": "06"},
        "transportista": {"autorizacion": {"numero": "AUT-TRA-77", "codEmisor": "10"}},
        "partida": {"ubigueo": "150203", "latitud": "-12.04637", "longitud": "-77.04279412"}
    }))
    .unwrap();
    assert_eq!(
        shipment.autorizacion,
        Some(Autorizacion {
            numero: Some("AUT-REM-2026-01".into()),
            cod_emisor: Some("06".into()),
        })
    );
    assert_eq!(
        shipment
            .transportista
            .as_ref()
            .and_then(|t: &Transportist| t.autorizacion.as_ref())
            .and_then(|a| a.numero.as_deref()),
        Some("AUT-TRA-77")
    );
    let partida = shipment.partida.unwrap();
    assert_eq!(
        partida.latitud,
        Some(Decimal::from_str("-12.04637").unwrap())
    );
    assert_eq!(
        partida.longitud,
        Some(Decimal::from_str("-77.04279412").unwrap())
    );
    assert!(
        serde_json::from_value::<Autorizacion>(json!({"numero": "1", "entidad": "06"})).is_err()
    );

    let detail: DespatchDetail =
        serde_json::from_value(json!({"codProdGS1": "7750182000014"})).unwrap();
    assert_eq!(detail.cod_prod_gs1.as_deref(), Some("7750182000014"));
    assert_eq!(
        serde_json::to_value(&detail).unwrap()["codProdGS1"],
        json!("7750182000014")
    );
}

#[test]
fn direction_constructor_leaves_coordinates_empty() {
    let point = Direction::new(Some("150101".into()), Some("AV LIMA".into()));
    assert_eq!((point.latitud, point.longitud), (None, None));
}
