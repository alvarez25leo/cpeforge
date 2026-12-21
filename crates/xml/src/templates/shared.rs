//! Fragmentos repetidos entre plantillas.
//!
//! Cada función reproduce un bloque idéntico de las plantillas, con las
//! mismas lecturas de atributos y en el mismo orden (importa para el error de
//! `strict_variables`).

use cpeforge_core::Decimal;
use cpeforge_core::model::client::Client;
use cpeforge_core::model::company::{Address, Company};
use cpeforge_core::model::sale::{
    CargoTransport, Charge, Contrato, DetailAttribute, Detraction, RelatedDocument, SaleDetail,
    TramoTransporte,
};

use crate::format::tributo_by_afectacion_free;
use crate::render::{Out, Result, truthy_list, truthy_num, truthy_str};

pub(crate) const XML_DECLARATION: &str = r#"<?xml version="1.0" encoding="utf-8"?>"#;

pub(crate) const EMPTY_EXTENSIONS: &str = "<ext:UBLExtensions><ext:UBLExtension><ext:ExtensionContent/></ext:UBLExtension></ext:UBLExtensions>";

/// Bloque `cac:Signature` (todas las plantillas, parcial
/// `partials/signature.xml.twig`).
pub(crate) fn signature(out: &mut Out<'_>, emp: Option<&Company>) -> Result<()> {
    let c = out.ctx().partial("partials/signature.xml.twig");
    out.raw("<cac:Signature><cbc:ID>SIGN")
        .text(c.get(emp, "ruc", |e| e.ruc.as_deref())?)
        .raw("</cbc:ID><cac:SignatoryParty><cac:PartyIdentification><cbc:ID>")
        .text(c.get(emp, "ruc", |e| e.ruc.as_deref())?)
        .raw("</cbc:ID></cac:PartyIdentification><cac:PartyName><cbc:Name><![CDATA[")
        .cdata(c.get(emp, "razonSocial", |e| e.razon_social.as_deref())?)
        .raw("]]></cbc:Name></cac:PartyName></cac:SignatoryParty><cac:DigitalSignatureAttachment><cac:ExternalReference><cbc:URI>#CPEForgeSign</cbc:URI></cac:ExternalReference></cac:DigitalSignatureAttachment></cac:Signature>");
    Ok(())
}

/// `{% for x in lista %}<cac:{tag}><cbc:ID>{{ x.nroDoc }}</cbc:ID><cbc:DocumentTypeCode>{{ x.tipoDoc }}…`
pub(crate) fn document_references(
    out: &mut Out<'_>,
    tag: &str,
    docs: Option<&Vec<RelatedDocument>>,
) {
    if truthy_list(docs) {
        for doc in docs.into_iter().flatten() {
            out.raw("<cac:")
                .raw(tag)
                .raw("><cbc:ID>")
                .text(doc.nro_doc.as_deref())
                .raw("</cbc:ID><cbc:DocumentTypeCode>")
                .text(doc.tipo_doc.as_deref())
                .raw("</cbc:DocumentTypeCode></cac:")
                .raw(tag)
                .raw(">");
        }
    }
}

/// Contrato de colaboración empresarial (`cac:ContractDocumentReference`):
/// factura y notas UBL 2.1.
pub(crate) fn contract(out: &mut Out<'_>, contrato: Option<&Contrato>) {
    let Some(contrato) = contrato else {
        return;
    };
    out.raw("<cac:ContractDocumentReference><cbc:ID>")
        .text(contrato.numero.as_deref())
        .raw("</cbc:ID><cbc:DocumentTypeCode>")
        .text(contrato.tipo.as_deref())
        .raw("</cbc:DocumentTypeCode>");
    if truthy_str(contrato.descripcion.as_deref()) {
        out.raw("<cbc:DocumentDescription><![CDATA[")
            .cdata(contrato.descripcion.as_deref())
            .raw("]]></cbc:DocumentDescription>");
    }
    if contrato.porcentaje.is_some() {
        out.raw("<cac:IssuerParty><cac:PartyLegalEntity><cac:ShareholderParty><cbc:PartecipationPercent>")
            .amount(contrato.porcentaje)
            .raw("</cbc:PartecipationPercent></cac:ShareholderParty></cac:PartyLegalEntity></cac:IssuerParty>");
    }
    out.raw("</cac:ContractDocumentReference>");
}

/// Detracción (`cac:PaymentMeans` + `cac:PaymentTerms`): factura y nota de
/// débito UBL 2.1.
pub(crate) fn detraction(out: &mut Out<'_>, detr: &Detraction) {
    out.raw("<cac:PaymentMeans><cbc:ID>Detraccion</cbc:ID><cbc:PaymentMeansCode>")
        .text(detr.cod_medio_pago.as_deref())
        .raw("</cbc:PaymentMeansCode><cac:PayeeFinancialAccount><cbc:ID>")
        .text(detr.cta_banco.as_deref())
        .raw("</cbc:ID></cac:PayeeFinancialAccount></cac:PaymentMeans><cac:PaymentTerms><cbc:ID>Detraccion</cbc:ID><cbc:PaymentMeansID>")
        .text(detr.cod_bien_detraccion.as_deref())
        .raw("</cbc:PaymentMeansID><cbc:PaymentPercent>")
        .num(detr.percent)
        .raw("</cbc:PaymentPercent><cbc:Amount currencyID=\"PEN\">")
        .amount(detr.mount)
        .raw("</cbc:Amount></cac:PaymentTerms>");
}

