package com.fatoora;

import org.junit.Test;
import java.math.BigDecimal;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.Paths;
import java.time.OffsetDateTime;
import static org.junit.Assert.*;

public class JavaContractsTest {
    /** An answer that the application stored: its status and its whole body. */
    private static ZatcaHttpResponse answered(int status, byte[] body) {
        return ZatcaHttpResponse.create(status, java.util.Collections.emptyMap(), body);
    }

    @Test public void importedSignedHashMatchesXml() throws Exception {
        Path fixtures = Paths.get(System.getProperty("fatoora.fixtures"));
        for (String kind : new String[]{"standard", "simplified"}) {
            String xml = new String(Files.readAllBytes(fixtures.resolve("cases/" + kind + "-invoice/sdk-signed.xml")), StandardCharsets.UTF_8);
            try (SignedInvoice invoice = SignedInvoice.fromXml(xml)) {
                assertEquals(Xml.computeInvoiceHash(xml), invoice.computeInvoiceHash());
                assertEquals(Xml.computeInvoiceHash(xml), invoice.getInvoiceHash());
                try (SignedInvoice restored = SignedInvoice.fromSubmissionJson(invoice.toSubmissionJson())) {
                    assertEquals(xml, restored.getXml());
                }
            }
        }
    }

    @Test public void nullableHttpStatusIsJavaCallable() throws Exception {
        assertEquals(Integer.class, ValidationResponse.class.getMethod("getHttpStatus").getReturnType());
        Path fixtures = Paths.get(System.getProperty("fatoora.fixtures"));
        String xml = new String(Files.readAllBytes(fixtures.resolve("cases/simplified-invoice/input.xml")), StandardCharsets.UTF_8);
        try (InvoiceSigner signer = InvoiceSigner.fromDer(
                 Files.readAllBytes(fixtures.resolve("credentials/certificate.der")),
                 Files.readAllBytes(fixtures.resolve("credentials/private-key.der")));
             SignedInvoice invoice = SignedInvoice.fromXml(signer.signXml(xml));
             Config config = Config.create(Environment.NonProduction);
             ZatcaClient client = ZatcaClient.create(config);
             ProductionCsid credentials = ProductionCsid.create(Environment.NonProduction, null, "token", "secret");
             InvoiceRequest request = client.prepareReportSimplifiedInvoice(invoice, credentials);
             ValidationResponse response = request.decodeResponse(answered(200, "{\"validationResults\":{\"status\":\"PASS\"},\"reportingStatus\":\"REPORTED\"}".getBytes(StandardCharsets.UTF_8)))) {
            Integer status = response.getHttpStatus();
            assertEquals(Integer.valueOf(200), status);
            assertEquals(ReportingStatus.Reported, response.getReportingStatus());
            assertEquals("REPORTED", response.getReportingStatusRaw());
            assertEquals(InvoiceOutcome.Accepted, response.getOutcome());
        }
    }

    @Test public void chainPositionIsJavaCallable() throws Exception {
        try (ChainPosition first = ChainPosition.first();
             ChainPosition next = ChainPosition.after(java.math.BigInteger.ONE, "2F8o6QJsKIIA4rfVz8negGoDCr5FYgZh6A1rUAxIl5o=")) {
            assertEquals(java.math.BigInteger.ONE, first.getInvoiceCounter());
            assertEquals(java.math.BigInteger.valueOf(2), next.getInvoiceCounter());
            assertEquals("2F8o6QJsKIIA4rfVz8negGoDCr5FYgZh6A1rUAxIl5o=", next.getPreviousInvoiceHash());
        }
    }

