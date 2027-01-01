import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createServer } from 'node:http';
import { Readable } from 'node:stream';
import { runInNewContext } from 'node:vm';
import { gzipSync } from 'node:zlib';
import * as sdk from '../index.mjs';
import * as raw from '../raw.mjs';
import * as generated from '../generated/index.mjs';
import wasm from '../generated/diplomat-wasm.mjs';
import { integerBooleanMethods } from '../patch.mjs';
import { lists, optionalResults, properties } from '../members.mjs';
const loadFixture = (path) => readFileSync(new URL(`../../../fatoora-core/tests/fixtures/${path}`, import.meta.url), 'utf8');
const config = sdk.Config.create(sdk.Environment.NonProduction);
const ccsid = () => sdk.ComplianceCsid.create(sdk.Environment.NonProduction, '123', 'token', 'secret');
const pcsid = () => sdk.ProductionCsid.create(sdk.Environment.NonProduction, null, 'token', 'secret');
/** An answer that the application stored: its status and its whole body. */
const answered = (status, body) => new sdk.HttpResponse(status, {}, body);
const invoice = () => sdk.SignedInvoice.fromXml(loadFixture('sdk-parity/cases/simplified-invoice/sdk-signed.xml'));
const credentialsBody = { requestID: 123, binarySecurityToken: 'new-token', secret: 'new-secret' };
const validationBody = { validationResults: { status: 'PASS' }, reportingStatus: 'REPORTED' };
const json = (body, status = 200) => new Response(JSON.stringify(body), { status });
const code = (n) => (error) => error.constructor === sdk.FatooraError.fromCode(n, '').constructor && error.code === n
  && error.cause instanceof sdk.BindingError && error.cause.code() === n;

test('artifact imports only supported host functions and generates real keys', () => {
  const module = new WebAssembly.Module(readFileSync(new URL('../fatoora_ffi.wasm', import.meta.url)));
  assert.deepEqual(WebAssembly.Module.imports(module).map(i => `${i.module}.${i.name}`), ['env.fatoora_random_fill']);
  const key = sdk.SigningKey.generate();
  assert.match(key.toPem(), /BEGIN PRIVATE KEY/);
  assert.notEqual(key.toPem(), sdk.SigningKey.generate().toPem());
  assert.equal(sdk.SigningKey.fromPem(key.toPem()).toPem(), key.toPem());
});

test('new fails on every class without a public constructor and names its factory', () => {
  // The handwritten classes, and those of the root that replace a generated one.
  const constructible = new Set([sdk.ZatcaClient, sdk.HttpResponse]);
  // No method returns these: one only has static methods, one is the `cause` of an error, and
  // `LocallyValidatedInvoice.report()` gives the last as plain data.
  const messages = {
    Xml: /^Xml has only static methods$/, BindingError: /^BindingError has no public constructor$/,
    IssuanceReport: /^IssuanceReport has no public constructor$/,
  };
  const isClass = (value) => typeof value === 'function' && /^class\b/.test(Function.prototype.toString.call(value));
  const checked = new Set();
  const logged = [];
  const { error: consoleError } = console;
  console.error = (...args) => logged.push(args);
  try {
    for (const module of [sdk, raw, generated]) {
      for (const [name, value] of Object.entries(module)) {
        if (!isClass(value) || constructible.has(value)
          || value.prototype instanceof Error || typeof value.getAllEntries === 'function') continue;
        checked.add(name);
        for (const args of [[], ['<Invoice/>'], [Symbol('constructor'), 1, []]]) {
          assert.throws(() => new value(...args), (error) => {
            assert.equal(error.constructor, TypeError, name);
            if (messages[name]) return messages[name].test(error.message);
            const [, kind, methods] = error.message.match(
              new RegExp(`^${name} has no public constructor; (use|it is returned by) (.+)$`)) ?? [];
            assert.ok(methods, error.message);
            for (const text of methods.replace('several methods, such as ', '').split(/, or |, | or | and /)) {
              const instance = text.match(/^(\w+)\(\) on an? (\w+)$/);
              const [owner, method] = instance ? [instance[2], instance[1]] : text.replace(/\(\)$/, '').split('.');
              // The native HttpResponse is replaced by a class with a constructor.
              const target = owner === 'HttpResponse' ? generated[owner] : raw[owner];
              // Only a static method is written so that it can be called like that.
              const callable = kind === 'use' && !instance ? target : target.prototype;
              assert.equal(typeof callable[method], 'function', `${name}: ${text}`);
            }
            return true;
          });
        }
        assert.throws(() => new (class extends value {})(), TypeError, name);
      }
    }
  } finally {
    console.error = consoleError;
  }
  assert.deepEqual(logged, []);
  // Every generated class except the enums.
  const opaque = Object.keys(generated).filter((name) => typeof generated[name]?.getAllEntries !== 'function'
    && isClass(generated[name]));
  assert.deepEqual([...checked].sort(), opaque.sort());
  assert.throws(() => new sdk.SignedInvoice('<Invoice/>'), {
    message: 'SignedInvoice has no public constructor; use sign() on an InvoiceSigner, SignedInvoice.fromXml or SignedInvoice.fromSubmissionJson',
  });
  assert.throws(() => new sdk.Csr(), /; use build\(\) on a CsrProperties, Csr\.fromDer or Csr\.fromPem$/);
  assert.throws(() => new sdk.FinalizedInvoice(), /; use build\(\) on an InvoiceBuilder or FinalizedInvoice\.fromXml$/);
  // An item of a list names the list, not the deprecated method that takes an index.
  assert.throws(() => new raw.ValidationMessage(), /; it is returned by ValidationResults\.infos\(\), ValidationResults\.warnings\(\) and ValidationResults\.errors\(\)$/);
  const deprecated = [...readFileSync(new URL('../raw.d.mts', import.meta.url), 'utf8')
    .matchAll(/^export (?:declare )?class (\w+)|@deprecated[^]*?\*\/\s*(?:static )?(?:get )?(\w+)/gm)];
  let owner;
  const names = new Set();
  for (const [, type, method] of deprecated) type ? owner = type : names.add(`${owner}.${method}`);
  assert.ok(names.has('ZatcaStageReport.finding') && names.has('BytesList.get'), [...names].join());
  for (const name of checked) {
    let message;
    try { new (generated[name])(); } catch (error) { ({ message } = error); }
    for (const [text] of message.matchAll(/\w+\.\w+/g)) assert.ok(!names.has(text), message);
  }
  assert.throws(() => new sdk.Party('Acme'), /; it is returned by InvoiceData\.seller\(\) and InvoiceData\.buyer\(\)$/);
});

test('optional strings preserve absent, empty and Arabic across repeated calls', () => {
  for (let i = 0; i < 100; i++) {
    for (const value of [null, '', 'شارع إضافي']) {
      const address = sdk.Address.create('SAU', 'الرياض', 'شارع الملك', '1234', '12222', value, null, null);
      assert.equal(address.additionalStreet, value);
      assert.equal(address.city, 'الرياض');
    }
  }
  assert.throws(() => sdk.Address.create('SAU', 'bad\0city', 'street', '1234', '12222', null, null, null), code(1));
});

test('invoice counters never wrap at 64 bits', () => {
  const hash = invoice().invoiceHash;
  const max = 2n ** 64n - 1n;
  const b = sdk.InvoiceBuilder.create(sdk.InvoiceTypeKind.Tax, sdk.InvoiceSubType.Simplified, null, null, null, null);
  for (const counter of [-5n, -1n, max + 1n, 2n ** 64n + 7n, '-5']) {
    assert.throws(() => sdk.ChainPosition.after(counter, hash), RangeError);
    assert.throws(() => b.setInvoiceCounter(counter), RangeError);
  }
  for (const counter of [1, undefined]) {
    assert.throws(() => sdk.ChainPosition.after(counter, hash), TypeError);
    assert.throws(() => b.setInvoiceCounter(counter), TypeError);
  }
  for (const counter of [2n ** 63n - 1n, 2n ** 63n, max - 1n]) {
    assert.equal(sdk.ChainPosition.after(counter, hash).invoiceCounter, counter + 1n);
  }
  assert.throws(() => sdk.ChainPosition.after(max, hash), sdk.ValidationError); // No successor.

  b.setId('JS-1'); b.setUuid('js-uuid'); b.setIssueDatetime('2024-01-01T12:30:00Z'); b.setCurrency('SAR');
  b.setPreviousInvoiceHash(hash); b.setInvoiceCounter(max);
  b.addPaymentMeans(sdk.PaymentMeans.create('10', null));
  b.setSeller('Acme Inc', sdk.Address.create('SAU', 'Riyadh', 'King Fahd', '1234', '12222', null, null, null), '301121971500003', null, null);
  b.addLineItem('Item', '1', 'PCE', '1.00', '15', sdk.VatCategory.Standard);
  const built = b.build();
  assert.equal(built.data().invoiceCounter, max);
  assert.match(built.xml, /<cbc:UUID>18446744073709551615<\/cbc:UUID>/);
});

test('decimal values remain exact and consumed builders fail safely', () => {
  const b = sdk.InvoiceBuilder.create(sdk.InvoiceTypeKind.Tax, sdk.InvoiceSubType.Simplified, null, null, null, null);
  b.setId('JS-1'); b.setUuid('js-uuid'); b.setIssueDatetime('2024-01-01T12:30:00Z');
  b.setCurrency('SAR'); b.setPreviousInvoiceHash('hash'); b.setInvoiceCounter(0n); b.addPaymentMeans(sdk.PaymentMeans.create('10', null));
  const a = sdk.Address.create('SAU', 'Riyadh', 'King Fahd', '1234', '12222', null, null, null);
  b.setSeller('Acme Inc', a, '301121971500003', null, null);
  b.addLineItem('Item', '3', 'PCE', '0.3333', '15', sdk.VatCategory.Standard);
  const inv = b.build();
  assert.equal(inv.totals().taxInclusive, '1.15');
  assert.match(inv.xml, />0.3333<\/cbc:PriceAmount>/);
  assert.throws(() => b.build(), code(1));
});

test('an issue time is a Date or strict text', () => {
  const build = (value) => {
    const b = sdk.InvoiceBuilder.create(sdk.InvoiceTypeKind.Tax, sdk.InvoiceSubType.Simplified);
    b.setId('JS-1'); b.setUuid('js-uuid'); b.setCurrency('SAR'); b.setPreviousInvoiceHash('hash'); b.setInvoiceCounter(1n);
    b.addPaymentMeans(sdk.PaymentMeans.create('10'));
    b.setSeller('Acme Inc', sdk.Address.create('SAU', 'Riyadh', 'King Fahd', '1234', '12222'), '301121971500003');
    b.addLineItem('Item', '1', 'PCE', '1', '15', sdk.VatCategory.Standard);
    b.setIssueDatetime(value);
    return b.build().data();
  };
  const issued = (value) => build(value).issueDatetime;
  const stated = (value) => { const data = build(value); return `${data.issueDate} ${data.issueTime}`; };
  assert.equal(stated(new Date('2026-02-28T21:30:00Z')), '2026-03-01 00:30:00');
  assert.equal(stated('2026-03-01T00:30:00'), '2026-03-01 00:30:00');
  assert.equal(stated('2026-02-28T21:30:00Z'), '2026-02-28 21:30:00Z');
  assert.equal(issued(new Date('2026-01-01T01:30:59.999+03:00')), '2026-01-01T01:30:59+03:00');
  assert.equal(issued(runInNewContext('new Date(0)')), '1970-01-01T03:00:00+03:00');
  assert.equal(issued('2026-01-01T09:00:00Z'), '2026-01-01T09:00:00Z');
  for (const text of ['2026-01-01T09:00:00.500Z', '2026-01-01T09:00:00+02:00']) assert.throws(() => issued(text), sdk.FatooraError);
  // What an invoice gives back states the same date and time on another one.
  for (const text of ['2026-03-01T00:30:00', '2026-02-28T21:30:00Z']) assert.equal(stated(issued(text)), stated(text));
  assert.throws(() => issued(new Date(NaN)), RangeError);
  assert.throws(() => issued(new Date(8.64e15)), sdk.InvalidInputError);
  assert.equal('setIssueDatetimeRfc3339' in sdk.InvoiceBuilder.prototype, false);
});

test('an invoice issued after midnight in Riyadh is not in the future', (t) => {
  const now = new Date('2026-02-28T21:30:00Z');
  t.mock.timers.enable({ apis: ['Date'], now });
  const b = sdk.InvoiceBuilder.create(sdk.InvoiceTypeKind.Tax, sdk.InvoiceSubType.Simplified);
  b.setId('JS-1'); b.setUuid('8e6000cf-1a98-4174-b3e7-b5d5954bc10d'); b.setCurrency('SAR'); b.setPreviousInvoiceHash('hash'); b.setInvoiceCounter(1n);
  b.addPaymentMeans(sdk.PaymentMeans.create('10'));
  b.setSeller('Acme Inc', sdk.Address.create('SAU', 'Riyadh', 'King Fahd', '1234', '12222'), '301121971500003');
  b.addLineItem('Item', '1', 'PCE', '1', '15', sdk.VatCategory.Standard);
  b.setIssueDatetime(new Date());
  const { xml } = b.build();
  const future = (options) => sdk.Xml.validateZatca(xml, options).stages.some(({ findings }) => findings.some(({ code }) => code === 'BR-KSA-04'));
  for (const options of [undefined, null, {}, '{}', { evaluatedAt: now }, { evaluatedAt: now.toISOString() }]) assert.equal(future(options), false);
  assert.equal(future({ evaluatedAt: '2026-02-28T20:59:59Z' }), true);
});

test('every length and index has a list', () => {
  for (const [name, value] of Object.entries(raw)) {
    if (typeof value !== 'function' || !value.prototype) continue;
    const lengths = Object.getOwnPropertyNames(value.prototype).filter(member => member.endsWith('Len'));
    assert.ok(lengths.length === 0 || lists[name] !== undefined || name === 'BindingError', name);
    for (const length of lengths) if (name !== 'BindingError') assert.ok(Object.values(lists[name]).some(([source]) => source === length), `${name}.${length}`);
  }
  const report = raw.Xml.validateZatca('<wrong/>', '{"evaluated_at":"2025-01-01T00:00:00Z"}');
  assert.equal(report.stages().length, 6);
  assert.equal(report.stages()[0].findings()[0].code, 'XSD_INVALID');
  assert.deepEqual(report.stages()[0].evaluatedAssertions(), []);
});