/// Bloque `cac:Contact` de emisor, cliente o vendedor.
pub(crate) fn contact_company(out: &mut Out<'_>, emp: Option<&Company>) -> Result<()> {
    contact(out, emp, |e| e.email.as_deref(), |e| e.telephone.as_deref())
}

/// Bloque `cac:Contact` de un cliente.
pub(crate) fn contact_client(out: &mut Out<'_>, client: Option<&Client>) -> Result<()> {
    contact(
        out,
        client,
        |c| c.email.as_deref(),
        |c| c.telephone.as_deref(),
    )
}

/// `cac:Contact` con teléfono y correo de `party`, leídos en el orden de la
/// plantilla (correo, teléfono, teléfono, correo).
fn contact<P>(
    out: &mut Out<'_>,
    party: Option<&P>,
    email: impl Fn(&P) -> Option<&str> + Copy,
    telephone: impl Fn(&P) -> Option<&str> + Copy,
) -> Result<()> {
    let c = out.ctx();
    let has_contact = truthy_str(c.get(party, "email", email)?)
        || truthy_str(c.get(party, "telephone", telephone)?);
    if has_contact {
        out.raw("<cac:Contact>");
        let telephone = c.get(party, "telephone", telephone)?;
        if truthy_str(telephone) {
            out.raw("<cbc:Telephone>")
                .text(telephone)
                .raw("</cbc:Telephone>");
        }
        let email = c.get(party, "email", email)?;
        if truthy_str(email) {
            out.raw("<cbc:ElectronicMail>")
                .text(email)
                .raw("</cbc:ElectronicMail>");
        }
        out.raw("</cac:Contact>");
    }
    Ok(())
}

/// `cac:RegistrationAddress` del emisor en UBL 2.1: el código de
/// establecimiento y el país siempre; las demás partes solo si tienen valor.
pub(crate) fn registration_address_21(out: &mut Out<'_>, addr: Option<&Address>) -> Result<()> {
    let c = out.ctx();
    out.raw("<cac:RegistrationAddress>");
    let ubigueo = c.get(addr, "ubigueo", |a| a.ubigueo.as_deref())?;
    if truthy_str(ubigueo) {
        out.raw("<cbc:ID>").text(ubigueo).raw("</cbc:ID>");
    }
    out.raw("<cbc:AddressTypeCode>")
        .text(c.get(addr, "codLocal", |a| a.cod_local.as_deref())?)
        .raw("</cbc:AddressTypeCode>");
    address_parts(
        out,
        c.get(addr, "urbanizacion", |a| a.urbanizacion.as_deref())?,
        c.get(addr, "provincia", |a| a.provincia.as_deref())?,
        c.get(addr, "departamento", |a| a.departamento.as_deref())?,
        c.get(addr, "distrito", |a| a.distrito.as_deref())?,
    );
    let direccion = c.get(addr, "direccion", |a| a.direccion.as_deref())?;
    if truthy_str(direccion) {
        out.raw("<cac:AddressLine><cbc:Line><![CDATA[")
            .cdata(direccion)
            .raw("]]></cbc:Line></cac:AddressLine>");
    }
    out.raw("<cac:Country><cbc:IdentificationCode>")
        .text(c.get(addr, "codigoPais", |a| a.codigo_pais.as_deref())?)
        .raw("</cbc:IdentificationCode></cac:Country></cac:RegistrationAddress>");
    Ok(())
}

/// Urbanización, provincia, departamento y distrito, cada uno solo si tiene
/// valor.
fn address_parts(
    out: &mut Out<'_>,
    urbanizacion: Option<&str>,
    provincia: Option<&str>,
    departamento: Option<&str>,
    distrito: Option<&str>,
) {
    for (tag, value) in [
        ("CitySubdivisionName", urbanizacion),
        ("CityName", provincia),
        ("CountrySubentity", departamento),
        ("District", distrito),
    ] {
        if truthy_str(value) {
            out.raw("<cbc:")
                .raw(tag)
                .raw(">")
                .text(value)
                .raw("</cbc:")
                .raw(tag)
                .raw(">");
        }
    }
}