    @Test public void validationForIssuanceIsJavaCallable() throws Exception {
        Path fixtures = Paths.get(System.getProperty("fatoora.fixtures"));
        // The sample with counter 0, as a device's first invoice.
        String unsigned = new String(Files.readAllBytes(fixtures.resolve("cases/simplified-invoice/input.xml")), StandardCharsets.UTF_8)
            .replaceFirst("<cbc:UUID>0</cbc:UUID>", "<cbc:UUID>1</cbc:UUID>");
        String xml;
        try (InvoiceSigner signer = InvoiceSigner.fromDer(
                Files.readAllBytes(fixtures.resolve("credentials/certificate.der")),
                Files.readAllBytes(fixtures.resolve("credentials/private-key.der")))) {
            xml = signer.signXml(unsigned);
        }
        try (SignedInvoice signed = SignedInvoice.fromXml(xml);
             ChainPosition first = ChainPosition.first();
             LocallyValidatedInvoice validated = signed.validateForIssuance(first);
             LocallyValidatedInvoice again = signed.validateForIssuance(first, OffsetDateTime.parse("2026-09-23T12:00+03:00"));
             SignedInvoice invoice = validated.invoice();
             IssuanceReport whole = again.report();
             ZatcaValidationReport report = whole.profileReport()) {
            assertEquals(xml, invoice.getXml());
            assertEquals(IssuanceOutcome.Passed, whole.getOutcome());
            assertTrue(report.isValid());
            java.util.List<ZatcaFindingData> warnings = again.getWarnings();
            assertFalse(warnings.isEmpty());
            for (ZatcaFindingData warning : warnings) assertEquals(Severity.Warning, warning.getSeverity());
            String hash = first.getPreviousInvoiceHash();
            OffsetDateTime time = OffsetDateTime.parse("2026-09-23T12:00+03:00");
            try (ZatcaValidationReport complete = Xml.validateZatca(xml, new ZatcaValidationOptions(hash));
                 ZatcaValidationReport dated = Xml.validateZatca(xml, new ZatcaValidationOptions(hash, time))) {
                assertTrue(complete.isValid() && dated.isValid());
                assertEquals(6, dated.getStages().size());
            }
            try (ChainPosition next = ChainPosition.afterInvoice(signed)) {
                signed.validateForIssuance(next).close();
                fail("The invoice has another chain position");
            } catch (IssuanceValidationException error) {
                assertEquals(IssuanceOutcome.Rejected, error.getReport().getOutcome());
                assertEquals("ICV_MISMATCH", error.getReport().getAdditionalFindings().get(0).getCode());
                assertTrue(error.getFindings().stream().anyMatch(finding -> finding.getCode().equals("ICV_MISMATCH")));
            }
        }
    }

    @Test public void renewalOutcomeIsJavaCallable() throws Exception {
        assertEquals(RenewalOutcome.class, RenewalRequest.class.getMethod("decodeResponse", ZatcaHttpResponse.class).getReturnType());
        try (ComplianceCsid compliance = ComplianceCsid.create(Environment.NonProduction, "88", "token", "secret")) {
            RenewalOutcome outcome = new RenewalOutcome.ComplianceRequired(compliance);
            assertFalse(outcome instanceof RenewalOutcome.Renewed);
            assertEquals("88", ((RenewalOutcome.ComplianceRequired) outcome).getCredentials().getRequestId());
        }
    }

    @Test public void storedResponsesAreJavaCallable() {
        byte[] body = "{\"validationResults\":{\"status\":\"PASS\"},\"reportingStatus\":\"REPORTED\"}".getBytes(StandardCharsets.UTF_8);
        try (ValidationResponse response = ValidationResponse.decodeResponse(InvoiceOperation.valueOf("Reporting"), answered(200, body))) {
            assertEquals(InvoiceOutcome.Accepted, response.getOutcome());
        }
        byte[] answer = ("{\"requestID\":88,\"dispositionMessage\":\"ISSUED\",\"binarySecurityToken\":\"token\","
            + "\"secret\":\"secret\"}").getBytes(StandardCharsets.UTF_8);
        RenewalOutcome outcome = RenewalOutcome.decodeResponse(Environment.Simulation, answered(200, answer));
        try (ProductionCsid credentials = ((RenewalOutcome.Renewed) outcome).getCredentials()) {
            assertEquals(Environment.Simulation, credentials.getEnv());
        }
    }

