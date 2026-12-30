#!/usr/bin/env python3
"""Generate the C# bindings: raw Diplomat output plus the idiomatic facade pass.

The Diplomat C# fork (mqqz/diplomat, see the dotnet README) emits one managed
wrapper class per FFI opaque. Those wrappers already own the native handle,
implement ``IDisposable`` and track borrow lifetimes, so instead of wrapping
them a second time this script rewrites the generated wrappers in place:

* value getters (zero-argument instance methods returning a string, number,
  bool or enum, optional or not) become read-only properties;
  methods returning native-owned ``IDisposable`` snapshots stay methods so
  ownership (``using``) remains explicit, as do ``To*``/``Into*`` conversions and
  ``Compute*`` calculations;
* a method in ``scripts/deprecations.py`` is marked ``[Obsolete]``;
* a length and the item at an index (``scripts/bridge_lists.py``) become one read-only list
  of plain ``<Class>Data`` records, and the pair is marked ``[Obsolete]``;
* a method that takes such an object also takes its ``<Class>Data``, so that an item of a list
  can go into another invoice. The copy keeps the exact value as JSON for this, and the JSON
  members of the bridge (``JSON_METHODS``) are internal;
* the last nullable parameters are optional;
* a fallible string getter ``X`` with an ``XPresent`` sibling (the FFI's
  ``x_present``/``x`` pair, see docs/development/diplomat.md) becomes one
  ``string?`` property that is null when ``XPresent`` is false; ``XPresent``
  is private;
* every decimal the Rust FFI parses (``decimal(param, ...)``) or returns
  (a ``fatoora_core`` getter typed ``Decimal``) is ``decimal`` in C#,
  converted with the invariant culture (never through ``double``);
* string inputs are encoded with a strict UTF-8 encoder, so unpaired
  surrogates throw ``EncoderFallbackException`` instead of becoming U+FFFD;
* an enum argument outside the enum throws ``ArgumentOutOfRangeException``: C# casts
  any integer to an enum, which is undefined behavior once it is a Rust enum;
* the members in ``SUMMARIES`` get a summary, because the generator copies no comments;
* native errors are thrown as ``FatooraException`` subclasses (see
  ``bindings/dotnet/src/Errors.cs``) and the wrappers in ``INTERNAL`` become internal;
* the Rust ``new`` constructors become ``Create`` factory methods, matching
  the Kotlin and JavaScript packages;
* raw overloads in ``PRIVATE_METHODS``, which take milliseconds or a time as text, become
  private helpers behind the ``TimeSpan``, ``DateTimeOffset``, header and ``Send`` overloads in
  ``bindings/dotnet/src``;
* owned native byte buffers (``RustVec``) are copied into ``byte[]`` and freed
  at once, so ``RustVec`` stays internal.

Decimal members are derived from the Rust sources, so new FFI members are
picked up without editing this script.
"""
import argparse
import os
from pathlib import Path
import re
import subprocess
import tempfile

import bridge_lists
import deprecations

ROOT = Path(__file__).resolve().parents[1]
FFI = ROOT / "fatoora-ffi/src"
CORE = ROOT / "fatoora-core/src"

VALUE_TYPES = {"string", "bool", "byte", "ushort", "int", "uint", "ulong", "nuint"}
METHOD_PREFIXES = ("To", "Into", "As", "Compute")
SIGNATURE = re.compile(
    r"^    public (?P<static>static )?(?P<ret>[\w<>\[\]?]+) (?P<name>\w+)\((?P<params>.*)\)$")
