"""Dart documentation for members whose Rust bridge has none, or writes for another language.

One block per class: `member: text` lines after the class's own text on the first
line. `new_` is the unnamed constructor. dart_facade.py fails on a public member
without documentation and on an entry that matches nothing.
"""
import re

UNKNOWN = "A value this version does not recognize."
CREDENTIALS = """
new_: Restores credentials saved from an earlier request.
environment: The environment that issued these credentials.
requestId: ZATCA's `requestID`, or null when it was not given.
binarySecurityToken: The Base64 certificate, used as the user name of API requests.
secret: The API secret. Store it as carefully as a password.
"""

TEXT = {
    "Address": """A postal address. Its content is checked when the invoice is built.
additionalNumber: The additional (plot) number.
additionalStreet: An additional street name.
buildingNumber: The building number.
city: The city name.
countryCode: The ISO 3166-1 alpha-2 country code, such as `SA`.
district: The city district.
postalCode: The postal code.
province: The province or region.
street: The street name.""",
    "Adjustment": """A discount or charge: a fixed amount, or a percentage of a base amount.
amount: Creates an adjustment of a fixed amount.
value: The adjustment amount, rounded to two decimals when it is a percentage.
baseAmount: The amount the percentage applies to, or null for a fixed amount.
percentage: The percentage, or null for a fixed amount.
reason: The reason as text, such as `Loyalty discount`.
reasonCode: The reason code, such as `95` for a discount.
withReason: Returns a copy with a reason, a reason code or both.""",
    "AdjustmentKind": """
allowance: Reduces the amount.
charge: Increases the amount.""",
    "AllowanceCharge": """A document-level discount or charge with its own VAT treatment.
new_: Creates a discount or charge of [amount], excluding VAT.
amount: The amount, excluding VAT.
baseAmount: The amount the percentage applies to, or null for a fixed amount.
category: The VAT category.
exemption: Why VAT does not apply. Empty for a standard-rated entry.
hasVatRate: Whether the XML states the VAT rate.
kind: Whether this is a discount or a charge.
omitVatRate: Returns a copy whose XML leaves the VAT rate out. Only for a zero rate that is out of scope.
percentage: The percentage, or null for a fixed amount.
rate: The VAT rate in percent.
reason: The reason as text.
reasonCode: The reason code, such as `95` for a discount.
taxCategoryCount: How many identical tax categories the XML repeats, normally 1.""",
    "Certificate": """
fromDer: Reads a DER certificate.
fromPem: Reads a PEM certificate.
permitsSimplifiedInvoices: Whether the certificate may sign simplified invoices. False when it does not say.
permitsStandardInvoices: Whether the certificate may sign standard invoices. False when it does not say.
toDer: The certificate as DER.
toPem: The certificate as PEM.""",
    "ClearanceStatus": f"\nunknown: {UNKNOWN}",
    "ComplianceCsid": "Credentials for ZATCA's compliance checks, exchanged for a [ProductionCsid]." + CREDENTIALS,
    "ProductionCsid": "Credentials for reporting and clearing invoices." + CREDENTIALS,
    "Csr": """A certificate signing request, sent to ZATCA to obtain a certificate.
extensionValuesDer: The DER value of each attribute in the request.
fromDer: Reads a DER request.
subject: The subject distinguished name.
toBase64: The DER form as Base64.
toDer: The request as DER.
toPem: The request as PEM.
toPemBase64: The PEM text as Base64, the form ZATCA's API expects.""",
    "CsrProperties": """The device and organization details for a [Csr].
new_: Creates the properties. The names match ZATCA's `csr.*` keys.
build: Creates a request signed with [key] for a certificate of [environment].""",
    "Environment": """
nonProduction: The developer portal's integration sandbox.
simulation: The simulation environment.
production: The live environment.""",
    "FinalizedInvoice": """A complete invoice that is ready to sign.
data: The invoice's contents.
fromFile: Reads invoice XML from a local file.
fromXml: Reads invoice XML.
totals: The calculated totals.
xml: The unsigned invoice XML.""",
    "InvoiceBuilder": """
addAdjustment: Adds a document-level discount or charge, such as one read from another invoice.
addBillingReference: Adds a reference to an earlier invoice.
addBuyerIdentifier: Adds another identifier to the buyer that is set. Setting the buyer again replaces it too. Throws if no buyer is set yet.
addItem: Adds a line, after any earlier ones.
addLineItem: Adds a line and calculates its amounts. See [InvoiceLineItem.new].
addNote: Adds a note. [language] is a code such as `ar`.
addPaymentMeans: Adds a means of payment.
addSellerIdentifier: Adds another identifier to the seller that is set. Setting the seller again replaces it too. Throws if no seller is set yet.
addTaxExemption: States why VAT does not apply to [category] at [rate].
addVatBreakdown: Adds a VAT subtotal to state as given, after checking its arithmetic.
build: Checks the values, calculates the totals and returns the invoice.\\n\\nThrows a [ValidationException] listing every missing or invalid field.
setBuyer: Sets the buyer. A standard invoice needs one.
setBuyerWithoutAddress: Sets a buyer whose address is unknown.
setContractId: Sets the contract number.
setCurrency: Sets the document currency, an ISO 4217 code such as `SAR`.
setDelivery: Sets the delivery dates, as `YYYY-MM-DD`.
setId: Sets the invoice number.
setPayableRoundingAmount: Sets the rounding added to the payable amount.
setPaymentInstruction: Sets the reason for a credit or debit note: the first note of every means of payment.\\n\\nZATCA wants a note on each one (BR-KSA-17). In other invoices it only goes on the first means of payment.\\n\\nThe means of payment can be added before or after this call, and their own notes follow. If one already starts with the same text, it is not repeated there. Replaces the note of an earlier call and the reason given to the constructor, but no note of a means of payment.
setPrepaidAmount: Sets the amount already paid.
setPreviousInvoiceHash: Sets the hash of the invoice issued before this one, in Base64.\\n\\nTake it from [SignedInvoice.invoiceHash] of that invoice. It is not a checksum of the XML file, and the builder does not check it.
setPurchaseOrderId: Sets the purchase order number.
setSeller: Sets the seller. [otherId] is a further identifier, such as a commercial registration number with the [scheme] `CRN`.
setTaxCurrency: Sets the currency for tax reporting and the VAT total in it.
setUuid: Sets the invoice UUID.""",
    "InvoiceData": """The contents of an invoice.
actualDeliveryDate: The delivery date, as `YYYY-MM-DD`.
adjustments: Document-level discounts and charges.
allowanceReason: The reason shared by every entry of [adjustments], or null when they differ or have none.
billingReferences: The earlier invoices this one refers to. A note starts with the invoice it corrects.
buyer: The buyer, or null when the invoice names none.
contractId: The contract number.
currency: The document currency, an ISO 4217 code.
flags: The invoice's characteristics.
id: The invoice number.
invoiceLevelCharge: The total of the document-level charges.
invoiceLevelDiscount: The total of the document-level discounts.
invoiceSubType: Whether the invoice is standard or simplified.
invoiceTypeKind: The kind of document.
issueDate: The issue date exactly as in the XML.
issueDateTime: The issue time, in UTC.
issueTime: The issue time of day exactly as in the XML.
latestDeliveryDate: The last delivery date, as `YYYY-MM-DD`.
lineItems: The invoice lines, in order.
notes: The invoice notes, in order.
originalInvoiceReason: Why a credit or debit note was issued, or null for other invoices.
paymentInstruction: The first note of the first means of payment.
paymentMeans: The means of payment, in order.
paymentMeansCode: The code of the first means of payment, or empty when there is none.
previousInvoiceHash: The hash of the previous invoice, in Base64.
purchaseOrderId: The purchase order number.
seller: The seller.
taxCurrency: The currency for tax reporting, when stated.
taxCurrencyAmount: The VAT total in [taxCurrency].
uuid: The invoice UUID.""",
    "InvoiceFlag": """
export: An export invoice.
nominal: A supply for no or token payment.
selfBilled: The buyer issued the invoice.
summary: The invoice covers several supplies.
thirdParty: A third party issued the invoice for the seller.""",
    "InvoiceLineItem": """One line of an invoice.
new_: Creates a line, calculating its net and VAT amounts.\\n\\n[unitPrice] excludes VAT. Use a [LineItemBuilder] for discounts, price bases or amounts you calculated yourself.
description: The item name.
documentReferences: The documents this line refers to, such as a prepayment invoice.
exemption: Why VAT does not apply. Empty for a standard-rated line.
hasGrossAmount: Whether the XML states the line amount including VAT.
hasTaxTotal: Whether the XML states the line's VAT amount.
hasVatRate: Whether the XML states the VAT rate.
id: The line number given to it, or null when lines are numbered automatically.
itemBuyerIdentifier: The buyer's identifier for the item.
itemGrossPrice: The unit price before [itemPriceDiscount].
itemPriceBaseQuantity: The quantity that [unitPrice] is for, or null for 1.
itemPriceBaseQuantityUnitCode: The unit of [itemPriceBaseQuantity].
itemPriceDiscount: The discount per unit, included in [unitPrice].
itemSellerIdentifier: The seller's identifier for the item.
itemStandardIdentifier: A standard identifier for the item, such as a GTIN.
quantity: The invoiced quantity.
taxSubtotals: VAT subtotals of the line, used for prepayments.
totalAmount: The net amount, excluding VAT.
unitCode: The unit of [quantity], such as `PCE`.
unitPrice: The net price, excluding VAT.
vatAmount: The VAT amount.
grossAmount: The amount with VAT (KSA-12), as the XML states it: [totalAmount] plus [vatAmount]. Null if the line leaves it out of the XML.
vatCategory: The VAT category.
vatRate: The VAT rate in percent. Zero when the XML does not state one.
withDocumentReference: Returns a copy that also refers to [reference].
withMetadata: Returns a copy with [exemption] and, when given, the line number [id].
withTaxSubtotal: Returns a copy with another VAT subtotal, used for prepayments.""",
    "InvoiceNote": """A note on an invoice.
language: The language code, `en` when the invoice states none.
languageId: The language code as stated, or null when there is none.
text: The text.""",
    "InvoiceOutcome": f"""
accepted: ZATCA accepted the invoice.
duplicate: ZATCA had already accepted an invoice with the same hash.
rejected: ZATCA rejected the invoice.
unknown: The response does not say, or says something this version does not recognize.""",
    "InvoiceSigner": """Signs invoices with a certificate and its private key.
fromDer: Creates a signer from a DER certificate and a DER PKCS#8 private key.
fromPem: Creates a signer from a PEM certificate and a PEM private key.
sign: Signs [invoice] and adds its QR code. Uses the invoice up, even when signing fails.
signXml: Signs invoice XML and returns the signed XML, with its QR code.""",
    "InvoiceSubType": """
simplified: A simplified invoice, reported to ZATCA after it is issued.
standard: A standard invoice, cleared by ZATCA before it is issued.""",
    "InvoiceTotals": """The totals of an invoice.
allowanceTotal: The total of the document-level discounts.
chargeTotal: The total of the document-level charges.
lineExtension: The sum of the line net amounts.
payableAmount: The amount due for payment.
payableRoundingAmount: The rounding included in [payableAmount].
prepaidAmount: The amount already paid.
taxAmount: The total VAT, in the document currency.
taxInclusive: The total including VAT.
taxableAmount: The total excluding VAT, after document-level discounts and charges.
vatBreakdown: The VAT for each category and rate.""",
    "LineItemBuilder": """
new_: Starts an empty line.
addAllowance: Adds a discount, which reduces the net amount.
addCharge: Adds a charge, which increases the net amount.
addDocumentReference: Adds a document this line refers to, such as a prepayment invoice.
addTaxSubtotal: Adds a VAT subtotal, used for prepayments.
build: Calculates the amounts you did not set and returns the line. A net amount or an amount including VAT that you set is checked.
setExemption: Sets why VAT does not apply.
setGrossAmountPresent: Sets whether the XML states the amount including VAT. It does by default.
setId: Sets the line number. Lines without one are numbered automatically.
setInvoicedQuantity: Sets the invoiced quantity. Required.
setInvoicedQuantityUnitCode: Sets the unit of the quantity, such as `PCE`.
setItemBuyerIdentifier: Sets the buyer's identifier for the item.
setItemGrossPrice: Sets the unit price before the discount from [setItemPriceDiscount].
setItemName: Sets the item name. Required.
setItemNetPrice: Sets the net unit price. Without it, it is the gross price less the discount.
setItemPriceBaseQuantity: Sets the quantity the price is for, 1 by default.
setItemPriceBaseQuantityUnitCode: Sets the unit of the price's base quantity.
setItemPriceDiscount: Sets the discount per unit.
setItemSellerIdentifier: Sets the seller's identifier for the item.
setItemStandardIdentifier: Sets a standard identifier for the item, such as a GTIN.
setLineAmountWithVat: Sets the amount including VAT, which must equal net plus VAT.
setLineNetAmount: Sets the net amount, which must be within 0.01 of the calculated one.
setLineVatAmount: Sets the VAT amount instead of calculating it. It is kept and not compared with the calculation, but it must be zero in a category other than standard.
setTaxTotalPresent: Sets whether the XML states the line's VAT amount. It does by default, and must unless the VAT is zero.
setVatCategory: Sets the VAT category. Required.
setVatRate: Sets the VAT rate in percent. Required unless the line is out of scope.""",
    "MessageType": f"\nunknown: {UNKNOWN}",
    "OriginalInvoiceRef": """A reference to an earlier document.
new_: Refers to the document numbered [id].\\n\\n[issueDate] is `YYYY-MM-DD` and [documentTypeCode] a UNCL1001 code, such as `386` for a prepayment invoice.
documentTypeCode: The UNCL1001 type code, such as `386` for a prepayment invoice.
id: The document number.
issueDate: The issue date, as `YYYY-MM-DD`.
issueTime: The issue time of day.
uuid: The document UUID.""",
    "OtherId": """An identifier other than a VAT number.
scheme: What kind of identifier this is, such as `CRN` for a commercial registration number.
value: The identifier.""",
    "Party": """A seller or buyer.
address: The address, or null when the invoice states none.
identifiers: Identifiers other than the VAT number.
name: The registered name.
vatId: The VAT registration number, or null when the invoice states none.""",
    "PaymentMeans": """A means of payment.
new_: Creates a means of payment from a UNTDID 4461 [code], such as `10` for cash.
accountIdentifier: The payee's account, such as an IBAN.
code: The UNTDID 4461 code, such as `10` for cash.
hasAccount: Whether the XML states a payee account, even an empty one.
instructionNotes: Notes, such as the reason for a credit note.
paymentTerms: The payment terms.
withAccount: Returns a copy with the payee's account [id], such as an IBAN, and payment [terms].
withInstructionNote: Returns a copy with another note.""",
    "ReportingStatus": f"\nunknown: {UNKNOWN}",
    "SignedInvoice": """A signed invoice, ready to report or clear.
certificateHash: The hash of the signing certificate, as embedded in the signature.
data: The invoice's contents.
fromFile: Reads signed invoice XML from a local file, with the same checks as [SignedInvoice.fromXml].
fromSubmissionJson: Reads a signed invoice from the JSON that [toSubmissionJson] or the `fatoora invoice-request` command wrote, in version 0.5.0 or later.\\n\\nThe invoice keeps the exact XML and passes the same checks as in [SignedInvoice.fromXml]. Throws an error unless the UUID and the hash in the JSON are those of the XML. Changes that the invoice hash leaves out, such as other line endings or comments, are not noticed.
fromXml: Reads signed invoice XML.\\n\\nThrows an error unless the signature, the invoice hash and the QR code match the content. It does not check that the signing certificate is trusted.
issuer: The issuer of the signing certificate.
publicKey: The public key of the signing certificate as Base64 DER text, not a [PublicKey].
qrCode: The QR code's content in Base64. Draw it with any QR package.
serialNumber: The serial number of the signing certificate, in decimal.
signature: The signature, as Base64 DER.
signedPropertiesHash: The hash of the signature's signed properties.
signingTime: The time when signing began, exactly as in the signature.\\n\\nIt is in UTC, and text because ZATCA's format has no time zone.
toSubmissionJson: The JSON body that ZATCA receives when the invoice is reported, cleared or checked for compliance: the invoice hash, the UUID and the exact signed XML in Base64.\\n\\nIt has no credentials, but it does contain the whole invoice, so do not log it. The order of the fields and the spacing may change between versions of this package.
toXmlBase64: The signed XML as Base64.
totals: The invoice's totals.
xml: The exact signed XML. Store and send it unchanged.""",
    "SigningKey": """A secp256k1 private key.
fromDer: Reads a DER PKCS#8 private key.
fromPem: Reads a PEM private key.
generate: Creates a random key.
toDer: The private key as DER PKCS#8. Store it securely.
toPem: The private key as PEM. Store it securely.""",
    "TaxExemption": """Why VAT does not apply to an amount.
new_: Creates an exemption from a [reasonCode] such as `VATEX-SA-29`, a [reason] or both.
reason: The reason as text.
reasonCode: The reason code, such as `VATEX-SA-29`.""",
    "ValidationLayer": f"\nunknown: {UNKNOWN}",
    "ValidationLocationKind": f"\nunknown: {UNKNOWN}",
    "ValidationMessage": """One message from ZATCA's checks.
category: The check that produced the message.
code: The rule or error code, such as `BR-KSA-98`.
message: The text.""",
    "ValidationResults": """The messages from ZATCA's checks.
errors: Problems that made ZATCA reject the invoice.
infos: Information that needs no action.
warnings: Problems that did not make ZATCA reject the invoice.""",
    "ValidationStatus": f"\nunknown: {UNKNOWN}",
    "VatBreakdown": """The VAT for one category and rate.
new_: Creates a VAT subtotal, for an invoice that must state given amounts.
category: The VAT category.
exemption: Why VAT does not apply. Empty for a standard-rated amount.
hasVatRate: Whether the XML states the VAT rate.
omitVatRate: Returns a copy whose XML leaves the VAT rate out. Only for a zero rate that is out of scope.
rate: The VAT rate in percent.
taxAmount: The VAT amount.
taxableAmount: The amount that VAT applies to.""",
    "ZatcaFinding": """
layer: The kind of check that produced the finding.
severity: Whether the finding makes the invoice invalid.""",
    "ZatcaStage": f"\nunknown: {UNKNOWN}",
    "ZatcaStageReport": """
findings: The problems found.
stage: Which stage this is.
status: Whether the stage ran to completion.""",
    "ZatcaStageStatus": f"\nunknown: {UNKNOWN}",
}


def entries():
    """Return {(class, member or None): text}."""
    result = {}
    for owner, block in TEXT.items():
        first, _, rest = block.partition("\n")
        if first:
            result[owner, None] = first
        for line in rest.strip().splitlines():
            member, text = re.fullmatch(r"(\w+): (.+)", line).groups()
            if (owner, member) in result:
                raise SystemExit(f"scripts/dart_docs.py: {owner}.{member} is documented twice")
            result[owner, member] = text.replace("\\n", "\n")
    return result