test('validateForIssuance returns evidence or throws every finding', () => {
  const xml = loadFixture('issuance/first-invoice.xml');
  const signed = sdk.SignedInvoice.fromXml(xml);
  const first = sdk.ChainPosition.first();
  const evaluatedAt = '2026-09-23T12:00:00+03:00';
  const validated = signed.validateForIssuance(first, { evaluatedAt });
  assert.ok(validated instanceof sdk.LocallyValidatedInvoice);
  assert.equal(validated.invoice().xml, xml);
  const whole = validated.report();
  assert.deepEqual(Object.keys(whole), ['outcome', 'profileReport', 'additionalFindings']);
  assert.deepEqual([whole.outcome, whole.additionalFindings], ['Passed', []]);
  // One plain record to store.
  assert.equal(JSON.parse(JSON.stringify(whole)).outcome, sdk.IssuanceOutcome.Passed.value);
  const report = whole.profileReport;
  assert.deepEqual(report, sdk.Xml.validateZatca(xml, { previousInvoiceHash: first.previousInvoiceHash, evaluatedAt }));
  assert.ok(report.isValid);
  assert.equal(report.evaluatedAt, evaluatedAt);
  assert.ok(validated.warnings().length > 0);
  assert.deepEqual(validated.warnings(), report.stages.flatMap(stage => stage.findings));
  assert.equal('warningsLen' in validated || 'warning' in validated, false);

  // A `Date`, or the host clock: WASM has none.
  const date = new Date('2026-09-23T09:00:00Z');
  const evaluated = (...args) => Date.parse(signed.validateForIssuance(...args).report().profileReport.evaluatedAt);
  assert.equal(evaluated(first, { evaluatedAt: date }), date.getTime());
  for (const options of [undefined, null, {}, { evaluatedAt: null }]) {
    const now = evaluated(first, options);
    assert.ok(Math.abs(Date.now() - now) < 60_000);
  }

  assert.throws(() => signed.validateForIssuance(sdk.ChainPosition.afterInvoice(signed), { evaluatedAt }), e => {
    assert.ok(e instanceof sdk.IssuanceValidationError && e instanceof sdk.ValidationError);
    assert.deepEqual([e.name, e.kind, e.code], ['IssuanceValidationError', 'Validation', 2]);
    const errors = e.findings.filter(finding => finding.severity === 'Error');
    assert.deepEqual(errors.map(({ layer, code }) => `${layer} ${code}`),
      ['PreviousInvoiceHash PIH_MISMATCH', 'InvoiceCounter ICV_MISMATCH']);
    assert.equal(e.report.outcome, 'Rejected');
    assert.deepEqual(e.findings.slice(0, -1), e.report.profileReport.stages.flatMap(stage => stage.findings));
    assert.deepEqual(e.findings.slice(-1), e.report.additionalFindings);
    assert.equal(e.report.profileReport.isValid, false);
    assert.equal(e.details.report.outcome, 'rejected');
    assert.equal(e.details.type, 'issuance_validation');
    assert.deepEqual(e.details.findings.map(finding => finding.code), e.findings.map(finding => finding.code));
    const copy = new sdk.IssuanceValidationError('m', { findings: e.findings, report: e.report });
    assert.deepEqual([copy.code, copy.findings, copy.report], [2, e.findings, e.report]);
    return true;
  });
  assert.throws(() => signed.validateForIssuance(first, { evaluatedAt: 'today' }), sdk.InvalidInputError);
  assert.throws(() => signed.validateForIssuance(), TypeError);
  // Anything that is not options must not be checked against the current time instead.
  const foreign = runInNewContext('new Date("2026-09-23T09:00:00Z")');
  for (const time of [evaluatedAt, date, foreign, [evaluatedAt]]) {
    assert.throws(() => signed.validateForIssuance(first, time), /^TypeError: options must be an object/);
  }
  for (const time of [date, foreign, [evaluatedAt]]) assert.throws(() => sdk.Xml.validateZatca(xml, time), TypeError);
  assert.equal(evaluated(first, { evaluatedAt: foreign }), date.getTime());
  assert.equal(Date.parse(sdk.Xml.validateZatca(xml, { evaluatedAt: foreign }).evaluatedAt), date.getTime());
  // An invalid `Date` of any realm must not be taken for now.
  for (const invalid of [new Date(NaN), runInNewContext('new Date(NaN)')]) {
    assert.throws(() => sdk.Xml.validateZatca(xml, { evaluatedAt: invalid }), RangeError);
    assert.throws(() => signed.validateForIssuance(first, { evaluatedAt: invalid }), RangeError);
  }
  // `JSON.stringify` makes `null`, which stands for now, of the last two.
  for (const time of [date.getTime(), true, {}, NaN, { toJSON: () => null }]) {
    assert.throws(() => signed.validateForIssuance(first, { evaluatedAt: time }), /^TypeError: evaluatedAt must be a Date/);
    assert.throws(() => sdk.Xml.validateZatca(xml, { evaluatedAt: time }), /^TypeError: evaluatedAt must be a Date/);
  }
  for (const evaluatedAt of [null, undefined]) {
    assert.ok(Math.abs(Date.now() - Date.parse(sdk.Xml.validateZatca(xml, { evaluatedAt }).evaluatedAt)) < 60_000);
  }
  assert.throws(() => new sdk.LocallyValidatedInvoice(), TypeError);
  assert.throws(() => new sdk.LocallyValidatedInvoice(whole), /validateForIssuance/);
  // A valid profile is not a pass: the certificate of the sample expires in 2029.
  assert.throws(() => signed.validateForIssuance(first, { evaluatedAt: '2036-09-23T12:00:00+03:00' }), e => {
    assert.deepEqual([e.report.outcome, e.report.profileReport.isValid], ['Rejected', true]);
    assert.deepEqual(e.report.additionalFindings.map(finding => finding.code), ['CERTIFICATE_EXPIRED']);
    return true;
  });
});

test('a chain position holds the invoice counter and the previous hash', () => {
  const signed = sdk.SignedInvoice.fromXml(loadFixture('sdk-parity/cases/standard-invoice/sdk-signed.xml')); // Counter 7.
  const first = sdk.ChainPosition.first();
  assert.equal(first.invoiceCounter, 1n);
  assert.equal(first.previousInvoiceHash, signed.data().previousInvoiceHash);
  const next = sdk.ChainPosition.afterInvoice(signed);
  assert.equal(next.invoiceCounter, 8n);
  assert.equal(next.previousInvoiceHash, signed.invoiceHash);
  const stored = sdk.ChainPosition.after(7n, signed.invoiceHash);
  assert.equal(stored.invoiceCounter, next.invoiceCounter);

  const issues = (...expected) => e => {
    assert.ok(e instanceof sdk.ValidationError);
    assert.deepEqual(e.details.issues.map(issue => `${issue.field} ${issue.kind}`), expected);
    return true;
  };
  assert.throws(() => sdk.ChainPosition.after(0n, first.previousInvoiceHash),
    issues('invoice_counter out_of_range', 'previous_invoice_hash invalid_format'));
  assert.throws(() => sdk.ChainPosition.afterInvoice(invoice()), issues('invoice_counter out_of_range')); // Counter 0.
  assert.throws(() => signed.ensureChainPosition(first), issues('invoice_counter mismatch'));
  assert.throws(() => signed.ensureChainPosition(next), issues('invoice_counter mismatch', 'previous_invoice_hash mismatch'));

  const build = (counter) => {
    const b = sdk.InvoiceBuilder.create(sdk.InvoiceTypeKind.Tax, sdk.InvoiceSubType.Simplified, null, null, null, null);
    b.setId('JS-8'); b.setUuid('js-uuid'); b.setIssueDatetime('2024-01-01T12:30:00Z'); b.setCurrency('SAR');
    b.setSeller('Acme Inc', sdk.Address.create('SA', 'Riyadh', 'King Fahd', '1234', '12222', null, null, null), '301121971500003', null, null);
    b.addLineItem('Item', '1', 'PCE', '100', '15', sdk.VatCategory.Standard);
    b.setChainPosition(next);
    if (counter !== undefined) b.setInvoiceCounter(counter);
    return b.build();
  };
  build().ensureChainPosition(next);
  build(8n).ensureChainPosition(next);
  assert.throws(() => build(7n), issues('invoice_counter mismatch'));
});

test('an argument of the wrong class throws a TypeError', () => {
  const signed = sdk.SignedInvoice.fromXml(loadFixture('sdk-parity/cases/standard-invoice/sdk-signed.xml'));
  const finalized = invoice();
  const b = sdk.InvoiceBuilder.create(sdk.InvoiceTypeKind.Tax, sdk.InvoiceSubType.Simplified, null, null, null, null);
  for (const wrong of [undefined, null, {}, signed]) {
    const position = { name: 'TypeError', message: 'position is not a ChainPosition' };
    assert.throws(() => signed.ensureChainPosition(wrong), position);
    assert.throws(() => finalized.ensureChainPosition(wrong), position);
    assert.throws(() => b.setChainPosition(wrong), { name: 'TypeError', message: 'value is not a ChainPosition' });
    assert.throws(() => b.addPaymentMeans(wrong), { name: 'TypeError', message: 'value is not a PaymentMeans' });
  }
});

test('prepared request retains context after invoice consumption and WASM memory growth', () => {
  const inv = invoice();
  const request = raw.ZatcaClient.create(config).prepareReportSimplifiedInvoice(inv, pcsid(), 'ar');
  const bytes = request.body().toUint8Array();
  const original = JSON.parse(Buffer.from(bytes).toString());
  assert.match(inv.zatcaKeySignature, /^[A-Za-z0-9+/]+=*$/);
  inv.intoXml();
  assert.throws(() => inv.zatcaKeySignature, code(1));
  wasm.memory.grow(1);
  for (let i = 0; i < 20; i++) sdk.SigningKey.generate();
  assert.equal(JSON.parse(Buffer.from(request.body().toUint8Array()).toString()).invoiceHash, original.invoiceHash);
  const result = request.decodeResponse(answered(200, new TextEncoder().encode(JSON.stringify(validationBody))));
  assert.equal(result.httpStatus, 200);
  assert.equal(result.outcome.value, 'Accepted');
  assert.equal(result.reportingStatus, sdk.ReportingStatus.Reported);
  assert.equal(result.reportingStatusRaw, 'REPORTED');
  assert.equal(result.validationResults().status, sdk.ValidationStatus.Pass);
  assert.equal(result.clearanceStatus, null);
  assert.equal(result.clearanceStatusRaw, null);
  const unknown = request.decodeResponse(answered(200, Buffer.from(JSON.stringify({validationResults: {status: 'PARTIAL'}, reportingStatus: 'LATER'}))));
  assert.equal(unknown.reportingStatus, sdk.ReportingStatus.Unknown);
  assert.equal(unknown.reportingStatusRaw, 'LATER');
  assert.equal(unknown.validationResults().status, sdk.ValidationStatus.Unknown);
  const decode = (body) => request.decodeResponse(answered(200, Buffer.from(JSON.stringify({validationResults: {}, ...body}))));
  assert.equal(result.clearedInvoiceXml, null);
  assert.equal(decode({clearedInvoice: Buffer.from('<Invoice/>').toString('base64')}).clearedInvoiceXml, '<Invoice/>');
  assert.throws(() => decode({clearedInvoice: '!!!'}).clearedInvoiceXml, e => e instanceof sdk.ClearedInvoiceError && e.reason === 'invalid_base64');
});

test('fetch sees Rust headers and body; concurrent requests decode independently', async () => {
  const pending = [];
  const client = new sdk.ZatcaClient(config, { fetch: (url, init) => new Promise(resolve => pending.push({url, init, resolve})) });
  const a = client.reportSimplifiedInvoice(invoice(), pcsid(), 'ar');
  const b = client.requestProductionCsid(ccsid());
  assert.equal(pending.length, 2);
  const headers = new Headers(pending[0].init.headers);
  assert.equal(headers.get('accept-version'), 'V2');
  assert.equal(headers.get('accept-language'), 'ar');
  assert.equal(headers.get('authorization'), `Basic ${Buffer.from('token:secret').toString('base64')}`);
  assert.equal(pending[0].init.redirect, 'manual');
  assert.equal(JSON.parse(new TextDecoder().decode(pending[1].init.body)).compliance_request_id, '123');
  pending[1].resolve(json(credentialsBody));
  assert.equal((await b).binarySecurityToken, 'new-token');
  pending[0].resolve(json(validationBody));
  assert.equal((await a).httpStatus, 200);
});

test('all credential operations share Rust decoding; a renewal says what comes next', async () => {
  const csr = sdk.CsrProperties.fromStr(loadFixture('csr-configs/csr-config-example-EN.properties')).build(sdk.SigningKey.generate(), sdk.Environment.NonProduction);
  const calls = [];
  const client = new sdk.ZatcaClient(config, { fetch: async (url, init) => {
    calls.push({url, init});
    return init.method === 'PATCH' ? json(renewalBody, renewalStatus) : json(credentialsBody);
  }});
  const issued = { ...credentialsBody, dispositionMessage: 'ISSUED' };
  const provisional = { ...credentialsBody, dispositionMessage: 'NOT_COMPLIANT' };
  let renewalStatus = 428, renewalBody = provisional;
  assert.equal((await client.requestComplianceCsid(csr, '123456')).env, sdk.Environment.NonProduction);
  const required = await client.renewCsid(pcsid(), csr, '123456');
  assert.equal(required.kind, 'ComplianceRequired');
  assert.ok(required.credentials instanceof sdk.ComplianceCsid);
  assert.equal(required.credentials.requestId, '123');
  assert.equal((await client.requestProductionCsid(required.credentials)).binarySecurityToken, 'new-token');
  // Code written for 0.8 fails instead of storing `undefined`, and the outcome is not lost.
  assert.deepEqual(Object.keys(required), ['kind', 'credentials']);
  assert.throws(() => required.secret, e => e instanceof TypeError && e.outcome === required && !e.message.includes('new-secret'));
  await assert.rejects(client.reportSimplifiedInvoice(invoice(), required));
  renewalStatus = 200;
  // The status and the disposition must agree.
  await assert.rejects(client.renewCsid(pcsid(), csr, '123456'), e => e instanceof sdk.ParseError
    && e.details.type === 'api_renewal_response' && e.details.reason === 'unexpected_disposition' && e.details.http_status === 200
    && !JSON.stringify(e.details).includes('new-secret'));
  renewalBody = issued;
  const request = raw.ZatcaClient.create(config).prepareRenewCsid(pcsid(), csr, '123456', null);
  for (const renewed of [
    await client.renewCsid(pcsid(), csr, '123456'),
    await sdk.sendPrepared(request, { fetch: async () => json(issued) }),
  ]) {
    assert.equal(renewed.kind, 'Renewed');
    assert.ok(renewed.credentials instanceof sdk.ProductionCsid);
    assert.equal(renewed.credentials.secret, 'new-secret');
  }
  assert.equal(request.decodeResponse(answered(428, new TextEncoder().encode(JSON.stringify(provisional)))).kind, 'ComplianceRequired');
  assert.equal(new Headers(calls[0].init.headers).get('otp'), '123456');
  assert.equal(calls[1].init.method, 'PATCH');
});

test('a cleared invoice is matched with the submitted one', () => {
  const bytes = (value) => new TextEncoder().encode(value);
  const submitted = sdk.SignedInvoice.fromXml(loadFixture('clearance/submitted.xml'));
  const synthetic = loadFixture('clearance/synthetic-200.json');
  const decode = (body, status = 200, operation = sdk.InvoiceOperation.Clearance) =>
    sdk.ValidationResponse.decodeResponse(operation, answered(status, bytes(body)));
  for (const [status, body] of [[202, loadFixture('clearance/sandbox-202.json')], [208, synthetic]]) {
    const cleared = decode(body, status).matchClearedInvoice(submitted);
    assert.equal(cleared.xml, Buffer.from(JSON.parse(body).clearedInvoice, 'base64').toString());
    assert.equal(cleared.uuid, submitted.data().uuid);
    assert.equal(cleared.invoiceHash, submitted.invoiceHash);
    assert.notEqual(cleared.qrCode, submitted.qrCode);
    const signer = cleared.signerCertificate();
    assert(cleared.xml.includes(Buffer.from(signer.toDer().toUint8Array()).toString('base64')));
    const spki = signer.publicKeySpkiDer().toUint8Array();
    assert.equal(spki[0], 0x30);
    // A P-256 key, like that of the simulation: bytes to compare, but no key to sign with.
    if (body === synthetic) assert.throws(() => signer.publicKey(), e => e instanceof sdk.InvalidInputError);
    else assert.deepEqual(signer.publicKey().toSpkiDer().toUint8Array(), spki);
    if (body === synthetic) cleared.verifySignature();
    else assert.throws(() => cleared.verifySignature(), e => e instanceof sdk.ClearedInvoiceError && e.reason === 'invalid_signature' && e.httpStatus === null);
  }
  const problem = (reason, field = null) => (e) => {
    assert.ok(e instanceof sdk.ClearedInvoiceError && e instanceof sdk.ParseError);
    assert.deepEqual([e.name, e.kind, e.code, e.reason, e.field], ['ClearedInvoiceError', 'Parse', 3, reason, field]);
    return true;
  };
  const other = JSON.stringify({ ...JSON.parse(synthetic), clearedInvoice: null });
  assert.equal(decode(other, 208).matchClearedInvoice(submitted), null);
  // Cut off: the invoice may have been in it.
  const cut = decode(synthetic.trimEnd().slice(0, -1), 208);
  assert.equal(cut.outcome, sdk.InvoiceOutcome.Duplicate);
  assert.throws(() => cut.matchClearedInvoice(submitted), problem('unreadable_response'));
  assert.throws(() => cut.clearedInvoiceXml, problem('unreadable_response'));
  const malformed = JSON.stringify({ ...JSON.parse(synthetic), clearedInvoice: 'PEludm9pY2U+' });
  assert.throws(() => decode(malformed).matchClearedInvoice(submitted), problem('invalid_xml'));
  assert.throws(() => decode(synthetic, 200, sdk.InvoiceOperation.Reporting).matchClearedInvoice(submitted), problem('not_clearance'));
  assert.throws(() => decode(synthetic).matchClearedInvoice(invoice()), problem('field_mismatch', 'id'));
  assert.throws(() => decode(synthetic).matchClearedInvoice('<Invoice/>'), { name: 'TypeError', message: 'submitted is not a SignedInvoice' });
});