# Raw members wrapped by hand-written idiomatic overloads: (Class, Method) -> private name.
PRIVATE_METHODS = {
    ("InvoiceBuilder", "SetIssueDatetimeRfc3339"): "SetIssueDatetimeRfc3339",
    ("SignedInvoice", "ValidateForIssuance"): "ValidateForIssuanceAt",
    ("InvoiceSigner", "SignAt"): "SignAtText",
    ("InvoiceSigner", "SignXmlAt"): "SignXmlAtText",
    ("FinalizedInvoice", "BeginSigningAt"): "BeginSigningAtText",
    ("Xml", "BeginSigningAt"): "BeginSigningAtText",
    ("Xml", "ValidateZatcaWithPreviousInvoiceHash"): "ValidateZatcaWithPreviousInvoiceHash",
    ("ZatcaClient", "WithTimeout"): "WithTimeoutMilliseconds",
    ("ZatcaHttpResponse", "AddHeader"): "AddHeader",
    ("ZatcaHttpResponse", "MarkIncomplete"): "MarkIncomplete",
    ("ZatcaHttpResponse", "MarkTooLarge"): "MarkTooLarge",
    ("ZatcaHttpResponse", "ExceededLimit"): "ExceededLimitBytes",
    ("ZatcaHttpResponse", "New"): "CreateWithoutHeaders",
    ("ZatcaHttpResponse", "RetryAfterSeconds"): "RetryAfterSeconds",
} | {("ZatcaClient", f"Send{kind}Request"): f"Send{kind}Request"
     for kind in ("Compliance", "Invoice", "Production", "Renewal")}
# Summaries of generated members, which have none otherwise: (Class, Method) -> lines.
LANGUAGE = (
    '<paramref name="acceptLanguage"/> is the language of ZATCA\'s messages: <c>en</c>, the default, or',
    '<c>ar</c>, with or without a region. Another value throws an <see cref="InvalidInputException"/>.')
STORED = (
    'a restart, with <see cref="ZatcaHttpResponse.Create"/>. <paramref name="environment"/> is the one the',
    "request went to: the response does not say it. The body has the token and secret, so protect it like",
    'the credentials. If the part with them is missing, this throws a <see cref="NetworkException"/>.')
