// Internal: adapts the generated classes in place: typed errors, `create`,
// value getters as properties, fallible optional strings merged from their
// `*Present` pairs, byte results as `Uint8Array` copies and unsigned 64-bit
// integers that never wrap (see members.mjs).
// Both `fatoority` and `fatoority/raw` import this module, so the classes
// behave the same through either entry point and instances returned anywhere
// share one prototype.
import * as generated from './generated/index.mjs';
import { FatooraError, fromBindingError } from './errors.mjs';
import { checkedOptions, evaluatedAtText, finding, isDate, issuanceReport } from './report.mjs';
import { installDecodeResponse, installRenewalOutcome, installStaticDecodeResponse } from './http.mjs';
import { byteResults, checkedArguments, hostTimeMethods, lists, optionalResults, properties } from './members.mjs';

const { BindingError } = generated;
const wrapped = Symbol('fatoority.wrapped');

function translate(error) {
  // Generated code throws `Error('BindingError: ...', { cause: BindingError })`.
  if (error instanceof Error && !(error instanceof FatooraError) && error.cause instanceof BindingError) {
    return fromBindingError(error.cause);
  }
  return error;
}

/**
 * Return `fn` under `name`, converting its result and throwing the typed errors
 * of errors.mjs with a stack that starts at the caller.
 */
function adapt(name, fn, convert) {
  const adapter = {
    // A method shorthand keeps `this` and the name, without a prototype.
    [name](...args) {
      try { return convert(fn.apply(this, args)); }
      catch (error) {
        const typed = translate(error);
        if (typed !== error) Error.captureStackTrace?.(typed, adapter); // V8 only
        throw typed;
      }
    },
  }[name];
  adapter[wrapped] = true;
  return adapter;
}

// WASM returns an unsigned 64-bit integer as a signed bigint.
const unsigned = (value) => (typeof value === 'bigint' ? BigInt.asUintN(64, value) : value);

function adaptMembers(target, skip, shape = {}) {
  const { properties = [], optionals = {}, booleans = [] } = shape;
  // `x` is null when `xPresent` is false; `xPresent` itself is not public.
  const present = {};
  for (const [name, has] of Object.entries(optionals)) {
    present[name] = target[has];
    delete target[has];
  }
  for (const name of Object.getOwnPropertyNames(target)) {
    if (skip.has(name)) continue;
    const descriptor = Object.getOwnPropertyDescriptor(target, name);
    if (typeof descriptor.value !== 'function' || descriptor.value[wrapped]) continue; // getters, enum singletons
    const convert = booleans.includes(name) ? Boolean : unsigned;
    const has = present[name];
    const value = descriptor.value;
    const fn = has ? function (...args) { return has.call(this) ? value.apply(this, args) : null; } : value;
    const adapted = adapt(name, fn, convert);
    if (properties.includes(name)) {
      // A getter needs no arguments, so the adapter serves as one directly.
      Object.defineProperty(target, name, { get: adapted, enumerable: false, configurable: true });
    } else {
      Object.defineProperty(target, name, { ...descriptor, value: adapted });
    }
  }
}

// Diplomat's JS backend returns plain `bool` results as the WASM integer
// 0/1 although the declarations say `boolean`. tests/runtime.test.mjs checks
// this list against every `(): boolean` instance method in the declarations.
export const integerBooleanMethods = {
  AllowanceCharge: ['hasVatRate'],
  BytesList: ['isEmpty'],
  Certificate: ['permitsStandardInvoices', 'permitsSimplifiedInvoices'],
  HttpResponse: ['isComplete'],
  InvoiceLineItem: ['hasVatRate', 'hasTaxTotal', 'hasGrossAmount'],
  PaymentMeans: ['hasAccount'],
  ValidationResponse: ['shouldResendToConfirm'],
  VatBreakdown: ['hasVatRate'],
  ZatcaValidationReport: ['isComplete', 'hasErrors', 'isValid'],
};

