# cpeforge-xml

XML UBL sin firma de comprobantes electrónicos peruanos. Recibe los modelos de
`cpeforge-core`.

## Alcance

Siete builders y 13 plantillas: factura y boleta UBL 2.0/2.1 (con guía
embebida), notas de crédito y débito 2.0/2.1, guía de remisión anterior y
2022, resumen diario, baja y reversión, retención y percepción. Opciones:
escape `html` o desactivado, `strict_variables` y reloj inyectable para las
fechas nulas.

**No incluye** firma, compresión, envío a SUNAT ni PDF.

## Seguridad e integridad del XML

- Con `Autoescape::Html` (valor por defecto) los textos se escapan como
  `htmlspecialchars(ENT_QUOTES)`. Con `Autoescape::Disabled` (el modo que usa
  la fachada `cpeforge`) se insertan tal cual: un `&` o `<` produce XML mal
  formado, así que esos textos deben llegar ya escapados. Son las dos únicas
  estrategias (contrato del crate): un XML UBL no contiene JavaScript, CSS ni
  URL que necesiten otro escape, así que no se añadirán `js`, `css` ni `url`.
- Los textos impresos dentro de `<![CDATA[…]]>` (descripciones, razones
  sociales, direcciones, observaciones, motivos) no se escapan. Un `]]>` en
  el valor se divide en `]]]]><![CDATA[>`: el XML sigue bien formado y
  conserva el texto, sin permitir inyectar elementos UBL. `tests/injection.rs`
  lo comprueba en todos los comprobantes.
- Los importes son `Decimal` exactos; no se usa `float`.
- La firma se referencia como `#CPEFORGE-SIGN` en `cac:Signature`.

## Conformidad SUNAT

- La factura, la boleta y las notas en UBL 2.0 y la guía de remisión anterior
  (`despatch`) existen por compatibilidad. SUNAT exige UBL 2.1 para
  comprobantes de pago y la guía 2022 (`DespatchBuilder` con
  `version = "2022"`) para la guía electrónica.
- La guía 2022 genera la GRE remitente (`tipo_doc = "09"`) y la GRE
  transportista (`"31"`, anexo N.° 14 de la R. S. 123-2022/SUNAT con las rutas
  de la R. S. 108-2026/SUNAT). En la transportista, `company` es el
  transportista emisor; `remitente` (obligatorio) va en
  `Shipment/Delivery/Despatch/DespatchParty`, `pagador_flete` en
  `OriginatorCustomerParty`, `envio.subcontratador` en
  `Consignment/LogisticsOperatorParty` y `envio.transportista.nro_mtc` es su
  registro MTC; no lleva motivo ni modalidad de traslado.
- `SettlementBuilder` genera la liquidación de compra (tipo `04`, UBL 2.1
  `SelfBilledInvoice`, anexo N.º 9-A, literal e), de la R. S.
  123-2022/SUNAT): el comprador que la emite va en
  `AccountingCustomerParty`, el vendedor sin RUC en `AccountingSupplierParty`
  (la condición de su domicilio, catálogo 60, en `AddressTypeCode`) y el
  lugar de la operación en `DeliveryTerms`. Cada línea lleva el IGV y la
  retención del impuesto a la renta (tributo `3000`, `IR`, `TOX`); el
  `TaxAmount` total es el IGV y la renta va en su propio subtotal. Falta el
  emisor, el vendedor o el lugar → `XmlError::Document`. Validado con
  `xmllint` en `tests/settlement.rs` y aceptado por SUNAT beta (compra
  interna `0501` y compra de oro `0503`).
- Factura con detracción por servicio de transporte de carga (operación
  `1004`, bien o servicio `027`): `SaleDetail::transporte_carga` emite, en
  `InvoiceLine/cac:Delivery`, los datos 113 a 118 del anexo N.º 9-A de la
  R. S. 114-2019/SUNAT: destino en `DeliveryLocation/Address`, detalle del
  viaje en `Despatch/Instructions`, origen en `Despatch/DespatchAddress`
  (ubigeos con `PE:INEI`) y un `DeliveryTerms` por valor referencial
  (`01` servicio, `02` carga efectiva, `03` carga útil nominal), en soles.
  Cada parte sale solo si tiene datos; las notas no la emiten. Los tramos y
  los vehículos (datos 119 a 128) no están soportados. Validado con
  `xmllint` en `tests/cargo_transport.rs` y aceptado por SUNAT beta, que
  rechaza la misma factura sin esos datos (3116).