SUMMARIES = {
    ("ZatcaClient", "RenewCsid"): (
        "Renew production credentials with a new CSR and one-time password.", *LANGUAGE),
    ("ZatcaClient", "PrepareRenewCsid"): (
        'Prepare <see cref="RenewCsid"/> for <c>Send</c> or your own HTTP code.', *LANGUAGE),
    ("ZatcaClient", "ReportSimplifiedInvoice"): ("Report a simplified invoice.", *LANGUAGE),
    ("ZatcaClient", "PrepareReportSimplifiedInvoice"): (
        'Prepare <see cref="ReportSimplifiedInvoice"/> for <c>Send</c> or your own HTTP code.', *LANGUAGE),
    ("ZatcaClient", "ClearStandardInvoice"): (
        "Clear a standard invoice, credit note or debit note. If it throws a",
        '<see cref="ClearanceDisabledException"/>, pass the same invoice to',
        '<see cref="ReportStandardInvoice"/>. Only the English message is recognised, so leave',
        '<paramref name="acceptLanguage"/> null, or <c>en</c>.'),
    ("ZatcaClient", "PrepareClearStandardInvoice"): (
        'Prepare <see cref="ClearStandardInvoice"/> for <c>Send</c> or your own HTTP code. Leave',
        '<paramref name="acceptLanguage"/> null, or <c>en</c>: a',
        '<see cref="ClearanceDisabledException"/> is only recognised in English.'),
    ("ZatcaClient", "ReportStandardInvoice"): (
        "Report a standard invoice, credit note or debit note while ZATCA has disabled clearance.",
        'Use it only after <see cref="ClearStandardInvoice"/> threw a',
        '<see cref="ClearanceDisabledException"/> for this invoice, and pass the same signed invoice.',
        'The response has no cleared invoice. HTTP 409 is an <see cref="ApiException"/> here,',
        "although the invoice may already be reported: read the message.", *LANGUAGE),
    ("ZatcaClient", "PrepareReportStandardInvoice"): (
        'Prepare <see cref="ReportStandardInvoice"/> for <c>Send</c> or your own HTTP code. Use it only',
        'after the clearance of this invoice threw a <see cref="ClearanceDisabledException"/>.', *LANGUAGE),
    ("InvoiceOperation", "StandardReporting"): (
        "Reporting of a standard invoice while ZATCA has disabled clearance. Unlike for a simplified",
        "invoice, HTTP 409 is an error."),
    ("ComplianceCsid", "DecodeResponse"): (
        "Decode the response to a request for compliance credentials, for example one stored before", *STORED),
    ("ProductionCsid", "DecodeResponse"): (
        "Decode the response to a first request for production credentials, for example one stored before",
        *STORED, 'Decode a renewal with <see cref="RenewalOutcome.DecodeResponse"/> instead.'),
    ("ValidationResponse", "DecodeResponse"): (
        'Decode the response to <paramref name="operation"/>, for example one stored before a restart, with',
        '<see cref="ZatcaHttpResponse.Create"/>. The result is the same as from the client or the prepared',
        "request. A status or operation inside the body is ignored. An incomplete response is never",
        'accepted and never a duplicate: it is a <see cref="NetworkException"/> if the body matters.'),
    ("ValidationResponse", "ShouldResendToConfirm"): (
        "Whether ZATCA may have the reported or cleared invoice, and sending the same signed XML again is",
        'the way to find out: the <see cref="Outcome"/> is unknown. If the second answer is the same, look',
        "into it yourself. ZATCA only recognises a duplicate for 24 hours. <c>false</c> for a compliance",
        "check, which neither reports nor clears the invoice. For a request without a response, see",
        '<see cref="FatooraException.ShouldResendToConfirm"/>.'),
    ("ValidationResponse", "MatchClearedInvoice"): (
        "The cleared invoice, after checking that ZATCA accepted it and that it is the submitted one.",
        "<c>null</c> means that ZATCA accepted the invoice and did not return it. A",
        '<see cref="ClearedInvoiceException"/> does not mean that ZATCA rejected the invoice.'),
}
# Wrappers only used by the hand-written code in bindings/dotnet/src: `FatooraException`
# replaces the first, and `ZatcaClientOptions` the second.
INTERNAL = {"BindingError", "ZatcaClientBuilder"}
# Raw classes hidden behind a hand-written type of the same name in bindings/dotnet/src:
# the wrapper becomes the internal Native<Name>, converted with <Name>.FromNative.
HANDWRITTEN = ("RenewalOutcome",)
# The exact value of an object as text, with which its plain copy becomes the object again.
JSON_METHODS = {"ToJson", "FromJson"}
# A list cannot have the name of the method that it replaces.
LIST_NAMES = {("InvoiceData", "payment_means"): "PaymentMeansList", ("InvoiceTotals", "vat_breakdown"): "VatBreakdowns"}
THROW = "throw new BindingErrorException(new BindingError(result.Err));"


def pascal(snake):
    return "".join(part[:1].upper() + part[1:] for part in snake.split("_"))


DEPRECATED = deprecations.by_name(pascal)
UNREPLACED = deprecations.unreplaced(pascal)
ITEM_TYPES = {}  # {(Class, item method): the class of the items}, filled from the generated methods.


def list_name(owner, name):
    return LIST_NAMES.get((owner, name), pascal(name))


def camel(snake):
    value = pascal(snake)
    value = value[:1].lower() + value[1:]
    return "@" + value if value in {"base", "string", "object", "params"} else value


def rust_functions():
    """Yield (opaque, function, params, body, bridged) for every method in fatoora-ffi."""
    for path in sorted(FFI.glob("*.rs")):
        current = None
        functions = []
        for line in path.read_text().splitlines():
            impl = re.match(r"^\s*impl (?:ffi::)?(\w+) \{", line)
            if impl:
                current = impl.group(1)
                continue
            function = re.match(r"^(\s*)(pub )?fn (\w+)\(", line)
            if function and current:
                bridged = function.group(1) == " " * 8 and bool(function.group(2))
                functions.append([current, function.group(3), bridged, []])
            elif re.match(r"^(    )?\}", line):
                current = None
            if functions and current:
                functions[-1][3].append(line)
        for opaque, name, bridged, lines in functions:
            body = "\n".join(lines)
            signature = body.split("{", 1)[0]
            arguments = signature[signature.index("(") + 1:signature.rindex(")")]
            params = re.findall(r"(?:^|,)\s*(?:mut )?(\w+)\s*:", arguments)
            yield opaque, name, params, body, bridged