const argumentChecks = {
  // WASM wraps integers modulo 2^64. Like WASM, `asUintN` throws a TypeError for a number
  // and reads a decimal string, so the comparison is loose.
  u64(value) {
    if (BigInt.asUintN(64, value) != value) {
      throw new RangeError(`${value} is not between 0 and ${2n ** 64n - 1n}`);
    }
  },
  // WASM keeps the low 16 bits, which would read an impossible status as another one.
  status(value) {
    if (typeof value !== 'number') throw new TypeError('status must be a number');
    if (!Number.isInteger(value) || value < 0 || value > 0xffff) throw new RangeError(`status must be an HTTP status, got ${value}`);
  },
  // Anything else without a `length`, such as an `ArrayBuffer`, would be read as empty.
  bytes(value) {
    // By tag: a `Uint8Array` of another realm is not an instance of this one's.
    if (!Array.isArray(value) && Object.prototype.toString.call(value) !== '[object Uint8Array]') {
      throw new TypeError('expected a Uint8Array or an array of byte values');
    }
  },
};

/** Check the arguments of the methods in `checkedArguments` before WASM converts them. */
function checkArguments(className, value) {
  for (const [key, checks] of Object.entries(checkedArguments[className] ?? {})) {
    const target = key.startsWith('static ') ? value : value.prototype;
    const name = key.replace('static ', '');
    const method = target[name];
    if (typeof method !== 'function') throw new Error(`${className}.${name} is missing`);
    const checked = { [name](...args) {
      for (const [index, kind] of Object.entries(checks)) argumentChecks[kind](args[index]);
      return method.apply(this, args);
    } }[name];
    Object.defineProperty(target, name, { value: checked, writable: true, configurable: true });
  }
}

const staticSkip = new Set(['length', 'name', 'prototype']);
const prototypeSkip = new Set(['constructor']);

for (const [className, value] of Object.entries(generated)) {
  if (typeof value !== 'function' || value === BindingError) continue;
  if (typeof value.getAllEntries === 'function') { // an enum class, such as `InvoiceFlag.bit`
    adaptMembers(value.prototype, prototypeSkip, { properties: properties[className] ?? [] });
    value.prototype.toString = function () { return this.value; };
    value.prototype.toJSON = function () { return this.value; };
    continue;
  }
  checkArguments(className, value);
  // Diplomat names a Rust `new` constructor `new_`; the public name is `create`.
  // Rename it before adapting so `create` reports errors at the caller.
  const generatedNew = value.new_;
  if (typeof generatedNew === 'function') {
    if (Object.hasOwn(value, 'create')) throw new Error(`${className} already has create`);
    const create = { create(...args) { return generatedNew.apply(this, args); } }.create;
    Object.defineProperty(value, 'create', { value: create, writable: true, configurable: true });
    delete value.new_;
  }
  // Diplomat copies a `&[u8]` result into a `number[]`; the public method
  // (`Bytes.toUint8Array`) returns a `Uint8Array` copy instead.
  for (const [generatedName, name] of Object.entries(byteResults[className] ?? {})) {
    const slice = value.prototype[generatedName];
    if (typeof slice !== 'function') throw new Error(`${className}.${generatedName} is missing`);
    const copy = { [name]() { return Uint8Array.from(slice.call(this)); } }[name];
    if (name !== generatedName) delete value.prototype[generatedName];
    Object.defineProperty(value.prototype, name, { value: copy, writable: true, configurable: true });
  }
  // WASM has no clock: `x(...)` is `xAt(..., signingTime)` with the host's current time.
  for (const [key, name] of Object.entries(hostTimeMethods[className] ?? {})) {
    const isStatic = key.startsWith('static ');
    const generatedName = key.replace('static ', '');
    const target = isStatic ? value : value.prototype;
    const withTime = target[generatedName];
    if (typeof withTime !== 'function') throw new Error(`${className}.${generatedName} is missing`);
    const now = { [name](...args) { return withTime.call(this, ...args, new Date().toISOString()); } }[name];
    Object.defineProperty(target, name, { value: now, writable: true, configurable: true });
    // `xAt` takes the time from the caller, as a `Date` or as RFC 3339 text.
    const at = {
      [generatedName](...args) {
        if (args.length !== withTime.length) throw new TypeError(`${className}.${generatedName} takes ${withTime.length} arguments`);
        const time = args.pop();
        // By tag and with the intrinsic methods: a `Date` of another realm is one too.
        if (isDate(time)) {
          if (Number.isNaN(Date.prototype.getTime.call(time))) throw new TypeError('signingTime is an invalid Date');
          return withTime.call(this, ...args, Date.prototype.toISOString.call(time));
        }
        if (typeof time !== 'string') throw new TypeError('signingTime must be a Date or an RFC 3339 string');
        return withTime.call(this, ...args, time);
      },
    }[generatedName];
    Object.defineProperty(target, generatedName, { value: at, writable: true, configurable: true });
  }
  adaptMembers(value, staticSkip);
  // Value getters become read-only properties and `*Present` pairs nullable strings
  // (members.mjs, generated by scripts/generate_js_facade.py).
  adaptMembers(value.prototype, prototypeSkip, {
    properties: properties[className], optionals: optionalResults[className],
    booleans: integerBooleanMethods[className],
  });
}

