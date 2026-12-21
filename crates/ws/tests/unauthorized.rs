//! Un HTTP 401 sin sobre SOAP (fault `HTTP` / `Unauthorized`) es el error de
//! credenciales `0102` en las cuatro operaciones: envío de comprobante, envío
//! de resumen, consulta de ticket y consulta de CDR. Los demás faults HTTP
//! conservan el código `HTTP`. Sin red: el cliente SOAP es simulado.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "pruebas: un fallo debe abortar la prueba"
)]

use cpeforge_core::model::response::ResponseError;
use cpeforge_ws::WsError;
use cpeforge_ws::outcome::TaxStatus;
use cpeforge_ws::services::{
    BillSender, ConsultCdrService, ExtService, SummarySender, UNAUTHORIZED_CODE, UNAUTHORIZED_MSG,
    is_unauthorized_fault,
};
use cpeforge_ws::soap::{SoapStatus, WsClient};

/// Cliente que responde a toda operación con el mismo fault.
#[derive(Clone)]
struct Faulty {
    code: &'static str,
    message: &'static str,
    detail: Option<&'static str>,
}

impl Faulty {
    fn fault(&self) -> WsError {
        WsError::SoapFault {
            code: self.code.to_owned(),
            message: self.message.to_owned(),
            detail: self.detail.map(str::to_owned),
        }
    }
}

impl WsClient for Faulty {
    async fn send_bill(&self, _: &str, _: &[u8]) -> Result<Option<Vec<u8>>, WsError> {
        Err(self.fault())
    }
    async fn send_summary(&self, _: &str, _: &[u8]) -> Result<Option<String>, WsError> {
        Err(self.fault())
    }
    async fn get_status(&self, _: &str) -> Result<Option<SoapStatus>, WsError> {
        Err(self.fault())
    }
    async fn consult(
        &self,
        _: bool,
        _: &str,
        _: &str,
        _: &str,
        _: i32,
    ) -> Result<Option<SoapStatus>, WsError> {
        Err(self.fault())
    }
}

/// Errores de las cuatro operaciones con su `TaxStatus`.
async fn outcomes(client: Faulty) -> Vec<(&'static str, ResponseError, TaxStatus)> {
    let bill = BillSender::new(client.clone())
        .send("20000000001-01-F001-1", b"<x/>")
        .await
        .unwrap();
    let summary = SummarySender::new(client.clone())
        .send("20000000001-RC-20240101-1", b"<x/>")
        .await
        .unwrap();
    let status = ExtService::new(client.clone())
        .get_status("1700000000001")
        .await
        .unwrap();
    let consult = ConsultCdrService::new(client.clone())
        .get_status("20000000001", "01", "F001", 1)
        .await
        .unwrap();
    let consult_cdr = ConsultCdrService::new(client)
        .get_status_cdr("20000000001", "01", "F001", 1)
        .await
        .unwrap();
    vec![
        (
            "sendBill",
            bill.base.error.clone().unwrap(),
            TaxStatus::of_bill(&bill),
        ),
        (
            "sendSummary",
            summary.base.error.clone().unwrap(),
            TaxStatus::of_summary(&summary),
        ),
        (
            "getStatus (ticket)",
            status.bill.base.error.clone().unwrap(),
            TaxStatus::of_status(&status),
        ),
        (
            "getStatus (consulta)",
            consult.bill.base.error.clone().unwrap(),
            TaxStatus::of_consult(&consult),
        ),
        (
            "getStatusCdr",
            consult_cdr.bill.base.error.clone().unwrap(),
            TaxStatus::of_consult(&consult_cdr),
        ),
    ]
}

#[tokio::test]
async fn http_401_is_the_credentials_error_in_every_operation() {
    for message in [
        "Unauthorized",
        " unauthorized ",
        "UNAUTHORIZED",
        "\t\r\n\0\u{b}Unauthorized\n",
    ] {
        // El `detail` se descarta: el mensaje es siempre el fijo.
        let client = Faulty {
            code: "HTTP",
            message,
            detail: Some(r#"{"x":"y"}"#),
        };
        for (operation, error, status) in outcomes(client).await {
            assert_eq!(
                error.code.as_deref(),
                Some(UNAUTHORIZED_CODE),
                "{operation} {message:?}"
            );
            assert_eq!(
                error.message.as_deref(),
                Some(UNAUTHORIZED_MSG),
                "{operation} {message:?}"
            );
            assert_eq!(status, TaxStatus::Exception, "{operation} {message:?}");
        }
    }
}

#[tokio::test]
async fn other_http_faults_keep_the_http_code() {
    for message in [
        "Unauthorized Access",
        "Service Unavailable",
        "Unauthorized.",
    ] {
        let client = Faulty {
            code: "HTTP",
            message,
            detail: None,
        };
        for (operation, error, status) in outcomes(client).await {
            assert_eq!(error.code.as_deref(), Some("HTTP"), "{operation}");
            assert_eq!(error.message.as_deref(), Some(message), "{operation}");
            assert_eq!(status, TaxStatus::Indeterminate, "{operation}");
        }
    }
}

#[test]
fn unauthorized_fault_requires_exact_http_code() {
    assert!(is_unauthorized_fault("HTTP", "Unauthorized"));
    assert!(is_unauthorized_fault("HTTP", " \x0bunAuthorized\0 "));
    // El `faultcode` se compara exacto.
    assert!(!is_unauthorized_fault("http", "Unauthorized"));
    assert!(!is_unauthorized_fault(" HTTP", "Unauthorized"));
    assert!(!is_unauthorized_fault("soap:Client", "Unauthorized"));
    // Solo se recortan espacio, \t, \n, \r, \0 y \x0B: otros espacios no.
    assert!(!is_unauthorized_fault("HTTP", "\u{a0}Unauthorized"));
    assert!(!is_unauthorized_fault("HTTP", "Unauthorized Access"));
    assert!(!is_unauthorized_fault("HTTP", ""));
}

#[tokio::test]
async fn soap_faults_with_unauthorized_text_are_not_http_401() {
    // Un fault SOAP con código propio conserva su código aunque el texto sea
    // `Unauthorized`.
    let client = Faulty {
        code: "soap:Client.0111",
        message: "Unauthorized",
        detail: None,
    };
    for (operation, error, _) in outcomes(client).await {
        assert_eq!(error.code.as_deref(), Some("0111"), "{operation}");
        assert_eq!(
            error.message.as_deref(),
            Some("Unauthorized"),
            "{operation}"
        );
    }
}