def decimal_members():
    """Return (inputs, outputs) as {(Class, Method): {param}} and {(Class, Method)}."""
    core_getters = set(re.findall(
        r"pub fn (\w+)\(&self\) -> (?:Option<|Result<)?Decimal\b",
        "\n".join(p.read_text() for p in CORE.rglob("*.rs"))))
    functions = list(rust_functions())
    decimals = {(o, n): set(re.findall(r"\bdecimal\(\s*(\w+)\s*,", b)) for o, n, _, b, _ in functions}
    params = {(o, n): p for o, n, p, _, _ in functions}
    changed = True
    while changed:  # Follow parameters forwarded to private helpers.
        changed = False
        for opaque, name, _, body, _ in functions:
            for callee, args in re.findall(r"\bSelf::(\w+)\(([^()]*)\)", body):
                callee_params = params.get((opaque, callee), [])
                for arg, param in zip((a.strip() for a in args.split(",")), callee_params):
                    if param in decimals[(opaque, callee)] and arg not in decimals[(opaque, name)]:
                        decimals[(opaque, name)].add(arg)
                        changed = True
    inputs, outputs = {}, set()
    for opaque, name, own, body, bridged in functions:
        if not bridged:
            continue
        key = (opaque, pascal(name))
        found = decimals[(opaque, name)] & set(own)
        if found:
            inputs[key] = {camel(p) for p in found}
        signature = body.split("{", 1)[0]
        if "&self" in signature and "DiplomatWrite" in signature:
            called = set(re.findall(r"\.(\w+)\(\)", body))
            if called & core_getters:
                outputs.add(key)
    return inputs, outputs


def split_params(params):
    return [p.strip() for p in params.split(",")] if params.strip() else []


def documented(text):
    """Shared documentation text as lines of C# XML documentation."""
    text = text.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;")
    text = re.sub(r"`null`|\bnull\b", '<see langword="null"/>', text)
    text = re.sub(r"\[(\w+)\]", lambda m: f'<see cref="{pascal(m[1])}"/>', text)
    return re.sub(r"`([^`]+)`", r"<c>\1</c>", text).splitlines()


def list_members(owner, docs):
    """The list properties of a class: {length method: lines}."""
    result = {}
    for entry in (e for e in bridge_lists.LISTS if e.owner == owner):
        length, item, name = pascal(entry.length), pascal(entry.item), list_name(owner, entry.name)
        field = f"_{name[:1].lower()}{name[1:]}"
        kind = ""
        if entry.kind:
            method, variant = map(pascal, entry.kind)
            kind = f", index => {method}(index) == global::Fatoora.{method}.{variant}"
        element = ITEM_TYPES[owner, item]
        copy = "item => item" if element == "string" else f"item => new {element}Data(item)"
        element = element if element == "string" else f"{element}Data"
        result.setdefault(length, []).extend((
            f"    private IReadOnlyList<{element}>? {field};",
            "",
            *summary(documented(docs(owner, entry.name))),
            "    /// <remarks>The items are copies: they stay valid after <see cref=\"Dispose\"/>, and have nothing to dispose.</remarks>",
            "    /// <exception cref=\"FatooraException\"></exception>",
            f"    public IReadOnlyList<{element}> {name}",
            "    {",
            "        get",
            "        {",
            "#pragma warning disable CS0618 // The list replaces these members.",
            f"            var length = {length}; // Throws after Dispose, also when the copy exists.",
            f"            return {field} ??= PlainData.List(length, {item}, {copy}{kind});",
            "#pragma warning restore CS0618",
            "        }",
            "    }",
            "",
        ))
    return result