/// `cac:Address` con ubigeo (dirección de entrega o ubicación del
/// adquirente): cada parte solo si tiene valor y el país con su lista.
pub(crate) fn ubigeo_address(out: &mut Out<'_>, addr: &Address) {
    out.raw("<cac:Address>");
    if truthy_str(addr.ubigueo.as_deref()) {
        out.raw("<cbc:ID>")
            .text(addr.ubigueo.as_deref())
            .raw("</cbc:ID>");
    }
    address_parts(
        out,
        addr.urbanizacion.as_deref(),
        addr.provincia.as_deref(),
        addr.departamento.as_deref(),
        addr.distrito.as_deref(),
    );
    if truthy_str(addr.direccion.as_deref()) {
        out.raw("<cac:AddressLine><cbc:Line><![CDATA[")
            .cdata(addr.direccion.as_deref())
            .raw("]]></cbc:Line></cac:AddressLine>");
    }
    out.raw(r#"<cac:Country><cbc:IdentificationCode listID="ISO 3166-1" listAgencyName="United Nations Economic Commission for Europe" listName="Country">"#)
        .text(addr.codigo_pais.as_deref())
        .raw("</cbc:IdentificationCode></cac:Country></cac:Address>");
}

/// `cac:AccountingSupplierParty` en UBL 2.1 (factura y notas):
/// `cac:PartyName` solo si hay nombre comercial y, al final, el agente de
/// ventas (`cac:AgentParty`, solo factura).
pub(crate) fn supplier_21(
    out: &mut Out<'_>,
    emp: Option<&Company>,
    agente: Option<&Client>,
) -> Result<()> {
    let c = out.ctx();
    out.raw(
        "<cac:AccountingSupplierParty><cac:Party><cac:PartyIdentification><cbc:ID schemeID=\"6\">",
    )
    .text(c.get(emp, "ruc", |e| e.ruc.as_deref())?)
    .raw("</cbc:ID></cac:PartyIdentification>");
    let trade_name = c.get(emp, "nombreComercial", |e| e.nombre_comercial.as_deref())?;
    if truthy_str(trade_name) {
        out.raw("<cac:PartyName><cbc:Name><![CDATA[")
            .cdata(c.get(emp, "nombreComercial", |e| e.nombre_comercial.as_deref())?)
            .raw("]]></cbc:Name></cac:PartyName>");
    }
    out.raw("<cac:PartyLegalEntity><cbc:RegistrationName><![CDATA[")
        .cdata(c.get(emp, "razonSocial", |e| e.razon_social.as_deref())?)
        .raw("]]></cbc:RegistrationName>");
    let addr = c.obj(emp, "address", |e| e.address.as_ref())?;
    registration_address_21(out, addr)?;
    out.raw("</cac:PartyLegalEntity>");
    contact_company(out, emp)?;
    if let Some(agente) = agente {
        out.raw("<cac:AgentParty><cac:PartyIdentification><cbc:ID schemeID=\"")
            .text(agente.tipo_doc.as_deref())
            .raw("\">")
            .text(agente.num_doc.as_deref())
            .raw("</cbc:ID></cac:PartyIdentification></cac:AgentParty>");
    }
    out.raw("</cac:Party></cac:AccountingSupplierParty>");
    Ok(())
}

/// Datos del adquirente que solo escribe `cac:AccountingCustomerParty`.
#[derive(Default)]
pub(crate) struct CustomerExtras<'a> {
    /// Ubicación en el lugar de destino (`cac:PhysicalLocation`).
    pub(crate) direccion_destino: Option<&'a Address>,
    /// Participantes del contrato de colaboración (`cac:ShareholderParty`).
    pub(crate) participantes: Option<&'a Vec<Client>>,
}

/// Parte con identificación, razón social, dirección opcional y contacto en
/// UBL 2.1 (`AccountingCustomerParty` o `SellerSupplierParty`).
pub(crate) fn party_21(
    out: &mut Out<'_>,
    tag: &str,
    party: Option<&Client>,
    extras: &CustomerExtras<'_>,
) -> Result<()> {
    // El adquirente es el parcial `partials/customer2.1.xml.twig`; el vendedor
    // va en la propia plantilla.
    let c = if tag == "AccountingCustomerParty" {
        out.ctx().partial("partials/customer2.1.xml.twig")
    } else {
        out.ctx()
    };
    out.raw("<cac:")
        .raw(tag)
        .raw("><cac:Party><cac:PartyIdentification><cbc:ID schemeID=\"")
        .text(c.get(party, "tipoDoc", |p| p.tipo_doc.as_deref())?)
        .raw("\">")
        .text(c.get(party, "numDoc", |p| p.num_doc.as_deref())?)
        .raw("</cbc:ID></cac:PartyIdentification>");
    if let Some(destino) = extras.direccion_destino {
        out.raw("<cac:PhysicalLocation>");
        ubigeo_address(out, destino);
        out.raw("</cac:PhysicalLocation>");
    }
    out.raw("<cac:PartyLegalEntity><cbc:RegistrationName><![CDATA[")
        .cdata(c.get(party, "rznSocial", |p| p.rzn_social.as_deref())?)
        .raw("]]></cbc:RegistrationName>");
    let addr = c.obj(party, "address", |p| p.address.as_ref())?;
    if let Some(addr) = addr {
        out.raw("<cac:RegistrationAddress>");
        if truthy_str(addr.ubigueo.as_deref()) {
            out.raw("<cbc:ID>")
                .text(addr.ubigueo.as_deref())
                .raw("</cbc:ID>");
        }
        address_parts(
            out,
            addr.urbanizacion.as_deref(),
            addr.provincia.as_deref(),
            addr.departamento.as_deref(),
            addr.distrito.as_deref(),
        );
        out.raw("<cac:AddressLine><cbc:Line><![CDATA[")
            .cdata(addr.direccion.as_deref())
            .raw("]]></cbc:Line></cac:AddressLine><cac:Country><cbc:IdentificationCode>")
            .text(addr.codigo_pais.as_deref())
            .raw("</cbc:IdentificationCode></cac:Country></cac:RegistrationAddress>");
    }
    for participante in extras.participantes.into_iter().flatten() {
        out.raw("<cac:ShareholderParty><cac:Party><cac:PartyIdentification><cbc:ID schemeID=\"")
            .text(participante.tipo_doc.as_deref())
            .raw("\">")
            .text(participante.num_doc.as_deref())
            .raw("</cbc:ID></cac:PartyIdentification><cac:PartyLegalEntity><cbc:RegistrationName><![CDATA[")
            .cdata(participante.rzn_social.as_deref())
            .raw("]]></cbc:RegistrationName></cac:PartyLegalEntity></cac:Party></cac:ShareholderParty>");
    }
    out.raw("</cac:PartyLegalEntity>");
    contact_client(out, party)?;
    out.raw("</cac:Party></cac:").raw(tag).raw(">");
    Ok(())
}

