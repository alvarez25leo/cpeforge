//! Factura y boleta en UBL 2.0 (`InvoiceParser`).
//!
//! A diferencia de los demás parsers, las consultas registran el prefijo
//! `xt` con el espacio de nombres del raíz y distinguen una lista vacía de
//! una consulta sin resultado (prefijo fuera de ámbito). En ese segundo caso
//! las operaciones sobre la lista fallan con el `Error`/`TypeError` del
//! contrato de compatibilidad.

use cpeforge_core::model::client::Client;
use cpeforge_core::model::company::{Address, Company};
use cpeforge_core::model::sale::{
    BaseSale, CargoTransport, Contrato, Detraction, Invoice, Legend, MedioPago, Prepayment,
    RelatedDocument, SaleDetail, SalePerception, TramoTransporte, VehiculoTransporte,
};
use rust_decimal::Decimal;

use crate::convert::{self, DateContext, explode_part, loose_eq, to_float};
use crate::dom::Node;
use crate::error::XmlParserError;
use crate::reader::{Lookup, evaluate, evaluate_scoped};

super::parser!(InvoiceParser, Invoice, "Invoice");

const CLASS: &str = "CPEForge\\Xml\\Parser\\InvoiceParser";

/// Resultado de una consulta: `None` si un prefijo no está en ámbito.
type List<'a> = Option<Vec<Node<'a>>>;

struct Xpt<'a> {
    xml: &'a Lookup<'a>,
    root_ns: &'a str,
}

impl<'a> Xpt<'a> {
    fn query(&self, query: &str, context: Option<Node<'a>>) -> Result<List<'a>, XmlParserError> {
        evaluate(self.xml.document, query, context, &[("xt", self.root_ns)])
    }

    /// Valor del primer nodo o `default`; error si la consulta no tuvo
    /// resultado.
    fn def_value(list: List<'a>, default: &str) -> Result<String, XmlParserError> {
        let list = list.ok_or_else(|| type_error("defValue"))?;
        Ok(list.first().map_or_else(|| default.to_owned(), Node::value))
    }

    /// Valor del primer nodo de la consulta, o cadena vacía.
    fn value(&self, query: &str, context: Option<Node<'a>>) -> Result<String, XmlParserError> {
        Self::def_value(self.query(query, context)?, "")
    }

    /// Importe del primer nodo de la consulta, o de `default`.
    fn float(
        &self,
        query: &str,
        context: Option<Node<'a>>,
        default: &str,
    ) -> Result<rust_decimal::Decimal, XmlParserError> {
        to_float(&Self::def_value(self.query(query, context)?, default)?)
    }

    /// Atributo `name` del primer nodo si es un elemento, o cadena vacía.
    fn attribute(
        &self,
        query: &str,
        context: Option<Node<'a>>,
        name: &str,
    ) -> Result<String, XmlParserError> {
        let list = self
            .query(query, context)?
            .ok_or_else(|| type_error("defNodeAttribute"))?;
        Ok(match list.first() {
            Some(node) if node.is_element() => node.attribute(name),
            _ => String::new(),
        })
    }

    /// Primer nodo de la consulta; error si la consulta no tuvo resultado.
    fn item(
        &self,
        query: &str,
        context: Option<Node<'a>>,
    ) -> Result<Option<Node<'a>>, XmlParserError> {
        let list = self.query(query, context)?.ok_or_else(|| {
            XmlParserError::runtime("Error", "Call to a member function item() on false")
        })?;
        Ok(list.first().copied())
    }

    /// Valor del primer nodo, o `None` si está vacío.
    fn nullable(
        &self,
        query: &str,
        context: Option<Node<'a>>,
    ) -> Result<Option<String>, XmlParserError> {
        let value = self.value(query, context)?;
        Ok((!value.is_empty()).then_some(value))
    }

    /// Importe del primer nodo, o `None` si está vacío.
    fn nullable_float(
        &self,
        query: &str,
        context: Option<Node<'a>>,
    ) -> Result<Option<Decimal>, XmlParserError> {
        self.nullable(query, context)?
            .map(|value| to_float(&value))
            .transpose()
    }