def data_record(name, members, docs):
    """A plain copy of a class. `members`: {method: (type, whether it is a property)}, without parameters."""
    lists = {pascal(e.length) for e in bridge_lists.LISTS if e.owner == name}
    fields = []
    for method, (ret, is_property) in members.items():
        base, optional = ret.rstrip("?"), "?" if ret.endswith("?") else ""
        if method in lists or method in JSON_METHODS:
            continue
        if base in bridge_lists.DATA:
            if base == name:
                continue  # A changed copy of the object itself.
            wrap = "Optional" if optional else "Copy"
            fields.append((method, f"{base}Data{optional}", f"PlainData.{wrap}(native.{method}(), item => new {base}Data(item))"))
        elif not is_property:
            raise SystemExit(f"{name}.{method}: unexpected member of a plain copy")
        elif base == "nuint":
            fields.append((method, "int", f"checked((int)native.{method})"))
        else:
            fields.append((method, ret, f"native.{method}"))
    snake = {method: re.sub(r"(?<!^)([A-Z])", r"_\1", method).lower() for method, *_ in fields}
    for entry in (e for e in bridge_lists.LISTS if e.owner == name):
        element = ITEM_TYPES[name, pascal(entry.item)]
        element = element if element == "string" else f"{element}Data"
        exposed = list_name(name, entry.name)
        snake[exposed] = entry.name
        fields.append((exposed, f"IReadOnlyList<{element}>", f"native.{exposed}"))
    json = "ToJson" in members
    about = documented(docs(name, None))
    lines = [
        "// <auto-generated/> by scripts/generate_dotnet.py", "", "using System.Collections.Generic;", "",
        "namespace Fatoora;", "", "#nullable enable", "",
        *(line[4:] for line in summary(about)),
        f"/// <remarks>Plain data copied from <see cref=\"{name}\"/>, with nothing to dispose.</remarks>",
        f"public sealed record {name}Data", "{",
        f"    internal {name}Data({name} native)", "    {",
        *(f"        {field} = {value};" for field, _, value in fields),
        *(["        json = new ExactJson(native.ToJson());"] if json else []), "    }",
    ]
    if json:
        lines += ["", "    private readonly ExactJson json;", "",
                  f"    internal {name} ToNative() => {name}.FromJson(json.Text);"]
    for field, kind, _ in fields:
        lines += ["", *summary(documented(docs(name, snake[field]))), f"    public {kind} {field} {{ get; }}"]
    return "\n".join([*lines, "}", ""])


def copy_overload(static, ret, name, params):
    """The method for plain copies in place of the objects, or nothing if it takes no such object."""
    pairs = [param.split(maxsplit=1) for param in params]
    copies = {param for kind, param in pairs if kind in bridge_lists.DATA}
    if not copies:
        return []
    if any(kind.rstrip("?") in bridge_lists.DATA and kind.endswith("?") for kind, _ in pairs):
        raise SystemExit(f"{name}: null would fit both the object and its copy")
    objects = " and ".join(f'<see cref="{kind}"/>' for kind in
                           dict.fromkeys(kind for kind, param in pairs if param in copies))
    declared = ", ".join(f"{kind}Data {param}" if param in copies else f"{kind} {param}" for kind, param in pairs)
    call = f"{name}({', '.join(f'{param}Object' if param in copies else param.split()[0] for _, param in pairs)})"
    return [
        "",
        *summary([f'Like the other <c>{name}</c>, for {"copies" if len(copies) > 1 else "a copy"} of {objects},',
                  "such as an item of a list."]),
        '    /// <exception cref="FatooraException"></exception>',
        f"    public {static}{ret} {name}({declared})",
        "    {",
        *(f"        ArgumentNullException.ThrowIfNull({param});" for _, param in pairs if param in copies),
        *(f"        using var {param}Object = {param}.ToNative();" for _, param in pairs if param in copies),
        f"        {'' if ret == 'void' else 'return '}{call};",
        "    }",
    ]