    @Test public void standardReportingIsJavaCallable() throws Exception {
        Path fixtures = Paths.get(System.getProperty("fatoora.fixtures"));
        byte[] disabled = Files.readAllBytes(fixtures.resolve("../clearance/specification-303.json"));
        String xml = new String(Files.readAllBytes(fixtures.resolve("cases/standard-invoice/sdk-signed.xml")), StandardCharsets.UTF_8);
        try (Config config = Config.create(Environment.NonProduction);
             ZatcaClient client = ZatcaClient.create(config);
             ProductionCsid credentials = ProductionCsid.create(Environment.NonProduction, null, "token", "secret");
             SignedInvoice invoice = SignedInvoice.fromXml(xml);
             InvoiceRequest report = client.prepareReportStandardInvoice(invoice, credentials)) {
            assertEquals(InvoiceOperation.StandardReporting, report.getOperation());
            assertThrows(ApiException.class, () -> report.decodeResponse(answered(303, disabled)));
        }
        ApiException error = assertThrows(ClearanceDisabledException.class,
            () -> ValidationResponse.decodeResponse(InvoiceOperation.Clearance, answered(303, disabled)));
        assertEquals(Integer.valueOf(303), error.getHttpStatus());
    }

    @Test public void clearedInvoicesAreJavaCallable() throws Exception {
        Path clearance = Paths.get(System.getProperty("fatoora.fixtures")).resolve("../clearance");
        String xml = new String(Files.readAllBytes(clearance.resolve("submitted.xml")), StandardCharsets.UTF_8);
        byte[] body = Files.readAllBytes(clearance.resolve("synthetic-200.json"));
        try (SignedInvoice submitted = SignedInvoice.fromXml(xml);
             ValidationResponse response = ValidationResponse.decodeResponse(InvoiceOperation.Clearance, answered(200, body));
             ClearedInvoice cleared = response.matchClearedInvoice(submitted)) {
            cleared.verifySignature();
            assertEquals(submitted.getInvoiceHash(), cleared.getInvoiceHash());
            assertEquals(response.getClearedInvoiceXml(), cleared.getXml());
        }
        // ZATCA can accept an invoice without returning it.
        try (SignedInvoice submitted = SignedInvoice.fromXml(xml);
             ValidationResponse response = ValidationResponse.decodeResponse(InvoiceOperation.Clearance, answered(208, new byte[0]));
             ClearedInvoice cleared = response.matchClearedInvoice(submitted)) {
            assertNull(cleared);
        }
    }

    @Test public void javaSignsWithAnExternalKey() throws Exception {
        Path fixtures = Paths.get(System.getProperty("fatoora.fixtures"));
        String xml = new String(Files.readAllBytes(fixtures.resolve("cases/simplified-invoice/input.xml")), StandardCharsets.UTF_8);
        byte[] certDer = Files.readAllBytes(fixtures.resolve("credentials/certificate.der"));
        byte[] keyDer = Files.readAllBytes(fixtures.resolve("credentials/private-key.der"));
        try (Certificate certificate = Certificate.fromDer(certDer);
             SigningKey key = SigningKey.fromDer(keyDer);
             InvoiceSigner signer = InvoiceSigner.create(certificate, key);
             FinalizedInvoice invoice = FinalizedInvoice.fromXml(xml);
             SignedInvoice software = signer.sign(invoice);
             PendingXmlSignature pending = Xml.beginSigning(xml, certificate)) {
            assertEquals("399999999900003", certificate.getVatNumber());
            assertTrue(certificate.getPermitsSimplifiedInvoices());
            assertEquals(32, pending.prehash().length);
            byte[] signature = java.util.Base64.getDecoder().decode(software.getSignature());
            // Two signings differ only in the time. The QR code has the hash, signature and key.
            try (SignedInvoice external = SignedInvoice.fromXml(pending.finishDer(signature))) {
                assertEquals(software.getQrCode(), external.getQrCode());
            }
            try {
                pending.finishDer(signature);
                fail("a finished signature is consumed");
            } catch (InvalidInputException expected) {
                assertTrue(expected.getMessage().contains("consumed"));
            }
        }
    }

