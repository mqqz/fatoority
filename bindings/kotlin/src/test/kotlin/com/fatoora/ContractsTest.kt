package com.fatoora

import kotlin.time.Duration.Companion.seconds
import java.io.File
import java.math.BigDecimal
import java.nio.charset.CharacterCodingException
import java.util.concurrent.CountDownLatch
import java.util.concurrent.Executors
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicBoolean
import kotlin.test.*
import kotlinx.coroutines.*

class ContractsTest {
    /** An answer that the application stored: its status and its whole body. */
    private fun answered(status: Int, body: ByteArray) = ZatcaHttpResponse.create(status, emptyMap(), body)

    @Test fun stringsOptionsAndErrors() {
        Address.create("SA", "الرياض", "Street", "1234", "12345", null, "", "حي العليا").use { a ->
            assertEquals("الرياض", a.city)
            assertNull(a.additionalStreet)
            assertEquals("", a.additionalNumber)
            assertEquals("حي العليا", a.district)
            assertNull(a.province)
            a.withProvince("منطقة الرياض").use { p -> assertEquals("منطقة الرياض", p.province) }
        }
        val error = assertFailsWith<InvalidInputException> { Address.create("XX", "a", "b", "1", "1") }
        assertEquals(1, error.code)
        assertEquals(ErrorKind.InvalidInput, error.kind)
        assertTrue(error.message.contains("Invalid country"))
        assertTrue(error.detailsJson.startsWith("{"))
        assertFailsWith<CharacterCodingException> { Address.create("SA", "\uD800", "b", "1", "1") }
        assertFailsWith<FatooraException> { Address.create("SA", "bad\u0000city", "b", "1", "1") }
    }

    @Test fun unsignedBoundariesRemainJavaCallable() {
        InvoiceBuilder.create(InvoiceTypeKind.Tax, InvoiceSubType.Standard).use { builder ->
            assertFailsWith<IllegalArgumentException> { builder.setFlags(-1) }
            assertFailsWith<IllegalArgumentException> { builder.setFlags(256) }
            builder.setFlags(InvoiceFlag.ThirdParty.bit or InvoiceFlag.Export.bit)
            val maximum = java.math.BigInteger("18446744073709551615")
            builder.setInvoiceCounter(maximum)
            assertFailsWith<IllegalArgumentException> { builder.setInvoiceCounter(maximum.add(java.math.BigInteger.ONE)) }
            assertFailsWith<IllegalArgumentException> { builder.setInvoiceCounter(java.math.BigInteger.valueOf(-1)) }
        }
    }

    @Test fun chainPositionHoldsTheCounterAndThePreviousHash() {
        val fixtures = File(System.getProperty("fatoora.fixtures"), "cases")
        fun signed(kind: String) = SignedInvoice.fromXml(File(fixtures, "$kind-invoice/sdk-signed.xml").readText())
        fun number(value: Long) = java.math.BigInteger.valueOf(value)
        signed("standard").use { invoice -> // Counter 7.
            ChainPosition.first().use { first ->
                assertEquals(number(1), first.invoiceCounter)
                invoice.data().use { assertEquals(it.previousInvoiceHash, first.previousInvoiceHash) }
                val error = assertFailsWith<ValidationException> { invoice.ensureChainPosition(first) }
                assertTrue(error.detailsJson.contains("invoice_counter"))
                assertFalse(error.detailsJson.contains("previous_invoice_hash"))
                assertFailsWith<ValidationException> { ChainPosition.after(number(7), first.previousInvoiceHash) }
            }
            ChainPosition.afterInvoice(invoice).use { next ->
                assertEquals(number(8), next.invoiceCounter)
                assertEquals(invoice.invoiceHash, next.previousInvoiceHash)
                InvoiceBuilder.create(InvoiceTypeKind.Tax, InvoiceSubType.Standard).use { builder ->
                    builder.setChainPosition(next)
                    builder.setInvoiceCounter(number(7))
                    assertTrue(assertFailsWith<ValidationException> { builder.build() }.detailsJson.contains("mismatch"))
                }
            }
        }
        val maximum = java.math.BigInteger("18446744073709551615")
        val hash = "2F8o6QJsKIIA4rfVz8negGoDCr5FYgZh6A1rUAxIl5o="
        assertFailsWith<ValidationException> { ChainPosition.after(maximum, hash) }
        ChainPosition.after(maximum.subtract(number(1)), hash).use { assertEquals(maximum, it.invoiceCounter) }
        signed("simplified").use { invoice -> // Counter 0.
            assertFailsWith<ValidationException> { ChainPosition.afterInvoice(invoice) }
        }
    }

    @Test fun validationForIssuanceGivesEvidenceOrEveryFinding() {
        val xml = File(System.getProperty("fatoora.fixtures"), "../issuance/first-invoice.xml").readText()
        // `toString` of this time leaves out the seconds.
        val time = java.time.OffsetDateTime.parse("2026-09-23T12:00+03:00")
        SignedInvoice.fromXml(xml).use { signed ->
            ChainPosition.first().use { first ->
                signed.validateForIssuance(first, evaluatedAt = time).use { validated ->
                    validated.invoice().use { assertEquals(xml, it.xml) }
                    validated.report().use { whole ->
                        assertEquals(IssuanceOutcome.Passed, whole.outcome)
                        assertTrue(whole.additionalFindings.isEmpty())
                        assertTrue(whole.toJson().contains("\"outcome\":\"passed\""))
                        whole.profileReport().use {
                            assertTrue(it.isValid)
                            assertEquals("2026-09-23T12:00:00+03:00", it.evaluatedAt)
                        }
                    }
                    assertTrue(validated.warnings.isNotEmpty() && validated.warnings.all { it.severity == Severity.Warning })
                    validated.report().use { whole ->
                        whole.profileReport().use { report -> assertEquals(report.stages.flatMap { it.findings }, validated.warnings) }
                    }
                    assertTrue(IssuanceReport::class.java.methods.none { it.name == "additionalFinding" || it.name == "getAdditionalFindingsLen" })
                    assertTrue(LocallyValidatedInvoice::class.java.methods.none { it.name == "warning" || it.name == "getWarningsLen" })
                }
                signed.validateForIssuance(first).use { now -> now.report().use { assertEquals(IssuanceOutcome.Passed, it.outcome) } }
            }
            ChainPosition.afterInvoice(signed).use { next ->
                val error = assertFailsWith<IssuanceValidationException> { signed.validateForIssuance(next, time) }
                assertEquals(ErrorKind.Validation, error.kind)
                assertEquals(
                    listOf("PIH_MISMATCH", "ICV_MISMATCH"),
                    error.findings.filter { it.severity == Severity.Error }.map { it.code },
                )
                assertEquals(IssuanceOutcome.Rejected, error.report.outcome)
                assertEquals(listOf("ICV_MISMATCH"), error.report.additionalFindings.map { it.code })
                error.report.profileReport().use { assertFalse(it.isValid) }
                assertTrue(error.detailsJson.contains("issuance_validation"))
            }
        }
    }

    @Test fun zatcaValidationReturnsTypedReport() {
        val time = java.time.OffsetDateTime.parse("2026-09-23T12:00+03:00")
        Xml.validateZatca("<wrong/>", ZatcaValidationOptions(evaluatedAt = time)).use { report ->
            assertFalse(report.isValid)
            assertTrue(report.hasErrors)
            assertEquals("2026-09-23T12:00:00+03:00", report.evaluatedAt)
            assertEquals(6, report.stages.size)
            val stage = report.stages[0]
            assertEquals(ZatcaStage.Xsd, stage.stage)
            assertEquals(ZatcaStageStatus.Completed, stage.status)
            assertNull(stage.provenance)
            assertEquals("XSD_INVALID", stage.findings[0].code)
            assertEquals(Severity.Error, stage.findings[0].severity)
            assertTrue(report.toJson().contains("\"is_valid\":false"))
        }
        val xml = File(System.getProperty("fatoora.fixtures"), "../issuance/first-invoice.xml").readText()
        val hash = ChainPosition.first().use { it.previousInvoiceHash }
        Xml.validateZatca(xml, ZatcaValidationOptions(previousInvoiceHash = hash)).use { report ->
            assertTrue(report.isComplete && report.isValid)
            assertTrue(report.stages[1].provenance!!.stylesheet.isNotEmpty())
            assertTrue(report.stages[1].evaluatedAssertions.isNotEmpty())
        }
        Xml.validateZatca(xml).use { assertFalse(it.isComplete) }
        assertFailsWith<ValidationException> { Xml.validateZatca(xml, ZatcaValidationOptions(" ")) }
        ComplianceCsid.create(Environment.Simulation, null, "token", "secret").use { assertNull(it.requestId) }
    }