test('stored responses decode without the client, the invoice or the credentials', async () => {
  const bytes = (value) => new TextEncoder().encode(JSON.stringify(value));
  const { Reporting, Clearance, Compliance } = sdk.InvoiceOperation;
  // The status and the operation come from the caller, whatever the body says.
  const forged = bytes({ ...validationBody, http_status: 409, operation: 'Clearance' });
  const sent = new sdk.ZatcaClient(config, { fetch: async () => new Response(forged) });
  const live = await sent.reportSimplifiedInvoice(invoice(), pcsid());
  const stored = sdk.ValidationResponse.decodeResponse(Reporting, answered(200, forged));
  assert.equal(stored.httpStatus, 200);
  assert.equal(stored.outcome, live.outcome);
  assert.equal(stored.outcome, sdk.InvoiceOutcome.Accepted);
  // The name is enough to store the operation.
  const { value } = Reporting;
  assert.equal(value, 'Reporting');
  assert.equal(sdk.ValidationResponse.decodeResponse(sdk.InvoiceOperation[value], answered(409, new Uint8Array())).outcome, sdk.InvoiceOutcome.Duplicate);
  assert.throws(() => sdk.ValidationResponse.decodeResponse(Clearance, answered(409, new Uint8Array())), e => e instanceof sdk.ApiError && e.details.http_status === 409);
  assert.throws(() => sdk.ValidationResponse.decodeResponse(Compliance, answered(200, new Uint8Array())), sdk.ParseError);

  const env = sdk.Environment.Simulation;
  const issued = bytes({ ...credentialsBody, dispositionMessage: 'ISSUED' });
  for (const credentials of [
    sdk.ComplianceCsid.decodeResponse(env, answered(200, issued)),
    sdk.ProductionCsid.decodeResponse(env, answered(200, issued)),
    sdk.decodeRenewalResponse(env, answered(200, issued)).credentials,
  ]) {
    assert.equal(credentials.env, env);
    assert.equal(credentials.secret, 'new-secret');
  }
  const provisional = bytes({ ...credentialsBody, dispositionMessage: 'NOT_COMPLIANT' });
  assert.equal(sdk.decodeRenewalResponse(env, answered(428, provisional)).kind, 'ComplianceRequired');
  assert.throws(() => sdk.ProductionCsid.decodeResponse(env, answered(428, provisional)), (e) => e instanceof sdk.ApiError && !JSON.stringify(e.details).includes('new-secret'));
});

test('stored credentials keep the headers and what is missing', () => {
  const env = sdk.Environment.Simulation;
  const body = new TextEncoder().encode(JSON.stringify({ ...credentialsBody, dispositionMessage: 'ISSUED' }));
  const slow = new sdk.HttpResponse(429, { 'Retry-After': '120' }, new Uint8Array());
  // It looks like a whole answer, and the credentials in it are not used.
  const cut = new sdk.HttpResponse(200, {}, body, { isComplete: false });
  const tooLarge = new sdk.HttpResponse(200, {}, body, { exceededLimit: 16 });
  const lost = 'api_credentials_response_lost';
  for (const [decode, transient, types] of [
    [sdk.ComplianceCsid.decodeResponse, false, [lost, lost]],
    [sdk.ProductionCsid.decodeResponse, true, ['api_response_read', 'api_response_too_large']],
    [sdk.decodeRenewalResponse, false, [lost, lost]],
    [raw.RenewalOutcome.decodeResponse, false, [lost, lost]],
  ]) {
    assert.throws(() => decode(env, slow), (e) => e instanceof sdk.ApiError && e.retryAfterMs === 120_000 && e.isTransient === transient);
    assert.throws(() => decode(env, cut), (e) => e instanceof sdk.NetworkError && e.details.type === types[0] && e.isTransient === transient);
    assert.throws(() => decode(env, tooLarge), (e) => e instanceof sdk.NetworkError && e.details.type === types[1] && !e.isTransient);
    assert.throws(() => decode(env, { status: 200, body }), TypeError);
  }
});

test('an impossible status and other byte containers are errors, not other values', () => {
  const body = new TextEncoder().encode(JSON.stringify(validationBody));
  const { Reporting } = sdk.InvoiceOperation;
  const env = sdk.Environment.Simulation;
  const request = raw.ZatcaClient.create(config).prepareReportSimplifiedInvoice(invoice(), pcsid(), null);
  const decoders = [
    (status, bytes) => sdk.ValidationResponse.decodeResponse(Reporting, answered(status, bytes)),
    (status, bytes) => sdk.ComplianceCsid.decodeResponse(env, answered(status, bytes)),
    (status, bytes) => sdk.ProductionCsid.decodeResponse(env, answered(status, bytes)),
    (status, bytes) => sdk.decodeRenewalResponse(env, answered(status, bytes)),
    (status, bytes) => request.decode(status, bytes),
  ];
  for (const decode of decoders) {
    // As 16 bits these are 200 or 409.
    for (const status of [65736, -65336, 4294967496, 65945, 200.7, NaN]) assert.throws(() => decode(status, body), RangeError);
    for (const status of ['200', undefined, null]) assert.throws(() => decode(status, body), TypeError);
    for (const bytes of [body.buffer, new DataView(body.buffer), '{}', undefined, null]) assert.throws(() => decode(200, bytes), TypeError);
  }
  assert.throws(() => sdk.Certificate.fromDer(new ArrayBuffer(8)), TypeError);
  assert.equal(decoders[0](200, Buffer.from(body)).outcome, sdk.InvoiceOutcome.Accepted);
  assert.equal(request.decode(200, [...body]).outcome, sdk.InvoiceOutcome.Accepted);
  assert.throws(() => decoders[0](0, body), sdk.ParseError);
});

test('prepared requests name what to store with their response', () => {
  const client = raw.ZatcaClient.create(config);
  const standard = sdk.SignedInvoice.fromXml(loadFixture('sdk-parity/cases/standard-invoice/sdk-signed.xml'));
  const { Reporting, Clearance, Compliance } = sdk.InvoiceOperation;
  assert.equal(client.prepareReportSimplifiedInvoice(invoice(), pcsid(), null).operation, Reporting);
  assert.equal(client.prepareClearStandardInvoice(standard, pcsid(), null).operation, Clearance);
  assert.equal(client.prepareCheckInvoiceCompliance(invoice(), ccsid()).operation, Compliance);
  assert.equal(client.prepareRequestProductionCsid(ccsid()).env, sdk.Environment.NonProduction);
});

test('HTTP failures decode in Rust; network, body-read and cancellation failures stay transport errors', async () => {
  for (const status of [400, 401, 429, 500]) {
    const client = new sdk.ZatcaClient(config, { fetch: async () => json(validationBody, status) });
    await assert.rejects(client.reportSimplifiedInvoice(invoice(), pcsid()), (e) => {
      assert.ok(e instanceof sdk.FatooraError);
      assert.equal(e.details.http_status, status);
      assert.equal(e.details.transient, status >= 429);
      // An error status never has the outcome accepted, whatever its body says.
      assert.equal(e.outcome, status === 400 ? sdk.InvoiceOutcome.Unknown : null);
      assert.equal(JSON.parse(e.cause.detailsJson()).http_status, status); return true;
    });
  }
  // A rejection with HTTP 400 has the outcome of one with HTTP 200.
  const rejectedBody = { validationResults: { status: 'ERROR' }, reportingStatus: 'NOT_REPORTED' };
  for (const status of [200, 400]) {
    const client = new sdk.ZatcaClient(config, { fetch: async () => json(rejectedBody, status) });
    const outcome = await client.reportSimplifiedInvoice(invoice(), pcsid()).then(r => r.outcome, e => e.outcome);
    assert.equal(outcome, sdk.InvoiceOutcome.Rejected);
  }
  // A repeated invoice hash is a duplicate acceptance, not an error, even with an empty body.
  for (const body of ['', JSON.stringify({ reportingStatus: 'NOT_REPORTED' })]) {
    const duplicate = new sdk.ZatcaClient(config, { fetch: async () => new Response(body, { status: 409 }) });
    const response = await duplicate.reportSimplifiedInvoice(invoice(), pcsid());
    assert.equal(response.httpStatus, 409);
    assert.equal(response.outcome, sdk.InvoiceOutcome.Duplicate);
    response.ensureAccepted();
  }
  const offline = new sdk.ZatcaClient(config, { fetch: async () => { throw new TypeError('fetch failed'); } });
  await assert.rejects(offline.reportSimplifiedInvoice(invoice(), pcsid()), e => e instanceof sdk.NetworkError && e.details.transient === true);
  const malformed = new sdk.ZatcaClient(config, { fetch: async () => new Response('bad') });
  await assert.rejects(malformed.reportSimplifiedInvoice(invoice(), pcsid()), code(3));
  const broken = new sdk.ZatcaClient(config, { fetch: async () => ({ status: 200, arrayBuffer: async () => { throw new Error('read'); } }) });
  await assert.rejects(broken.requestProductionCsid(ccsid()), e => e instanceof sdk.NetworkError && e.code === 7 && e.kind === sdk.ErrorKind.Network
    && e.details.type === 'api_response_read' && e.details.http_status === 200 && e.details.transient === true && e.cause.message === 'read');
  const abort = new AbortController(); abort.abort();
  const cancelled = new sdk.ZatcaClient(config, { fetch: async (_url, {signal}) => { signal.throwIfAborted(); } });
  await assert.rejects(cancelled.requestProductionCsid(ccsid(), {signal: abort.signal}), e => e instanceof sdk.NetworkError && e.details.type === 'network' && e.details.transient === false && e.cause.name === 'AbortError');
  const expired = AbortSignal.timeout(1);
  await new Promise((resolve) => setTimeout(resolve, 20));
  await assert.rejects(cancelled.requestProductionCsid(ccsid(), {signal: expired}), e => e instanceof sdk.NetworkError && e.details.transient === true && e.cause.name === 'TimeoutError');
});

// A fetch that never answers. It ignores its signal unless `obey` is set.
const hang = (obey) => (_url, { signal }) => new Promise((_, reject) => {
  if (obey) signal.addEventListener('abort', () => reject(signal.reason), { once: true });
});
const activeTimers = () => process.getActiveResourcesInfo().filter((name) => name === 'Timeout').length;

test('a request that takes too long is the transient error of AbortSignal.timeout', async () => {
  assert.equal(raw.ZatcaClient.create(config).timeoutMs, 60_000); // The default of sendPrepared.
  const request = () => raw.ZatcaClient.create(config).prepareRequestProductionCsid(ccsid());
  const describe = (promise) => promise.then(() => assert.fail('no timeout'), (e) => {
    assert.ok(e instanceof sdk.NetworkError);
    return { message: e.message, details: e.details, cause: e.cause.name, text: e.cause.message };
  });
  const timers = activeTimers();
  for (const obey of [true, false]) {
    const fetch = hang(obey);
    const expected = await describe(new sdk.ZatcaClient(config, { fetch }).requestProductionCsid(ccsid(), { signal: AbortSignal.timeout(5) }));
    assert.equal(expected.cause, 'TimeoutError');
    assert.equal(expected.details.transient, true);
    assert.deepEqual(await describe(new sdk.ZatcaClient(config, { fetch, timeoutMs: 5 }).requestProductionCsid(ccsid())), expected);
    assert.deepEqual(await describe(sdk.sendPrepared(request(), { fetch, timeoutMs: 5 })), expected);
  }
  // A controller instead of its signal.
  await assert.rejects(sdk.sendPrepared(request(), { fetch: hang(true), signal: new AbortController() }), TypeError);
  assert.equal(activeTimers(), timers);
});

test('the timeout includes the body and closes it', async () => {
  let closed = 0;
  const web = () => new ReadableStream({ start(c) { c.enqueue(new Uint8Array(1)); }, cancel() { closed += 1; } });
  const node = () => new Readable({ read() {}, destroy(error, done) { closed += 1; done(error); } });
  for (const body of [web, node]) {
    const fetch = async () => ({ status: 200, headers: new Headers(), body: body() });
    await assert.rejects(new sdk.ZatcaClient(config, { fetch, timeoutMs: 5 }).requestProductionCsid(ccsid()), (e) => {
      assert.ok(e instanceof sdk.NetworkError);
      assert.equal(e.cause.name, 'TimeoutError');
      assert.deepEqual(e.details, { type: 'api_response_read', http_status: 200, transient: true, unsent: false, resend_to_confirm: true, message: e.cause.message });
      return true;
    });
  }
  assert.equal(closed, 2);
  // The same with the real fetch: the headers arrive, the body does not.
  const server = createServer((_, response) => { response.writeHead(200, { 'content-length': 100 }); response.write('{'); });
  await new Promise((resolve) => server.listen(0, '127.0.0.1', resolve));
  try {
    const endpoint = `http://127.0.0.1:${server.address().port}`;
    await assert.rejects(new sdk.ZatcaClient(config, { endpoint, timeoutMs: 200 }).requestProductionCsid(ccsid()),
      (e) => e.details.type === 'api_response_read' && e.details.transient === true && e.cause.name === 'TimeoutError');
  } finally {
    server.closeAllConnections();
    server.close();
  }
});

test('the timeout and a signal work together', async () => {
  const controller = new AbortController();
  const listeners = { added: 0, removed: 0 };
  for (const [method, count] of [['addEventListener', 'added'], ['removeEventListener', 'removed']]) {
    const original = controller.signal[method];
    controller.signal[method] = function (...args) { listeners[count] += 1; return original.apply(this, args); };
  }
  const { signal } = controller;
  const timers = activeTimers();
  const answers = new sdk.ZatcaClient(config, { fetch: async () => json(credentialsBody) });
  assert.equal((await answers.requestProductionCsid(ccsid(), { signal })).secret, 'new-secret');
  assert.deepEqual(listeners, { added: 1, removed: 1 });
  assert.equal(activeTimers(), timers); // Not even the one of the default timeout.

  const slow = new sdk.ZatcaClient(config, { fetch: hang(false) });
  const pending = slow.requestProductionCsid(ccsid(), { signal });
  controller.abort();
  await assert.rejects(pending, (e) => e.details.transient === false && e.cause === signal.reason);
  assert.equal(activeTimers(), timers);
  // Nothing is sent once the signal has aborted, also by a fetch that ignores it.
  const never = new sdk.ZatcaClient(config, { fetch: () => assert.fail('sent') });
  await assert.rejects(never.requestProductionCsid(ccsid(), { signal }), (e) => e.cause === signal.reason);
  const short = new sdk.ZatcaClient(config, { fetch: hang(true), timeoutMs: 5 });
  await assert.rejects(short.requestProductionCsid(ccsid(), { signal: new AbortController().signal }),
    (e) => e.details.transient === true && e.cause.name === 'TimeoutError');
  for (const timeoutMs of [0, -1, 1.5, Infinity, 2 ** 31, '1', null]) {
    assert.throws(() => new sdk.ZatcaClient(config, { timeoutMs }), RangeError);
    await assert.rejects(sdk.sendPrepared(raw.ZatcaClient.create(config).prepareRequestProductionCsid(ccsid()), { timeoutMs }), RangeError);
  }
});

test('the endpoint replaces the address of the environment', async () => {
  const seen = [];
  const fetch = async (url) => { seen.push(url); return json(credentialsBody); };
  await new sdk.ZatcaClient(config, { fetch, endpoint: 'http://mock:8080/zatca' }).requestProductionCsid(ccsid());
  assert.deepEqual(seen, ['http://mock:8080/zatca/production/csids']);
  const production = sdk.Config.create(sdk.Environment.Production);
  for (const [chosen, endpoint, reason] of [
    [config, 'mock:8080', 'invalid_endpoint'], [config, 'https://user:hidden@mock', 'invalid_endpoint'],
    [production, 'http://mock:8080', 'insecure_endpoint'],
  ]) {
    assert.throws(() => new sdk.ZatcaClient(chosen, { endpoint }), (e) => {
      assert.ok(e instanceof sdk.InvalidInputError);
      assert.deepEqual(e.details, { type: 'client_config', reason, transient: false, unsent: true, resend_to_confirm: false });
      return !e.message.includes('hidden');
    });
  }
  assert.throws(() => new sdk.ZatcaClient(config, { endpoint: null }), TypeError);
  new sdk.ZatcaClient(production, { endpoint: 'https://gateway.example' });
});