    @Test public void javaSignsWithTheCertificateOfItsCredentials() throws Exception {
        Path fixtures = Paths.get(System.getProperty("fatoora.fixtures"));
        // ZATCA encodes the certificate in Base64 twice.
        java.util.Base64.Encoder encoder = java.util.Base64.getEncoder();
        String token = encoder.encodeToString(encoder.encode(Files.readAllBytes(fixtures.resolve("credentials/certificate.der"))));
        try (ProductionCsid credentials = ProductionCsid.create(Environment.NonProduction, null, token, "secret");
             SigningKey key = SigningKey.fromDer(Files.readAllBytes(fixtures.resolve("credentials/private-key.der")));
             Certificate certificate = credentials.certificate();
             PublicKey publicKey = certificate.publicKey();
             InvoiceSigner signer = InvoiceSigner.create(certificate, key)) {
            assertNotNull(signer);
            assertTrue(publicKey.toSpkiPem().startsWith("-----BEGIN PUBLIC KEY-----"));
            assertEquals("399999999900003", certificate.getVatNumber());
        }
    }

    @Test public void clientTimeoutIsAJavaDuration() {
        try (Config config = Config.create(Environment.NonProduction);
             ZatcaClient client = ZatcaClient.withTimeout(config, java.time.Duration.ofSeconds(30))) {
            assertNotNull(client);
            try { ZatcaClient.withTimeout(config, java.time.Duration.ZERO); fail("Expected IllegalArgumentException"); }
            catch (IllegalArgumentException e) { assertTrue(e.getMessage().contains("timeout")); }
        }
    }

    @Test public void clientSettingsUseTheBuilder() throws Exception {
        byte[] answer = "{\"requestID\":1,\"binarySecurityToken\":\"issued\",\"secret\":\"issued\"}".getBytes("UTF-8");
        com.sun.net.httpserver.HttpServer server = com.sun.net.httpserver.HttpServer.create(
            new java.net.InetSocketAddress("127.0.0.1", 0), 0);
        server.createContext("/zatca/production/csids", exchange -> {
            exchange.sendResponseHeaders(200, answer.length);
            exchange.getResponseBody().write(answer);
            exchange.close();
        });
        server.start();
        String address = "http://127.0.0.1:" + server.getAddress().getPort();
        try (Config config = Config.create(Environment.NonProduction);
             ComplianceCsid compliance = ComplianceCsid.create(Environment.NonProduction, "1", "token", "secret")) {
            ZatcaClientBuilder builder = ZatcaClientBuilder.create(config)
                .setTimeout(java.time.Duration.ofSeconds(20))
                .setConnectTimeout(java.time.Duration.ofSeconds(5))
                .setMaxResponseBytes(answer.length)
                .setEndpoint(address + "/zatca")
                .setProxy("http://proxy.invalid:3128")
                .disableProxy();
            try (ZatcaClient client = builder.build();
                 ProductionCsid issued = client.requestProductionCsid(compliance)) {
                assertEquals("issued", issued.getSecret());
                try (ProductionRequest request = client.prepareRequestProductionCsid(compliance);
                     ZatcaHttpResponse response = client.send(request);
                     Bytes body = response.body();
                     ProductionCsid decoded = request.decodeResponse(response)) {
                    assertEquals(200, response.getStatus());
                    assertTrue(response.isComplete());
                    assertNull(response.getRetryAfter());
                    assertArrayEquals(answer, body.toByteArray());
                    assertEquals("issued", decoded.getSecret());
                }
            }
            // The builder can be used again. The server is the proxy here.
            builder.setEndpoint("http://gateway.invalid/zatca").setProxy(address);
            try (ZatcaClient client = builder.build()) { client.requestProductionCsid(compliance).close(); }
        } finally {
            server.stop(0);
        }
    }