/// Un `cac:TaxSubtotal` de cabecera con base, impuesto y esquema fijo.
pub(crate) struct Scheme {
    pub(crate) id: &'static str,
    pub(crate) name: &'static str,
    pub(crate) code: &'static str,
}

pub(crate) const ISC: Scheme = Scheme {
    id: "2000",
    name: "ISC",
    code: "EXC",
};
pub(crate) const IGV: Scheme = Scheme {
    id: "1000",
    name: "IGV",
    code: "VAT",
};
pub(crate) const INA: Scheme = Scheme {
    id: "9998",
    name: "INA",
    code: "FRE",
};
pub(crate) const EXO: Scheme = Scheme {
    id: "9997",
    name: "EXO",
    code: "VAT",
};
pub(crate) const GRA: Scheme = Scheme {
    id: "9996",
    name: "GRA",
    code: "FRE",
};
pub(crate) const EXP: Scheme = Scheme {
    id: "9995",
    name: "EXP",
    code: "FRE",
};
pub(crate) const IVAP: Scheme = Scheme {
    id: "1016",
    name: "IVAP",
    code: "VAT",
};
pub(crate) const OTROS: Scheme = Scheme {
    id: "9999",
    name: "OTROS",
    code: "OTH",
};
pub(crate) const ICBPER: Scheme = Scheme {
    id: "7152",
    name: "ICBPER",
    code: "OTH",
};

pub(crate) fn tax_scheme(out: &mut Out<'_>, scheme: &Scheme) {
    out.raw("<cac:TaxScheme><cbc:ID>")
        .raw(scheme.id)
        .raw("</cbc:ID><cbc:Name>")
        .raw(scheme.name)
        .raw("</cbc:Name><cbc:TaxTypeCode>")
        .raw(scheme.code)
        .raw("</cbc:TaxTypeCode></cac:TaxScheme>");
}

/// `TaxAmount` de los tributos sin impuesto (exonerado, inafecto y
/// exportación): formato n(12,2) de SUNAT.
pub(crate) const ZERO_TAX: &str = "0.00";

/// Importe de impuesto en un subtotal: `n_format` o un literal (ver
/// [`ZERO_TAX`]).
pub(crate) enum TaxAmount<'a> {
    Amount(Option<cpeforge_core::Decimal>),
    Literal(&'a str),
}

/// `<cac:TaxSubtotal>` con `TaxableAmount`, `TaxAmount` y categoría simple.
pub(crate) fn tax_subtotal(
    out: &mut Out<'_>,
    currency: Option<&str>,
    taxable: Option<cpeforge_core::Decimal>,
    tax: &TaxAmount<'_>,
    scheme: &Scheme,
) {
    out.raw("<cac:TaxSubtotal><cbc:TaxableAmount currencyID=\"")
        .text(currency)
        .raw("\">")
        .amount(taxable)
        .raw("</cbc:TaxableAmount><cbc:TaxAmount currencyID=\"")
        .text(currency)
        .raw("\">");
    match tax {
        TaxAmount::Amount(value) => out.amount(*value),
        TaxAmount::Literal(text) => out.raw(text),
    };
    out.raw("</cbc:TaxAmount><cac:TaxCategory>");
    tax_scheme(out, scheme);
    out.raw("</cac:TaxCategory></cac:TaxSubtotal>");
}