test('responses are read up to the limit', async () => {
  assert.equal(raw.ZatcaClient.create(config).maxResponseBytes, 16 * 1024 * 1024); // The default of sendPrepared.
  const text = JSON.stringify(credentialsBody);
  const size = new TextEncoder().encode(text).length;
  const request = () => raw.ZatcaClient.create(config).prepareRequestProductionCsid(ccsid());
  const send = (response, maxResponseBytes) => Promise.all([
    new sdk.ZatcaClient(config, { fetch: async () => response(), maxResponseBytes }).requestProductionCsid(ccsid()),
    sdk.sendPrepared(request(), { fetch: async () => response(), maxResponseBytes }),
  ]);
  let cancelled = 0;
  const endless = () => new Response(new ReadableStream({
    pull(controller) { controller.enqueue(new Uint8Array(1024)); }, cancel() { cancelled += 1; },
  }));
  const unstreamed = () => ({ status: 200, arrayBuffer: async () => new TextEncoder().encode(text).buffer });
  for (const response of [() => new Response(text), unstreamed]) {
    for (const credentials of await send(response, size)) assert.equal(credentials.secret, 'new-secret');
  }
  for (const [response, limit, status] of [
    [() => new Response(text), size - 1, 200], [unstreamed, size - 1, 200], [endless, 5000, 200],
  ]) {
    await assert.rejects(send(response, limit), (e) => {
      assert.ok(e instanceof sdk.NetworkError);
      assert.deepEqual(e.details, { type: 'api_response_too_large', http_status: status, limit, transient: false, unsent: false, resend_to_confirm: true });
      return true;
    });
  }
  await new Promise(setImmediate);
  assert.equal(cancelled, 2);
  for (const maxResponseBytes of [0, -1, 1.5, 2 ** 32, '1']) {
    assert.throws(() => new sdk.ZatcaClient(config, { maxResponseBytes }), RangeError);
    await assert.rejects(sdk.sendPrepared(request(), { maxResponseBytes }), RangeError);
  }
});

test('a custom fetch without web streams has the same limit', async () => {
  const send = (response) => new sdk.ZatcaClient(config, { fetch: async () => response, maxResponseBytes: 1000 }).requestProductionCsid(ccsid());
  const tooLarge = (e) => {
    assert.deepEqual(e.details, { type: 'api_response_too_large', http_status: 200, limit: 1000, transient: false, unsent: false, resend_to_confirm: true });
    return true;
  };
  let produced = 0;
  const node = Readable.from((function* () { for (;;) { produced += 100; yield Buffer.alloc(100); } })());
  const arrayBuffer = () => assert.fail('the whole body was read');
  await assert.rejects(send({ status: 200, headers: new Headers(), body: node, arrayBuffer }), tooLarge);
  assert.ok(node.destroyed);
  assert.ok(produced < 10_000, `${produced} bytes were produced`);
  for (const body of [{}, null]) {
    await assert.rejects(send({ status: 200, headers: new Headers({ 'content-length': '5000' }), body, arrayBuffer }), tooLarge);
  }
  const text = Buffer.from(JSON.stringify(credentialsBody));
  const body = Readable.from([text.subarray(0, 10), text.subarray(10)]);
  assert.equal((await send({ status: 200, headers: new Headers(), body, arrayBuffer })).secret, 'new-secret');
  const broken = Readable.from((function* () { yield text; throw new Error('cut off'); })());
  await assert.rejects(send({ status: 200, headers: new Headers(), body: broken, arrayBuffer }), (e) => e.details.type === 'api_response_read');
});

test('the limit counts a compressed body after it is opened', async () => {
  const text = JSON.stringify(credentialsBody);
  // Without compression, gzip only adds its header, so more bytes arrive than are read.
  const compressed = gzipSync(text, { level: 0 });
  assert.ok(compressed.length > text.length);
  const headers = { 'content-encoding': 'gzip', 'content-length': compressed.length };
  const server = createServer((_, response) => response.writeHead(200, headers).end(compressed));
  await new Promise((resolve) => server.listen(0, '127.0.0.1', resolve));
  try {
    const endpoint = `http://127.0.0.1:${server.address().port}`;
    const send = (maxResponseBytes) => new sdk.ZatcaClient(config, { endpoint, maxResponseBytes }).requestProductionCsid(ccsid());
    assert.equal((await send(text.length)).secret, 'new-secret');
    await assert.rejects(send(text.length - 1), (e) => e.details.type === 'api_response_too_large');
  } finally {
    server.closeAllConnections();
    server.close();
  }
  const unstreamed = { status: 200, headers: new Headers(headers), arrayBuffer: async () => new TextEncoder().encode(text).buffer };
  const client = new sdk.ZatcaClient(config, { fetch: async () => unstreamed, maxResponseBytes: text.length });
  assert.equal((await client.requestProductionCsid(ccsid())).secret, 'new-secret');
});

test('an oversized credential error is decoded from its status', async () => {
  const client = (status) => new sdk.ZatcaClient(config, {
    fetch: async () => new Response(new Uint8Array(5000), { status }), maxResponseBytes: 1000,
  });
  const csr = sdk.CsrProperties.fromStr(loadFixture('csr-configs/csr-config-example-EN.properties'))
    .build(sdk.SigningKey.generate(), sdk.Environment.NonProduction);
  await assert.rejects(client(401).renewCsid(pcsid(), csr, '123345'), sdk.UnauthorizedError);
  await assert.rejects(client(401).requestProductionCsid(ccsid()), sdk.UnauthorizedError);
  for (const [status, send] of [
    [200, (c) => c.requestProductionCsid(ccsid())],
    [428, (c) => c.renewCsid(pcsid(), csr, '123345')],
    [400, (c) => c.reportSimplifiedInvoice(invoice(), pcsid())],
  ]) {
    await assert.rejects(send(client(status)), (e) => {
      // A renewal has an OTP, which ZATCA takes once: the same request cannot be sent again.
      const expected = status === 428
        ? { type: 'api_credentials_response_lost', http_status: 428, message: 'the response is larger than 1000 bytes', transient: false, unsent: false, resend_to_confirm: false }
        : { type: 'api_response_too_large', http_status: status, limit: 1000, transient: false, unsent: false, resend_to_confirm: status === 200 };
      assert.deepEqual(e.details, expected);
      return true;
    });
  }
  // No answer, or one that breaks off, to a request with an OTP.
  const failed = new sdk.ZatcaClient(config, { fetch: async () => { throw new TypeError('fetch failed'); } });
  const cut = new sdk.ZatcaClient(config, { fetch: async () => new Response(new ReadableStream({ start(c) { c.error(new Error('broken')); } }), { status: 200 }) });
  for (const send of [(c) => c.requestComplianceCsid(csr, '123345'), (c) => c.renewCsid(pcsid(), csr, '123345')]) {
    await assert.rejects(send(failed), (e) => {
      assert.ok(e instanceof sdk.NetworkError && e.cause.message === 'fetch failed');
      assert.deepEqual(e.details, { type: 'api_credentials_response_lost', http_status: null, message: 'fetch failed', transient: false, unsent: false, resend_to_confirm: false });
      assert.deepEqual([e.httpStatus, e.isTransient, e.isUnsent, e.shouldResendToConfirm], [null, false, false, false]);
      return true;
    });
    await assert.rejects(send(cut), (e) => {
      assert.ok(e instanceof sdk.NetworkError && e.cause.message === 'broken');
      assert.deepEqual(e.details, { type: 'api_credentials_response_lost', http_status: 200, message: 'broken', transient: false, unsent: false, resend_to_confirm: false });
      return true;
    });
  }
  // Nor is a complete error answer a reason to use the OTP again.
  for (const status of [429, 503]) {
    const refused = new sdk.ZatcaClient(config, { fetch: async () => new Response('later', { status, headers: { 'Retry-After': '9' } }) });
    const asked = (e) => [e.constructor, e.httpStatus, e.retryAfterMs, e.isTransient, e.shouldResendToConfirm];
    for (const send of [(c) => c.requestComplianceCsid(csr, '123345'), (c) => c.renewCsid(pcsid(), csr, '123345')]) {
      await assert.rejects(send(refused), (e) => { assert.deepEqual(asked(e), [sdk.ApiError, status, 9000, false, false]); return true; });
    }
    await assert.rejects(refused.requestProductionCsid(ccsid()), (e) => e.httpStatus === status && e.isTransient);
  }
  // The exchange for production credentials has no OTP.
  await assert.rejects(failed.requestProductionCsid(ccsid()), (e) => e.details.type === 'network' && e.shouldResendToConfirm);
  await assert.rejects(cut.requestProductionCsid(ccsid()), (e) => e.details.type === 'api_response_read' && e.shouldResendToConfirm);
  // A request that was stopped before it left still has its OTP.
  const stopped = new AbortController(); stopped.abort();
  await assert.rejects(failed.requestComplianceCsid(csr, '123345', { signal: stopped.signal }), (e) => e.details.type === 'network' && e.isUnsent);
  // The body breaks off: a refusal stays one.
  for (const [status, resend] of [[200, true], [400, false]]) {
    const body = () => new ReadableStream({ start(c) { c.error(new Error('broken')); } });
    const broken = new sdk.ZatcaClient(config, { fetch: async () => new Response(body(), { status }) });
    await assert.rejects(broken.reportSimplifiedInvoice(invoice(), pcsid()), (e) => {
      assert.deepEqual([e.details.type, e.httpStatus, e.cause.message], ['api_response_read', status, 'broken']);
      assert.deepEqual([e.shouldResendToConfirm, e.isTransient], [resend, true]);
      return true;
    });
  }
  for (const [status, expected] of [[401, sdk.UnauthorizedError], [503, sdk.ApiError]]) {
    await assert.rejects(client(status).reportSimplifiedInvoice(invoice(), pcsid()),
      (e) => e instanceof expected && e.httpStatus === status && e.isTransient === (status === 503));
  }
});

test('a standard invoice is reported only after ZATCA says that clearance is disabled', async () => {
  const disabled = loadFixture('clearance/specification-303.json');
  const standard = sdk.SignedInvoice.fromXml(loadFixture('sdk-parity/cases/standard-invoice/sdk-signed.xml'));
  const { Clearance, Reporting, StandardReporting } = sdk.InvoiceOperation;
  let sent, clearance, reporting;
  const client = new sdk.ZatcaClient(config, { fetch: async (url, init) => {
    sent.push({ path: new URL(url).pathname.replace(/.*(?=\/invoices)/, ''), init });
    const [body, status] = url.includes('clearance') ? clearance : reporting;
    return new Response(body, { status });
  }});
  const submit = async () => {
    sent = [];
    try {
      return await client.clearStandardInvoice(standard, pcsid());
    } catch (error) {
      if (!(error instanceof sdk.ClearanceDisabledError)) throw error;
      assert.ok(error instanceof sdk.ApiError);
      assert.deepEqual([error.name, error.kind, error.httpStatus, error.isTransient, error.isUnsent],
        ['ClearanceDisabledError', 'Api', 303, false, false]);
      return client.reportStandardInvoice(standard, pcsid(), 'ar');
    }
  };
  clearance = [disabled, 303];
  reporting = [JSON.stringify(validationBody), 200];
  const response = await submit();
  assert.deepEqual(sent.map(({ path }) => path), ['/invoices/clearance/single', '/invoices/reporting/single']);
  assert.deepEqual(sent[1].init.body, sent[0].init.body);
  const headers = new Headers(sent[1].init.headers);
  assert.deepEqual([headers.get('clearance-status'), headers.get('accept-language')], ['0', 'ar']);
  assert.equal(response.outcome, sdk.InvoiceOutcome.Accepted);
  assert.equal(response.clearedInvoiceXml, null);
  assert.throws(() => response.matchClearedInvoice(standard), e => e.reason === 'not_clearance');

  const plain = (status) => (e) => e.constructor === sdk.ApiError && e.httpStatus === status;
  // Reporting never leads to a third request.
  reporting = [disabled, 303];
  await assert.rejects(submit(), plain(303));
  assert.equal(sent.length, 2);
  for (const [body, status] of [['', 303], ['{"message":"See other"}', 303], [disabled, 400], [disabled, 503]]) {
    clearance = [body, status];
    await assert.rejects(submit(), plain(status));
    assert.equal(sent.length, 1);
  }

  const bytes = new TextEncoder().encode(disabled);
  assert.throws(() => sdk.ValidationResponse.decodeResponse(Clearance, answered(303, bytes)), sdk.ClearanceDisabledError);
  assert.throws(() => sdk.ValidationResponse.decodeResponse(Reporting, answered(303, bytes)), plain(303));
  assert.throws(() => sdk.ValidationResponse.decodeResponse(StandardReporting, answered(409, new Uint8Array())), plain(409));
  assert.equal(client.prepareReportStandardInvoice(standard, pcsid()).operation, StandardReporting);
  assert.throws(() => client.prepareReportStandardInvoice(invoice(), pcsid()),
    e => e instanceof sdk.InvalidInputError && e.details.reason === 'invoice_not_standard');
  assert.equal(new sdk.ClearanceDisabledError('disabled').code, 10);
});

test('each call sends its own Clearance-Status', async () => {
  const standard = sdk.SignedInvoice.fromXml(loadFixture('sdk-parity/cases/standard-invoice/sdk-signed.xml'));
  for (const [options, cleared] of [[{}, '1'], [{ disableSandboxClearance: false }, '1'], [{ disableSandboxClearance: true }, '0']]) {
    const sent = [];
    const client = new sdk.ZatcaClient(config, { ...options, fetch: async (_, init) => {
      sent.push(new Headers(init.headers).get('clearance-status'));
      return json(validationBody);
    }});
    await client.reportSimplifiedInvoice(invoice(), pcsid());
    await client.clearStandardInvoice(standard, pcsid());
    await client.reportStandardInvoice(standard, pcsid());
    assert.deepEqual(sent, ['0', cleared, '0']);
  }
  for (const environment of [sdk.Environment.Simulation, sdk.Environment.Production]) {
    assert.throws(() => new sdk.ZatcaClient(sdk.Config.create(environment), { disableSandboxClearance: true }),
      e => e instanceof sdk.InvalidInputError && e.details.reason === 'sandbox_only');
  }
  assert.throws(() => new sdk.ZatcaClient(config, { disableSandboxClearance: true, endpoint: 'https://gw-fatoora.zatca.gov.sa/e-invoicing/core' }),
    e => e instanceof sdk.InvalidInputError && e.details.reason === 'sandbox_only');
  assert.throws(() => new sdk.ZatcaClient(config, { disableSandboxClearance: 1 }), TypeError);
});

test('a redirect is a response and is not followed', async () => {
  let requests = 0;
  const server = createServer((_, response) => {
    requests += 1;
    response.writeHead(303, { Location: '/elsewhere', 'X-Request-Id': 'abc-1' }).end();
  });
  await new Promise((resolve) => server.listen(0, '127.0.0.1', resolve));
  try {
    const client = new sdk.ZatcaClient(config, { endpoint: `http://127.0.0.1:${server.address().port}` });
    const standard = sdk.SignedInvoice.fromXml(loadFixture('sdk-parity/cases/standard-invoice/sdk-signed.xml'));
    const response = await client.send(client.prepareClearStandardInvoice(standard, pcsid()));
    assert.deepEqual([response.status, response.headers.get('x-request-id'), response.isComplete], [303, 'abc-1', true]);
    await assert.rejects(client.clearStandardInvoice(standard, pcsid()),
      (e) => e instanceof sdk.ApiError && e.httpStatus === 303 && !e.isTransient && !e.isUnsent);
    assert.equal(requests, 2);
  } finally {
    server.closeAllConnections();
    server.close();
  }
  // What a browser gives for it. tests/browser.mjs checks a real one.
  const hidden = new sdk.ZatcaClient(config, { fetch: async () => ({ status: 0, type: 'opaqueredirect', headers: new Headers(), body: null }) });
  await assert.rejects(hidden.requestProductionCsid(ccsid()), (e) => {
    assert.match(e.message, /redirect/);
    assert.ok(e instanceof sdk.NetworkError);
    // The same request gives the same answer.
    assert.deepEqual([e.httpStatus, e.isTransient, e.isUnsent, e.shouldResendToConfirm], [null, false, false, false]);
    return true;
  });
});