    @Test fun listsArePlainCopies() {
        val item = LineItemBuilder.create().use { line ->
            line.setItemName("case")
            line.setInvoicedQuantity(BigDecimal("3"))
            line.setItemNetPrice(BigDecimal("100"))
            line.setVatRate(BigDecimal("15"))
            line.setVatCategory(VatCategory.Standard)
            line.setItemSellerIdentifier("SKU-1")
            Adjustment.percentOf(BigDecimal("300"), BigDecimal("10")).use { percentage ->
                percentage.withReason("rebate", "95").use(line::addAllowance)
            }
            Adjustment.amount(BigDecimal("5")).use(line::addCharge)
            line.build()
        }
        val note = OriginalInvoiceRef.create("INV-1", date = "2026-09-01").use {
            InvoiceBuilder.newWithReference(InvoiceTypeKind.CreditNote, InvoiceSubType.Simplified, it, "return")
        }
        val finalized = note.use { builder ->
            builder.setId("CN-1")
            builder.setUuid("8e6000cf-1a98-4174-b3e7-b5d5954bc10d")
            builder.setIssueDatetime(java.time.OffsetDateTime.parse("2026-01-01T01:30:59.999999999+03:00"))
            builder.setCurrency("SAR")
            builder.setPreviousInvoiceHash("hash")
            builder.setInvoiceCounter(java.math.BigInteger.ONE)
            // An identifier needs its party first.
            assertFailsWith<InvalidInputException> { builder.addSellerIdentifier("early") }
            assertFailsWith<InvalidInputException> { builder.addBuyerIdentifier("early") }
            Address.create("SA", "Riyadh", "Street", "1234", "12345").use {
                builder.setSeller("Seller", it, "301121971500003", "first", "CRN")
                builder.addSellerIdentifier("replaced") // Setting the seller again replaces this one too.
                builder.setSeller("Seller", it, "301121971500003", "first", "CRN")
            }
            builder.addSellerIdentifier("second")
            PaymentMeans.create("10", "by cash").use { means ->
                means.withInstructionNote("second note").use(builder::addPaymentMeans)
            }
            builder.addNote("en", "Thank you")
            builder.addNote("ar", "شكرا")
            TaxExemption.create().use { none ->
                Adjustment.amount(BigDecimal("5")).use { builder.addCharge(it, VatCategory.Standard, BigDecimal("15"), none) }
            }
            item.use(builder::addItem)
            builder.build()
        }
        finalized.use {
            val data = finalized.data()
            assertEquals("2026-01-01T01:30:59+03:00", data.issueDatetime)
            assertEquals("2026-01-01" to "01:30:59", data.issueDate to data.issueTime)
            val line = data.lineItems.single()
            assertEquals("case" to 0, line.description to line.totalAmount.compareTo(BigDecimal("275")))
            assertEquals(listOf("rebate" to "95"), line.allowances.map { it.reason to it.reasonCode })
            assertEquals(0, line.allowances[0].value.compareTo(BigDecimal("30")))
            assertEquals(0, line.charges.single().value.compareTo(BigDecimal("5")))
            assertEquals("SKU-1", line.itemSellerIdentifier?.value)
            assertNull(line.itemBuyerIdentifier)
            assertNull(line.exemption.reason)
            assertEquals(AdjustmentKind.Charge to 1, data.adjustments.single().let { it.kind to it.taxCategoryCount })
            assertEquals("INV-1" to "2026-09-01", data.billingReferences.single().let { it.id to it.issueDate })
            assertEquals(listOf("en" to "Thank you", "ar" to "شكرا"), data.notes.map { it.languageId to it.text })
            assertEquals(listOf("return", "by cash", "second note"), data.paymentMeans.single().instructionNotes)
            data.seller().use { seller -> assertEquals(listOf("first", "second"), seller.identifiers.map { it.value }) }
            finalized.totals().use { totals ->
                assertEquals(0, totals.vatBreakdown.single().taxAmount.compareTo(BigDecimal("42")))
            }
            finalized.data().use { again ->
                assertEquals(data.lineItems, again.lineItems)
                assertEquals(line.hashCode(), again.lineItems[0].hashCode())
                assertFalse(line.equals(line.charges[0]))
            }
            assertTrue(line.toString().startsWith("InvoiceLineItemData(itemGrossPrice="))
            assertFailsWith<UnsupportedOperationException> { (data.lineItems as MutableList).clear() }
            @Suppress("DEPRECATION") // The former members still work.
            run {
                assertEquals(java.math.BigInteger.ONE, data.lineItemsLen)
                data.lineItem(java.math.BigInteger.ZERO).use { former ->
                    assertEquals(line.description, former.description)
                    assertEquals(AdjustmentKind.Allowance, former.adjustmentKind(java.math.BigInteger.ZERO))
                }
            }
            val (references, payments) = data.billingReferences to data.paymentMeans
            val (notes, adjustments) = data.notes to data.adjustments
            val issued = data.issueDatetime
            data.close()
            assertEquals(1, line.charges.size)
            // The items of the lists go into another invoice, although the native objects are gone.
            InvoiceBuilder.create(InvoiceTypeKind.CreditNote, InvoiceSubType.Simplified).use { copied ->
                copied.setId("CN-1")
                copied.setUuid("8e6000cf-1a98-4174-b3e7-b5d5954bc10d")
                copied.setIssueDatetime(issued)
                copied.setCurrency("SAR")
                copied.setPreviousInvoiceHash("hash")
                copied.setInvoiceCounter(java.math.BigInteger.ONE)
                Address.create("SA", "Riyadh", "Street", "1234", "12345").use {
                    copied.setSeller("Seller", it, "301121971500003", "first", "CRN")
                }
                copied.addSellerIdentifier("second")
                references.forEach(copied::addBillingReference)
                payments.forEach(copied::addPaymentMeans)
                notes.forEach { copied.addNote(it.languageId, it.text) }
                adjustments.forEach(copied::addAdjustment)
                copied.addItem(line)
                copied.build().use { copy -> assertEquals(finalized.xml, copy.xml) }
                assertFailsWith<FatooraException> { copied.addItem(line) } // Consumed by build.
            }
            InvoiceBuilder.create(InvoiceTypeKind.Tax, InvoiceSubType.Simplified).use {
                it.addAllowance(line.allowances[0], VatCategory.Standard, BigDecimal("15"), line.exemption)
            }
            assertFailsWith<IllegalStateException> { data.lineItems }
        }
        InvoiceLineItem.create("Item", BigDecimal.ONE, "PCE", BigDecimal.TEN, BigDecimal("15"), VatCategory.Standard).use { simple ->
            assertTrue(simple.documentReferences.isEmpty() && simple.allowances.isEmpty())
            OriginalInvoiceRef.create("PRE-1").use(simple::withDocumentReference).use { referring ->
                simple.withDocumentReference(referring.documentReferences[0]).use {
                    assertEquals(referring.documentReferences, it.documentReferences)
                }
            }
            OriginalInvoiceRef.create("PRE-1").use(simple::withDocumentReference).use { referring ->
                assertEquals("PRE-1", referring.documentReferences.single().id)
            }
            TaxExemption.create().use { none ->
                VatBreakdown.create(VatCategory.Standard, BigDecimal("15"), BigDecimal.TEN, BigDecimal("1.5"), none)
            }.use(simple::withTaxSubtotal).use { prepaid -> assertEquals(1, prepaid.taxSubtotals.size) }
        }
    }