    /// Una parte de una consulta mayor (un predicado): se evalúa desde
    /// `at`, pero sus prefijos se resuelven en el ámbito del contexto
    /// original `scope`, como el resto de la consulta.
    fn scoped(
        &self,
        query: &str,
        at: Node<'a>,
        scope: Node<'a>,
    ) -> Result<List<'a>, XmlParserError> {
        evaluate_scoped(self.xml.document, query, at, scope, &[("xt", self.root_ns)])
    }

    /// Si los prefijos de todas las partes están definidos en `scope`: con
    /// uno indefinido, la consulta completa no tiene resultado.
    fn defined(&self, parts: &[&str], scope: Node<'a>) -> Result<bool, XmlParserError> {
        for part in parts {
            if self.scoped(part, scope, scope)?.is_none() {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// Primer nodo de `query` con un hijo `child`, si hay alguno (`query[child]`).
    fn item_with(
        &self,
        query: &str,
        child: &str,
        context: Option<Node<'a>>,
    ) -> Result<Option<Node<'a>>, XmlParserError> {
        let scope = context.unwrap_or_else(|| self.xml.root());
        let list = match self.query(query, context)? {
            Some(list) if self.defined(&[child], scope)? => list,
            _ => {
                return Err(XmlParserError::runtime(
                    "Error",
                    "Call to a member function item() on false",
                ));
            }
        };
        for node in list {
            if !self
                .scoped(child, node, scope)?
                .unwrap_or_default()
                .is_empty()
            {
                return Ok(Some(node));
            }
        }
        Ok(None)
    }

    /// Primer `leaf` de los `query` cuyo hijo `key` vale exactamente `value`
    /// (`query[key="value"]/leaf`), o `None` si está vacío.
    fn nullable_float_where(
        &self,
        query: &str,
        (key, value): (&str, &str),
        leaf: &str,
        context: Option<Node<'a>>,
    ) -> Result<Option<Decimal>, XmlParserError> {
        let scope = context.unwrap_or_else(|| self.xml.root());
        let list = match self.query(query, context)? {
            Some(list) if self.defined(&[key, leaf], scope)? => list,
            _ => return Err(type_error("defValue")),
        };
        for node in list {
            let keys = self.scoped(key, node, scope)?.unwrap_or_default();
            if keys.iter().any(|k| k.value() == value)
                && let Some(found) = self.scoped(leaf, node, scope)?.unwrap_or_default().first()
            {
                let text = found.value();
                return if text.is_empty() {
                    Ok(None)
                } else {
                    to_float(&text).map(Some)
                };
            }
        }
        Ok(None)
    }

    /// Nodos de la consulta; sin resultado, ninguno.
    fn each(
        &self,
        query: &str,
        context: Option<Node<'a>>,
    ) -> Result<Vec<Node<'a>>, XmlParserError> {
        Ok(self.query(query, context)?.unwrap_or_default())
    }
}

fn type_error(method: &str) -> XmlParserError {
    XmlParserError::runtime(
        "TypeError",
        format!(
            "{CLASS}::{method}(): Argument #1 ($nodeList) must be of type DOMNodeList, false given"
        ),
    )
}