test('both decoders of a renewal request return the same union', async () => {
  const csr = sdk.CsrProperties.fromStr(loadFixture('csr-configs/csr-config-example-EN.properties'))
    .build(sdk.SigningKey.generate(), sdk.Environment.NonProduction);
  for (const [status, dispositionMessage, kind, type] of [
    [200, 'ISSUED', 'Renewed', sdk.ProductionCsid],
    [428, 'NOT_COMPLIANT', 'ComplianceRequired', sdk.ComplianceCsid],
  ]) {
    const client = new sdk.ZatcaClient(config, { fetch: async () => json({ ...credentialsBody, dispositionMessage }, status) });
    const request = client.prepareRenewCsid(pcsid(), csr, '123456');
    const response = await client.send(request);
    for (const outcome of [request.decode(response.status, response.body), request.decodeResponse(response)]) {
      assert.equal(outcome.kind, kind);
      assert.ok(outcome.credentials instanceof type);
      assert.equal(outcome.credentials.secret, 'new-secret');
    }
  }
});

test('send keeps the response as it arrived, and the request decodes it', async () => {
  const body = new Uint8Array([0xff, 0, 0x7b]);
  const headers = { 'Retry-After': '30', 'X-Request-Id': 'abc-1' };
  const seen = [];
  const fetch = async (url) => { seen.push(url); return new Response(body, { status: 429, headers }); };
  const client = new sdk.ZatcaClient(config, { fetch });
  const request = client.prepareReportSimplifiedInvoice(invoice(), pcsid());
  const response = await client.send(request);
  assert.ok(response instanceof sdk.HttpResponse && response instanceof raw.HttpResponse);
  assert.equal(response.status, 429);
  assert.deepEqual(response.body, body);
  assert.equal(response.headers.get('x-request-id'), 'abc-1');
  assert.equal(response.retryAfterMs, 30_000);
  assert.equal(response.isComplete, true);
  const patient = new sdk.ZatcaClient(config, { fetch: async () => new Response('', { status: 429, headers: { 'Retry-After': '99999999999999' } }) });
  await assert.rejects(patient.requestProductionCsid(ccsid()), (e) => e.retryAfterMs === 0xffff_ffff * 1000);
  assert.throws(() => request.decodeResponse(response), (e) => {
    assert.ok(e instanceof sdk.ApiError);
    assert.deepEqual([e.httpStatus, e.isTransient, e.isUnsent, e.retryAfterMs], [429, true, false, 30_000]);
    return true;
  });
  assert.throws(() => request.decodeResponse({ status: 200, body }), TypeError);
  // Printing it shows neither the body nor the headers.
  const { inspect } = await import('node:util');
  assert.doesNotMatch(inspect(response), /abc-1|255/);

  // Every kind of request, with a fetch that leaves out the headers.
  const csr = sdk.CsrProperties.fromStr(loadFixture('csr-configs/csr-config-example-EN.properties'))
    .build(sdk.SigningKey.generate(), sdk.Environment.NonProduction);
  const standard = sdk.SignedInvoice.fromXml(loadFixture('sdk-parity/cases/standard-invoice/sdk-signed.xml'));
  const issued = { ...credentialsBody, ...validationBody, dispositionMessage: 'ISSUED' };
  const issuing = new sdk.ZatcaClient(config, { fetch: async () => {
    const { status, body: stream } = json(issued);
    return { status, body: stream };
  } });
  const decode = async (prepared) => {
    const answer = await issuing.send(prepared);
    assert.equal(answer.retryAfterMs, null);
    return prepared.decodeResponse(answer);
  };
  assert.equal((await decode(issuing.prepareRequestComplianceCsid(csr, '123456'))).secret, 'new-secret');
  assert.equal((await decode(issuing.prepareRequestProductionCsid(ccsid()))).secret, 'new-secret');
  assert.equal((await decode(issuing.prepareRenewCsid(pcsid(), csr, '123456'))).kind, 'Renewed');
  assert.equal((await decode(issuing.prepareCheckInvoiceCompliance(invoice(), ccsid()))).outcome, sdk.InvoiceOutcome.Accepted);
  assert.equal((await decode(issuing.prepareClearStandardInvoice(standard, pcsid()))).httpStatus, 200);
  const language = { name: 'TypeError', message: "acceptLanguage must be 'en', 'ar' or null; the options come after it" };
  for (const wrong of [true, {}, { signal: new AbortController().signal }]) {
    assert.throws(() => issuing.prepareRenewCsid(pcsid(), csr, '123456', wrong), language);
    for (const [method, document] of [['ClearStandardInvoice', standard], ['ReportStandardInvoice', standard], ['ReportSimplifiedInvoice', invoice()]]) {
      assert.throws(() => issuing[`prepare${method}`](document, pcsid(), wrong), language);
      await assert.rejects(issuing[method[0].toLowerCase() + method.slice(1)](document, pcsid(), wrong), language);
    }
  }

  // A request for another address is not sent.
  const other = new sdk.ZatcaClient(config, { fetch, endpoint: 'http://mock:8080' });
  await assert.rejects(other.send(request), (e) => e instanceof sdk.InvalidInputError && e.details.reason === 'endpoint_mismatch' && e.isUnsent && e.httpStatus === null);
  // Nor when one address is below the other.
  const [outer, inner] = ['http://127.0.0.1:9/api', 'http://127.0.0.1:9/api/simulation'].map(endpoint =>
    new sdk.ZatcaClient(config, { endpoint, fetch: async () => new Response('{}', { status: 500 }) }));
  for (const [from, to] of [[outer, inner], [inner, outer]]) {
    const nested = from.prepareRequestProductionCsid(ccsid());
    await assert.rejects(to.send(nested), (e) => e.details.reason === 'endpoint_mismatch');
    assert.equal((await from.send(nested)).status, 500);
  }
  assert.equal(seen.length, 1);
});

test('a stored incomplete response is decoded without its request', () => {
  const accepted = Buffer.from('{"validationResults":{"status":"PASS"},"clearanceStatus":"CLEARED"}');
  const decode = (operation, ...parts) => sdk.ValidationResponse.decodeResponse(operation, new sdk.HttpResponse(...parts));
  const { Clearance, Reporting } = sdk.InvoiceOperation;
  assert.equal(decode(Clearance, 200, {}, accepted).outcome, sdk.InvoiceOutcome.Accepted);
  assert.equal(decode(Clearance, 208, {}, new Uint8Array(), { isComplete: true }).outcome, sdk.InvoiceOutcome.Duplicate);
  // Not the whole answer, even if it looks like one.
  for (const [status, body] of [[200, accepted], [208, new Uint8Array()], [208, accepted]]) {
    assert.equal(new sdk.HttpResponse(status, {}, body, { isComplete: false }).isComplete, false);
    assert.throws(() => decode(Clearance, status, {}, body, { isComplete: false }), (e) => e instanceof sdk.NetworkError
      && /the body is incomplete/.test(e.message) && e.httpStatus === status && e.shouldResendToConfirm);
  }
  // This status says enough, and the headers say how long to wait.
  assert.throws(() => decode(Reporting, 503, { 'Retry-After': '7' }, Buffer.from('{'), { isComplete: false }),
    (e) => e instanceof sdk.ApiError && e.httpStatus === 503 && e.retryAfterMs === 7000);
  for (const isComplete of [0, 1, null, 'false']) {
    assert.throws(() => new sdk.HttpResponse(200, {}, accepted, { isComplete }), /^TypeError: isComplete must be a boolean/);
  }
  assert.throws(() => sdk.ValidationResponse.decodeResponse(Clearance, { status: 200, body: accepted }), TypeError);
});

test('a stored response keeps why it is incomplete', () => {
  const accepted = Buffer.from('{"validationResults":{"status":"PASS"},"reportingStatus":"REPORTED"}');
  // What an application stores, and the response that it makes of it later.
  const restart = (response) => {
    const row = JSON.stringify([response.status, response.isComplete, response.exceededLimit, response.retryAfterMs]);
    const [status, isComplete, exceededLimit, retryAfterMs] = JSON.parse(row);
    const headers = retryAfterMs === null ? {} : { 'retry-after': String(retryAfterMs / 1000) };
    return new sdk.HttpResponse(status, headers, response.body, { isComplete, exceededLimit });
  };
  const facts = (response) => {
    try { return sdk.ValidationResponse.decodeResponse(sdk.InvoiceOperation.Reporting, response).outcome; }
    catch (e) { return [e.constructor.name, e.details.type, e.details.limit ?? null, e.isTransient, e.shouldResendToConfirm, e.retryAfterMs]; }
  };
  const tooLarge = new sdk.HttpResponse(200, {}, accepted, { exceededLimit: 16 });
  assert.deepEqual([tooLarge.isComplete, tooLarge.exceededLimit], [false, 16]);
  assert.deepEqual(facts(tooLarge), ['NetworkError', 'api_response_too_large', 16, false, true, null]);
  const cut = new sdk.HttpResponse(208, {}, Buffer.from('{'), { isComplete: false });
  assert.deepEqual([cut.isComplete, cut.exceededLimit], [false, null]);
  assert.deepEqual(facts(cut).slice(1, 4), ['api_response_read', null, true]);
  const slow = new sdk.HttpResponse(429, { Date: 'Mon, 28 Dec 2026 10:00:00 GMT', 'Retry-After': 'Mon, 28 Dec 2026 10:01:30 GMT' }, new Uint8Array());
  assert.deepEqual(facts(slow).slice(3), [true, true, 90_000]);
  const duplicate = new sdk.HttpResponse(409, {}, new Uint8Array());
  assert.equal(duplicate.exceededLimit, null);
  assert.equal(facts(duplicate), sdk.InvoiceOutcome.Duplicate);
  const refused = new sdk.HttpResponse(409, {}, Buffer.from('{'), { exceededLimit: 16 });
  for (const response of [tooLarge, cut, slow, duplicate, refused]) assert.deepEqual(facts(restart(response)), facts(response));
  for (const exceededLimit of [-1, 1.5, 2 ** 32, '16', true]) {
    assert.throws(() => new sdk.HttpResponse(200, {}, accepted, { exceededLimit }), /^TypeError: exceededLimit must be null or a whole number of bytes/);
  }
});

test('a response from another HTTP client keeps its headers', () => {
  const client = new sdk.ZatcaClient(config);
  const request = client.prepareRequestProductionCsid(ccsid());
  const body = new TextEncoder().encode('later');
  const http2 = { ':status': 429, 'retry-after': '120', 'set-cookie': ['a=1', 'b=2'], date: undefined, [Symbol('sensitive')]: [] };
  assert.deepEqual([...new sdk.HttpResponse(429, http2, body).headers],
    [['retry-after', '120'], ['set-cookie', 'a=1'], ['set-cookie', 'b=2']]);
  for (const headers of [{ 'Retry-After': '120' }, [['retry-after', '120']], new Headers({ 'retry-after': '120' }), http2]) {
    const response = new sdk.HttpResponse(429, headers, body);
    assert.deepEqual([response.status, response.isComplete, response.retryAfterMs], [429, true, 120_000]);
    assert.deepEqual(response.body, body);
    assert.throws(() => request.decodeResponse(response), (e) => e instanceof sdk.ApiError && e.retryAfterMs === 120_000);
  }
  // Code for 0.8 passes only these two, which do not say how long to wait.
  assert.throws(() => request.decode(429, body), (e) => e instanceof sdk.ApiError && e.retryAfterMs === null);
  assert.equal(request.decodeResponse(new sdk.HttpResponse(200, {}, Buffer.from(JSON.stringify(credentialsBody)))).secret, 'new-secret');
  assert.throws(() => new sdk.HttpResponse(70_000, {}, body), RangeError);
  for (const wrong of [['200', {}, body], [200, {}, 'text'], [200, {}, body.buffer], [200, {}], [200, null, body]]) {
    assert.throws(() => new sdk.HttpResponse(...wrong), TypeError);
  }
});

// `fetch` sends here, and not the Rust client that interop/consumer tests.
test('a lost answer is resolved by sending the same document after a restart', async () => {
  const received = [];
  const duplicate = JSON.stringify({ validationResults: { status: 'PASS' }, reportingStatus: 'NOT_REPORTED' });
  const server = createServer(async (request, response) => {
    received.push(Buffer.concat(await request.toArray()).toString());
    if (received.length === 1) request.socket.destroy(); // ZATCA keeps the invoice, but the answer is lost.
    else response.writeHead(409, { Connection: 'close' }).end(duplicate);
  });
  await new Promise((resolve) => server.listen(0, '127.0.0.1', resolve));
  const endpoint = `http://127.0.0.1:${server.address().port}`;

  // Only text and bytes survive from one run of the program to the next.
  const position = sdk.ChainPosition.first();
  const issued = sdk.SignedInvoice.fromXml(loadFixture('issuance/first-invoice.xml')).validateForIssuance(position).invoice();
  const submission = issued.toSubmissionJson();
  const submit = async () => {
    const client = new sdk.ZatcaClient(config, { endpoint });
    const request = client.prepareReportSimplifiedInvoice(sdk.SignedInvoice.fromSubmissionJson(submission), pcsid());
    const response = await client.send(request);
    assert.equal(response.isComplete, true);
    return { operation: request.operation.value, status: response.status, body: Buffer.from(response.body) };
  };
  try {
    await assert.rejects(submit(), (e) => {
      assert.ok(e instanceof sdk.NetworkError);
      assert.deepEqual([e.httpStatus, e.isUnsent, e.isTransient, e.shouldResendToConfirm], [null, false, true, true]);
      return true;
    });
    assert.equal(received.length, 1); // It was not sent again by itself.
    const { operation, status, body } = await submit();
    assert.deepEqual(received, [submission, submission]);
    const answer = sdk.ValidationResponse.decodeResponse(sdk.InvoiceOperation[operation], answered(status, body));
    assert.deepEqual([answer.outcome, answer.httpStatus], [sdk.InvoiceOutcome.Duplicate, 409]);
    answer.ensureAccepted();
  } finally {
    server.close();
  }
});

test('a language is understood or refused', () => {
  const client = new sdk.ZatcaClient(config);
  const prepare = (language) => client.prepareReportSimplifiedInvoice(invoice(), pcsid(), language);
  for (const [language, sent] of [[undefined, 'en'], [null, 'en'], ['en-US', 'en'], ['AR', 'ar'], ['ar-SA', 'ar']]) {
    const headers = new Headers(JSON.parse(prepare(language).headersJson));
    assert.equal(headers.get('accept-language'), sent);
  }
  assert.throws(() => prepare('fr'), (e) => e instanceof sdk.InvalidInputError && e.details.reason === 'unsupported_language' && e.isUnsent);
});

test('a saved CSR is read again', () => {
  const pem = sdk.CsrProperties.fromStr(loadFixture('csr-configs/csr-config-example-EN.properties'))
    .build(sdk.SigningKey.generate(), sdk.Environment.NonProduction).toPem();
  assert.equal(sdk.Csr.fromPem(pem).toPem(), pem);
  assert.throws(() => sdk.Csr.fromPem('no PEM'), (e) => e instanceof sdk.InvalidInputError && e.details.type === 'csr_decode');
});

test('a saved CSR and key show that they belong together', () => {
  const key = sdk.SigningKey.generate();
  const request = sdk.CsrProperties.fromStr(loadFixture('csr-configs/csr-config-example-EN.properties'))
    .build(key, sdk.Environment.NonProduction);
  const saved = sdk.Csr.fromPem(request.toPem());
  saved.verify();
  const bytes = (publicKey) => Buffer.from(publicKey.toSpkiDer().toUint8Array());
  const savedKey = sdk.SigningKey.fromPem(key.toPem());
  assert.deepEqual(bytes(saved.publicKey()), bytes(savedKey.publicKey()));
  assert.notDeepEqual(bytes(saved.publicKey()), bytes(sdk.SigningKey.generate().publicKey()));

  // One changed letter of the organization: the request is read, and does not verify.
  const der = Buffer.from(request.toDer().toUint8Array());
  const at = der.indexOf('Maximum');
  assert.ok(at > 0);
  der.write('Minimum', at);
  const changed = sdk.Csr.fromDer(der);
  assert.deepEqual(bytes(changed.publicKey()), bytes(key.publicKey()));
  assert.throws(() => changed.verify(), (e) => e instanceof sdk.InvalidInputError && e.details.type === 'csr_signature');
});