/// `<cac:TaxTotal>` de UBL 2.0 con un único subtotal: el mismo importe ya
/// formateado en `TaxAmount` total y del subtotal.
pub(crate) fn tax_total_20(
    out: &mut Out<'_>,
    currency: Option<&str>,
    formatted: &str,
    scheme: &Scheme,
) {
    out.raw("<cac:TaxTotal><cbc:TaxAmount currencyID=\"")
        .text(currency)
        .raw("\">")
        .text(Some(formatted))
        .raw("</cbc:TaxAmount><cac:TaxSubtotal><cbc:TaxAmount currencyID=\"")
        .text(currency)
        .raw("\">")
        .text(Some(formatted))
        .raw("</cbc:TaxAmount><cac:TaxCategory>");
    tax_scheme(out, scheme);
    out.raw("</cac:TaxCategory></cac:TaxSubtotal></cac:TaxTotal>");
}

/// Variación de las líneas UBL 2.1 entre factura y notas.
pub(crate) struct Line21 {
    /// `InvoiceLine`, `CreditNoteLine` o `DebitNoteLine`.
    pub(crate) line_tag: &'static str,
    /// `InvoicedQuantity`, `CreditedQuantity` o `DebitedQuantity`.
    pub(crate) quantity_tag: &'static str,
    /// Solo la factura emite cargos y descuentos por línea.
    pub(crate) charges: bool,
    /// La factura emite `cbc:Value` si no es nulo, más `cbc:ValueQuantity` y
    /// `cbc:StartTime`; las notas solo `cbc:Value` si es verdadero.
    pub(crate) invoice_attributes: bool,
    /// Solo la factura emite el transporte de carga sujeto a detracción.
    pub(crate) cargo_transport: bool,
}