def summary(lines):
    return [f"    /// {line}" for line in ("<summary>", *lines, "</summary>")]


def transform_class(name, text, inputs, outputs, enums, docs):
    """Return the text, the methods found, and the members without parameters."""
    lines = text.split("\n")
    result = []
    index = 0
    seen = set()
    members = {}
    for entry in (e for e in bridge_lists.LISTS if e.owner == name):
        ITEM_TYPES[name, pascal(entry.item)] = next(
            m["ret"] for m in map(SIGNATURE.match, lines) if m and m["name"] == pascal(entry.item))
    lists = list_members(name, docs)
    replaced = {pascal(method): " or ".join(list_name(name, item) for item in names)
                for (owner, method), names in bridge_lists.deprecated().items() if owner == name}
    if name == bridge_lists.BYTES_LIST[0]:
        replaced = {pascal(method): "ToList()" for method in bridge_lists.BYTES_LIST[1:]}
    list_only = {pascal(method) for owner, method in bridge_lists.LIST_ONLY if owner == name}
    methods = {m["name"]: m["ret"] for m in map(SIGNATURE.match, lines) if m and not m["params"]}
    # `x_present`/`x` pairs: a fallible optional string the FFI cannot return as Option.
    optional_pairs = {m for m, ret in methods.items() if ret == "string" and methods.get(m + "Present") == "bool"}
    hidden = {m + "Present" for m in optional_pairs}
    while index < len(lines):
        line = lines[index]
        match = SIGNATURE.match(line)
        if not match or match["name"] in {name, "Dispose"}:
            result.append(line)
            index += 1
            continue
        end = lines.index("    }", index)
        body = lines[index + 2:end]
        method, ret, params = match["name"], match["ret"], split_params(match["params"])
        key = (name, method)
        seen.add(key)
        if key in SUMMARIES:
            start = len(result)
            while result[start - 1].startswith("    ///"):
                start -= 1
            result[start:start] = summary(SUMMARIES[key])

        # Decimal inputs.
        for param in inputs.get(key, ()):
            position = next((i for i, p in enumerate(params) if p.split()[-1] == param), None)
            if position is None or params[position].split()[0] not in {"string", "string?"}:
                raise SystemExit(f"{name}.{method}: decimal parameter {param} not found")
            params[position] = params[position].replace("string", "decimal", 1)
            body = [b for b in body if f"throw new ArgumentNullException(nameof({param}))" not in b]
            body = [b.replace(f"Diplomat.Utf8.Clone({param})", f"Diplomat.Utf8.Clone(FatooraDecimal.Format({param}))")
                    for b in body]
            if not any(f"FatooraDecimal.Format({param})" in b for b in body):
                raise SystemExit(f"{name}.{method}: unexpected conversion of {param}")

        # Decimal results become decimals.
        is_decimal = key in outputs
        if is_decimal and ret not in {"string", "string?"}:
            raise SystemExit(f"{name}.{method}: decimal result has unexpected type {ret}")
        if is_decimal:
            ret = ret.replace("string", "decimal")
            body = [b.replace("return writeable.ToUnicode();",
                              "return FatooraDecimal.Parse(writeable.ToUnicode());") for b in body]
            if not any("FatooraDecimal.Parse(" in b for b in body):
                raise SystemExit(f"{name}.{method}: unexpected decimal result conversion")
        if ret == "RustVec":
            ret = "byte[]"
            owned = "return new RustVec(result.Ptr, result.Len);"
            if not any(b.strip() == owned for b in body):
                raise SystemExit(f"{name}.{method}: unexpected RustVec result")
            body = [b.replace(owned, "using (var copy = new RustVec(result.Ptr, result.Len)) return copy.Clone();")
                    for b in body]
        if method in optional_pairs:
            ret += "?"
            body = [f"        if (!{method}Present)", "        {", "            return null;", "        }"] + body

        checks = [f"        if (!Enum.IsDefined({param})) throw new ArgumentOutOfRangeException(nameof({param}));"
                  for kind, param in (p.split() for p in params) if kind in enums]
        if any(p.split()[0].rstrip("?[]") in enums and p.split()[0] not in enums for p in params):
            raise SystemExit(f"{name}.{method}: unexpected enum parameter")
        body = checks + body

        exposed = "Create" if match["static"] and method == "New" else method
        visibility = "public"
        if key in PRIVATE_METHODS:
            exposed, visibility = PRIVATE_METHODS[key], "private"
        if method in hidden or method in list_only:
            visibility = "private"
        if name in bridge_lists.DATA and method in JSON_METHODS:
            visibility = "internal"
        base = ret.rstrip("?")
        is_property = (not match["static"] and not params and ret != "void"
                       and not any(method.startswith(p) and method[len(p):][:1].isupper()
                                   for p in METHOD_PREFIXES)
                       and (base in VALUE_TYPES or base == "decimal" or base in enums))
        if not match["static"] and not params:
            members[method] = (ret, is_property)
        if visibility == "public":
            # Before a parameter without a default, C# allows none.
            for position in reversed(range(len(params))):
                if not params[position].split()[0].endswith("?"):
                    break
                params[position] += " = null"
        if replacement := DEPRECATED.get(key):
            result.append(f'    [Obsolete("Renamed to {replacement}.")]')
        elif advice := UNREPLACED.get(key):
            result.append(f'    [Obsolete("{advice}")]')
        elif replacement := replaced.get(method):
            if method in lists:
                start = len(result)
                while result[start - 1].startswith("    ///"):
                    start -= 1
                result[start:start] = lists[method]
            if method not in list_only:
                result.append(f'    [Obsolete("Use {replacement}.")]')
        if is_property:
            if method == name:
                raise SystemExit(f"{name}.{method}: property would share its class name")
            result.append(f"    {visibility} {ret} {exposed}")
            result.append("    {")
            result.append("        get")
            result.append("        {")
            result.extend(("    " + b) if b else b for b in body)
            result.append("        }")
            result.append("    }")
        else:
            result.append(f"    {visibility} {match['static'] or ''}{ret} {exposed}({', '.join(params)})")
            result.append("    {")
            result.extend(body)
            result.append("    }")
            if visibility == "public":
                result.extend(copy_overload(match["static"] or "", ret, exposed, params))
        index = end + 1
    text = "\n".join(result)
    text = text.replace(THROW, "throw FatooraException.FromNative(new BindingError(result.Err));")
    text = text.replace('/// <exception cref="BindingErrorException"></exception>',
                        '/// <exception cref="FatooraException"></exception>')
    if lists:
        text = text.replace("using System;\n", "using System;\nusing System.Collections.Generic;\n", 1)
    return text, seen, members