test('an incomplete body is a response, and only its status can still be decoded', async () => {
  const cause = new Error('reset');
  const partial = new TextEncoder().encode('{"validationResults":{"status":"PASS"},"reportingStatus":"REPORTED"}');
  const broken = (status) => async () => new Response(new ReadableStream({
    pull(controller) { if (this.sent) controller.error(cause); else { this.sent = true; controller.enqueue(partial); } },
  }), { status, headers: { 'Retry-After': '5' } });
  const csr = sdk.CsrProperties.fromStr(loadFixture('csr-configs/csr-config-example-EN.properties'))
    .build(sdk.SigningKey.generate(), sdk.Environment.NonProduction);
  const client = (status) => new sdk.ZatcaClient(config, { fetch: broken(status) });
  const request = client(200).prepareReportSimplifiedInvoice(invoice(), pcsid());
  const response = await client(200).send(request);
  assert.equal(response.isComplete, false);
  assert.deepEqual(response.body, partial);
  assert.throws(() => request.decodeResponse(response), (e) => {
    assert.ok(e instanceof sdk.NetworkError);
    assert.equal(e.cause, cause);
    assert.deepEqual([e.httpStatus, e.isTransient, e.isUnsent, e.shouldResendToConfirm], [200, true, false, true]);
    return true;
  });
  for (const [status, expected] of [[400, sdk.ApiError], [401, sdk.UnauthorizedError], [428, sdk.ApiError], [503, sdk.ApiError]]) {
    await assert.rejects(client(status).requestProductionCsid(ccsid()), (e) => {
      assert.ok(e instanceof expected, String(e));
      assert.equal(e.httpStatus, status);
      return true;
    });
  }
  // This status has the credentials of a renewal in its body.
  await assert.rejects(client(428).renewCsid(pcsid(), csr, '123456'), (e) => e instanceof sdk.NetworkError && e.cause === cause && e.httpStatus === 428);
  await assert.rejects(client(503).renewCsid(pcsid(), csr, '123456'), (e) => e instanceof sdk.ApiError && e.retryAfterMs === 5_000);
});

test('a response and its error agree on sending the same invoice again', () => {
  const { Reporting, StandardReporting, Clearance, Compliance } = sdk.InvoiceOperation;
  const unclear = '{"validationResults":{}}';
  for (const [operation, status, body, expected] of [
    [Reporting, 200, '{"validationResults":{"status":"PASS"},"reportingStatus":"REPORTED"}', false],
    [Reporting, 409, '', false],
    [Reporting, 200, unclear, true],
    [StandardReporting, 200, unclear, true],
    [Clearance, 200, unclear, true],
    [Compliance, 200, unclear, false],
    [Reporting, 200, '<html>', true],
    [Reporting, 503, '', true],
    [Reporting, 400, '', false],
    [StandardReporting, 409, '', false],
  ]) {
    const context = `${operation.value} ${status} ${body}`;
    try {
      const response = sdk.ValidationResponse.decodeResponse(operation, answered(status, new TextEncoder().encode(body)));
      assert.equal(response.shouldResendToConfirm, expected, context);
      response.ensureAccepted();
      assert.equal(expected, false, context);
    } catch (error) {
      if (!(error instanceof sdk.FatooraError)) throw error;
      assert.equal(error.shouldResendToConfirm, expected, context);
    }
  }
});

test('only a request that fetch never saw is unsent', async () => {
  let calls = 0;
  const fetch = async () => { calls += 1; throw new TypeError('fetch failed', { cause: { code: 'ECONNREFUSED' } }); };
  const client = new sdk.ZatcaClient(config, { fetch });
  await assert.rejects(client.requestProductionCsid(ccsid()), (e) => e.isTransient && !e.isUnsent && e.httpStatus === null && e.retryAfterMs === null);
  await assert.rejects(client.requestProductionCsid(ccsid(), { signal: AbortSignal.abort() }), (e) => !e.isTransient && e.isUnsent && !e.shouldResendToConfirm);
  // Cancelled after it left: the caller did not want to wait, but ZATCA may have the invoice.
  const abort = new AbortController();
  const waiting = new sdk.ZatcaClient(config, { fetch: () => new Promise(() => { abort.abort(); }) });
  await assert.rejects(waiting.reportSimplifiedInvoice(invoice(), pcsid(), undefined, { signal: abort.signal }),
    (e) => !e.isTransient && !e.isUnsent && e.shouldResendToConfirm);
  assert.equal(calls, 1);
  const wrong = sdk.ProductionCsid.create(sdk.Environment.Simulation, null, 'token', 'secret');
  await assert.rejects(client.reportSimplifiedInvoice(invoice(), wrong),
    (e) => e.details.reason === 'environment_mismatch' && e.isUnsent);
  // So is a mistake in the input, but not an error that no request is part of.
  await assert.rejects(client.reportSimplifiedInvoice(invoice(), pcsid(), 'ar\0'),
    (e) => e instanceof sdk.InvalidInputError && e.isUnsent && !e.isTransient && e.httpStatus === null);
  assert.throws(() => sdk.SignedInvoice.fromXml('<nope/>'), (e) => e instanceof sdk.FatooraError && !e.isUnsent);
  assert.equal(calls, 1);
  assert.deepEqual([new sdk.FatooraError('mine').isUnsent, new sdk.FatooraError('mine').httpStatus], [false, null]);
});

test('validation uses supplied time and the public facade supplies a default', () => {
  const xml = loadFixture('sdk-parity/cases/simplified-invoice/sdk-signed.xml');
  assert.throws(() => raw.Xml.validateZatca(xml, null), e => e instanceof sdk.FatooraError && e.message.includes('evaluated_at'));
  const a = sdk.Xml.validateZatca(xml, JSON.stringify({evaluated_at: '2025-01-01T00:00:00Z'}));
  assert.equal(Object.getPrototypeOf(a), Object.prototype);
  assert.equal(a.evaluatedAt, '2025-01-01T03:00:00+03:00');
  assert.equal(a.stages.length, 6);
  assert.equal(a.stages[0].stage, 'Xsd');
  assert.equal(a.stages[0].status, sdk.ZatcaStageStatus.Completed.value);
  assert.equal(a.isValid, a.isComplete && !a.hasErrors);
  assert.equal(typeof a.isValid, 'boolean');
  assert.ok(sdk.Xml.validateZatca(xml).evaluatedAt);
  for (const options of [{evaluatedAt: '2025-01-01T00:00:00Z'}, {evaluatedAt: new Date('2025-01-01T00:00:00Z')}]) {
    const { evaluatedAt } = sdk.Xml.validateZatca(xml, options);
    assert.equal(evaluatedAt, '2025-01-01T03:00:00+03:00');
  }
  const unchained = sdk.Xml.validateZatca(xml, {evaluatedAt: '2025-01-01T00:00:00Z'});
  const chained = sdk.Xml.validateZatca(xml, {previousInvoiceHash: 'NWZlY2ViNjZmZmM4NmYzOGQ5NTI3ODZjNmQ2OTZjNzljMmRiYzIzOWRkNGU5MWI0NjcyOWQ3M2EyN2ZiNTdlOQ==', evaluatedAt: '2025-01-01T00:00:00Z'});
  assert.equal(unchained.stages.at(-1).status, 'ContextRequired');
  assert.notEqual(chained.stages.at(-1).status, 'ContextRequired');
  assert.throws(() => sdk.Xml.validateZatca(xml, 42), TypeError);
});

test('validation report is plain data matching the native report', () => {
  const xml = loadFixture('sdk-parity/cases/simplified-invoice/sdk-signed.xml')
    .replace('<cbc:InvoiceTypeCode name="0200000">388', '<cbc:InvoiceTypeCode name="0200000">389');
  const options = {evaluated_at: '2025-01-01T00:00:00Z'};
  const report = sdk.Xml.validateZatca(xml, {evaluatedAt: options.evaluated_at});
  const native = JSON.parse(raw.Xml.validateZatca(xml, JSON.stringify(options)).toJson());
  assert.deepEqual(structuredClone(report), report);
  assert.deepEqual(JSON.parse(JSON.stringify(report)), report);
  assert.equal(report.schemaVersion, native.schema_version);
  assert.equal(report.profile, native.profile);
  assert.deepEqual([report.isComplete, report.hasErrors, report.isValid], [native.is_complete, native.has_errors, native.is_valid]);
  assert.equal(report.isValid, false);
  const snake = (value) => value.replace(/[a-z](?=[A-Z])/g, '$&_').toLowerCase();
  report.stages.forEach((stage, i) => {
    const expected = native.stages[i];
    assert.equal(snake(stage.stage), expected.stage);
    assert.equal(snake(stage.status), expected.status);
    assert.deepEqual(stage.provenance, expected.provenance ?? null);
    assert.deepEqual(stage.evaluatedAssertions, expected.evaluated_assertions);
    assert.deepEqual(stage.findings.map(f => [f.code, snake(f.severity), snake(f.layer), f.message, f.assertionSite]),
      expected.findings.map(f => [f.code, f.severity, f.layer, f.message, f.assertion_site ?? null]));
  });
  const findings = report.stages.flatMap(stage => stage.findings);
  const typeCode = findings.find(f => f.code === 'BR-KSA-05');
  assert.equal(typeCode.severity, 'Error');
  assert.equal(typeCode.layer, 'BusinessRules');
  assert.equal(typeCode.location.kind, 'XPath');
  assert.match(typeCode.location.path, /InvoiceTypeCode/);
  assert.equal(findings.find(f => f.code === 'SIGNATURE_DIGEST').location, null);
});

test('a changed signed invoice names the failed check', () => {
  const xml = loadFixture('sdk-parity/cases/simplified-invoice/sdk-signed.xml');
  assert.throws(() => sdk.SignedInvoice.fromXml(xml.replace('<cbc:ProfileID>', ' <cbc:ProfileID>')), (error) => {
    assert.equal(error.constructor, sdk.InvalidInputError);
    assert.equal(error.details.type, 'invoice_integrity');
    assert.deepEqual(error.details.findings.map(f => [f.code, f.layer]), [['SIGNATURE_DIGEST', 'signature']]);
    return true;
  });
});

test('clearance and compliance use their own acceptance fields', async () => {
  const client = new sdk.ZatcaClient(config, {fetch: async (url) => url.includes('/clearance/')
    ? json({validationResults: {status: 'PASS'}, clearanceStatus: 'CLEARED', reportingStatus: 'NOT_REPORTED'})
    : json({validationResults: {status: 'WARNING'}, reportingStatus: 'NOT_REPORTED'})});
  const standard = sdk.SignedInvoice.fromXml(loadFixture('sdk-parity/cases/standard-invoice/sdk-signed.xml'));
  assert.equal((await client.clearStandardInvoice(standard, pcsid())).outcome.value, 'Accepted');
  assert.equal((await client.checkInvoiceCompliance(invoice(), ccsid())).outcome.value, 'Accepted');
  await assert.rejects(client.clearStandardInvoice(invoice(), pcsid()), code(1));
  assert.equal((await client.clearStandardInvoice(standard, pcsid())).clearanceStatus, sdk.ClearanceStatus.Cleared);
  const language = { name: 'TypeError', message: /^acceptLanguage must be/ };
  // Code from 0.8 that still passes a clearance mode fails, before anything is sent.
  for (const [mode, expected] of [[true, language], [false, language], ['Enabled', sdk.InvalidInputError], ['Disabled', sdk.InvalidInputError]]) {
    await assert.rejects(client.clearStandardInvoice(standard, pcsid(), mode), expected);
    await assert.rejects(client.reportSimplifiedInvoice(invoice(), pcsid(), mode), expected);
  }
});

test('compressed schemas preserve valid Arabic input and reject schema-invalid XML', () => {
  const xml = loadFixture('sdk-parity/cases/simplified-invoice/sdk-signed.xml');
  assert.equal(sdk.Xml.validate(xml), true);
  const invalid = xml.replaceAll('cbc:ProfileID', 'cbc:InvalidProfileID');
  assert.notEqual(invalid, xml);
  assert.throws(() => sdk.Xml.validate(invalid), e => e instanceof sdk.FatooraError && e.cause instanceof sdk.BindingError);
  // Failed runs must not corrupt the cached compiled schema.
  assert.equal(sdk.Xml.validate(xml), true);
});

test('documented examples and signing work in the optimized artifact', async () => {
  const examples = await import('../examples/sdk.mjs');
  const csr = examples.generateCsr(loadFixture('csr-configs/csr-config-example-EN.properties'));
  assert.match(csr.csrPem, /BEGIN CERTIFICATE REQUEST/);
  const xml = loadFixture('sdk-parity/cases/simplified-invoice/sdk-signed.xml');
  assert.equal(examples.validateInvoice(xml, undefined, '2025-01-01T00:00:00Z').stages.length, 6);
  const response = await examples.reportInvoice(xml, 'token', 'secret', {fetch: async () => json(validationBody)});
  assert.equal(response.outcome.value, 'Accepted');
  const cert = readFileSync(new URL('../../../fatoora-core/tests/fixtures/sdk-parity/credentials/certificate.der', import.meta.url));
  const key = readFileSync(new URL('../../../fatoora-core/tests/fixtures/sdk-parity/credentials/private-key.der', import.meta.url));
  const signer = sdk.InvoiceSigner.fromDer(cert, key);
  const signed = examples.signInvoice(xml, signer.certificate().toPem(), sdk.SigningKey.fromDer(key).toPem());
  assert.equal(sdk.Xml.computeInvoiceHash(signed), sdk.Xml.computeInvoiceHash(xml));
  assert.ok(sdk.SignedInvoice.fromXml(signed).signature);
  // WASM has no clock: `sign` passes the host time, and `signAt` takes the time from the caller.
  {
    const input = loadFixture('sdk-parity/cases/simplified-invoice/input.xml');
    const at = new Date('2026-12-23T09:00:00Z');
    const fixed = signer.signXmlAt(input, at);
    assert.equal(sdk.SignedInvoice.fromXml(fixed).signingTime, '2026-12-23T09:00:00');
    assert.equal(signer.signXmlAt(input, '2026-12-23T12:00:00+03:00'), fixed);
    assert.notEqual(signer.signXmlAt(input, new Date(at.getTime() + 1000)), fixed);
    // A Date of another realm, such as an iframe, is no instance of this realm's Date.
    const foreign = runInNewContext("new Date('2026-12-23T09:00:00Z')");
    assert.equal(foreign instanceof Date, false);
    assert.equal(signer.signXmlAt(input, foreign), fixed);
    const invoice = sdk.FinalizedInvoice.fromXml(input);
    const prehash = invoice.beginSigningAt(signer.certificate(), at).prehash();
    assert.deepEqual(invoice.beginSigningAt(signer.certificate(), at).prehash(), prehash);
    assert.deepEqual(sdk.Xml.beginSigningAt(invoice.xml, signer.certificate(), at).prehash(), prehash);
    assert.equal(signer.signAt(invoice, at).signingTime, '2026-12-23T09:00:00');
    // The invoice states whole seconds, but the certificate is checked at the exact time.
    assert.equal(signer.signXmlAt(input, new Date(at.getTime() + 999)), fixed);
    signer.signXmlAt(input, new Date('2029-01-09T09:19:30Z'));
    assert.throws(() => signer.signXmlAt(input, new Date('2029-01-09T09:19:30.001Z')), sdk.InvalidInputError);
    // The certificate is not valid then.
    assert.throws(() => signer.signXmlAt(input, '1999-01-01T00:00:00Z'), e => e instanceof sdk.FatooraError);
    assert.throws(() => signer.signXmlAt(input, 'yesterday'), e => e instanceof sdk.FatooraError);
    assert.throws(() => signer.signXmlAt(input, 5), TypeError);
    assert.throws(() => signer.signXmlAt(input, new Date(NaN)), TypeError);
    assert.throws(() => signer.signXmlAt(input), TypeError);
  }
  const finalized = sdk.FinalizedInvoice.fromXml(loadFixture('sdk-parity/cases/simplified-invoice/input.xml'));
  // Two signings differ only in the time. The QR code has the hash, signature and key.
  const now = signer.sign(finalized);
  assert.equal(now.qrCode, sdk.SignedInvoice.fromXml(signer.signXml(loadFixture('sdk-parity/cases/simplified-invoice/input.xml'))).qrCode);
  assert.ok(Math.abs(Date.parse(`${now.signingTime}Z`) - Date.now()) < 300_000, now.signingTime);
});