    @Test public void aStoredIncompleteResponseIsDecodedWithoutItsRequest() {
        byte[] accepted = "{\"validationResults\":{\"status\":\"PASS\"},\"clearanceStatus\":\"CLEARED\"}".getBytes(StandardCharsets.UTF_8);
        java.util.Map<String, java.util.List<String>> none = java.util.Collections.emptyMap();
        try (ZatcaHttpResponse stored = ZatcaHttpResponse.create(200, none, accepted);
             ValidationResponse response = ValidationResponse.decodeResponse(InvoiceOperation.Clearance, stored)) {
            assertEquals(InvoiceOutcome.Accepted, response.getOutcome());
        }
        // Not the whole answer, even if it looks like one.
        for (int status : new int[] {200, 208}) {
            try (ZatcaHttpResponse tooLarge = ZatcaHttpResponse.create(status, none, accepted, false, 16L)) {
                assertEquals(Long.valueOf(16), tooLarge.getExceededLimit());
                try { ValidationResponse.decodeResponse(InvoiceOperation.Clearance, tooLarge).close(); fail("Expected NetworkException"); }
                catch (NetworkException e) { assertFalse(e.isTransient()); }
            }
            try (ZatcaHttpResponse stored = ZatcaHttpResponse.create(status, none, accepted, false)) {
                assertFalse(stored.isComplete());
                assertNull(stored.getExceededLimit());
                try { ValidationResponse.decodeResponse(InvoiceOperation.Clearance, stored).close(); fail("Expected NetworkException"); }
                catch (NetworkException e) { assertEquals(Integer.valueOf(status), e.getHttpStatus()); assertTrue(e.shouldResendToConfirm()); }
            }
        }
    }

    @Test public void aResponseFromAnotherHttpClientKeepsItsHeaders() {
        // HttpURLConnection has the status line under the key null.
        java.util.Map<String, java.util.List<String>> headers = new java.util.HashMap<>();
        headers.put(null, java.util.Arrays.asList("HTTP/1.1 429 Too Many Requests"));
        headers.put("Retry-After", java.util.Arrays.asList("120"));
        headers.put("X-Request-Id", java.util.Arrays.asList("abc-1", "abc-2"));
        try (Config config = Config.create(Environment.NonProduction);
             ZatcaClient client = ZatcaClient.create(config);
             ComplianceCsid compliance = ComplianceCsid.create(Environment.NonProduction, "1", "token", "secret");
             ProductionRequest request = client.prepareRequestProductionCsid(compliance);
             ZatcaHttpResponse response = ZatcaHttpResponse.create(429, headers, new byte[0])) {
            assertEquals(429, response.getStatus());
            assertTrue(response.isComplete());
            assertEquals(java.time.Duration.ofSeconds(120), response.getRetryAfter());
            assertTrue(response.getHeadersJson().contains("abc-1") && response.getHeadersJson().contains("abc-2"));
            assertFalse(response.getHeadersJson().contains("HTTP/1.1"));
            try { request.decodeResponse(response).close(); fail("Expected ApiException"); }
            catch (ApiException e) { assertEquals(java.time.Duration.ofSeconds(120), e.getRetryAfter()); }
            // Code for 0.8 passes only these two, which do not say how long to wait.
            try { request.decode(429, new byte[0]).close(); fail("Expected ApiException"); }
            catch (ApiException e) { assertNull(e.getRetryAfter()); }
            headers.put("Broken\0", java.util.Arrays.asList("1"));
            try { ZatcaHttpResponse.create(200, headers, new byte[0]).close(); fail("Expected an error"); }
            catch (FatooraException expected) { }
            try { ZatcaHttpResponse.create(70000, headers, new byte[0]).close(); fail("Expected an error"); }
            catch (IllegalArgumentException expected) { }
        }
    }