    @Test fun prepaymentLinesAreAddedUp() {
        val none = TaxExemption.create()
        val paid = VatBreakdown.create(VatCategory.Standard, BigDecimal("15"), BigDecimal("20"), BigDecimal("3"), none)
        val zero = VatBreakdown.create(VatCategory.Zero, BigDecimal.ZERO, BigDecimal.TEN, BigDecimal.ZERO, none)
        val original = OriginalInvoiceRef.create("PRE-1001", date = "2026-10-25", time = "09:00:00")
        val first = InvoiceLineItem.prepayment("First advance", original, paid)
        val mixed = first.withTaxSubtotal(zero)
        // The copies in the lists work too.
        val second = InvoiceLineItem.prepayment("Second advance", first.documentReferences[0], first.taxSubtotals[0])
        assertEquals("PRE-1001" to "386", second.documentReferences.single().let { it.id to it.documentTypeCode })
        fun build(prepaid: BigDecimal?) = InvoiceBuilder.create(InvoiceTypeKind.Tax, InvoiceSubType.Simplified).use { builder ->
            builder.setId("PREPAID")
            builder.setUuid("8e6000cf-1a98-4174-b3e7-b5d5954bc10d")
            builder.setIssueDatetime("2026-01-01T01:30:59")
            builder.setCurrency("SAR")
            builder.setPreviousInvoiceHash("hash")
            builder.setInvoiceCounter(java.math.BigInteger.ONE)
            Address.create("SA", "Riyadh", "Street", "1234", "12345").use { builder.setSeller("Seller", it, "301121971500003") }
            builder.addLineItem("Item", BigDecimal.ONE, "PCE", BigDecimal("100"), BigDecimal("15"), VatCategory.Standard)
            builder.addItem(mixed)
            builder.addItem(second)
            prepaid?.let(builder::setPrepaidAmount)
            builder.build()
        }
        for (given in listOf(null, BigDecimal("56"))) {
            build(given).use { invoice ->
                invoice.totals().use {
                    assertEquals(0, it.prepaidAmount.compareTo(BigDecimal("56")))
                    assertEquals(0, it.payableAmount.compareTo(BigDecimal("59")))
                }
            }
        }
        for (wrong in listOf(BigDecimal.ZERO, BigDecimal("55.99"))) {
            assertTrue("prepaid_amount" in assertFailsWith<ValidationException> { build(wrong) }.detailsJson)
        }
        listOf(second, mixed, first, original, zero, paid, none).forEach { it.close() }
    }

    @Test fun binaryListsAreCopied() {
        val properties = File(System.getProperty("fatoora.fixtures"), "../csr-configs/csr-config-example-EN.properties").readText()
        val csr = CsrProperties.fromStr(properties).use { csr -> SigningKey.generate().use { csr.build(it, Environment.NonProduction) } }
        val owner = csr.use { it.extensionValuesDer() }
        val values = owner.toList()
        owner.close()
        assertTrue(values.isNotEmpty() && values.all { it.isNotEmpty() })
        assertFailsWith<IllegalStateException> { owner.toList() }
    }

    @Test fun amountsAreExactBigDecimals() {
        InvoiceLineItem.create("Item", BigDecimal("2"), "PCE", BigDecimal("10.50"), BigDecimal("15"), VatCategory.Standard).use { item ->
            assertEquals(0, BigDecimal("2").compareTo(item.quantity))
            assertEquals(0, BigDecimal("10.5").compareTo(item.unitPrice))
            assertEquals(0, BigDecimal("21").compareTo(item.totalAmount))
            assertEquals(0, BigDecimal("3.15").compareTo(item.vatAmount))
            // Issue 201: the amount with VAT, as the XML states it.
            assertEquals(0, BigDecimal("24.15").compareTo(item.grossAmount))
            assertEquals(0, BigDecimal("15").compareTo(item.vatRate))
            assertTrue(item.hasVatRate)
        }
        // Digits beyond double precision survive both directions; exponents are written plainly.
        // Digits beyond double precision survive both directions.
        val precise = BigDecimal("1234.567890123456789")
        InvoiceLineItem.create("Item", precise, "PCE", BigDecimal.ONE, BigDecimal("15"), VatCategory.Standard).use {
            assertEquals(precise.toPlainString(), it.quantity.toPlainString())
        }
        Adjustment.amount(BigDecimal("12.50")).use { assertEquals(0, BigDecimal("12.5").compareTo(it.value)) }
        Adjustment.amount(BigDecimal("1E+3")).use { assertEquals(0, BigDecimal("1000").compareTo(it.value)) }
        Adjustment.percentOf(BigDecimal("200"), BigDecimal("10")).use { adjustment ->
            assertEquals(0, BigDecimal("200").compareTo(adjustment.baseAmount))
            assertEquals(0, BigDecimal("10").compareTo(adjustment.percentage))
            assertNull(adjustment.reason)
        }
        assertFailsWith<InvalidInputException> { Adjustment.amount(BigDecimal("1E+40")) }
    }

    @Test fun errorCodesMapToExceptionSubclasses() {
        val expected = mapOf(
            1 to InvalidInputException::class, 2 to ValidationException::class, 3 to ParseException::class,
            4 to XmlException::class, 5 to CryptoException::class, 6 to IoException::class,
            7 to NetworkException::class, 8 to UnauthorizedException::class, 9 to InternalException::class,
            10 to ApiException::class,
        )
        for ((code, type) in expected) {
            val error = FatooraException.fromCode(code, "message", "{}")
            assertEquals(type, error::class)
            assertEquals(code, error.code)
            assertEquals(code, error.kind!!.code)
            assertEquals("${error.kind}Exception", error::class.simpleName)
        }
        assertEquals(ErrorKind.entries.map { it.code }, expected.keys.toList())
        val unknown = FatooraException.fromCode(99, "message", "{}")
        assertEquals(FatooraException::class, unknown::class)
        assertNull(unknown.kind)
        assertFailsWith<XmlException> { SignedInvoice.fromXml("<not-closed") }
    }

    @Test fun keyBytesAndClose() {
        val key = SigningKey.generate()
        val pem = key.toPem()
        key.toDer().use { bytes ->
            val copy = bytes.toByteArray()
            bytes.close()
            SigningKey.fromDer(copy).use { assertEquals(pem, it.toPem()) }
            assertFailsWith<IllegalStateException> { bytes.toByteArray() }
        }
        key.close(); key.close()
        assertFailsWith<IllegalStateException> { key.toPem() }
    }

    @Test fun consumptionDoesNotBecomeUseAfterFree() {
        InvoiceBuilder.create(InvoiceTypeKind.Tax, InvoiceSubType.Standard).use { b ->
            assertFailsWith<FatooraException> { b.build() }
            assertFailsWith<FatooraException> { b.setId("again") }
        }
    }

    @Test fun closeWaitsForAnActiveNativeRead() {
        val key = SigningKey.generate()
        val entered = CountDownLatch(1)
        val release = CountDownLatch(1)
        val closing = CountDownLatch(1)
        val pool = Executors.newFixedThreadPool(2)
        try {
            val read = pool.submit<String> { nativeCall(listOf(key)) {
                entered.countDown(); check(release.await(5, TimeUnit.SECONDS)); key.toPem()
            } }
            assertTrue(entered.await(5, TimeUnit.SECONDS))
            val close = pool.submit { closing.countDown(); key.close() }
            assertTrue(closing.await(5, TimeUnit.SECONDS))
            assertFalse(close.isDone)
            release.countDown()
            assertTrue(read.get(5, TimeUnit.SECONDS).contains("PRIVATE KEY"))
            close.get(5, TimeUnit.SECONDS)
            assertFailsWith<IllegalStateException> { key.toPem() }
        } finally { release.countDown(); pool.shutdownNow(); key.close() }
    }

    @Test fun reverseArgumentOrdersDoNotDeadlock() {
        SigningKey.generate().use { a -> SigningKey.generate().use { b ->
            val pool = Executors.newFixedThreadPool(2)
            try {
                val first = pool.submit { repeat(100) { nativeCall(listOf(a,b)) { a.toPem(); b.toPem() } } }
                val second = pool.submit { repeat(100) { nativeCall(listOf(b,a)) { b.toPem(); a.toPem() } } }
                first.get(10, TimeUnit.SECONDS); second.get(10, TimeUnit.SECONDS)
            } finally { pool.shutdownNow() }
        } }
    }