def transform(sources):
    """Apply the facade pass to the raw generator output (name -> text)."""
    inputs, outputs = decimal_members()
    enums = {n[:-3] for n, t in sources.items() if re.search(r"^public enum ", t, re.M)}
    sources = dict(sources)
    del sources["BindingErrorException.cs"]
    seen = set()
    records = {}
    bridge_lists.check()
    docs = bridge_lists.documentation()
    for file, text in list(sources.items()):
        if file.startswith(("Raw", "Diplomat")) or "\npublic partial class " not in text:
            continue
        name = file[:-3]
        text, found, members = transform_class(name, text, inputs, outputs, enums, docs)
        seen |= found
        if name in bridge_lists.DATA:
            records[name] = members
        if name in INTERNAL:
            text = text.replace(f"public partial class {name}", f"internal partial class {name}")
        sources[file] = text
    if missing := set(bridge_lists.DATA) - set(records):
        raise SystemExit(f"Classes missing from C# output: {sorted(missing)}")
    for name, members in records.items():
        sources[f"{name}Data.cs"] = data_record(name, members, docs)
    for (name, member), lines in SUMMARIES.items():
        if name in enums:
            text, declaration = sources[f"{name}.cs"], f"    {member} = "
            if text.count(declaration) != 1:
                raise SystemExit(f"Unexpected C# output for {name}.{member}")
            sources[f"{name}.cs"] = text.replace(declaration, "\n".join((*summary(lines), declaration)))
            seen.add((name, member))
    for name in HANDWRITTEN:
        native, returned = f"Native{name}", f"return new {name}(result.Ok);"
        text = re.sub(rf"(?<![\w.]){name}\b", native, sources.pop(f"{name}.cs"))
        public = f"public partial class {native}"
        if public not in text or not any(returned in t for t in sources.values()):
            raise SystemExit(f"Unexpected C# output for the handwritten {name}")
        sources = {file: t.replace(returned, f"return {name}.FromNative(new {native}(result.Ok));")
                   for file, t in sources.items()}
        sources[f"{native}.cs"] = text.replace(public, f"internal partial class {native}")
    # Upstream Diplomat encodes `string` inputs with the lenient UTF-8 encoder, which turns
    # unpaired surrogates into U+FFFD. Keep rejecting them (EncoderFallbackException).
    # Byte buffers reach callers as byte[] copies; the native owner stays internal.
    for public, internal in (("public sealed class RustVec", "internal sealed class RustVec"),
                             ("public delegate void RustVecSpanAction", "internal delegate void RustVecSpanAction")):
        if public not in sources["RustVec.cs"]:
            raise SystemExit(f"Unexpected RustVec.cs; update the rewrite of {public!r}")
        sources["RustVec.cs"] = sources["RustVec.cs"].replace(public, internal)
    lenient = "public static byte[] Clone(string value) => System.Text.Encoding.UTF8.GetBytes(value);"
    if lenient not in sources["Utf8.cs"]:
        raise SystemExit("Unexpected Utf8.Clone in C# output; update the strict UTF-8 rewrite")
    sources["Utf8.cs"] = sources["Utf8.cs"].replace(lenient, (
        "private static readonly System.Text.UTF8Encoding Strict = new System.Text.UTF8Encoding(false, true);\n\n"
        "    public static byte[] Clone(string value) => Strict.GetBytes(value);"))
    deprecations.require_all(seen, DEPRECATED | UNREPLACED)
    missing = (set(inputs) | outputs | set(PRIVATE_METHODS) | set(SUMMARIES)) - seen
    if missing:
        raise SystemExit(f"Members missing from C# output: {sorted(missing)}")
    if any("BindingErrorException" in t for t in sources.values()):
        raise SystemExit("Unrewritten BindingErrorException reference")
    return {name: text.encode() for name, text in sources.items()}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    output = ROOT / "bindings/dotnet/generated"
    with tempfile.TemporaryDirectory() as temporary:
        subprocess.run([
            os.environ.get("DIPLOMAT_TOOL_DOTNET", str(ROOT / ".tools/diplomat-fork/bin" /
                ("diplomat-tool.exe" if os.name == "nt" else "diplomat-tool"))),
            "--entry", "fatoora-ffi/src/lib.rs",
            "--config", "lib_name=fatoora_ffi",
            "--config", "dotnet.namespace=Fatoora",
            "--config", "dotnet.diplomat_str_as_string=true",
            "--config", "dotnet.exception_message_method=Message",
            "dotnet", temporary,
        ], cwd=ROOT, check=True)
        raw = {p.name: p.read_bytes().decode() for p in Path(temporary).glob("*.cs")}
        if not raw:
            raise SystemExit("Generator produced no C# sources")
        sources = transform(raw)
        existing = {p.name: p.read_bytes() for p in output.glob("*.cs")}
        if args.check:
            if sources != existing:
                raise SystemExit("Stale C# bindings; run scripts/generate_dotnet.py")
        else:
            output.mkdir(parents=True, exist_ok=True)
            for obsolete in existing.keys() - sources.keys():
                (output / obsolete).unlink()
            for name, content in sources.items():
                (output / name).write_bytes(content)


if __name__ == "__main__":
    main()