test('binary data is a Uint8Array copy in and out', () => {
  const key = sdk.SigningKey.generate();
  const bytes = key.toDer();
  assert.equal(bytes.asSlice, undefined);
  assert.equal(raw.Bytes, sdk.Bytes);
  const der = bytes.toUint8Array();
  assert.ok(der instanceof Uint8Array);
  assert.ok(der.length > 0);
  // Each call returns an independent copy outside WASM memory.
  const again = bytes.toUint8Array();
  assert.notEqual(der.buffer, again.buffer);
  assert.notEqual(der.buffer, wasm.memory.buffer);
  der.fill(0);
  assert.deepEqual(bytes.toUint8Array(), again);
  // Inputs accept a Uint8Array, a Buffer or an array of byte values.
  assert.deepEqual(sdk.SigningKey.fromDer(again).toDer().toUint8Array(), again);
  assert.deepEqual(sdk.SigningKey.fromDer(Buffer.from(again)).toDer().toUint8Array(), again);
  assert.deepEqual(sdk.SigningKey.fromDer([...again]).toDer().toUint8Array(), again);
  assert.throws(() => sdk.SigningKey.fromDer(new Uint8Array([1, 2, 3])), e => e instanceof sdk.FatooraError);
});

test('validation options preserve Rust errors before host clock injection', () => {
  const xml = loadFixture('sdk-parity/cases/simplified-invoice/sdk-signed.xml');
  for (const options of ['{', '', 'null', 'true', '42', '"text"', '[]', '[1]', '{"evaluated_at":42}', ' '.repeat(4096) + '{}', JSON.stringify({unknown: 'ع'.repeat(2048)})]) {
    let expected;
    try { generated.Xml.validateZatca(xml, options); }
    catch (error) { expected = error; }
    assert.ok(expected?.cause instanceof sdk.BindingError, options.slice(0, 40));
    assert.throws(() => sdk.Xml.validateZatca(xml, options), code(expected.cause.code()));
  }
  for (const options of [null, '{}', '{"evaluated_at":null}', '{"evaluated_at":"2025-01-01T00:00:00Z"}']) {
    assert.equal(sdk.Xml.validateZatca(xml, options).stages.length, 6);
  }
});

test('the submission JSON restores the exact invoice and is the body of every request', () => {
  for (const kind of ['simplified-invoice', 'standard-credit']) {
    const stored = JSON.parse(loadFixture(`submissions/${kind}-0.8.0.json`));
    const signed = sdk.SignedInvoice.fromSubmissionJson(JSON.stringify(stored));
    assert.equal(signed.xml, Buffer.from(stored.invoice, 'base64').toString());
    assert.equal(signed.invoiceHash, stored.invoiceHash);
    const json = signed.toSubmissionJson();
    assert.deepEqual(JSON.parse(json), stored);
    assert.equal(sdk.SignedInvoice.fromXml(signed.xml).toSubmissionJson(), json);

    const client = raw.ZatcaClient.create(config);
    const requests = [
      kind.startsWith('simplified')
        ? client.prepareReportSimplifiedInvoice(signed, pcsid(), null)
        : client.prepareClearStandardInvoice(signed, pcsid(), null),
      client.prepareCheckInvoiceCompliance(signed, ccsid()),
    ];
    for (const request of requests) assert.equal(Buffer.from(request.body().toUint8Array()).toString(), json);
  }
  const stored = JSON.parse(loadFixture('submissions/simplified-invoice-0.8.0.json'));
  for (const [change, reason] of [
    [{ uuid: 'other' }, 'uuid_mismatch'],
    [{ invoiceHash: 'other' }, 'invoice_hash_mismatch'],
    [{ invoice: '<Invoice/>' }, 'invalid_invoice_encoding'],
    [{ secret: 'SECRET-CONTENT' }, 'malformed'],
  ]) {
    assert.throws(() => sdk.SignedInvoice.fromSubmissionJson(JSON.stringify({ ...stored, ...change })), (error) => {
      assert.deepEqual(error.details, { type: 'submission_json', reason });
      assert.doesNotMatch(error.message, /SECRET/);
      return error instanceof sdk.InvalidInputError;
    });
  }
});

test('stored and computed invoice hashes agree, and former names still work', () => {
  for (const [kind, id] of [['standard', 'INV-STD-1001'], ['simplified', 'INV-1']]) {
    const directory = `sdk-parity/cases/${kind}-invoice`;
    const xml = loadFixture(`${directory}/sdk-signed.xml`);
    const { hash } = JSON.parse(loadFixture(`${directory}/expected.json`));
    const signed = sdk.SignedInvoice.fromXml(xml);
    assert.equal(signed.invoiceHash, hash);
    assert.equal(signed.computeInvoiceHash(), hash);
    assert.equal(sdk.Xml.computeInvoiceHash(xml), hash);
    // Signing does not change the hash.
    const unsigned = loadFixture(`${directory}/input.xml`);
    assert.equal(sdk.Xml.computeInvoiceHash(unsigned), hash);
    const finalized = sdk.FinalizedInvoice.fromXml(unsigned);
    assert.equal(finalized.computeInvoiceHash(), sdk.Xml.computeInvoiceHash(finalized.xml));
    // Computing does not verify the stored hash; reading the signed invoice does.
    const changed = xml.replaceAll(id, 'CHANGED');
    assert.notEqual(sdk.Xml.computeInvoiceHash(changed), hash);
    assert.throws(() => sdk.SignedInvoice.fromXml(changed), sdk.FatooraError);
    assert.equal(signed.hash, hash);
    assert.equal(sdk.Xml.hash(xml), hash);
    assert.equal(finalized.hash, finalized.computeInvoiceHash());
  }
});

test('optional line fields and repeated identifiers survive WASM import', () => {
  const b = sdk.InvoiceBuilder.create(sdk.InvoiceTypeKind.Tax, sdk.InvoiceSubType.Simplified, null, null, null, null);
  b.setId('JS-fields'); b.setUuid('uuid'); b.setIssueDatetime('2024-01-01T12:30:00Z');
  // An identifier needs its party first.
  assert.throws(() => b.addSellerIdentifier('early', null), sdk.FatooraError);
  assert.throws(() => b.addBuyerIdentifier('early', null), sdk.FatooraError);
  b.setCurrency('SAR'); b.setPreviousInvoiceHash('hash'); b.setInvoiceCounter(1n);
  b.setSeller('Seller', sdk.Address.create('SA', 'Riyadh', 'Street', '1234', '12222', null, null, null), '301121971500003', 'first', 'CRN');
  b.addSellerIdentifier('replaced', 'OTH'); // Setting the seller again replaces this one too.
  b.setSeller('Seller', sdk.Address.create('SA', 'Riyadh', 'Street', '1234', '12222', null, null, null), '301121971500003', 'first', 'CRN');
  b.addSellerIdentifier('second', 'OTH');
  const line = sdk.LineItemBuilder.create();
  line.setItemName('case'); line.setInvoicedQuantity('30'); line.setItemNetPrice('100');
  line.setItemPriceBaseQuantity('12'); line.setVatRate('15'); line.setVatCategory(sdk.VatCategory.Standard);
  line.addAllowance(sdk.Adjustment.percentOf('250', '10').withReason('rebate', '95'));
  b.addItem(line.build());
  b.addPaymentMeans(sdk.PaymentMeans.create('30', 'one').withInstructionNote('two').withAccount('bank', 'net 30'));
  const invoice = b.build();
  const parsed = sdk.FinalizedInvoice.fromXml(invoice.xml);
  assert.equal(parsed.data().lineItem(0).totalAmount, '225');
  // Issue 201: the amount with VAT, as the XML states it.
  {
    const line = parsed.data().lineItem(0);
    assert.equal(Number(line.grossAmount), Number(line.totalAmount) + Number(line.vatAmount));
    assert.match(invoice.xml, new RegExp(`>${line.grossAmount.replace('.', '\\.')}(\\.0+)?</cbc:RoundingAmount>`));
    const without = sdk.LineItemBuilder.create();
    without.setItemName('item');
    without.setInvoicedQuantity('1');
    without.setItemNetPrice('100');
    without.setVatCategory(sdk.VatCategory.OutOfScope);
    without.setGrossAmountPresent(false);
    assert.equal(without.build().grossAmount, null);
  }
  assert.equal(parsed.data().lineItem(0).itemPriceBaseQuantity, '12');
  assert.equal(parsed.data().seller().identifiersLen, 2);
  assert.equal(parsed.data().seller().identifier(1).value, 'second');
  assert.equal(parsed.data().paymentMeans(0).instructionNotesLen, 2);
  assert.equal(parsed.data().paymentMeans(0).instructionNoteAt(1), 'two');
  // The lists that replace the lengths and indexes.
  const [item, ...others] = parsed.data().lineItems();
  assert.ok(item instanceof sdk.InvoiceLineItem);
  assert.equal(others.length, 0);
  assert.deepEqual(item.allowances().map(({ value, reason, reasonCode }) => [value, reason, reasonCode]), [['25', 'rebate', '95']]);
  assert.deepEqual(item.charges(), []);
  assert.deepEqual(parsed.data().seller().identifiers().map(({ value }) => value), ['first', 'second']);
  assert.deepEqual(parsed.data().paymentMeans().map(means => means.instructionNotes()), [['one', 'two']]);
  assert.deepEqual(parsed.totals().vatBreakdown().map(({ taxableAmount }) => taxableAmount), [parsed.totals().vatBreakdown(0).taxableAmount]);
  assert.throws(() => parsed.data().paymentMeans(1), sdk.InvalidInputError);
  assert.equal(parsed.xml, invoice.xml);
});

test('signed import reads a QR timestamp without an offset as Riyadh time', () => {
  // The SDK writes 12:15 in Riyadh into the QR code of an invoice from 09:15 UTC.
  const signed = sdk.SignedInvoice.fromXml(loadFixture('sdk-parity-typed/cases/standard-invoice/sdk-signed.xml'));
  assert.equal(signed.data().issueDatetime, '2024-02-10T09:15:00Z');
  assert.ok(Buffer.from(signed.qrCode, 'base64').includes('2024-02-10T12:15:00'));
  assert.throws(() => sdk.SignedInvoice.fromXml(
    loadFixture('business-rules/integrity/cases/qr-time-offset/input.xml')),
    e => e instanceof sdk.FatooraError && e.cause instanceof sdk.BindingError && e.message.includes('QR_TIMESTAMP'));
});

test('signed import preserves XML with line-wrapped certificates', () => {
  for (const kind of ['standard', 'simplified']) {
    const xml = loadFixture(`sdk-parity/cases/${kind}-invoice/sdk-signed.xml`);
    const wrapped = xml.replace(/(<ds:X509Certificate>)([^<]+)(<\/ds:X509Certificate>)/,
      (_, start, certificate, end) => start + certificate.match(/.{1,64}/g).join(' \t\r\n') + end);
    assert.notEqual(wrapped, xml);
    const original = sdk.SignedInvoice.fromXml(xml);
    const parsed = sdk.SignedInvoice.fromXml(wrapped);
    assert.equal(parsed.xml, wrapped);
    assert.equal(parsed.qrCode, original.qrCode);
  }
});

test('library failures throw one error class per code', () => {
  assert.equal(sdk.FatooraError.fromCode(null, 'm').constructor, sdk.FatooraError);
  const future = sdk.FatooraError.fromCode(99, 'm', {details: {type: 'future'}});
  assert.equal(future.constructor, sdk.FatooraError);
  assert.deepEqual([future.code, future.kind, future.details], [99, null, {type: 'future'}]);
  const names = ['InvalidInputError', 'ValidationError', 'ParseError', 'XmlError', 'CryptoError', 'IoError',
    'NetworkError', 'UnauthorizedError', 'InternalError', 'ApiError'];
  assert.deepEqual(Object.keys(sdk.ErrorKind), names.map(n => n.replace(/Error$/, '')));
  for (const [index, kind] of Object.values(sdk.ErrorKind).entries()) {
    const n = index + 1;
    const ErrorClass = sdk[`${kind}Error`];
    const error = sdk.FatooraError.fromCode(n, 'm');
    assert.equal(error.constructor, ErrorClass);
    assert.equal(error.code, n);
    assert.ok(error instanceof sdk.FatooraError && error instanceof Error);
    assert.equal(error.name, `${kind}Error`);
    assert.equal(error.kind, kind);
    // Constructed directly, a subclass carries its own code and kind.
    const direct = new ErrorClass('m');
    assert.equal(direct.code, n);
    assert.equal(direct.kind, kind);
  }
  const base = new sdk.FatooraError('m');
  assert.equal(base.code, null);
  assert.equal(base.kind, null);
  let error;
  try { sdk.Address.create('SAU', 'bad\0city', 'street', '1234', '12222', null, null, null); }
  catch (caught) { error = caught; }
  assert.ok(error instanceof sdk.InvalidInputError);
  assert.equal(error.message, 'text must not contain NUL');
  assert.deepEqual(error.details, {type: 'binding_error'});
  assert.equal(error.kind, 'InvalidInput');
  assert.doesNotMatch(error.stack.split('\n')[1], /patch\.mjs|errors\.mjs/);
  assert.throws(() => sdk.SigningKey.fromPem('not a key'), e => e instanceof sdk.FatooraError && e.code === e.cause.code());
  // fatoority/raw shares the generated classes, so it throws the same types.
  assert.throws(() => raw.Address.create('SAU', '\0', '', '', '', null, null, null), sdk.InvalidInputError);
});

test('create replaces new_ and the package root exports a deliberate API', () => {
  const withCreate = Object.entries(generated).filter(([, value]) => typeof value?.create === 'function').map(([name]) => name);
  assert.equal(withCreate.length, 16);
  for (const name of withCreate) {
    assert.equal(generated[name].new_, undefined, name);
    if (!['ZatcaClient', 'ZatcaClientBuilder'].includes(name)) assert.equal(sdk[name], generated[name]);
  }
  assert.ok(sdk.Config.create(sdk.Environment.Simulation) instanceof sdk.Config);
  assert.equal(sdk.Config.create('Production').env, sdk.Environment.Production);
  const replaced = ['Xml', 'HttpResponse', 'ZatcaClient', 'IssuanceReport', 'ZatcaValidationReport', 'ZatcaStageReport', 'ZatcaFinding', 'ZatcaRuleSource'];
  // Without a runtime value in the root: a union of plain objects, and the options of ZatcaClient.
  const typesOnly = ['RenewalOutcome', 'ZatcaClientBuilder'];
  for (const [name, value] of Object.entries(generated)) {
    if (typesOnly.includes(name)) assert.equal(name in sdk, false, name);
    else if (replaced.includes(name)) assert.notEqual(sdk[name], value, name);
    else assert.equal(sdk[name], value, name);
  }
  assert.deepEqual(Object.keys(raw).sort(), Object.keys(generated).sort());
});

test('the root declares everything in raw.d.mts except the client builder', () => {
  const names = (file) => {
    const text = readFileSync(new URL(file, import.meta.url), 'utf8');
    const listed = [...text.matchAll(/^export (?:type )?\{([^}]*)\}/gm)].flatMap(([, list]) => list.match(/\w+/g));
    return new Set([...listed, ...[...text.matchAll(/^export (?:declare )?(?:class|interface|type) (\w+)/gm)].map(([, name]) => name)]);
  };
  const root = names('../index.d.mts');
  assert.deepEqual([...names('../raw.d.mts')].filter((name) => !root.has(name)), ['ZatcaClientBuilder']);
});