fn parse(xml: &Lookup<'_>, dates: &DateContext) -> Result<Invoice, XmlParserError> {
    let root_ns = xml.root().namespace().ok_or_else(|| {
        XmlParserError::runtime(
            "TypeError",
            "DOMXPath::registerNamespace(): Argument #2 ($namespace) must be of type string, null given",
        )
    })?;
    let x = Xpt { xml, root_ns };
    let id = x.value("/xt:Invoice/cbc:ID", None)?;
    let tipo_doc = x.value("/xt:Invoice/cbc:InvoiceTypeCode", None)?;
    let tipo_moneda = x.value("/xt:Invoice/cbc:DocumentCurrencyCode", None)?;
    let fecha_emision = dates.parse(&x.value("/xt:Invoice/cbc:IssueDate", None)?)?;
    let company = company(&x)?;
    let client = client(&x)?;
    let mut inv = Invoice {
        base: BaseSale {
            serie: explode_part(&id, 0),
            correlativo: explode_part(&id, 1),
            tipo_doc: Some(tipo_doc),
            tipo_moneda: Some(tipo_moneda),
            fecha_emision: Some(fecha_emision),
            company: Some(company),
            client: Some(client),
            ..BaseSale::default()
        },
        ..Invoice::default()
    };

    let extensions = x.item("/xt:Invoice/ext:UBLExtensions", None)?;
    let additional = x.item("//sac:AdditionalInformation", extensions)?;
    load_totals(&x, &mut inv, additional)?;
    load_tributos(&x, &mut inv)?;
    let monetary_total = x.item("/xt:Invoice/cac:LegalMonetaryTotal", None)?;
    inv.tipo_operacion = Some(x.value("sac:SUNATTransaction/cbc:ID", additional)?);
    inv.sum_dscto_global = Some(x.float("cbc:AllowanceTotalAmount", monetary_total, "0")?);
    inv.total_anticipos = Some(x.float("cbc:PrepaidAmount", monetary_total, "0")?);
    inv.anticipos = Some(prepayments(&x)?);
    inv.base.mto_otros_tributos = Some(x.float("cbc:ChargeTotalAmount", monetary_total, "0")?);
    inv.base.mto_imp_venta = Some(x.float("cbc:PayableAmount", monetary_total, "0")?);
    inv.base.details = Some(details(&x)?);
    inv.base.legends = Some(legends(&x, additional)?);

    // loadExtras()
    inv.base.compra = Some(x.value("/xt:Invoice/cac:OrderReference/cbc:ID", None)?);
    let due = x.value("/xt:Invoice/cac:PaymentMeans/cbc:PaymentDueDate", None)?;
    if !convert::is_empty(&due) {
        inv.fec_vencimiento = Some(dates.parse(&due)?);
    }
    let mut guias = Vec::new();
    // Una consulta sin resultado cuenta como lista vacía.
    for guia in x.each("/xt:Invoice/cac:DespatchDocumentReference", None)? {
        let at = Some(guia);
        guias.push(RelatedDocument {
            tipo_doc: Some(x.value("cbc:DocumentTypeCode", at)?),
            nro_doc: Some(x.value("cbc:ID", at)?),
        });
    }
    inv.base.guias = Some(guias);

    let incoterm = x.value("/xt:Invoice/cac:DeliveryTerms/cbc:ID", None)?;
    if !incoterm.is_empty() {
        inv.incoterm = Some(incoterm);
    }
    // Agente de ventas y medio de pago con su autorización (operación 0302).
    let agent = "/xt:Invoice/cac:AccountingSupplierParty/cac:Party/cac:AgentParty/cac:PartyIdentification/cbc:ID";
    if !x.each(agent, None)?.is_empty() {
        inv.agente_ventas = Some(Client {
            tipo_doc: Some(x.attribute(agent, None, "schemeID")?),
            num_doc: Some(x.value(agent, None)?),
            ..Client::default()
        });
    }
    if let Some(means) = x.item_with("/xt:Invoice/cac:PaymentMeans", "cbc:PaymentID", None)? {
        let at = Some(means);
        inv.medio_pago = Some(MedioPago {
            codigo: Some(x.value("cbc:PaymentMeansCode", at)?),
            autorizacion: Some(x.value("cbc:PaymentID", at)?),
        });
    }

    load_contrato(&x, &mut inv)?;
    Ok(inv)
}

/// Contrato de colaboración (`cac:ContractDocumentReference`) y los otros
/// participantes (`cac:ShareholderParty` del adquirente).
fn load_contrato(x: &Xpt<'_>, inv: &mut Invoice) -> Result<(), XmlParserError> {
    if let Some(node) = x.item("/xt:Invoice/cac:ContractDocumentReference", None)? {
        let at = Some(node);
        let descripcion = x.value("cbc:DocumentDescription", at)?;
        let porcentaje = x.value(
            "cac:IssuerParty/cac:PartyLegalEntity/cac:ShareholderParty/cbc:PartecipationPercent",
            at,
        )?;
        inv.base.contrato = Some(Contrato {
            numero: Some(x.value("cbc:ID", at)?),
            tipo: Some(x.value("cbc:DocumentTypeCode", at)?),
            descripcion: (!descripcion.is_empty()).then_some(descripcion),
            porcentaje: if porcentaje.is_empty() {
                None
            } else {
                Some(to_float(&porcentaje)?)
            },
        });
    }
    let mut participantes = Vec::new();
    for party in x.each(
        "/xt:Invoice/cac:AccountingCustomerParty/cac:Party/cac:PartyLegalEntity/cac:ShareholderParty/cac:Party",
        None,
    )? {
        let at = Some(party);
        participantes.push(Client {
            tipo_doc: Some(x.attribute("cac:PartyIdentification/cbc:ID", at, "schemeID")?),
            num_doc: Some(x.value("cac:PartyIdentification/cbc:ID", at)?),
            rzn_social: Some(x.value("cac:PartyLegalEntity/cbc:RegistrationName", at)?),
            ..Client::default()
        });
    }
    if !participantes.is_empty() {
        inv.base.participantes = Some(participantes);
    }
    Ok(())
}