/// Líneas de factura y notas UBL 2.1.
pub(crate) fn lines_21(
    out: &mut Out<'_>,
    details: Option<&Vec<SaleDetail>>,
    currency: Option<&str>,
    kind: &Line21,
) -> Result<()> {
    for (index, detail) in details.into_iter().flatten().enumerate() {
        out.raw("<cac:")
            .raw(kind.line_tag)
            .raw("><cbc:ID>")
            .index(index)
            .raw("</cbc:ID><cbc:");
        out.raw(kind.quantity_tag)
            .raw(" unitCode=\"")
            .text(detail.unidad.as_deref())
            .raw("\">")
            .num(detail.cantidad)
            .raw("</cbc:")
            .raw(kind.quantity_tag)
            .raw("><cbc:LineExtensionAmount currencyID=\"")
            .text(currency)
            .raw("\">")
            .amount(detail.mto_valor_venta)
            .raw("</cbc:LineExtensionAmount><cac:PricingReference>");
        if truthy_num(detail.mto_valor_gratuito) {
            out.raw("<cac:AlternativeConditionPrice><cbc:PriceAmount currencyID=\"")
                .text(currency)
                .raw("\">")
                .limit(detail.mto_valor_gratuito, 10)
                .raw("</cbc:PriceAmount><cbc:PriceTypeCode>02</cbc:PriceTypeCode></cac:AlternativeConditionPrice>");
        } else {
            out.raw("<cac:AlternativeConditionPrice><cbc:PriceAmount currencyID=\"")
                .text(currency)
                .raw("\">")
                .limit(detail.mto_precio_unitario, 10)
                .raw("</cbc:PriceAmount><cbc:PriceTypeCode>01</cbc:PriceTypeCode></cac:AlternativeConditionPrice>");
        }
        out.raw("</cac:PricingReference>");
        if kind.cargo_transport {
            if let Some(cargo) = detail.transporte_carga.as_ref() {
                cargo_transport(out, cargo);
            }
        }
        if kind.charges {
            line_charges(out, detail.cargos.as_ref(), "true", currency);
            line_charges(out, detail.descuentos.as_ref(), "false", currency);
        }
        out.raw("<cac:TaxTotal><cbc:TaxAmount currencyID=\"")
            .text(currency)
            .raw("\">")
            .amount(detail.total_impuestos)
            .raw("</cbc:TaxAmount>");
        if truthy_num(detail.isc) {
            out.raw("<cac:TaxSubtotal><cbc:TaxableAmount currencyID=\"")
                .text(currency)
                .raw("\">")
                .amount(detail.mto_base_isc)
                .raw("</cbc:TaxableAmount><cbc:TaxAmount currencyID=\"")
                .text(currency)
                .raw("\">")
                .amount(detail.isc)
                .raw("</cbc:TaxAmount><cac:TaxCategory><cbc:Percent>")
                .limit(detail.porcentaje_isc, 5)
                .raw("</cbc:Percent><cbc:TierRange>")
                .text(detail.tip_sis_isc.as_deref())
                .raw("</cbc:TierRange>");
            tax_scheme(out, &ISC);
            out.raw("</cac:TaxCategory></cac:TaxSubtotal>");
        }
        out.raw("<cac:TaxSubtotal><cbc:TaxableAmount currencyID=\"")
            .text(currency)
            .raw("\">")
            .amount(detail.mto_base_igv)
            .raw("</cbc:TaxableAmount><cbc:TaxAmount currencyID=\"")
            .text(currency)
            .raw("\">")
            .amount(detail.igv)
            .raw("</cbc:TaxAmount><cac:TaxCategory><cbc:Percent>")
            .limit(detail.porcentaje_igv, 5)
            .raw("</cbc:Percent><cbc:TaxExemptionReasonCode>")
            .text(detail.tip_afe_igv.as_deref())
            .raw("</cbc:TaxExemptionReasonCode>");
        let free = detail.mto_valor_gratuito.is_some_and(|v| v > Decimal::ZERO);
        let afect = tributo_by_afectacion_free(detail.tip_afe_igv.as_deref(), free);
        out.raw("<cac:TaxScheme><cbc:ID>")
            .text(Some(afect.id))
            .raw("</cbc:ID><cbc:Name>")
            .text(Some(afect.name))
            .raw("</cbc:Name><cbc:TaxTypeCode>")
            .text(Some(afect.code))
            .raw("</cbc:TaxTypeCode></cac:TaxScheme></cac:TaxCategory></cac:TaxSubtotal>");
        if truthy_num(detail.otro_tributo) {
            out.raw("<cac:TaxSubtotal><cbc:TaxableAmount currencyID=\"")
                .text(currency)
                .raw("\">")
                .amount(detail.mto_base_oth)
                .raw("</cbc:TaxableAmount><cbc:TaxAmount currencyID=\"")
                .text(currency)
                .raw("\">")
                .amount(detail.otro_tributo)
                .raw("</cbc:TaxAmount><cac:TaxCategory><cbc:Percent>")
                .limit(detail.porcentaje_oth, 5)
                .raw("</cbc:Percent>");
            tax_scheme(out, &OTROS);
            out.raw("</cac:TaxCategory></cac:TaxSubtotal>");
        }
        if truthy_num(detail.icbper) {
            out.raw("<cac:TaxSubtotal><cbc:TaxAmount currencyID=\"")
                .text(currency)
                .raw("\">")
                .amount(detail.icbper)
                .raw("</cbc:TaxAmount><cbc:BaseUnitMeasure unitCode=\"NIU\">")
                .num(detail.cantidad)
                .raw("</cbc:BaseUnitMeasure><cac:TaxCategory><cbc:PerUnitAmount currencyID=\"")
                .text(currency)
                .raw("\">")
                .amount(detail.factor_icbper)
                .raw("</cbc:PerUnitAmount>");
            tax_scheme(out, &ICBPER);
            out.raw("</cac:TaxCategory></cac:TaxSubtotal>");
        }
        out.raw("</cac:TaxTotal><cac:Item><cbc:Description><![CDATA[")
            .cdata(detail.descripcion.as_deref())
            .raw("]]></cbc:Description>");
        if truthy_str(detail.cod_producto.as_deref()) {
            out.raw("<cac:SellersItemIdentification><cbc:ID>")
                .text(detail.cod_producto.as_deref())
                .raw("</cbc:ID></cac:SellersItemIdentification>");
        }
        if truthy_str(detail.cod_prod_gs1.as_deref()) {
            out.raw("<cac:StandardItemIdentification><cbc:ID");
            gtin_scheme(out, detail.cod_prod_gs1.as_deref());
            out.raw(">")
                .text(detail.cod_prod_gs1.as_deref())
                .raw("</cbc:ID></cac:StandardItemIdentification>");
        }
        if truthy_str(detail.cod_prod_sunat.as_deref()) {
            out.raw("<cac:CommodityClassification><cbc:ItemClassificationCode>")
                .text(detail.cod_prod_sunat.as_deref())
                .raw("</cbc:ItemClassificationCode></cac:CommodityClassification>");
        }
        if truthy_list(detail.atributos.as_ref()) {
            for attribute in detail.atributos.iter().flatten() {
                item_property_21(out, attribute, kind.invoice_attributes)?;
            }
        }
        out.raw("</cac:Item><cac:Price><cbc:PriceAmount currencyID=\"")
            .text(currency)
            .raw("\">")
            .limit(detail.mto_valor_unitario, 10)
            .raw("</cbc:PriceAmount></cac:Price></cac:")
            .raw(kind.line_tag)
            .raw(">");
    }
    Ok(())
}

/// `cbc:MultiplierFactorNumeric` con el factor a 5 decimales, o nada si no
/// hay factor. La referencia escribe el elemento vacío, que no es un
/// `xsd:decimal` válido; el elemento es opcional en UBL 2.1.
pub(crate) fn multiplier_factor(out: &mut Out<'_>, factor: Option<Decimal>) {
    if factor.is_some() {
        out.raw("<cbc:MultiplierFactorNumeric>")
            .limit(factor, 5)
            .raw("</cbc:MultiplierFactorNumeric>");
    }
}