test('enum value unions in raw.d.mts match the runtime enum classes', () => {
  const declarations = readFileSync(new URL('../raw.d.mts', import.meta.url), 'utf8');
  const unions = new Map([...declarations.matchAll(/^export type (\w+)Value = (.+);$/gm)]
    .map(([, name, body]) => [name, [...body.matchAll(/'(\w+)'/g)].map(m => m[1])]));
  const enums = Object.entries(generated).filter(([, value]) => typeof value?.getAllEntries === 'function');
  assert.deepEqual([...unions.keys()].sort(), enums.map(([name]) => name).sort());
  for (const [name, Enum] of enums) {
    const values = [...Enum.getAllEntries()].map(([value]) => value);
    assert.deepEqual(unions.get(name), values, name);
    for (const value of values) assert.equal(new Enum(value).value, value);
    for (const value of values) {
      const instance = new Enum(value);
      assert.equal(String(instance), value);
      assert.deepEqual(JSON.parse(JSON.stringify(instance)), value);
    }
  }
});

test('generated boolean getters return booleans', () => {
  const declared = {};
  for (const name of Object.keys(generated)) {
    let source;
    try { source = readFileSync(new URL(`../generated/${name}.d.mts`, import.meta.url), 'utf8'); }
    catch { continue; }
    // `*Present` halves of optional-string pairs are removed, not adapted.
    const hidden = Object.values(optionalResults[name] ?? {});
    const methods = [...source.matchAll(/^    (\w+)\(\): boolean;$/gm)].map(m => m[1])
      .filter(method => !hidden.includes(method));
    if (methods.length) declared[name] = methods;
  }
  assert.deepEqual(integerBooleanMethods, declared);
  const report = raw.Xml.validateZatca(loadFixture('sdk-parity/cases/simplified-invoice/sdk-signed.xml'), '{"evaluated_at":"2025-01-01T00:00:00Z"}');
  assert.equal(typeof report.isValid, 'boolean');
  assert.equal(sdk.PaymentMeans.create('10', null).hasAccount, false);
  assert.equal(sdk.Xml.validate(loadFixture('sdk-parity/cases/simplified-invoice/sdk-signed.xml')), true);
});

test('two-phase signing: prehash bytes, host clock, consumption and CSR', async (t) => {
  // The signed invoice states the second in which it was signed, so a real clock would change it.
  const now = new Date('2026-12-23T09:00:00Z');
  t.mock.timers.enable({ apis: ['Date'], now });
  const { createHash, createPrivateKey, createPublicKey, sign } = await import('node:crypto');
  const fixture = (path) => readFileSync(new URL(`../../../fatoora-core/tests/fixtures/sdk-parity/${path}`, import.meta.url));
  const certDer = fixture('credentials/certificate.der');
  const keyDer = fixture('credentials/private-key.der');
  const xml = loadFixture('sdk-parity/cases/simplified-invoice/input.xml');
  const privateKey = createPrivateKey({ key: keyDer, format: 'der', type: 'pkcs8' });
  // DER ECDSA-Sig-Value → 64-byte r ‖ s.
  const rawSignature = (der) => {
    const integer = (offset) => {
      const length = der[offset + 1];
      const bytes = der.subarray(offset + 2, offset + 2 + length);
      return [Buffer.concat([Buffer.alloc(32), bytes.subarray(bytes[0] === 0 ? 1 : 0)]).subarray(-32), offset + 2 + length];
    };
    const [r, next] = integer(2);
    return Buffer.concat([r, integer(next)[0]]);
  };

  const certificate = sdk.Certificate.fromDer(certDer);
  assert.equal(certificate.vatNumber, '399999999900003');
  assert.equal(certificate.invoiceTypes, '1100');
  assert.equal(certificate.permitsStandardInvoices, true);
  assert.equal(certificate.permitsSimplifiedInvoices, true);
  assert.equal(certificate.notAfter, '2029-01-09T09:19:30+00:00');
  assert.deepEqual(certificate.toDer().toUint8Array(), new Uint8Array(certDer));
  assert.equal(sdk.Certificate.fromPem(certificate.toPem()).subject, certificate.subject);

  const token = loadFixture('certs/zatca_cert_b64.txt').trim();
  for (const Csid of [sdk.ComplianceCsid, sdk.ProductionCsid]) {
    const issued = Csid.create(sdk.Environment.NonProduction, null, token, 'secret');
    assert.deepEqual(issued.certificate().toDer().toUint8Array(), new Uint8Array(certDer));
  }
  assert.equal(sdk.Certificate.fromBinarySecurityToken(token).toPem(), certificate.toPem());
  assert.throws(() => pcsid().certificate(), e => e instanceof sdk.InvalidInputError
    && e.details.type === 'binary_security_token' && e.details.reason === 'invalid_base64');

  const issuedKey = sdk.Certificate.fromBinarySecurityToken(token).publicKey();
  const spki = issuedKey.toSpkiDer().toUint8Array();
  const nodeKey = createPublicKey(privateKey);
  assert.deepEqual(Buffer.from(spki), nodeKey.export({ type: 'spki', format: 'der' }));
  assert.equal(issuedKey.toSpkiPem(), nodeKey.export({ type: 'spki', format: 'pem' }));
  const point = issuedKey.toSec1().toUint8Array();
  assert.deepEqual([point.length, point[0]], [65, 4]);
  for (const readBack of [
    sdk.PublicKey.fromSpkiDer(spki), sdk.PublicKey.fromSpkiPem(issuedKey.toSpkiPem()), sdk.PublicKey.fromSec1(point),
  ]) assert.deepEqual(readBack.toSpkiDer().toUint8Array(), spki);
  const p256 = sdk.Certificate.fromPem(loadFixture('certs/synthetic_p256.pem'));
  assert.throws(() => p256.publicKey(), e => e instanceof sdk.InvalidInputError && e.details.type === 'unsupported_key');

  const signer = sdk.InvoiceSigner.create(certificate, sdk.SigningKey.fromDer(keyDer));
  assert.throws(() => sdk.InvoiceSigner.create(certificate, sdk.SigningKey.generate()), sdk.InvalidInputError);
  const software = signer.signAt(sdk.FinalizedInvoice.fromXml(xml), now);
  // Deterministic ECDSA: the software signature is what an HSM holding the key returns.
  const hsmDer = Buffer.from(software.signature, 'base64');

  const pending = sdk.Xml.beginSigning(xml, certificate);
  const prehash = pending.prehash();
  assert.ok(prehash instanceof Uint8Array);
  const hash = createHash('sha256').update(Buffer.from(sdk.Xml.computeInvoiceHash(xml), 'base64')).digest();
  assert.deepEqual(Buffer.from(prehash), hash, 'prehash = SHA-256(invoice hash)');
  assert.equal(sdk.SignedInvoice.fromXml(pending.finishDer(hsmDer)).qrCode, software.qrCode);
  assert.throws(() => pending.finishDer(hsmDer), sdk.InvalidInputError, 'consumed');
  // `beginSigning` passes the host time, and `beginSigningAt` takes the time from the caller.
  assert.equal(typeof sdk.FinalizedInvoice.prototype.beginSigningAt, 'function');
  assert.equal(typeof sdk.Xml.beginSigningAt, 'function');

  // Node's crypto.sign hashes EC input again: the classic mistake, caught by finish.
  const doubleHashed = sdk.Xml.beginSigning(xml, certificate);
  assert.throws(() => doubleHashed.finishDer(sign(null, doubleHashed.prehash(), privateKey)), /without hashing it again/);

  const finalized = sdk.FinalizedInvoice.fromXml(xml);
  const invoicePending = finalized.beginSigning(certificate);
  assert.equal(invoicePending.finishRaw(rawSignature(hsmDer)).qrCode, software.qrCode);
  assert.deepEqual(finalized.beginSigning(certificate).prehash(), prehash, 'the invoice stays usable');

  // CSR: ECDSA-SHA256 over CertificationRequestInfo equals ECDSA over the prehash.
  const publicKey = sdk.PublicKey.fromSpkiDer(createPublicKey(privateKey).export({ type: 'spki', format: 'der' }));
  const properties = sdk.CsrProperties.fromStr(loadFixture('csr-configs/csr-config-example-EN.properties'));
  const expected = properties.build(sdk.SigningKey.fromDer(keyDer), sdk.Environment.Production);
  const csrDer = expected.toDer().toUint8Array();
  const header = csrDer[1] & 0x80 ? 2 + (csrDer[1] & 0x7f) : 2;
  const infoLength = csrDer[header + 1] & 0x80
    ? 2 + (csrDer[header + 1] & 0x7f) + Number(csrDer.subarray(header + 2, header + 2 + (csrDer[header + 1] & 0x7f)).reduce((n, b) => n * 256 + b, 0))
    : 2 + csrDer[header + 1];
  const info = csrDer.subarray(header, header + infoLength);
  const csrPending = properties.beginSigning(publicKey, sdk.Environment.Production);
  assert.deepEqual(Buffer.from(csrPending.prehash()), createHash('sha256').update(info).digest());
  // Node uses a random nonce, so compare the signed request body; finish verified the signature.
  const csr = csrPending.finishDer(sign('sha256', info, privateKey));
  assert.deepEqual(csr.toDer().toUint8Array().subarray(header, header + infoLength), info);
  const extensions = csr.extensionValuesDer();
  assert.ok(extensions.toArray().length > 0);
  assert.deepEqual(extensions.toArray()[0], extensions.get(0).toUint8Array());

  // The example signs with the host time.
  const examples = await import('../examples/sdk.mjs');
  assert.equal(await examples.signWithExternalKey(xml, certificate.toPem(), async () => hsmDer), software.xml);
});

test('renamed members have only their core names', () => {
  const rebate = sdk.Adjustment.percentOf('250', '10');
  assert.equal(rebate.value, '25');
  assert.equal(rebate.percentage, '10');
  assert.equal(rebate.suppliedAmount('25').value, '25');
  assert.throws(() => rebate.suppliedAmount('24').value, sdk.ValidationError);
  const subtotal = sdk.VatBreakdown.create(sdk.VatCategory.OutOfScope, '0', '10', '0', sdk.TaxExemption.create('VATEX-SA-OOS', 'reason'));
  assert.equal(subtotal.omitVatRate().hasVatRate, false);
  // The 0.5 names, deprecated in 0.6, are gone in 0.7.
  assert.equal(Object.hasOwn(sdk.Adjustment, 'percentage'), false);
  for (const name of ['withSuppliedAmount', 'percent']) assert.equal(name in sdk.Adjustment.prototype, false, name);
  for (const Class of [sdk.AllowanceCharge, sdk.VatBreakdown]) assert.equal('withoutVatRate' in Class.prototype, false);
});

test('value getters are read-only properties and optional text is a plain string', () => {
  for (const [name, members] of Object.entries(properties)) {
    for (const member of members) {
      const descriptor = Object.getOwnPropertyDescriptor(generated[name].prototype, member);
      assert.equal(typeof descriptor?.get, 'function', `${name}.${member}`);
      assert.equal(descriptor.set, undefined, `${name}.${member}`);
    }
  }
  const address = sdk.Address.create('SA', 'Riyadh', 'Street', '1234', '12222', null, '5678', 'Olaya');
  assert.equal(address.city, 'Riyadh');
  assert.equal(address.district, 'Olaya');
  assert.equal(address.additionalStreet, null);
  assert.equal(address.province, null);
  assert.equal(address.withProvince('Riyadh Region').province, 'Riyadh Region');
  // The 0.5 call form is a hard break: the property value is not callable.
  assert.throws(() => address.city(), TypeError);
  assert.throws(() => { 'use strict'; address.city = 'Jeddah'; }, TypeError);
  for (const [name, pairs] of Object.entries(optionalResults)) {
    for (const [member, has] of Object.entries(pairs)) {
      const descriptor = Object.getOwnPropertyDescriptor(generated[name].prototype, member);
      assert.equal(typeof descriptor?.get, 'function', `${name}.${member}`);
      assert.equal(has in generated[name].prototype, false, `${name}.${has}`);
    }
  }
  const rebate = sdk.Adjustment.percentOf('250', '10').withReason('rebate', null);
  assert.deepEqual([rebate.value, rebate.baseAmount, rebate.percentage, rebate.reason, rebate.reasonCode],
    ['25', '250', '10', 'rebate', null]);
  const invoice = sdk.SignedInvoice.fromXml(loadFixture('sdk-parity/cases/simplified-invoice/sdk-signed.xml'));
  assert.equal(typeof invoice.data().invoiceCounter, 'bigint');
  assert.equal(invoice.data().vatCategory, sdk.VatCategory.Standard);
  assert.equal(typeof invoice.totals().payableAmount, 'string');
});

test('the VAT category of an invoice is the one of its first line', () => {
  const build = (category) => {
    const b = sdk.InvoiceBuilder.create(sdk.InvoiceTypeKind.Tax, sdk.InvoiceSubType.Simplified);
    b.setId('CATEGORY'); b.setUuid('uuid'); b.setIssueDatetime('2024-01-01T12:30:00Z');
    b.setCurrency('SAR'); b.setPreviousInvoiceHash('hash'); b.setInvoiceCounter(1n);
    b.setSeller('Acme', sdk.Address.create('SA', 'Riyadh', 'King Fahd', '1234', '12222'), '399999999900003');
    b.addPaymentMeans(sdk.PaymentMeans.create('10'));
    if (category) b.setVatCategory(category);
    b.addLineItem('Medicine', '1', 'PCE', '50', '0', sdk.VatCategory.Zero);
    b.addLineItem('Notebook', '2', 'PCE', '50', '15', sdk.VatCategory.Standard);
    return b.build();
  };
  const plain = build();
  const other = build(sdk.VatCategory.Exempt);
  assert.equal(other.xml, plain.xml);
  for (const invoice of [plain, other, sdk.FinalizedInvoice.fromXml(plain.xml)]) {
    assert.equal(invoice.data().vatCategory, sdk.VatCategory.Zero);
    assert.deepEqual(invoice.totals().vatBreakdown().map((group) => [group.category, group.taxableAmount]).sort(),
      [[sdk.VatCategory.Standard, '100'], [sdk.VatCategory.Zero, '50']].sort());
  }
});

test('prepayment lines are added up and a given total is checked', () => {
  const original = sdk.OriginalInvoiceRef.create('PRE-1001', null, '2026-10-25', '09:00:00');
  const none = sdk.TaxExemption.create();
  const paid = sdk.VatBreakdown.create(sdk.VatCategory.Standard, '15', '20', '3', none);
  const mixed = sdk.InvoiceLineItem.prepayment('First advance', original, paid)
    .withTaxSubtotal(sdk.VatBreakdown.create(sdk.VatCategory.Zero, '0', '10', '0', none));
  const second = sdk.InvoiceLineItem.prepayment('Second advance', original, paid);
  assert.equal(second.documentReferences()[0].documentTypeCode, '386');
  const build = (prepaid) => {
    const b = sdk.InvoiceBuilder.create(sdk.InvoiceTypeKind.Tax, sdk.InvoiceSubType.Simplified);
    b.setId('PREPAID'); b.setUuid('uuid'); b.setIssueDatetime('2024-01-01T12:30:00Z');
    b.setCurrency('SAR'); b.setPreviousInvoiceHash('hash'); b.setInvoiceCounter(1n);
    b.setSeller('Acme', sdk.Address.create('SA', 'Riyadh', 'King Fahd', '1234', '12222'), '399999999900003');
    b.addPaymentMeans(sdk.PaymentMeans.create('10'));
    b.addLineItem('Item', '1', 'PCE', '100', '15', sdk.VatCategory.Standard);
    b.addItem(mixed); b.addItem(second);
    if (prepaid !== undefined) b.setPrepaidAmount(prepaid);
    return b.build().totals();
  };
  for (const totals of [build(), build('56')]) {
    assert.deepEqual([totals.prepaidAmount, totals.payableAmount], ['56', '59']);
  }
  for (const wrong of ['0', '55.99']) {
    assert.throws(() => build(wrong), (e) => e instanceof sdk.ValidationError
      && e.details.issues[0].field === 'prepaid_amount' && e.details.issues[0].kind === 'mismatch');
  }
});

test('property getters throw the typed errors at the caller', () => {
  const invoice = sdk.SignedInvoice.fromXml(loadFixture('sdk-parity/cases/simplified-invoice/sdk-signed.xml'));
  invoice.intoXml();
  let error;
  try { void invoice.qrCode; }
  catch (caught) { error = caught; }
  assert.ok(error instanceof sdk.FatooraError, String(error));
  assert.doesNotMatch(error.stack.split('\n')[1], /patch\.mjs|errors\.mjs/);
});