    @Test public void aWrongInputOfARequestIsUnsent() {
        String properties = "csr.common.name=TST-886431145-399999999900003\n"
            + "csr.serial.number=1-TST|2-TST|3-ed22f1d8-e6a2-1118-9b58-d9a8f11e445f\n"
            + "csr.organization.identifier=399999999900003\ncsr.organization.unit.name=Riyadh Branch\n"
            + "csr.organization.name=Maximum Speed Tech Supply LTD\ncsr.country.name=SA\ncsr.invoice.type=1100\n"
            + "csr.location.address=RRRD2929\ncsr.industry.business.category=Supply activities\n";
        try (Config config = Config.create(Environment.NonProduction);
             SigningKey key = SigningKey.generate();
             CsrProperties request = CsrProperties.fromStr(properties);
             Csr csr = request.build(key, Environment.NonProduction);
             ZatcaClient client = ZatcaClientBuilder.create(config).setEndpoint("http://127.0.0.1:1").build()) {
            client.requestComplianceCsid(csr, "12\0003").close();
            fail("Expected InvalidInputException");
        } catch (InvalidInputException e) {
            assertTrue(e.isUnsent() && !e.isTransient());
            assertNull(e.getHttpStatus());
        }
    }

    @Test public void anUnclearAnswerSaysToSendTheInvoiceAgain() {
        byte[] unclear = "{\"validationResults\":{}}".getBytes(java.nio.charset.StandardCharsets.UTF_8);
        try (ValidationResponse response = ValidationResponse.decodeResponse(InvoiceOperation.Reporting, answered(200, unclear))) {
            assertTrue(response.shouldResendToConfirm());
            response.ensureAccepted();
            fail("Expected ApiException");
        } catch (ApiException e) {
            assertTrue(e.shouldResendToConfirm() && !e.isTransient());
            assertEquals(InvoiceOutcome.Unknown, e.getOutcome());
        }
        byte[] rejected = "{\"validationResults\":{\"status\":\"ERROR\"},\"reportingStatus\":\"NOT_REPORTED\"}".getBytes(java.nio.charset.StandardCharsets.UTF_8);
        try (ValidationResponse response = ValidationResponse.decodeResponse(InvoiceOperation.Reporting, answered(400, rejected))) {
            fail("Expected ApiException");
        } catch (ApiException e) {
            assertEquals(InvoiceOutcome.Rejected, e.getOutcome());
        }
    }

    @Test public void theBuilderRejectsUnusableSettings() {
        Config config = Config.create(Environment.Production);
        ZatcaClientBuilder builder = ZatcaClientBuilder.create(config);
        for (java.time.Duration bad : new java.time.Duration[] {java.time.Duration.ZERO, java.time.Duration.ofSeconds(-1)}) {
            try { builder.setTimeout(bad); fail("Expected IllegalArgumentException"); }
            catch (IllegalArgumentException expected) { }
            try { builder.setConnectTimeout(bad); fail("Expected IllegalArgumentException"); }
            catch (IllegalArgumentException e) { assertTrue(e.getMessage().startsWith("connectTimeout must be ")); }
        }
        for (long bad : new long[] {0, -1, 4294967296L}) {
            try { builder.setMaxResponseBytes(bad); fail("Expected IllegalArgumentException"); }
            catch (IllegalArgumentException e) { assertTrue(e.getMessage().startsWith("maxResponseBytes must be ")); }
        }
        builder.setEndpoint("http://gateway.example");
        try { builder.build(); fail("Expected InvalidInputException"); }
        catch (InvalidInputException e) { assertTrue(e.getDetailsJson().contains("insecure_endpoint")); }
        try { ZatcaClientBuilder.create(config).disableSandboxClearance().build(); fail("Expected InvalidInputException"); }
        catch (InvalidInputException e) { assertTrue(e.getDetailsJson().contains("sandbox_only")); }
        config.close();
        try { builder.build(); fail("Expected IllegalStateException"); }
        catch (IllegalStateException expected) { }
    }

