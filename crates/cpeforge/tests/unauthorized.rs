//! `See` ante un HTTP 401 sin sobre SOAP: error `0102` con la descripción del
//! catálogo de códigos o, sin ella, el mensaje fijo de credenciales. Sin red.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "pruebas: un fallo debe abortar la prueba"
)]

use std::sync::Arc;

use cpeforge::factory::SendResult;
use cpeforge::resolver::DocumentKind;
use cpeforge::{ErrorCodeProvider, See};
use cpeforge_core::model::response::ResponseError;
use cpeforge_gre_api::{HttpRequest, HttpResponse, HttpTransport, TransportError};
use cpeforge_ws::outcome::TaxStatus;
use cpeforge_ws::services::{UNAUTHORIZED_CODE, UNAUTHORIZED_MSG};

/// Responde a todo con un estado HTTP y una página HTML (sin sobre SOAP).
#[derive(Clone)]
struct HtmlError {
    status: u16,
    reason: &'static str,
}

impl HttpTransport for HtmlError {
    async fn send(&self, _: HttpRequest) -> Result<HttpResponse, TransportError> {
        Ok(HttpResponse {
            status: self.status,
            reason: self.reason.into(),
            headers: vec![("Content-Type".into(), "text/html".into())],
            body: b"<html><body>error</body></html>".to_vec(),
        })
    }
}

/// Catálogo con una respuesta fija para todo código.
struct Fixed(Option<&'static str>);

impl ErrorCodeProvider for Fixed {
    fn get_value(&self, code: &str) -> Option<String> {
        assert_eq!(code, UNAUTHORIZED_CODE, "solo se consulta el código 0102");
        self.0.map(str::to_owned)
    }
}

/// Errores del envío de factura y de resumen y de la consulta de ticket.
async fn errors(
    transport: HtmlError,
    provider: Option<Arc<dyn ErrorCodeProvider>>,
) -> Vec<(&'static str, ResponseError, TaxStatus)> {
    let mut see = See::new(transport);
    see.set_service("http://127.0.0.1:9/soap").set_clave_sol(
        "20000000001",
        "MODDATOS",
        "clave-ficticia",
    );
    see.set_code_provider(provider);
    let bill = match see
        .send_xml(DocumentKind::Invoice, "20000000001-01-F001-1", b"<x/>")
        .await
        .unwrap()
    {
        SendResult::Bill(bill) => bill,
        other => panic!("se esperaba BillResult: {other:?}"),
    };
    let summary = match see
        .send_xml(DocumentKind::Summary, "20000000001-RC-20240101-1", b"<x/>")
        .await
        .unwrap()
    {
        SendResult::Summary(summary) => summary,
        other => panic!("se esperaba SummaryResult: {other:?}"),
    };
    let status = see.get_status("1700000000001").await.unwrap();
    vec![
        (
            "factura",
            bill.base.error.clone().unwrap(),
            TaxStatus::of_bill(&bill),
        ),
        (
            "resumen",
            summary.base.error.clone().unwrap(),
            TaxStatus::of_summary(&summary),
        ),
        (
            "ticket",
            status.bill.base.error.clone().unwrap(),
            TaxStatus::of_status(&status),
        ),
    ]
}

const UNAUTHORIZED: HtmlError = HtmlError {
    status: 401,
    reason: "Unauthorized",
};

#[tokio::test]
async fn http_401_without_provider_uses_the_fixed_message() {
    for (operation, error, status) in errors(UNAUTHORIZED, None).await {
        assert_eq!(
            error.code.as_deref(),
            Some(UNAUTHORIZED_CODE),
            "{operation}"
        );
        assert_eq!(
            error.message.as_deref(),
            Some(UNAUTHORIZED_MSG),
            "{operation}"
        );
        assert_eq!(status, TaxStatus::Exception, "{operation}");
    }
}

#[tokio::test]
async fn http_401_with_provider_uses_the_catalog_text() {
    let provider: Arc<dyn ErrorCodeProvider> = Arc::new(Fixed(Some("Credenciales ficticias")));
    let results = errors(UNAUTHORIZED, Some(provider)).await;
    // El envío de factura y de resumen usa el catálogo.
    for (operation, error, status) in &results[..2] {
        assert_eq!(
            error.code.as_deref(),
            Some(UNAUTHORIZED_CODE),
            "{operation}"
        );
        assert_eq!(
            error.message.as_deref(),
            Some("Credenciales ficticias"),
            "{operation}"
        );
        assert_eq!(*status, TaxStatus::Exception, "{operation}");
    }
    // La consulta de ticket de `See` no usa el catálogo de códigos.
    let (_, error, status) = &results[2];
    assert_eq!(error.code.as_deref(), Some(UNAUTHORIZED_CODE));
    assert_eq!(error.message.as_deref(), Some(UNAUTHORIZED_MSG));
    assert_eq!(*status, TaxStatus::Exception);
}

#[tokio::test]
async fn http_401_with_empty_catalog_text_uses_the_fixed_message() {
    for text in [None, Some(""), Some("0")] {
        let provider: Arc<dyn ErrorCodeProvider> = Arc::new(Fixed(text));
        for (operation, error, _) in errors(UNAUTHORIZED, Some(provider)).await {
            assert_eq!(
                error.code.as_deref(),
                Some(UNAUTHORIZED_CODE),
                "{operation} {text:?}"
            );
            assert_eq!(
                error.message.as_deref(),
                Some(UNAUTHORIZED_MSG),
                "{operation} {text:?}"
            );
        }
    }
}

/// Catálogo que no debe consultarse.
struct Untouched;

impl ErrorCodeProvider for Untouched {
    fn get_value(&self, code: &str) -> Option<String> {
        panic!("no se esperaba consultar el código {code}")
    }
}

#[tokio::test]
async fn other_http_errors_keep_the_http_code() {
    for (status, reason) in [(401, "Unauthorized Access"), (503, "Service Unavailable")] {
        for provider in [
            None,
            Some(Arc::new(Untouched) as Arc<dyn ErrorCodeProvider>),
        ] {
            for (operation, error, tax) in errors(HtmlError { status, reason }, provider).await {
                assert_eq!(error.code.as_deref(), Some("HTTP"), "{operation} {reason}");
                assert_eq!(error.message.as_deref(), Some(reason), "{operation}");
                assert_eq!(tax, TaxStatus::Indeterminate, "{operation}");
            }
        }
    }
}