/// Cargos o descuentos de una línea UBL 2.1.
fn line_charges(
    out: &mut Out<'_>,
    charges: Option<&Vec<Charge>>,
    indicator: &str,
    currency: Option<&str>,
) {
    if truthy_list(charges) {
        for charge in charges.into_iter().flatten() {
            out.raw("<cac:AllowanceCharge><cbc:ChargeIndicator>")
                .raw(indicator)
                .raw("</cbc:ChargeIndicator><cbc:AllowanceChargeReasonCode>")
                .text(charge.cod_tipo.as_deref())
                .raw("</cbc:AllowanceChargeReasonCode>");
            multiplier_factor(out, charge.factor);
            out.raw("<cbc:Amount currencyID=\"")
                .text(currency)
                .raw("\">")
                .amount(charge.monto)
                .raw("</cbc:Amount><cbc:BaseAmount currencyID=\"")
                .text(currency)
                .raw("\">")
                .amount(charge.monto_base)
                .raw("</cbc:BaseAmount></cac:AllowanceCharge>");
        }
    }
}

/// Transporte de carga sujeto a detracción (anexo N.º 9-A de la
/// R. S. 114-2019/SUNAT, datos 113 a 128), en el orden del XSD de
/// `cac:Delivery`: destino, despacho (detalle del viaje y origen), los
/// valores referenciales y los tramos con sus vehículos.
fn cargo_transport(out: &mut Out<'_>, cargo: &CargoTransport) {
    out.raw("<cac:Delivery>");
    if let Some(destino) = cargo.destino.as_ref() {
        out.raw("<cac:DeliveryLocation>");
        cargo_point(out, "Address", destino);
        out.raw("</cac:DeliveryLocation>");
    }
    if cargo.origen.is_some() || truthy_str(cargo.detalle_viaje.as_deref()) {
        out.raw("<cac:Despatch>");
        if truthy_str(cargo.detalle_viaje.as_deref()) {
            out.raw("<cbc:Instructions><![CDATA[")
                .cdata(cargo.detalle_viaje.as_deref())
                .raw("]]></cbc:Instructions>");
        }
        if let Some(origen) = cargo.origen.as_ref() {
            cargo_point(out, "DespatchAddress", origen);
        }
        out.raw("</cac:Despatch>");
    }
    for (code, value) in [
        ("01", cargo.valor_referencial),
        ("02", cargo.valor_carga_efectiva),
        ("03", cargo.valor_carga_util),
    ] {
        if value.is_some() {
            out.raw("<cac:DeliveryTerms><cbc:ID>")
                .raw(code)
                .raw("</cbc:ID><cbc:Amount currencyID=\"PEN\">")
                .amount(value)
                .raw("</cbc:Amount></cac:DeliveryTerms>");
        }
    }
    if truthy_list(cargo.tramos.as_ref()) {
        out.raw("<cac:Shipment><cbc:ID>01</cbc:ID>");
        for tramo in cargo.tramos.iter().flatten() {
            cargo_leg(out, tramo);
        }
        out.raw("</cac:Shipment>");
    }
    out.raw("</cac:Delivery>");
}