    @Test public void javaUsesFactoriesOverloadsAndExceptions() {
        try (SigningKey key = SigningKey.generate();
             SigningKey restored = SigningKey.fromPem(key.toPem());
             Address address = Address.create("SA", "الرياض", "Street", "1234", "12345")) {
            assertEquals(key.toPem(), restored.toPem());
            assertEquals("الرياض", address.getCity());
            assertNull(address.getAdditionalStreet());
        }
        try { Address.create("XX", "a", "b", "1", "1"); fail("Expected InvalidInputException"); }
        catch (InvalidInputException e) {
            assertEquals(1, e.getCode());
            assertEquals(ErrorKind.InvalidInput, e.getKind());
            assertNull(e.getHttpStatus());
            assertNull(e.getRetryAfter());
            assertFalse(e.isTransient() || e.isUnsent());
            assertNotNull(e.getMessage());
        }
        try { Address.create("XX", "a", "b", "1", "1"); fail("Expected FatooraException"); }
        catch (FatooraException e) { assertTrue(e instanceof InvalidInputException); }
    }

    @Test public void issueTimesTakeAnOffsetDateTime() {
        try (InvoiceBuilder builder = InvoiceBuilder.create(InvoiceTypeKind.Tax, InvoiceSubType.Simplified)) {
            builder.setIssueDatetime(OffsetDateTime.now());
            builder.setIssueDatetime("2026-01-01T09:00:00Z");
            try { builder.setIssueDatetime("2026-01-01T09:00:00.5Z"); fail("The text form is strict"); }
            catch (FatooraException e) { assertNotNull(e.getMessage()); }
            try { builder.setIssueDatetime(OffsetDateTime.MAX); fail("The year has more than four digits"); }
            catch (InvalidInputException e) { assertNotNull(e.getMessage()); }
        }
    }

    @Test public void javaAddsTheItemsOfAListToAnotherInvoice() throws Exception {
        byte[] file = Files.readAllBytes(Paths.get(System.getProperty("fatoora.fixtures"), "cases/simplified-invoice/sdk-signed.xml"));
        try (SignedInvoice invoice = SignedInvoice.fromXml(new String(file, StandardCharsets.UTF_8));
             InvoiceData data = invoice.data();
             InvoiceBuilder builder = InvoiceBuilder.create(InvoiceTypeKind.CreditNote, InvoiceSubType.Simplified, "INV-1")) {
            assertFalse(data.getLineItems().isEmpty());
            for (InvoiceLineItemData item : data.getLineItems()) builder.addItem(item);
            for (PaymentMeansData means : data.getPaymentMeans()) builder.addPaymentMeans(means);
            for (OriginalInvoiceRefData reference : data.getBillingReferences()) builder.addBillingReference(reference);
        }
    }

    @Test public void javaSeesAmountsAndPropertyGetters() {
        try (InvoiceLineItem item = InvoiceLineItem.create("Item", new BigDecimal("2"), "PCE",
                 new BigDecimal("10.50"), new BigDecimal("15"), VatCategory.Standard);
             ZatcaValidationReport report = Xml.validateZatca("<wrong/>")) {
            BigDecimal total = item.getTotalAmount();
            assertEquals(0, new BigDecimal("21").compareTo(total));
            assertEquals(0, new BigDecimal("3.15").compareTo(item.getVatAmount()));
            assertEquals(0, new BigDecimal("24.15").compareTo(item.getGrossAmount()));
            assertTrue(item.hasVatRate());
            assertFalse(report.isValid());
            assertTrue(report.hasErrors());
            assertEquals(4, InvoiceFlag.Export.getBit());
            assertEquals("XSD_INVALID", report.getStages().get(0).getFindings().get(0).getCode());
        }
    }
}