/** Replace methods with handwritten ones (`REPLACED` in scripts/generate_js_facade.py). */
function replaceMethods(target, methods) {
  for (const [name, value] of Object.entries(methods)) {
    Object.defineProperty(target, name, { value, writable: true, configurable: true });
  }
}

// Each pair of a length and an item by index gets one method that returns an array.
for (const [className, methods] of Object.entries(lists)) {
  const { prototype } = generated[className];
  for (const [name, [length, item, kind, variant]] of Object.entries(methods)) {
    const itemAt = prototype[item];
    if (typeof itemAt !== 'function' || !(length in prototype)) throw new Error(`${className}.${item} is missing`);
    replaceMethods(prototype, {
      [name](only) {
        // `paymentMeans(index)` is one item, and `paymentMeans()` the list.
        if (name === item && only !== undefined) return itemAt.call(this, only);
        const items = [];
        for (let index = 0, end = this[length]; index < end; index++) {
          if (!kind || this[kind](index).value === variant) items.push(itemAt.call(this, index));
        }
        return items;
      },
    });
  }
}
replaceMethods(generated.BytesList.prototype, {
  toArray() { return Array.from({ length: this.len() }, (_, index) => this.get(index).toUint8Array()); },
});

const { setIssueDatetime, setIssueDatetimeRfc3339 } = generated.InvoiceBuilder.prototype;
delete generated.InvoiceBuilder.prototype.setIssueDatetimeRfc3339;
replaceMethods(generated.InvoiceBuilder.prototype, {
  setIssueDatetime(value) {
    return isDate(value) ? setIssueDatetimeRfc3339.call(this, Date.prototype.toISOString.call(value)) : setIssueDatetime.call(this, value);
  },
});

const { LocallyValidatedInvoice, SignedInvoice } = generated;
const { validateForIssuance } = SignedInvoice.prototype;
const { report: nativeReport, warning, warningsLen } = LocallyValidatedInvoice.prototype;
replaceMethods(SignedInvoice.prototype, {
  // WASM has no clock, so the host supplies the time.
  validateForIssuance(position, options) {
    const { evaluatedAt } = checkedOptions(options ?? {}, 'an object, such as { evaluatedAt }');
    return validateForIssuance.call(this, position, evaluatedAtText(evaluatedAt ?? new Date()));
  },
});
delete LocallyValidatedInvoice.prototype.warningsLen;
delete LocallyValidatedInvoice.prototype.warning;
replaceMethods(LocallyValidatedInvoice.prototype, {
  report() { return issuanceReport(nativeReport.call(this)); },
  warnings() {
    return Array.from({ length: warningsLen.call(this) }, (_, index) => finding(warning.call(this, index)));
  },
});

installDecodeResponse(generated.InvoiceRequest);
installDecodeResponse(generated.ComplianceRequest);
installDecodeResponse(generated.ProductionRequest);
installDecodeResponse(generated.RenewalRequest);
installRenewalOutcome(generated.RenewalRequest);
for (const type of [generated.ValidationResponse, generated.ComplianceCsid, generated.ProductionCsid, generated.RenewalOutcome]) {
  installStaticDecodeResponse(type);
}
