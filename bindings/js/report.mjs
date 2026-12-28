// Internal: copies native validation reports into plain data and checks the options of
// both validations, for errors.mjs, index.mjs and patch.mjs.

// By tag: a `Date` of another realm is not an instance of this one's.
export const isDate = (value) => Object.prototype.toString.call(value) === '[object Date]';

/** Options as an object. A time passed directly must not be taken for "now". */
export function checkedOptions(options, expected) {
  if (typeof options !== 'object' || Array.isArray(options) || isDate(options)) {
    throw new TypeError(`options must be ${expected}`);
  }
  return options;
}

/** An `evaluatedAt` option as text; Rust checks its format. */
export function evaluatedAtText(value) {
  if (isDate(value)) return Date.prototype.toISOString.call(value);
  if (typeof value !== 'string') throw new TypeError('evaluatedAt must be a Date or an RFC 3339 string');
  return value;
}

function location(finding) {
  const kind = finding.locationKind;
  if (kind === null) return null;
  switch (kind.value) {
    case 'Field': case 'XPath': return { kind: kind.value, path: finding.locationPath };
    case 'Xml': return { kind: 'Xml', line: finding.locationLine, column: finding.locationColumn };
    default: return { kind: kind.value };
  }
}

/** One native finding as plain data. */
export function finding(native) {
  return {
    code: native.code, severity: native.severity.value, layer: native.layer.value,
    message: native.message, assertionSite: native.assertionSite, location: location(native),
  };
}

function stage(native) {
  const provenance = native.provenance();
  return {
    stage: native.stage.value,
    status: native.status.value,
    provenance: provenance === null ? null : { stylesheet: provenance.stylesheet, sha256: provenance.sha256 },
    evaluatedAssertions: native.evaluatedAssertions(),
    findings: native.findings().map(finding),
  };
}

/** Copy the native report of a run before issuance into plain data. */
export function issuanceReport(native) {
  return {
    outcome: native.outcome.value,
    profileReport: report(native.profileReport()),
    additionalFindings: native.additionalFindings().map(finding),
  };
}

/** Copy a native report into plain data once, so no WASM handle outlives the call. */
export function report(native) {
  return {
    schemaVersion: native.schemaVersion,
    profile: native.profile,
    evaluatedAt: native.evaluatedAt,
    isComplete: native.isComplete,
    hasErrors: native.hasErrors,
    isValid: native.isValid,
    stages: native.stages().map(stage),
  };
}
