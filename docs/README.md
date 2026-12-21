# Equivalencias con Greenter

CPEForge es un proyecto independiente que tomó como referencia funcional el
SDK PHP [Greenter](https://github.com/thegreenter/greenter) v5.5.0 (MIT). Esta
página sirve solo para orientarse si se viene de ese proyecto: indica qué
crate de CPEForge cubre cada paquete y qué identificadores cambiaron. CPEForge
no está afiliado a Greenter ni a SUNAT.

## Paquetes

| Paquete Greenter (PHP) | Crate CPEForge (Rust) | Directorio |
| --- | --- | --- |
| `greenter/core` | `cpeforge-core` | `crates/core` |
| `greenter/xml` | `cpeforge-xml` | `crates/xml` |
| `thegreenter/xmldsig` | `cpeforge-xmldsig` | `crates/xmldsig` |
| `greenter/gre-api` | `cpeforge-gre-api` | `crates/gre-api` |
| `greenter/ws` | `cpeforge-ws` | `crates/ws` |
| `greenter/lite` | `cpeforge` (paquete principal) | `crates/cpeforge` |
| `greenter/validator` | `cpeforge-validator` | `crates/validator` |
| `greenter/xcodes` | `cpeforge-xcodes` | `crates/xcodes` |
| `greenter/xml-parser` | `cpeforge-xml-parser` | `crates/xml-parser` |
| `greenter/cpe-validator` | `cpeforge-cpe-validator` | `crates/cpe-validator` |
| `greenter/ubl-validator` | `cpeforge-ubl-validator` | `crates/ubl-validator` |
| `greenter/report` | `cpeforge-report` | `crates/report` |
| — | `cpeforge-xml-limits` (apoyo, sin equivalente) | `crates/xml-limits` |
| `greenter/htmltopdf` | sin implementar | — |
| `greenter/data` | sin equivalente (datos de ejemplo) | — |

Los crates `greenter-rs-*` publicados antes del cambio de nombre ya no
existen en crates.io; sus sucesores son los `cpeforge-*` de la tabla.

## Identificadores que cambiaron

| Antes | CPEForge |
| --- | --- |
| Id de la firma `GreenterSign` | `CPEForgeSign` |
| Referencia UBL `#GreenterSign` | `#CPEForgeSign` |
| User-Agent `Greenter-Client/1.0.0/PHP` (API GRE) | `CPEForge/0.1.0` |
| Nombres de clase `Greenter\Model\…`, `Greenter\Sunat\GRE\…` en errores y en `DocumentKind::from_class_name` | `CPEForge\Model\…`, `CPEForge\Sunat\GRE\…` |
| Función XSLT `Greenter\Validator\Xml\XsltFunctions::matches` | `CPEForge\Validator\Xml\XsltFunctions::matches` |
| `php_class()` (`cpe-validator`, `gre-api`, `xml-parser`) | `error_class()` |
| `XmlParserError::php_message()` | `error_message()` |
| `ApiError::Php` (`gre-api`) / `XmlParserError::Php` | `ApiError::Decode` / `XmlParserError::Runtime` |
| `PhpTypeError` (`validator`) | `SetterTypeError` |
| `response_code::php_int_cast` (`core`) | `response_code::int_cast` |
| `format::php_float_string` (`xml`) | `format::float_string` |
| `X509ContentType::from_php` (`xmldsig`) | `X509ContentType::from_code` |
| `key::php_base64_decode` (`xmldsig`) | `key::lenient_base64_decode` |
| módulo `report::php` | `report::format` |

Las reglas XSL que llamen a la función `matches` con el nombre anterior deben
actualizarse al nuevo nombre.

## Cambios incorporados de la versión 5.4.0

| Cambio | Crates | Detalle |
| --- | --- | --- |
| Indicador de emisión excepcional en percepción (campo 7 de «Percepciones1_0») | `core`, `xml`, `xml-parser`, `validator` | `Perception::ind_excepcional` (`01`, reglas 3322-3324). Se escribe como `sac:ExceptionalIndicator` tras `cbc:IssueTime` solo si tiene valor; el validador exige 2 caracteres. |
| Número de pago o cobro | `core`, `xml`, `xml-parser`, `validator` | `Payment::numero` va en `cac:Payment/cbc:ID`; sin valor se usa la posición (1). El validador exige `> 0`; el parser lo lee del propio `cac:Payment`, igual que `cbc:PaidDate`. |
| Un pago o cobro por comprobante relacionado | `validator` | `Count` máximo 1 en `RetentionDetail::pagos` y `PerceptionDetail::cobros` (el XSD admite un `cac:Payment`). `cpeforge-xml` ya rechazaba más de uno con `XmlError::MultiplePayments`. |
| `TaxAmount` de EXO, INA y EXP con formato n(12,2) | `xml` | `0.00` en lugar de `0` en factura, notas UBL 2.1 y liquidación de compra. |
| Dirección de entrega con partes opcionales | `xml` | En la factura UBL 2.1 cada parte de `cac:Delivery/…/cac:Address` es opcional: la exportación de servicios puede declarar solo el país. |
| Dirección del agente de retención y percepción | `xml` | `cbc:CityName` es la provincia y `cbc:CountrySubentity` el departamento. |

**Compatibilidad:** quien haya invertido a propósito `departamento` y
`provincia` en la dirección del emisor de retenciones o percepciones para
compensar el orden anterior debe volver a asignarlos a su campo real. Los
parsers de retención y percepción siguen leyendo `cbc:CityName` como
departamento, igual que la referencia.

## Cambios incorporados de la versión 5.5.0

| Cambio | Crates | Detalle |
| --- | --- | --- |
| Factura: contrato, participantes, agente de ventas, incoterm, medio de pago y dirección de destino | `core`, `xml`, `xml-parser` | `BaseSale::contrato` y `participantes`, `Invoice::agente_ventas`, `incoterm`, `medio_pago` y `direccion_destino`. Las notas 2.1 llevan contrato y participantes; la nota de débito, detracción (`Note::detraccion`). |
| Transporte de carga con tramos y vehículos (datos 119 a 128) | `core`, `xml`, `xml-parser`, `report` | `CargoTransport` cambia: `origen` y `destino` son `Address`, los valores se llaman `valor_referencial`, `valor_carga_efectiva` y `valor_carga_util` (los nombres JSON anteriores siguen aceptándose) y se agregan `tramos` (`TramoTransporte`, `VehiculoTransporte`). |
| Línea del comprobante | `core`, `xml` | GTIN con `schemeID` por longitud, tributo `9996` en las afectaciones 17 y 40 gratuitas, `NIU` en la base del ICBPER, porcentajes con 5 decimales y atributos con cantidad y hora de inicio. `SaleDetail::factor_icbper` vale `0.5` por defecto. |
| Resumen diario: gratuitas agrupadas | `core`, `xml`, `validator` | `SummaryDetail::gratuitas` (`SummaryGratuitas`) tiene prioridad sobre los campos sueltos; el bloque `9996` sale solo con IGV gratuito. Sin documento del adquirente no se escribe `AccountingCustomerParty`. El validador exige gratuitas no negativas y un nombre de adquirente de 3 a 250 caracteres. |
| Retención y percepción: redondeo y receptor | `core`, `xml`, `validator` | `redondeo` (entre -1 y 1) como `cbc:PayableRoundingAmount`, que el XSD 2.3.0 aún no define. El receptor lleva nombre comercial (`Client::nombre_comercial`, hasta 1500 caracteres) y domicilio. |
| Domicilios y razón social | `xml` | Las partes vacías de un domicilio no se escriben; el nombre comercial del emisor solo si tiene valor; leyendas, observación y motivo de la nota 2.1 en CDATA. |
| Escape por defecto en las fachadas | `cpeforge`, `xml` | `See` y `Api` escapan los textos (`Autoescape::Html`). Quien enviaba los textos ya escapados debe fijar `Autoescape::Disabled`. |
| Credenciales SOL rechazadas | `ws`, `cpeforge` | Un HTTP 401 de SUNAT se informa como el código `0102` (usuario o clave incorrectos). |
| GRE 2022 | `core`, `xml`, `report` | Autorización especial del vehículo y del transportista, contenedores con precinto, coordenadas de partida y llegada, y código GS1 del bien. |
| Códigos de error | `xcodes` | La referencia ya busca el código como clave literal (antes admitía inyección XPath); se retiró esa diferencia registrada. |

**Compatibilidad:** los literales exhaustivos de los modelos de `core` deben
agregar los campos nuevos (o usar `..Default::default()`), y quien construya
`CargoTransport` debe pasar a `Address` y a los nombres nuevos de los valores.
Una plantilla de reporte propia que lea `valorRefServicio`,
`valorRefCargaEfectiva`, `valorRefCargaUtil` o `codLocal`/`ruc` del origen o
destino del transporte de carga imprime vacío: debe usar `valorReferencial`,
`valorCargaEfectiva`, `valorCargaUtil` y los campos de `Address`.

Mejora propia de CPEForge en la misma versión (no viene de la referencia):
`cpeforge-xmldsig` rechaza una firma con más de un `ds:SignedInfo`
(CVE-2019-3465), tanto en el perfil SUNAT (`SignedXml::verify_xml` da
`false`) como en `XmlSecurityDsig::validate_reference`
(`Error::MultipleSignedInfo`).

No aplican en CPEForge: el registro de builders por subclase y los avisos de
métodos obsoletos de la fachada, porque los modelos de Rust no tienen
herencia.

## Herramienta de contraste

`oracle/`, `example/php/` y los `scripts/*_parity.sh` ejecutan la referencia
PHP sobre los mismos casos que Rust. Se conservan como herramienta de
contraste; no forman parte de los crates publicados. La salida de la
referencia se traduce a la identidad CPEForge antes de compararla
(`oracle/identidad.py`), y en los oráculos que firman de extremo a extremo la
referencia firma ya con `CPEForgeSign`/`#CPEForgeSign`
(`oracle/php/identidad.php`), así que firmas, digest y ZIP se siguen
comparando byte a byte.