    @Test fun cancellationClosesAnUndeliveredOwner() = runBlocking {
        val entered = CountDownLatch(1)
        val release = CountDownLatch(1)
        val destroyed = AtomicBoolean()
        val worker = launch { nativeIO {
            entered.countDown(); check(release.await(5, TimeUnit.SECONDS))
            object : NativeResource() { init { attach { destroyed.set(true) } } }
        } }
        withContext(Dispatchers.IO) { check(entered.await(5, TimeUnit.SECONDS)) }
        worker.cancel(); release.countDown(); worker.join()
        assertTrue(destroyed.get())
    }

    @Test fun clientTimeoutsAreDurations() {
        Config.create(Environment.NonProduction).use { config ->
            ZatcaClient.withTimeout(config, java.time.Duration.ofSeconds(30)).close()
            ZatcaClient.withTimeout(config, kotlin.time.Duration.parse("1.5s")).close()
            ZatcaClient.withTimeout(config, java.time.Duration.ofNanos(1)).close()
            for (bad in listOf(java.time.Duration.ZERO, java.time.Duration.ofMillis(-1),
                               java.time.Duration.ofMillis(4294967296L), java.time.Duration.ofSeconds(Long.MAX_VALUE))) {
                assertFailsWith<IllegalArgumentException> { ZatcaClient.withTimeout(config, bad) }
            }
            for (bad in listOf(kotlin.time.Duration.ZERO, kotlin.time.Duration.INFINITE, -kotlin.time.Duration.INFINITE)) {
                assertFailsWith<IllegalArgumentException> { ZatcaClient.withTimeout(config, bad) }
            }
        }
        // Rounded up to whole milliseconds, like Python's timeout.
        assertEquals(1u, timeoutMillis(java.time.Duration.ofNanos(1)))
        assertEquals(1001u, timeoutMillis(java.time.Duration.ofSeconds(1, 1)))
        assertEquals(1500u, timeoutMillis(javaDuration(kotlin.time.Duration.parse("1.5s"))))
        assertEquals(UInt.MAX_VALUE, timeoutMillis(java.time.Duration.ofMillis(4294967295L)))
        assertFailsWith<IllegalArgumentException> { timeoutMillis(java.time.Duration.ofMillis(4294967295L).plusNanos(1)) }
    }

    @Test fun clientSettingsReachTheClient() {
        val server = com.sun.net.httpserver.HttpServer.create(java.net.InetSocketAddress("127.0.0.1", 0), 0)
        val paths = java.util.concurrent.ConcurrentLinkedQueue<String>()
        val answer = """{"requestID":1,"binarySecurityToken":"issued","secret":"issued"}""".toByteArray()
        server.createContext("/") { exchange ->
            paths.add(exchange.requestURI.path)
            exchange.sendResponseHeaders(200, answer.size.toLong())
            exchange.responseBody.use { it.write(answer) }
        }
        server.start()
        val address = "http://127.0.0.1:${server.address.port}"
        try {
            Config.create(Environment.NonProduction).use { config ->
                ComplianceCsid.create(Environment.NonProduction, "1", "token", "secret").use { compliance ->
                    ZatcaClient.create(
                        config, timeout = 20.seconds, connectTimeout = 5.seconds,
                        maxResponseBytes = answer.size.toLong(), endpoint = "$address/zatca",
                        proxy = "http://proxy.invalid:3128", useProxy = false,
                    ).use { client ->
                        client.requestProductionCsid(compliance).use { assertEquals("issued", it.secret) }
                    }
                    ZatcaClient.create(config, endpoint = address, maxResponseBytes = answer.size - 1L).use { client ->
                        val error = assertFailsWith<NetworkException> { client.requestProductionCsid(compliance) }
                        assertTrue(error.detailsJson.contains("api_response_too_large"))
                    }
                    // The server is the proxy here: the host itself does not exist.
                    ZatcaClient.create(config, endpoint = "http://gateway.invalid", proxy = address).use { client ->
                        client.requestProductionCsid(compliance).close()
                    }
                }
            }
            assertEquals(3, paths.size)
            assertEquals("/zatca/production/csids", paths.first())
        } finally {
            server.stop(0)
        }
    }

    @Test fun aSentResponseIsKeptAndDecoded() {
        val server = com.sun.net.httpserver.HttpServer.create(java.net.InetSocketAddress("127.0.0.1", 0), 0)
        var status = 429
        // Not UTF-8, and it repeats what the errors look for.
        val answer = byteArrayOf(-1) + """{"transient":false,"unsent":true}""".toByteArray()
        server.createContext("/") { exchange ->
            exchange.responseHeaders.add("Retry-After", "30")
            exchange.responseHeaders.add("X-Request-Id", "abc-1")
            exchange.sendResponseHeaders(status, answer.size.toLong())
            exchange.responseBody.use { it.write(answer) }
        }
        server.start()
        val address = "http://127.0.0.1:${server.address.port}"
        try {
            Config.create(Environment.NonProduction).use { config ->
                val compliance = ComplianceCsid.create(Environment.NonProduction, "1", "token", "secret")
                ZatcaClient.create(config, endpoint = address).use { client ->
                    client.prepareRequestProductionCsid(compliance).use { request ->
                        client.send(request).use { response ->
                            assertEquals(429, response.status)
                            assertTrue(response.isComplete)
                            response.body().use { assertContentEquals(answer, it.toByteArray()) }
                            assertEquals("abc-1", response.header("X-REQUEST-ID"))
                            assertNull(response.header("missing"))
                            assertTrue(response.headersJson.contains("abc-1"))
                            assertEquals(java.time.Duration.ofSeconds(30), response.retryAfter)
                            val error = assertFailsWith<ApiException> { request.decodeResponse(response) }
                            assertEquals(429, error.httpStatus)
                            assertTrue(error.isTransient)
                            assertFalse(error.isUnsent)
                            assertEquals(java.time.Duration.ofSeconds(30), error.retryAfter)
                        }
                        ZatcaClient.create(config).use { other ->
                            val error = assertFailsWith<InvalidInputException> { other.send(request) }
                            assertTrue(error.isUnsent && error.detailsJson.contains("endpoint_mismatch"))
                            assertNull(error.httpStatus)
                            assertNull(error.retryAfter)
                        }
                    }
                    status = 401
                    runBlocking {
                        client.prepareRequestProductionCsid(compliance).use { request ->
                            client.sendAsync(request).use { response ->
                                assertFailsWith<UnauthorizedException> { request.decodeResponse(response) }
                            }
                        }
                    }
                }
                status = 200
                ZatcaClient.create(config, endpoint = address, maxResponseBytes = 3).use { client ->
                    client.prepareRequestProductionCsid(compliance).use { request ->
                        client.send(request).use { response ->
                            assertFalse(response.isComplete)
                            val error = assertFailsWith<NetworkException> { request.decodeResponse(response) }
                            assertEquals(200, error.httpStatus)
                            assertFalse(error.isTransient || error.isUnsent)
                            assertTrue(error.shouldResendToConfirm)
                        }
                    }
                }
                server.stop(0)
                ZatcaClient.create(config, endpoint = address).use { client ->
                    val error = assertFailsWith<NetworkException> { client.requestProductionCsid(compliance) }
                    assertTrue(error.isUnsent && error.isTransient)
                    assertFalse(error.shouldResendToConfirm)
                }
                compliance.close()
            }
        } finally {
            server.stop(0)
        }
    }

    @Test fun errorPropertiesReadOnlyTheTopLevelOfTheDetails() {
        val nested = """{"body":"\\"transient\\":true,\\\\","response":{"transient":true,"http_status":1},"list":[{"unsent":true}], "http_status" : 503 ,"unsent":false,"transient":true}"""
        val error = FatooraException.fromCode(10, "message", nested)
        assertEquals(503, error.httpStatus)
        assertTrue(error.isTransient)
        assertFalse(error.isUnsent)
        assertNull(error.retryAfter)
        for (details in listOf("{}", "", "not json", """{"http_status":null}""", """{"http_status":"5""", """{"http_status":""", """["http_status",1]""")) {
            val other = FatooraException.fromCode(10, "message", details)
            assertNull(other.httpStatus, details)
            assertFalse(other.isTransient || other.isUnsent || other.shouldResendToConfirm, details)
        }
    }