/// Detracción del transporte de carga (operación 1004) en
/// `cac:InvoiceLine/cac:Delivery`.
fn load_transporte_carga<'a>(
    x: &Xpt<'a>,
    line: Node<'a>,
) -> Result<Option<CargoTransport>, XmlParserError> {
    let Some(delivery) = x.item("cac:Delivery", Some(line))? else {
        return Ok(None);
    };
    let at = Some(delivery);
    let direccion = |path: &str| -> Result<Option<Address>, XmlParserError> {
        let Some(node) = x.item(path, at)? else {
            return Ok(None);
        };
        Ok(Some(Address {
            ubigueo: Some(x.value("cbc:ID", Some(node))?),
            direccion: Some(x.value("cac:AddressLine/cbc:Line", Some(node))?),
            ..Address::default()
        }))
    };
    let mut tramos = Vec::new();
    for consignment in x.each("cac:Shipment/cac:Consignment", at)? {
        let leg = Some(consignment);
        let mut vehiculos = Vec::new();
        for unit in x.each("cac:TransportHandlingUnit", leg)? {
            let unit = Some(unit);
            let retorno = x.value("cac:TransportEquipment/cbc:ReturnabilityIndicator", unit)?;
            let dimension = "cac:MeasurementDimension";
            vehiculos.push(VehiculoTransporte {
                configuracion: x.nullable("cac:TransportEquipment/cbc:SizeTypeCode", unit)?,
                carga_util: x.nullable_float_where(
                    dimension,
                    ("cbc:AttributeID", "01"),
                    "cbc:Measure",
                    unit,
                )?,
                carga_efectiva: x.nullable_float_where(
                    dimension,
                    ("cbc:AttributeID", "02"),
                    "cbc:Measure",
                    unit,
                )?,
                valor_referencial_tm: x.nullable_float(
                    "cac:TransportEquipment/cac:Delivery/cac:DeliveryTerms/cbc:Amount",
                    unit,
                )?,
                retorno_vacio: (!retorno.is_empty()).then(|| convert::trim(&retorno) == "true"),
            });
        }
        tramos.push(TramoTransporte {
            id: x.nullable("cbc:ID", leg)?,
            ubigeo_origen: x
                .nullable("cac:PlannedPickupTransportEvent/cac:Location/cbc:ID", leg)?,
            ubigeo_destino: x
                .nullable("cac:PlannedDeliveryTransportEvent/cac:Location/cbc:ID", leg)?,
            descripcion: x.nullable("cbc:CarrierServiceInstructions", leg)?,
            valor_carga_efectiva: x.nullable_float("cac:DeliveryTerms/cbc:Amount", leg)?,
            valor_carga_nominal: x.nullable_float("cbc:DeclaredForCarriageValueAmount", leg)?,
            vehiculos: Some(vehiculos),
        });
    }
    let terms = "cac:DeliveryTerms";
    Ok(Some(CargoTransport {
        origen: direccion("cac:Despatch/cac:DespatchAddress")?,
        destino: direccion("cac:DeliveryLocation/cac:Address")?,
        detalle_viaje: x.nullable("cac:Despatch/cbc:Instructions", at)?,
        valor_referencial: x.nullable_float_where(terms, ("cbc:ID", "01"), "cbc:Amount", at)?,
        valor_carga_efectiva: x.nullable_float_where(terms, ("cbc:ID", "02"), "cbc:Amount", at)?,
        valor_carga_util: x.nullable_float_where(terms, ("cbc:ID", "03"), "cbc:Amount", at)?,
        tramos: Some(tramos),
    }))
}