- Resumen diario con las reglas SUNAT vigentes desde el 01/01/2027
  (R. S. 000048-2026/SUNAT): las operaciones gratuitas se informan
  desagregadas en `SummaryDetail` (`mto_oper_gratuitas_gravadas`,
  `_exoneradas`, `_inafectas` y `_exportacion`, `InstructionID` 06 a 09 del
  catálogo 11) y, si hay gratuitas gravadas, el IGV gratuito
  `mto_igv_gratuitas` sale en su propio `cac:TaxTotal` (tributo `9996`,
  `GRA`, `FRE`) con la tasa de `porcentaje_igv`. `mto_oper_gratuitas` sigue
  escribiendo el código 05 para los resúmenes anteriores a esa fecha.
  `SummaryDetail::sunat_2027_issues` (y `Summary::sunat_2027_issues`, con el
  índice del ítem) informa sin escribir el XML el uso del 05, la falta de la
  tasa (2992) y el IGV o el IGV gratuito fuera de la tolerancia de ±1
  (4019); la tasa vigente del emisor la contrasta el llamador. Validado con
  `xmllint` en `tests/resumen_2027.rs`.
- Nombre del adquirente en el resumen diario (campo 10.3, opcional desde
  2027): `SummaryDetail::cliente_nombre` se escribe como
  `cac:Party/cac:PartyLegalEntity/cbc:RegistrationName` dentro de
  `cac:AccountingCustomerParty` solo si no está vacío.
  `sunat_2027_issues` informa `InvalidCustomerName` (2022) si no tiene entre
  3 y 250 caracteres, es solo espacios o lleva tabulaciones o saltos de línea.
- Nota de débito por penalidades (motivo `13` del catálogo 10, desde 2027) sin
  documento modificado: no escribe `cac:BillingReference` (2524) y usa `-`
  como `cbc:ReferenceID`. Las demás notas no cambian. Validado con `xmllint`
  en `tests/reglas_sunat.rs`.
- Todo XML generado valida contra el XSD (`tests/schema.rs`, con `xmllint`)
  salvo los documentos vacíos o incompletos y los textos sin escapar con
  `Autoescape::Disabled`. Para lograrlo:
  - cantidades, porcentajes e importes de cargos de línea se escriben en
    notación posicional (`0.000001`, `100000000000000`), nunca con exponente;
  - los importes con límite de decimales desde `1e14` no se rellenan con
    ceros (`1000000000000000`, no `1000000000000000.0000000000`, que supera
    la precisión de `xsd:decimal` en libxml2);
  - un cargo o descuento sin factor omite `cbc:MultiplierFactorNumeric` en
    vez de dejarlo vacío;
  - una retención o percepción con más de un pago o cobro en un comprobante
    relacionado devuelve `XmlError::MultiplePayments`: el esquema admite un
    `cac:Payment` por comprobante, así que cada pago se informa como un
    comprobante relacionado propio.
- `cpeforge_xml::format` conserva además las conversiones exactas
  (`float_string`, `n_format`, `n_format_limit`) y ofrece las variantes
  válidas para XSD (`xsd_float_string`, `xsd_n_format_limit`).

## Rendimiento

`cargo test --release -p cpeforge-xml --all-features --test bench -- --ignored --nocapture`
(solo render, Apple Silicon, mediana de 5 ejecuciones):

| Comprobante (1000 líneas) | Tiempo |
| --- | --- |
| Factura UBL 2.1 (2,7 MB) | 1,69 ms |
| Factura UBL 2.0 (1,4 MB) | 0,76 ms |
| Nota de crédito 2.1 (2,0 MB) | 1,19 ms |
| Guía 2022 (0,5 MB) | 0,31 ms |
| Resumen diario (1,5 MB) | 0,82 ms |

Pico de memoria al renderizar una factura de 5000 líneas (13,3 MB de XML):
20,7 MB.

## Ejemplos

```bash
cargo run -p cpeforge-xml --example invoice_xml
cargo run -p cpeforge-xml --example despatch_2022_xml
```

## Estado

Versión estable. La API pública sigue SemVer: los errores, resultados y
opciones pueden crecer sin romper el código que la usa (ver el
[README del repositorio](https://github.com/alvarez25leo/cpeforge#estado)).

## Licencia

MIT. Ver `LICENSE` y, para el material de terceros incluido, `LICENSE-THIRD-PARTY` y `NOTICE`.