    @Test fun aResponseAndItsErrorAgreeOnSendingTheSameInvoiceAgain() {
        val unclear = """{"validationResults":{}}"""
        for ((operation, answer, expected) in listOf(
            Triple(InvoiceOperation.Reporting, 200 to """{"validationResults":{"status":"PASS"},"reportingStatus":"REPORTED"}""", false),
            Triple(InvoiceOperation.Reporting, 200 to unclear, true),
            Triple(InvoiceOperation.Clearance, 200 to unclear, true),
            Triple(InvoiceOperation.Compliance, 200 to unclear, false),
            Triple(InvoiceOperation.Reporting, 200 to "<html>", true),
            Triple(InvoiceOperation.Reporting, 503 to "", true),
            Triple(InvoiceOperation.Reporting, 400 to "", false),
            Triple(InvoiceOperation.StandardReporting, 409 to "", false),
        )) {
            val (status, body) = answer
            try {
                ValidationResponse.decodeResponse(operation, answered(status, body.toByteArray())).use {
                    assertEquals(expected, it.shouldResendToConfirm, "$operation $answer")
                    it.ensureAccepted()
                    assertFalse(expected, "$operation $answer")
                }
            } catch (error: FatooraException) {
                assertEquals(expected, error.shouldResendToConfirm, "$operation $answer")
            }
        }
    }

    @Test fun aRejectionHasTheSameOutcomeAsAResponseAndAsAnError() {
        val rejected = """{"validationResults":{"status":"ERROR"},"reportingStatus":"NOT_REPORTED"}""".toByteArray()
        ValidationResponse.decodeResponse(InvoiceOperation.Reporting, answered(200, rejected)).use {
            assertEquals(InvoiceOutcome.Rejected, it.outcome)
            assertEquals(InvoiceOutcome.Rejected, assertFailsWith<ApiException> { it.ensureAccepted() }.outcome)
        }
        for ((status, expected) in listOf(400 to InvoiceOutcome.Rejected, 503 to null)) {
            val error = assertFailsWith<FatooraException> {
                ValidationResponse.decodeResponse(InvoiceOperation.Reporting, answered(status, rejected)).close()
            }
            assertEquals(expected, error.outcome, "$status")
        }
        assertNull(FatooraException.fromCode(10, "m", "not json").outcome)
    }

    @Test fun unusableClientSettingsAreRejected() {
        Config.create(Environment.Production).use { config ->
            fun rejected(reason: String, create: () -> ZatcaClient) {
                val error = assertFailsWith<InvalidInputException> { create() }
                assertTrue(error.detailsJson.contains("\"$reason\""), error.detailsJson)
            }
            rejected("invalid_endpoint") { ZatcaClient.create(config, endpoint = "gateway.example") }
            rejected("insecure_endpoint") { ZatcaClient.create(config, endpoint = "http://gateway.example") }
            rejected("invalid_proxy") { ZatcaClient.create(config, proxy = "gateway.example:8080") }
            rejected("sandbox_only") { ZatcaClient.create(config, disableSandboxClearance = true) }
            fun named(setting: String, create: () -> ZatcaClient) {
                val message = assertFailsWith<IllegalArgumentException> { create() }.message!!
                assertTrue(message.startsWith("$setting must be "), message)
            }
            for (bad in listOf(0, -1, 4294967296L)) {
                named("maxResponseBytes") { ZatcaClient.create(config, maxResponseBytes = bad) }
            }
            for (bad in listOf(kotlin.time.Duration.ZERO, (-1).seconds, kotlin.time.Duration.INFINITE)) {
                named("timeout") { ZatcaClient.create(config, timeout = bad) }
                named("connectTimeout") { ZatcaClient.create(config, timeout = 30.seconds, connectTimeout = bad) }
            }
        }
    }

    @Test fun twoPhaseSigningForExternalKeys() {
        val root = File(System.getProperty("fatoora.fixtures"))
        val certDer = File(root, "credentials/certificate.der").readBytes()
        val keyDer = File(root, "credentials/private-key.der").readBytes()
        val xml = File(root, "cases/simplified-invoice/input.xml").readText()
        Certificate.fromDer(certDer).use { certificate ->
            certificate.toDer().use { assertContentEquals(certDer, it.toByteArray()) }
            Certificate.fromPem(certificate.toPem()).use { assertEquals(certificate.subject, it.subject) }
            assertEquals("399999999900003", certificate.vatNumber)
            assertEquals("1100", certificate.invoiceTypes)
            assertEquals("2029-01-09T09:19:30+00:00", certificate.notAfter)
            assertTrue(certificate.permitsStandardInvoices && certificate.permitsSimplifiedInvoices)
            assertFailsWith<InvalidInputException> { Certificate.fromDer(byteArrayOf(1, 2, 3)) }
            val token = File(root, "../certs/zatca_cert_b64.txt").readText().trim()
            val issued = listOf(
                ComplianceCsid.create(Environment.NonProduction, null, token, "secret").use { it.certificate() },
                ProductionCsid.create(Environment.NonProduction, null, token, "secret").use { it.certificate() },
                Certificate.fromBinarySecurityToken(token),
            )
            for (own in issued) own.use { assertEquals(certificate.toPem(), it.toPem()) }
            ProductionCsid.create(Environment.NonProduction, null, "opaque-token", "secret").use { opaque ->
                val error = assertFailsWith<InvalidInputException> { opaque.certificate() }
                assertTrue("invalid_base64" in error.detailsJson && "opaque-token" !in error.detailsJson)
            }
            // The key outlives its certificate. PKCS#8 for secp256k1 ends with the same point.
            Certificate.fromDer(certDer).use { it.publicKey() }.use { key ->
                val spki = key.toSpkiDer().use { it.toByteArray() }
                val point = key.toSec1().use { it.toByteArray() }
                assertContentEquals(keyDer.copyOfRange(keyDer.size - 65, keyDer.size), point)
                val readBack = listOf(
                    PublicKey.fromSpkiDer(spki), PublicKey.fromSpkiPem(key.toSpkiPem()), PublicKey.fromSec1(point),
                )
                for (own in readBack) own.use { assertContentEquals(spki, it.toSpkiDer().use { der -> der.toByteArray() }) }
            }
            Certificate.fromPem(File(root, "../certs/synthetic_p256.pem").readText()).use { p256 ->
                val error = assertFailsWith<InvalidInputException> { p256.publicKey() }
                assertTrue("unsupported_key" in error.detailsJson)
            }
            SigningKey.generate().use { other ->
                assertFailsWith<InvalidInputException> { InvoiceSigner.create(certificate, other) }
            }
            SigningKey.fromDer(keyDer).use { key -> InvoiceSigner.create(certificate, key).use { signer ->
                signer.certificate().use { own -> own.toDer().use { assertContentEquals(certDer, it.toByteArray()) } }
                // Deterministic ECDSA: the software signature stands in for an HSM.
                val software = FinalizedInvoice.fromXml(xml).use { signer.sign(it) }.use { it.qrCode to java.util.Base64.getDecoder().decode(it.signature) }
                Xml.beginSigning(xml, certificate).use { pending ->
                    val prehash = pending.prehash()
                    val expected = java.security.MessageDigest.getInstance("SHA-256").digest(java.util.Base64.getDecoder().decode(Xml.computeInvoiceHash(xml)))
                    assertContentEquals(expected, prehash)
                    // Two signings differ only in the time. The QR code has the hash, signature and key.
                    SignedInvoice.fromXml(pending.finishDer(software.second)).use { assertEquals(software.first, it.qrCode) }
                    assertFailsWith<InvalidInputException> { pending.finishDer(software.second) }
                    assertContentEquals(prehash, pending.prehash())
                }
                FinalizedInvoice.fromXml(xml).use { invoice ->
                    invoice.beginSigning(certificate).use { failed ->
                        assertFailsWith<InvalidInputException> { failed.finishRaw(ByteArray(10)) }
                    }
                    invoice.beginSigning(certificate).use { retry ->
                        retry.finishDer(software.second).use { assertEquals(software.first, it.qrCode) }
                    }
                }
                val properties = CsrProperties.fromStr(File(root, "../csr-configs/csr-config-example-EN.properties").readText())
                properties.use {
                    // PKCS#8 for secp256k1 ends with the 65-byte uncompressed public point.
                    PublicKey.fromSec1(keyDer.copyOfRange(keyDer.size - 65, keyDer.size)).use { publicKey ->
                        it.beginSigning(publicKey, Environment.Production).use { pending ->
                            assertEquals(32, pending.prehash().size)
                            assertFailsWith<InvalidInputException> { pending.finishDer(byteArrayOf(0x30)) }
                            assertFailsWith<InvalidInputException> { pending.finishDer(byteArrayOf(0x30)) }
                        }
                    }
                }
            } }
        }
    }