fn address<'a>(x: &Xpt<'a>, node: Option<Node<'a>>) -> Result<Option<Address>, XmlParserError> {
    // Una consulta sin resultado cuenta como lista vacía.
    let found = x
        .query("cac:Party/cac:PostalAddress", node)?
        .unwrap_or_default();
    let Some(address) = found.first().copied() else {
        return Ok(None);
    };
    let at = Some(address);
    Ok(Some(Address {
        direccion: Some(x.value("cbc:StreetName", at)?),
        departamento: Some(x.value("cbc:CityName", at)?),
        provincia: Some(x.value("cbc:CountrySubentity", at)?),
        distrito: Some(x.value("cbc:District", at)?),
        ubigueo: Some(x.value("cbc:ID", at)?),
        ..Address::default()
    }))
}

fn company(x: &Xpt<'_>) -> Result<Company, XmlParserError> {
    let node = x.item("/xt:Invoice/cac:AccountingSupplierParty", None)?;
    Ok(Company {
        ruc: Some(x.value("cbc:CustomerAssignedAccountID", node)?),
        nombre_comercial: Some(x.value("cac:Party/cac:PartyName/cbc:Name", node)?),
        razon_social: Some(x.value("cac:Party/cac:PartyLegalEntity/cbc:RegistrationName", node)?),
        address: address(x, node)?,
        ..Company::default()
    })
}

fn client(x: &Xpt<'_>) -> Result<Client, XmlParserError> {
    let node = x.item("/xt:Invoice/cac:AccountingCustomerParty", None)?;
    Ok(Client {
        num_doc: Some(x.value("cbc:CustomerAssignedAccountID", node)?),
        tipo_doc: Some(x.value("cbc:AdditionalAccountID", node)?),
        rzn_social: Some(x.value("cac:Party/cac:PartyLegalEntity/cbc:RegistrationName", node)?),
        address: address(x, node)?,
        ..Client::default()
    })
}

fn load_totals<'a>(
    x: &Xpt<'a>,
    inv: &mut Invoice,
    node: Option<Node<'a>>,
) -> Result<(), XmlParserError> {
    if node.is_none() {
        return Ok(());
    }
    for total in x.each("sac:AdditionalMonetaryTotal", node)? {
        let at = Some(total);
        let id = x.value("cbc:ID", at)?;
        let id = convert::trim(&id);
        let val = x.float("cbc:PayableAmount", at, "0")?;
        if loose_eq(id, "1001") {
            inv.base.mto_oper_gravadas = Some(val);
        } else if loose_eq(id, "1002") {
            inv.base.mto_oper_inafectas = Some(val);
        } else if loose_eq(id, "1003") {
            inv.base.mto_oper_exoneradas = Some(val);
        } else if loose_eq(id, "1004") {
            inv.base.mto_oper_gratuitas = Some(val);
        } else if loose_eq(id, "2001") {
            inv.perception = Some(SalePerception {
                cod_reg: Some(x.attribute("cbc:ID", at, "schemeID")?),
                mto: Some(val),
                mto_base: Some(x.float("sac:ReferenceAmount", at, "0")?),
                mto_total: Some(x.float("sac:TotalAmount", at, "0")?),
                ..SalePerception::default()
            });
        } else if loose_eq(id, "2003") {
            inv.detraccion = Some(Detraction {
                mount: Some(val),
                percent: Some(x.float("cbc:Percent", at, "0")?),
                value_ref: Some(x.float("sac:ReferenceAmount", at, "0")?),
                ..Detraction::default()
            });
        } else if loose_eq(id, "2005") {
            inv.mto_descuentos = Some(val);
        }
    }
    Ok(())
}

fn load_tributos(x: &Xpt<'_>, inv: &mut Invoice) -> Result<(), XmlParserError> {
    for tax in x.each("/xt:Invoice/cac:TaxTotal", None)? {
        let at = Some(tax);
        let name = x.value("cac:TaxSubtotal/cac:TaxCategory/cac:TaxScheme/cbc:Name", at)?;
        let val = x.float("cbc:TaxAmount", at, "0")?;
        if loose_eq(&name, "IGV") {
            inv.base.mto_igv = Some(val);
        } else if loose_eq(&name, "ISC") {
            inv.base.mto_isc = Some(val);
        } else if loose_eq(&name, "OTROS") {
            inv.base.sum_otros_cargos = Some(val);
        }
    }
    Ok(())
}