/// Tramo del viaje (`cac:Consignment`, datos 119 a 128).
fn cargo_leg(out: &mut Out<'_>, tramo: &TramoTransporte) {
    out.raw("<cac:Consignment><cbc:ID>")
        .text(tramo.id.as_deref())
        .raw("</cbc:ID>");
    if truthy_str(tramo.descripcion.as_deref()) {
        out.raw("<cbc:CarrierServiceInstructions><![CDATA[")
            .cdata(tramo.descripcion.as_deref())
            .raw("]]></cbc:CarrierServiceInstructions>");
    }
    if tramo.valor_carga_nominal.is_some() {
        out.raw("<cbc:DeclaredForCarriageValueAmount currencyID=\"PEN\">")
            .amount(tramo.valor_carga_nominal)
            .raw("</cbc:DeclaredForCarriageValueAmount>");
    }
    for (tag, ubigeo) in [
        (
            "PlannedPickupTransportEvent",
            tramo.ubigeo_origen.as_deref(),
        ),
        (
            "PlannedDeliveryTransportEvent",
            tramo.ubigeo_destino.as_deref(),
        ),
    ] {
        if truthy_str(ubigeo) {
            out.raw("<cac:")
                .raw(tag)
                .raw(r#"><cac:Location><cbc:ID schemeAgencyName="PE:INEI" schemeName="Ubigeos">"#)
                .text(ubigeo)
                .raw("</cbc:ID></cac:Location></cac:")
                .raw(tag)
                .raw(">");
        }
    }
    if tramo.valor_carga_efectiva.is_some() {
        out.raw("<cac:DeliveryTerms><cbc:Amount currencyID=\"PEN\">")
            .amount(tramo.valor_carga_efectiva)
            .raw("</cbc:Amount></cac:DeliveryTerms>");
    }
    for vehiculo in tramo.vehiculos.iter().flatten() {
        out.raw("<cac:TransportHandlingUnit><cac:TransportEquipment>");
        if truthy_str(vehiculo.configuracion.as_deref()) {
            out.raw(
                r#"<cbc:SizeTypeCode listAgencyName="PE:MTC" listName="Configuracion Vehícular">"#,
            )
            .text(vehiculo.configuracion.as_deref())
            .raw("</cbc:SizeTypeCode>");
        }
        if let Some(retorno) = vehiculo.retorno_vacio {
            out.raw("<cbc:ReturnabilityIndicator>")
                .raw(if retorno { "true" } else { "false" })
                .raw("</cbc:ReturnabilityIndicator>");
        }
        if vehiculo.valor_referencial_tm.is_some() {
            out.raw("<cac:Delivery><cac:DeliveryTerms><cbc:Amount currencyID=\"PEN\">")
                .amount(vehiculo.valor_referencial_tm)
                .raw("</cbc:Amount></cac:DeliveryTerms></cac:Delivery>");
        }
        out.raw("</cac:TransportEquipment>");
        for (code, value) in [("01", vehiculo.carga_util), ("02", vehiculo.carga_efectiva)] {
            if value.is_some() {
                out.raw("<cac:MeasurementDimension><cbc:AttributeID>")
                    .raw(code)
                    .raw("</cbc:AttributeID><cbc:Measure unitCode=\"TNE\">")
                    .amount(value)
                    .raw("</cbc:Measure></cac:MeasurementDimension>");
            }
        }
        out.raw("</cac:TransportHandlingUnit>");
    }
    out.raw("</cac:Consignment>");
}

/// Punto del viaje: ubigeo (catálogo 13, siempre) y dirección detallada.
fn cargo_point(out: &mut Out<'_>, tag: &str, point: &Address) {
    out.raw("<cac:")
        .raw(tag)
        .raw(r#"><cbc:ID schemeAgencyName="PE:INEI" schemeName="Ubigeos">"#)
        .text(point.ubigueo.as_deref())
        .raw("</cbc:ID>");
    if truthy_str(point.direccion.as_deref()) {
        out.raw("<cac:AddressLine><cbc:Line><![CDATA[")
            .cdata(point.direccion.as_deref())
            .raw("]]></cbc:Line></cac:AddressLine>");
    }
    out.raw("</cac:").raw(tag).raw(">");
}

/// `schemeID="GTIN-n"` del código GS1 cuando su largo es un GTIN válido
/// (8, 12, 13 o 14 caracteres).
pub(crate) fn gtin_scheme(out: &mut Out<'_>, code: Option<&str>) {
    let len = code.map_or(0, |c| c.chars().count());
    if matches!(len, 8 | 12 | 13 | 14) {
        out.raw(" schemeID=\"GTIN-").raw(&len.to_string()).raw("\"");
    }
}

/// `cac:AdditionalItemProperty` de UBL 2.1 (con periodo de uso).
///
/// `invoice`: la factura emite `cbc:Value` si no es nulo, la cantidad
/// (`cbc:ValueQuantity`) y la hora de inicio; las notas solo el valor
/// verdadero y el periodo sin hora.
pub(crate) fn item_property_21(
    out: &mut Out<'_>,
    atr: &DetailAttribute,
    invoice: bool,
) -> Result<()> {
    let value_not_null = invoice;
    out.raw("<cac:AdditionalItemProperty ><cbc:Name>")
        .text(atr.name.as_deref())
        .raw("</cbc:Name><cbc:NameCode>")
        .text(atr.code.as_deref())
        .raw("</cbc:NameCode>");
    let emit_value = if value_not_null {
        atr.value.is_some()
    } else {
        truthy_str(atr.value.as_deref())
    };
    if emit_value {
        out.raw("<cbc:Value>")
            .text(atr.value.as_deref())
            .raw("</cbc:Value>");
    }
    if invoice && atr.cantidad.is_some() {
        out.raw("<cbc:ValueQuantity");
        if truthy_str(atr.unidad.as_deref()) {
            out.raw(" unitCode=\"")
                .text(atr.unidad.as_deref())
                .raw("\"");
        }
        out.raw(">")
            .amount(atr.cantidad)
            .raw("</cbc:ValueQuantity>");
    }
    let has_duration = atr.duracion.is_some_and(|d| d != 0);
    let start_time = invoice && atr.hora_inicio.is_some();
    if atr.fec_inicio.is_some() || start_time || atr.fec_fin.is_some() || has_duration {
        out.raw("<cac:UsabilityPeriod>");
        if atr.fec_inicio.is_some() {
            out.raw("<cbc:StartDate>")
                .date(atr.fec_inicio.as_ref())?
                .raw("</cbc:StartDate>");
        }
        if start_time {
            out.raw("<cbc:StartTime>")
                .time(atr.hora_inicio.as_ref())?
                .raw("</cbc:StartTime>");
        }
        if atr.fec_fin.is_some() {
            out.raw("<cbc:EndDate>")
                .date(atr.fec_fin.as_ref())?
                .raw("</cbc:EndDate>");
        }
        if has_duration {
            out.raw("<cbc:DurationMeasure unitCode=\"DAY\">")
                .int(atr.duracion)
                .raw("</cbc:DurationMeasure>");
        }
        out.raw("</cac:UsabilityPeriod>");
    }
    out.raw("</cac:AdditionalItemProperty>");
    Ok(())
}