    @Test fun renewalSaysWhetherComplianceChecksComeFirst() {
        fun answer(disposition: String) =
            """{"requestID":88,"dispositionMessage":"$disposition","binarySecurityToken":"new-token","secret":"new-secret"}""".toByteArray()
        val properties = File(System.getProperty("fatoora.fixtures"), "../csr-configs/csr-config-example-EN.properties").readText()
        Config.create(Environment.NonProduction).use { config -> ZatcaClient.create(config).use { client ->
            val request = SigningKey.generate().use { key ->
                CsrProperties.fromStr(properties).use { it.build(key, Environment.NonProduction) }.use { csr ->
                    ProductionCsid.create(Environment.NonProduction, null, "token", "secret").use { current ->
                        client.prepareRenewCsid(current, csr, "123456")
                    }
                }
            }
            request.use {
                when (val outcome = it.decodeResponse(answered(428, answer("NOT_COMPLIANT")))) {
                    is RenewalOutcome.ComplianceRequired -> outcome.credentials.use { credentials ->
                        assertEquals("88", credentials.requestId)
                        assertFalse("new-" in outcome.toString())
                        client.prepareRequestProductionCsid(credentials).use { exchange ->
                            assertEquals("POST", exchange.method)
                            assertEquals(credentials.env, exchange.env)
                        }
                    }
                    is RenewalOutcome.Renewed -> error("HTTP 428 credentials need compliance checks")
                }
                val error = assertFailsWith<ParseException> { it.decodeResponse(answered(200, answer("NOT_COMPLIANT"))) }
                assertTrue("api_renewal_response" in error.detailsJson)
                assertFalse("new-" in error.detailsJson)
                val (credentials) = it.decodeResponse(answered(200, answer("ISSUED"))) as RenewalOutcome.Renewed
                credentials.use { renewed -> assertEquals("new-token", renewed.binarySecurityToken) }
            }
        } }
    }

    @Suppress("DEPRECATION")
    @Test fun storedAndComputedInvoiceHashesAgree() {
        val cases = File(System.getProperty("fatoora.fixtures"), "cases")
        for ((kind, id, hash) in listOf(
            Triple("standard", "INV-STD-1001", "XnojNFGYVaNWwqEh3NRN09p8Irx6n0H8ldi+A+XoRyg="),
            Triple("simplified", "INV-1", "aqY8frWKpauDQqXCsdne5hYwMQCo1DUUNKLfSAtT2mg="),
        )) {
            val xml = File(cases, "$kind-invoice/sdk-signed.xml").readText()
            assertEquals(hash, Xml.computeInvoiceHash(xml))
            SignedInvoice.fromXml(xml).use { signed ->
                assertEquals(hash, signed.invoiceHash)
                assertEquals(hash, signed.computeInvoiceHash())
                assertEquals(hash, signed.hash)
            }
            assertEquals(hash, Xml.hash(xml))
            // Signing does not change the hash.
            val unsigned = File(cases, "$kind-invoice/input.xml").readText()
            assertEquals(hash, Xml.computeInvoiceHash(unsigned))
            FinalizedInvoice.fromXml(unsigned).use { invoice ->
                assertEquals(Xml.computeInvoiceHash(invoice.xml), invoice.computeInvoiceHash())
                assertEquals(invoice.computeInvoiceHash(), invoice.hash)
            }
            // Computing does not verify the stored hash; reading the signed invoice does.
            val changed = xml.replace(id, "CHANGED")
            assertNotEquals(hash, Xml.computeInvoiceHash(changed))
            assertFailsWith<FatooraException> { SignedInvoice.fromXml(changed) }
        }
    }

    @Test fun clearedInvoicesAreMatchedWithTheSubmittedOne() {
        val root = File(System.getProperty("fatoora.fixtures"), "../clearance")
        val synthetic = File(root, "synthetic-200.json").readBytes()
        fun <T> cleared(status: Int, body: ByteArray, operation: InvoiceOperation = InvoiceOperation.Clearance, check: (ClearedInvoice) -> T) =
            SignedInvoice.fromXml(File(root, "submitted.xml").readText()).use { submitted ->
                ValidationResponse.decodeResponse(operation, answered(status, body)).use { response ->
                    response.matchClearedInvoice(submitted)?.use { cleared ->
                        assertEquals(response.clearedInvoiceXml, cleared.xml)
                        submitted.data().use { assertEquals(it.uuid, cleared.uuid) }
                        assertEquals(submitted.invoiceHash, cleared.invoiceHash)
                        assertNotEquals(submitted.qrCode, cleared.qrCode)
                        check(cleared)
                    }
                }
            }
        cleared(208, synthetic) { it.verifySignature() }
        cleared(208, synthetic) { stamped ->
            stamped.signerCertificate().use { signer ->
                val der = signer.toDer().use { it.toByteArray() }
                assertTrue(stamped.xml.contains(java.util.Base64.getEncoder().encodeToString(der)))
                val key = signer.publicKeySpkiDer().use { it.toByteArray() }
                assertEquals(0x30, key[0].toInt())
                // A P-256 key, like that of the simulation: bytes to compare, but no key to sign with.
                assertFailsWith<FatooraException> { signer.publicKey() }
            }
        }
        cleared(202, File(root, "sandbox-202.json").readBytes()) { stamped ->
            stamped.signerCertificate().use { signer ->
                val key = signer.publicKeySpkiDer().use { it.toByteArray() }
                val same = signer.publicKey().use { publicKey -> publicKey.toSpkiDer().use { it.toByteArray() } }
                assertContentEquals(same, key)
            }
        }
        cleared(202, File(root, "sandbox-202.json").readBytes()) {
            val error = assertFailsWith<ClearedInvoiceException> { it.verifySignature() }
            assertEquals(listOf("invalid_signature", null, null), listOf(error.reason, error.field, error.httpStatus))
        }
        val other = assertFailsWith<ClearedInvoiceException> { cleared(200, synthetic, InvoiceOperation.Compliance) {} }
        assertEquals("not_clearance", other.reason)
        assertTrue(other is ParseException && other.httpStatus == 200)
        assertNull(cleared(208, ByteArray(0)) { true })
        val unreadable = assertFailsWith<ClearedInvoiceException> { cleared(208, "{".toByteArray()) {} }
        assertEquals("unreadable_response", unreadable.reason)
        val differs = FatooraException.fromCode(3, "m", "{\"field\": \"seller\", \"type\":\"api_cleared_invoice\"}")
        assertEquals("seller", (differs as ClearedInvoiceException).field)
    }