fn prepayments(x: &Xpt<'_>) -> Result<Vec<Prepayment>, XmlParserError> {
    let mut out = Vec::new();
    for node in x.each("/xt:Invoice/cac:PrepaidPayment", None)? {
        let at = Some(node);
        out.push(Prepayment {
            total: Some(x.float("cbc:PaidAmount", at, "0")?),
            tipo_doc_rel: Some(x.attribute("cbc:ID", at, "schemeID")?),
            nro_doc_rel: Some(x.value("cbc:ID", at)?),
        });
    }
    Ok(out)
}

fn legends<'a>(x: &Xpt<'a>, node: Option<Node<'a>>) -> Result<Vec<Legend>, XmlParserError> {
    let mut out = Vec::new();
    if node.is_none() {
        return Ok(out);
    }
    for legend in x.each("sac:AdditionalProperty", node)? {
        let at = Some(legend);
        out.push(Legend {
            code: Some(x.value("cbc:ID", at)?),
            value: Some(x.value("cbc:Value", at)?),
        });
    }
    Ok(out)
}

fn details(x: &Xpt<'_>) -> Result<Vec<SaleDetail>, XmlParserError> {
    let mut out = Vec::new();
    for node in x.each("/xt:Invoice/cac:InvoiceLine", None)? {
        let at = Some(node);
        let mut det = SaleDetail {
            cantidad: Some(x.float("cbc:InvoicedQuantity", at, "0")?),
            unidad: Some(x.attribute("cbc:InvoicedQuantity", at, "unitCode")?),
            mto_valor_venta: Some(x.float("cbc:LineExtensionAmount", at, "")?),
            mto_valor_unitario: Some(x.float("cac:Price/cbc:PriceAmount", at, "")?),
            descripcion: Some(x.value("cac:Item/cbc:Description", at)?),
            cod_producto: Some(x.value("cac:Item/cac:SellersItemIdentification/cbc:ID", at)?),
            cod_prod_sunat: Some(x.value(
                "cac:Item/cac:CommodityClassification/cbc:ItemClassificationCode",
                at,
            )?),
            ..SaleDetail::default()
        };
        for tax in x.each("cac:TaxTotal", at)? {
            let tax = Some(tax);
            let name = x.value(
                "cac:TaxSubtotal/cac:TaxCategory/cac:TaxScheme/cbc:Name",
                tax,
            )?;
            let val = x.float("cbc:TaxAmount", tax, "0")?;
            if loose_eq(&name, "IGV") {
                det.igv = Some(val);
                det.tip_afe_igv = Some(x.value(
                    "cac:TaxSubtotal/cac:TaxCategory/cbc:TaxExemptionReasonCode",
                    tax,
                )?);
            } else if loose_eq(&name, "ISC") {
                det.isc = Some(val);
                det.tip_sis_isc =
                    Some(x.value("cac:TaxSubtotal/cac:TaxCategory/cbc:TierRange", tax)?);
            }
        }
        for desc in x.each("cac:AllowanceCharge", at)? {
            let desc = Some(desc);
            let charge = x.value("cbc:ChargeIndicator", desc)?;
            if loose_eq(convert::trim(&charge), "false") {
                det.descuento = Some(x.float("cbc:Amount", desc, "0")?);
            }
        }
        for price in x.each("cac:PricingReference", at)? {
            let price = Some(price);
            let code = x.value("cac:AlternativeConditionPrice/cbc:PriceTypeCode", price)?;
            let value = x.float("cac:AlternativeConditionPrice/cbc:PriceAmount", price, "0")?;
            let code = convert::trim(&code);
            if loose_eq(code, "01") {
                det.mto_precio_unitario = Some(value);
            } else if loose_eq(code, "02") {
                det.mto_valor_gratuito = Some(value);
            }
        }
        det.transporte_carga = load_transporte_carga(x, node)?;
        out.push(det);
    }
    Ok(out)
}