    @Test fun standardInvoicesAreReportedOnlyAfterClearanceIsDisabled() {
        val root = File(System.getProperty("fatoora.fixtures"))
        val disabled = File(root, "../clearance/specification-303.json").readBytes()
        val reported = """{"validationResults":{"status":"PASS"},"reportingStatus":"REPORTED"}""".toByteArray()
        val sent = mutableListOf<Triple<String, String, String>>()
        var clearance = 303 to disabled
        var reporting = 200 to reported
        val server = com.sun.net.httpserver.HttpServer.create(java.net.InetSocketAddress("127.0.0.1", 0), 0)
        server.createContext("/") { exchange ->
            val path = exchange.requestURI.path
            val body = String(exchange.requestBody.readBytes())
            sent += Triple(path, exchange.requestHeaders.getFirst("Clearance-Status"), body)
            val (status, answer) = if ("clearance" in path) clearance else reporting
            exchange.responseHeaders.add("Connection", "close")
            exchange.sendResponseHeaders(status, if (answer.isEmpty()) -1 else answer.size.toLong())
            if (answer.isNotEmpty()) exchange.responseBody.write(answer)
            exchange.close()
        }
        server.start()
        val invoice = SignedInvoice.fromXml(File(root, "cases/standard-invoice/sdk-signed.xml").readText())
        val simplified = SignedInvoice.fromXml(File(root, "cases/simplified-invoice/sdk-signed.xml").readText())
        val credentials = ProductionCsid.create(Environment.NonProduction, null, "token", "secret")
        val config = Config.create(Environment.NonProduction)
        val client = ZatcaClient.create(config, endpoint = "http://127.0.0.1:${server.address.port}")
        try {
            fun submit(): ValidationResponse {
                sent.clear()
                return try {
                    client.clearStandardInvoice(invoice, credentials)
                } catch (error: ClearanceDisabledException) {
                    assertEquals(listOf(303, false, false), listOf(error.httpStatus, error.isTransient, error.isUnsent))
                    client.reportStandardInvoice(invoice, credentials)
                }
            }
            submit().use { response ->
                assertEquals(InvoiceOutcome.Accepted, response.outcome)
                assertNull(response.clearedInvoiceXml)
                val error = assertFailsWith<ClearedInvoiceException> { response.matchClearedInvoice(invoice) }
                assertEquals("not_clearance", error.reason)
            }
            assertEquals(listOf("/invoices/clearance/single" to "1", "/invoices/reporting/single" to "0"), sent.map { it.first to it.second })
            assertEquals(invoice.toSubmissionJson(), sent[0].third)
            assertEquals(sent[0].third, sent[1].third)
            runBlocking { client.reportStandardInvoiceAsync(invoice, credentials, "ar").use { assertEquals(200, it.httpStatus) } }

            // Each call has its own header. The setting for the sandbox only changes the clearance.
            sent.clear()
            ZatcaClient.create(config, endpoint = "http://127.0.0.1:${server.address.port}", disableSandboxClearance = true).use {
                it.reportSimplifiedInvoice(simplified, credentials).close()
                assertFailsWith<ClearanceDisabledException> { it.clearStandardInvoice(invoice, credentials) }
                it.reportStandardInvoice(invoice, credentials).close()
            }
            runBlocking { client.reportSimplifiedInvoiceAsync(simplified, credentials).close() }
            assertEquals(listOf("0", "0", "0", "0"), sent.map { it.second })

            // Reporting never leads to a third request.
            reporting = 303 to disabled
            assertEquals(ApiException::class, assertFailsWith<ApiException> { submit() }::class)
            assertEquals(2, sent.size)
            for (answer in listOf(303 to ByteArray(0), 303 to """{"message":"See other"}""".toByteArray(), 400 to disabled)) {
                clearance = answer
                val error = assertFailsWith<ApiException> { submit() }
                assertEquals(ApiException::class, error::class)
                assertEquals(answer.first, error.httpStatus)
                assertEquals(1, sent.size)
            }

            client.prepareReportStandardInvoice(invoice, credentials).use {
                assertEquals(InvoiceOperation.StandardReporting, it.operation)
                assertFailsWith<ApiException> { it.decodeResponse(answered(409, ByteArray(0))) }
            }
            val error = assertFailsWith<InvalidInputException> { client.prepareReportStandardInvoice(simplified, credentials) }
            assertTrue(error.isUnsent && "invoice_not_standard" in error.detailsJson)
        } finally {
            server.stop(0)
            listOf(client, config, credentials, simplified, invoice).forEach { it.close() }
        }
    }

    @Test fun submissionJsonRestoresTheExactInvoice() {
        val fixtures = File(System.getProperty("fatoora.fixtures"), "../submissions")
        val stored = File(fixtures, "simplified-invoice-0.8.0.json").readText()
        SignedInvoice.fromSubmissionJson(stored).use { invoice ->
            val json = invoice.toSubmissionJson()
            SignedInvoice.fromSubmissionJson(json).use { assertEquals(invoice.xml, it.xml) }
            SignedInvoice.fromXml(invoice.xml).use { assertEquals(json, it.toSubmissionJson()) }
            assertTrue(invoice.toXmlBase64() in stored && invoice.invoiceHash in stored)
            Config.create(Environment.NonProduction).use { config -> ZatcaClient.create(config).use { client ->
                ProductionCsid.create(Environment.NonProduction, null, "token", "secret").use { credentials ->
                    client.prepareReportSimplifiedInvoice(invoice, credentials).use { request ->
                        request.body().use { assertEquals(json, String(it.toByteArray())) }
                    }
                }
            } }
            val changed = stored.replace(invoice.invoiceHash, "other")
            val error = assertFailsWith<InvalidInputException> { SignedInvoice.fromSubmissionJson(changed) }
            assertTrue("\"invoice_hash_mismatch\"" in error.detailsJson)
        }
    }

    @Test fun storedResponsesDecodeWithoutTheRequest() {
        val reported = """{"operation":"Clearance","validationResults":{"status":"PASS"},"reportingStatus":"REPORTED"}""".toByteArray()
        for ((operation, status, body, outcome) in listOf(
            listOf(InvoiceOperation.Reporting, 200, reported, InvoiceOutcome.Accepted),
            listOf(InvoiceOperation.Clearance, 200, reported, InvoiceOutcome.Unknown),
            listOf(InvoiceOperation.Reporting, 409, ByteArray(0), InvoiceOutcome.Duplicate),
        )) {
            ValidationResponse.decodeResponse(operation as InvoiceOperation, answered(status as Int, body as ByteArray)).use {
                assertEquals(status, it.httpStatus)
                assertEquals(outcome, it.outcome)
            }
        }
        assertFailsWith<ApiException> { ValidationResponse.decodeResponse(InvoiceOperation.Clearance, answered(409, ByteArray(0))) }
        ZatcaHttpResponse.create(503, mapOf("Retry-After" to listOf("7")), ByteArray(0), isComplete = false).use { cut ->
            val error = assertFailsWith<ApiException> { ValidationResponse.decodeResponse(InvoiceOperation.Reporting, cut) }
            assertEquals(503 to java.time.Duration.ofSeconds(7), error.httpStatus to error.retryAfter)
        }
        ZatcaHttpResponse.create(208, emptyMap(), ByteArray(0), isComplete = false).use { cut ->
            assertNull(cut.exceededLimit)
            val error = assertFailsWith<NetworkException> { ValidationResponse.decodeResponse(InvoiceOperation.Clearance, cut) }
            assertTrue(error.isTransient)
        }
        // A stored answer keeps why it is incomplete: too large is another error than broken off.
        ZatcaHttpResponse.create(208, emptyMap(), ByteArray(0), exceededLimit = 16).use { tooLarge ->
            assertFalse(tooLarge.isComplete)
            assertEquals(16L, tooLarge.exceededLimit)
            ZatcaHttpResponse.create(tooLarge.status, emptyMap(), ByteArray(0), tooLarge.isComplete, tooLarge.exceededLimit).use { restored ->
                assertEquals(16L, restored.exceededLimit)
                for (stored in listOf(tooLarge, restored)) {
                    val error = assertFailsWith<NetworkException> { ValidationResponse.decodeResponse(InvoiceOperation.Clearance, stored) }
                    assertFalse(error.isTransient)
                    assertTrue(error.shouldResendToConfirm)
                }
            }
        }
        assertFailsWith<IllegalArgumentException> { ZatcaHttpResponse.create(208, emptyMap(), ByteArray(0), exceededLimit = -1) }
        assertFailsWith<ParseException> { ValidationResponse.decodeResponse(InvoiceOperation.Reporting, answered(200, ByteArray(0))) }

        fun answer(disposition: String) =
            """{"requestID":88,"dispositionMessage":"$disposition","binarySecurityToken":"new-token","secret":"new-secret"}""".toByteArray()
        val environment = Environment.Simulation
        ComplianceCsid.decodeResponse(environment, answered(200, answer("ISSUED"))).use { assertEquals(environment, it.env) }
        ProductionCsid.decodeResponse(environment, answered(200, answer("ISSUED"))).use { assertEquals(environment, it.env) }
        val (renewed) = RenewalOutcome.decodeResponse(environment, answered(200, answer("ISSUED"))) as RenewalOutcome.Renewed
        renewed.use { assertEquals(environment, it.env) }
        val (required) = RenewalOutcome.decodeResponse(environment, answered(428, answer("NOT_COMPLIANT"))) as RenewalOutcome.ComplianceRequired
        required.use { assertEquals("new-secret", it.secret) }
        assertFailsWith<ApiException> { ProductionCsid.decodeResponse(environment, answered(428, answer("NOT_COMPLIANT"))) }

        // A stored answer keeps its headers and what is missing. The whole body arrived here, and is not used.
        val slow = ZatcaHttpResponse.create(429, mapOf("Retry-After" to listOf("120")), ByteArray(0))
        val cut = ZatcaHttpResponse.create(200, emptyMap(), answer("ISSUED"), isComplete = false)
        for ((decode, transient) in listOf<Pair<(ZatcaHttpResponse) -> Any, Boolean>>(
            { response: ZatcaHttpResponse -> ComplianceCsid.decodeResponse(environment, response) } to false,
            { response: ZatcaHttpResponse -> ProductionCsid.decodeResponse(environment, response) } to true,
            { response: ZatcaHttpResponse -> RenewalOutcome.decodeResponse(environment, response) } to false,
        )) {
            val refused = assertFailsWith<ApiException> { decode(slow) }
            assertEquals(java.time.Duration.ofMinutes(2) to transient, refused.retryAfter to refused.isTransient)
            val lost = assertFailsWith<NetworkException> { decode(cut) }
            assertEquals(200 to transient, lost.httpStatus to lost.isTransient)
        }
        slow.close()
        cut.close()
        // A closed response is an error, not a crash.
        assertFailsWith<IllegalStateException> { RenewalOutcome.decodeResponse(environment, cut) }
    }

    @Test fun aSavedCsrAndKeyShowThatTheyBelongTogether() {
        val properties = File(System.getProperty("fatoora.fixtures")).resolve("../csr-configs/csr-config-example-EN.properties").readText()
        fun bytes(key: PublicKey) = key.use { it.toSpkiDer().use { der -> der.toByteArray() } }
        SigningKey.generate().use { key ->
            val request = CsrProperties.fromStr(properties).use { it.build(key, Environment.NonProduction) }
            val savedKey = SigningKey.fromPem(key.toPem())
            Csr.fromPem(request.toPem()).use { saved ->
                saved.verify()
                assertContentEquals(bytes(savedKey.publicKey()), bytes(saved.publicKey()))
                assertFalse(bytes(SigningKey.generate().publicKey()).contentEquals(bytes(saved.publicKey())))
            }
            // One changed letter of the organization: the request is read, and does not verify.
            val der = request.toDer().use { it.toByteArray() }
            val at = String(der, Charsets.ISO_8859_1).indexOf("Maximum")
            assertTrue(at > 0)
            der[at + 1] = 'i'.code.toByte()
            Csr.fromDer(der).use { changed ->
                assertContentEquals(bytes(key.publicKey()), bytes(changed.publicKey()))
                val error = assertFailsWith<InvalidInputException> { changed.verify() }
                assertTrue(error.detailsJson.contains("csr_signature"), error.detailsJson)
            }
            savedKey.close()
            request.close()
        }
    }

    @Test fun aLanguageIsUnderstoodOrRefused() {
        val properties = File(System.getProperty("fatoora.fixtures")).resolve("../csr-configs/csr-config-example-EN.properties").readText()
        val environment = Environment.NonProduction
        val saved = CsrProperties.fromStr(properties).use { it.build(SigningKey.generate(), environment) }.use { it.toPem() }
        assertFailsWith<InvalidInputException> { Csr.fromPem("no PEM") }
        Csr.fromPem(saved).use { csr ->
            assertEquals(saved, csr.toPem())
            ZatcaClient.create(Config.create(environment)).use { client ->
                val credentials = ProductionCsid.create(environment, null, "token", "secret")
                client.prepareRenewCsid(credentials, csr, "123456", "AR").use {
                    assertTrue(it.headersJson.contains("[\"accept-language\",\"ar\"]"))
                }
                val error = assertFailsWith<InvalidInputException> { client.prepareRenewCsid(credentials, csr, "123456", "fr") }
                assertTrue(error.isUnsent && error.detailsJson.contains("unsupported_language"))
            }
        }
    }

    @Test fun sdkHashSigningAndPreparedRequests() {
        val root = File(System.getProperty("fatoora.fixtures"))
        val xml = File(root, "cases/simplified-invoice/input.xml").readText()
        assertEquals("aqY8frWKpauDQqXCsdne5hYwMQCo1DUUNKLfSAtT2mg=", Xml.computeInvoiceHash(xml))
        InvoiceSigner.fromDer(File(root,"credentials/certificate.der").readBytes(), File(root,"credentials/private-key.der").readBytes()).use { signer ->
            val signed = signer.signXml(xml)
            // Issue 164: the caller gives the time, so two signings are the same.
            val at = java.time.OffsetDateTime.parse("2026-12-23T12:00:00+03:00")
            val fixed = signer.signXmlAt(xml, at)
            assertTrue(fixed.contains("2026-12-23T09:00:00"))
            assertEquals(fixed, signer.signXmlAt(xml, at.withOffsetSameInstant(java.time.ZoneOffset.UTC)))
            assertNotEquals(fixed, signer.signXmlAt(xml, at.plusSeconds(1)))
            signer.certificate().use { certificate ->
                FinalizedInvoice.fromXml(xml).use { invoice ->
                    val prehash = invoice.beginSigningAt(certificate, at).use { it.prehash() }
                    assertContentEquals(prehash, Xml.beginSigningAt(invoice.xml, certificate, at).use { it.prehash() })
                    signer.signAt(invoice, at).use { assertEquals("2026-12-23T09:00:00", it.signingTime) }
                }
            }
            // The invoice states whole seconds, but the certificate is checked at the exact time.
            assertEquals(fixed, signer.signXmlAt(xml, at.plusNanos(999_999_999)))
            val end = java.time.OffsetDateTime.parse("2029-01-09T09:19:30Z")
            signer.signXmlAt(xml, end)
            assertFailsWith<InvalidInputException> { signer.signXmlAt(xml, end.plusNanos(1)) }
            // The certificate is not valid then.
            assertFailsWith<FatooraException> { signer.signXmlAt(xml, java.time.OffsetDateTime.parse("1999-01-01T00:00:00Z")) }
            Config.create(Environment.NonProduction).use { config -> ZatcaClient.create(config).use { client ->
                assertEquals(Environment.NonProduction, config.env)
                val credentials = ProductionCsid.create(Environment.NonProduction, null, "token", "secret")
                val invoice = SignedInvoice.fromXml(signed)
                assertEquals(Xml.computeInvoiceHash(signed), invoice.computeInvoiceHash())
                assertTrue(invoice.zatcaKeySignature!!.isNotEmpty())
                val request = client.prepareReportSimplifiedInvoice(invoice, credentials)
                credentials.close(); invoice.close()
                request.use {
                    assertEquals("POST", it.method)
                    it.body().use { body -> assertTrue(String(body.toByteArray()).contains("invoiceHash")) }
                    it.decodeResponse(answered(200, """{"validationResults":{"status":"PASS"},"reportingStatus":"REPORTED"}""".toByteArray())).use { response ->
                        assertEquals(InvoiceOutcome.Accepted, response.outcome)
                        assertEquals(ReportingStatus.Reported, response.reportingStatus)
                        assertEquals("REPORTED", response.reportingStatusRaw)
                        assertNull(response.clearanceStatus)
                        assertNull(response.clearedInvoiceXml)
                        response.validationResults().use { results -> assertEquals(ValidationStatus.Pass, results.status) }
                        response.ensureAccepted()
                    }
                    assertFailsWith<FatooraException> { it.decodeResponse(answered(400, "bad response".toByteArray())) }
                    val cleared = { encoded: String ->
                        it.decodeResponse(answered(200, """{"validationResults":{},"clearedInvoice":"$encoded"}""".toByteArray()))
                    }
                    cleared("PEludm9pY2UvPg==").use { response -> assertEquals("<Invoice/>", response.clearedInvoiceXml) }
                    cleared("!!!").use { response ->
                        assertEquals(3, assertFailsWith<FatooraException> { response.clearedInvoiceXml }.code)
                    }
                }
            } }
        }
    }
}
