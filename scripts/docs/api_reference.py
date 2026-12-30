"""Read each binding's public API from its source, for the generated reference pages.

The binding facades are generated or follow one style, so small line-based
parsers are enough and the documentation build needs no compiler. Rust and Dart
have hosted API documentation; `inventory/*.json` links to it instead.
"""
import ast
from dataclasses import dataclass, field
from functools import cache
import html
import json
from pathlib import Path
import re
import sys

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts"))
import bridge_lists  # noqa: E402
BINDINGS = ROOT / "bindings"


@dataclass
class Member:
    name: str
    kind: str  # constructor, static, property, method or value
    signature: str
    doc: str = ""


@dataclass
class Type:
    name: str
    kind: str  # class, enum, interface, struct, function
    signature: str
    doc: str = ""
    members: list[Member] = field(default_factory=list)


# ---------------------------------------------------------------- Python

def _python_signature(node, name=None):
    text = ast.unparse(ast.FunctionDef(
        name=name or node.name, args=node.args, body=[ast.Pass()], decorator_list=[],
        returns=node.returns, type_params=[], lineno=1))
    text = text.split("\n")[0].removeprefix("def ").removesuffix(":")
    text = re.sub(r"\((self|cls)(, )?", "(", text, count=1)
    text = re.sub(r"'([A-Z]\w+)'", r"\1", text)
    text = re.sub(r"\b_uuid\.UUID\b", "UUID", text)
    for alias, public in {"_DecimalIn": "Decimal | str | int", "_DateIn": "date | str",
                          "_DateTimeIn": "datetime | str", "_UuidIn": "UUID | str"}.items():
        text = text.replace(alias, public)
    return ("async " if isinstance(node, ast.AsyncFunctionDef) else "") + text


def _python_members(node, classes):
    members = {}
    for base in node.bases:
        base = getattr(base, "id", "")
        if base.startswith("_") and base in classes and base != "_Owned":
            members.update({m.name: m for m in _python_members(classes[base], classes)})
    if any(getattr(base, "id", "") == "_Owned" for base in node.bases):
        members["close"] = Member("close", "method", "close() -> None", "Release the native object. Safe to call twice; `with` calls it for you.")
    enum = any(ast.unparse(b) in ("IntEnum", "IntFlag", "str", "Enum", "_WireStatus") for b in node.bases)
    dataclass_ = any("dataclass" in ast.unparse(d) for d in node.decorator_list)
    fields = []
    for item in node.body:
        if isinstance(item, ast.Assign) and enum:
            name = item.targets[0].id
            if not name.startswith("_"):
                members[name] = Member(name, "value", ast.unparse(item))
        elif isinstance(item, ast.AnnAssign) and dataclass_ and not item.target.id.startswith("_"):
            name = item.target.id
            if "InitVar" in ast.unparse(item.annotation):
                continue
            text = f"{name}: {ast.unparse(item.annotation)}"
            members[name] = Member(name, "property", re.sub(r"'([A-Z]\w+)'", r"\1", text))
            fields.append(item)
        elif isinstance(item, (ast.FunctionDef, ast.AsyncFunctionDef)):
            decorators = [ast.unparse(d) for d in item.decorator_list]
            if item.name == "__init__":
                members["__init__"] = Member(node.name, "constructor", _python_signature(item, node.name).removesuffix(" -> None"), ast.get_docstring(item) or "")
                continue
            if item.name.startswith("_"):
                continue
            if any("overload" in d for d in decorators):
                continue
            kind = "property" if any("property" in d for d in decorators) else \
                "static" if "classmethod" in decorators or "staticmethod" in decorators else "method"
            signature = _python_signature(item)
            if kind == "property":
                signature = signature.replace("() ->", ":").replace(" :", ":")
            members[item.name] = Member(item.name, kind, signature, ast.get_docstring(item) or "")
    if fields and "__init__" not in members:
        parts = []
        for item in fields:
            text = re.sub(r"'([A-Z]\w+)'", r"\1", f"{item.target.id}: {ast.unparse(item.annotation)}")
            if item.value is not None:
                default = ast.unparse(item.value)
                factory = re.search(r"default_factory=(\w+)", default)
                text += f" = {factory[1] + '()' if factory else default}"
            parts.append(text)
        members = {"__init__": Member(node.name, "constructor", f"{node.name}({', '.join(parts)})"), **members}
    return list(members.values())


def _python_comment(lines, index):
    """The `#:` comment just above `lines[index]`."""
    doc = []
    while index and lines[index - 1].startswith("#:"):
        index -= 1
        doc.insert(0, lines[index].removeprefix("#:").strip())
    return "\n".join(doc)


def python_api():
    package = BINDINGS / "python/fatoora"
    exported = re.findall(r'^    "(\w+)",$', (package / "__init__.py").read_text(), re.M)
    classes, functions, aliases = {}, {}, {}
    for name in ("api.py", "_async.py", "errors.py"):
        source = (package / name).read_text()
        for node in ast.parse(source).body:
            if isinstance(node, ast.ClassDef):
                classes[node.name] = node
            elif isinstance(node, ast.FunctionDef):
                functions[node.name] = node
            elif isinstance(node, ast.Assign) and getattr(node.targets[0], "id", None) in exported:
                aliases[node.targets[0].id] = Type(node.targets[0].id, "type", ast.unparse(node),
                                                   _python_comment(source.split("\n"), node.lineno - 1))
    result = []
    for name in exported:
        if name in functions:
            node = functions[name]
            result.append(Type(name, "function", _python_signature(node), ast.get_docstring(node) or ""))
            continue
        if name in aliases:
            result.append(aliases[name])
            continue
        node = classes[name]
        members = _python_members(node, classes)
        values = any(m.kind == "value" for m in members) or name in ("ErrorKind",)
        bases = [ast.unparse(b) for b in node.bases if not ast.unparse(b).startswith("_")]
        signature = f"class {name}" + (f"({', '.join(bases)})" if bases else "")
        result.append(Type(name, "enum" if values else "class", signature, ast.get_docstring(node) or "", members))
    return result


# ---------------------------------------------------------------- Shared text helpers

def _block_comment(lines, index):
    """The `/** ... */` comment that ends just above `lines[index]`."""
    index -= 1
    replacement = ""
    while index >= 0 and lines[index].strip().startswith("@"):
        if used := re.match(r'\s*@Deprecated\("Use (.+)"\)$', lines[index]):
            replacement = "Deprecated: use " + " or ".join(f"`{name}`" for name in used[1].split(" or ")) + "."
        index -= 1
    if replacement or index < 0 or not lines[index].rstrip().endswith("*/"):
        return replacement
    end = index
    while "/**" not in lines[index]:
        index -= 1
        if index < 0 or "*/" in lines[index]:
            return ""
    text = "\n".join(line.strip() for line in lines[index:end + 1])
    text = text.removeprefix("/**").removesuffix("*/")
    return "\n".join(re.sub(r"^\s*\* ?", "", line) for line in text.split("\n")).strip()


def _balanced(lines, index, stop):
    """Join lines from `index` until a `stop` character at bracket depth zero."""
    depth, out, quote = 0, "", ""
    for line in lines[index:]:
        for char in line.strip() + " ":
            if quote:
                quote = "" if char == quote else quote
            elif char in "\"'":
                quote = char
            elif char in stop and depth == 0:
                return re.sub(r"\s+", " ", out).strip()
            elif char in "([<{":
                depth += 1
            elif char in ")]}" or (char == ">" and not out.endswith(("-", "="))):
                depth -= 1
            out += char
    raise ValueError(f"unterminated declaration: {lines[index]}")


# ---------------------------------------------------------------- TypeScript

def _typescript_file(path):
    lines = path.read_text().split("\n")
    types, index = {}, 0
    while index < len(lines):
        line = lines[index]
        match = re.match(r"export (?:declare )?(class|interface|const|type|function) (\w+)", line)
        if not match:
            index += 1
            continue
        kind, name = match.groups()
        doc = _block_comment(lines, index)
        if kind == "type":
            # One line per case of a union of objects.
            text = _balanced(lines, index, ";").replace("= | {", "=\n  | {").replace("} | {", "}\n  | {")
            if name not in types:
                types[name] = Type(name, "type", text.removeprefix("export "), doc)
            index += 1
        elif kind == "function":
            text = _balanced(lines, index, ";").removeprefix("export ").removeprefix("declare ")
            existing = types.get(name)
            if existing:
                existing.signature += "\n" + text
            else:
                types[name] = Type(name, "function", text, doc)
            index += 1
        else:
            header = _balanced(lines, index, "{").removeprefix("export ").removeprefix("declare ")
            entry = types[name] = Type(name, "interface" if kind == "interface" else "class", header, doc)
            single = re.search(r"\{(.*)\}\s*$", line)
            if single:
                body = [part.strip() + ";" for part in single[1].split(";") if part.strip()]
                index += 1
            else:
                body, index = [], index + 1
                while not re.match(r"^\}", lines[index]):
                    body.append(lines[index])
                    index += 1
            _typescript_members(entry, body, constants=kind == "const")
    return types


def _typescript_members(entry, body, constants):
    if constants:
        entry.kind, entry.signature = "enum", f"const {entry.name}"
    for index, line in enumerate(body):
        text = line.strip()
        if not text or text.startswith(("*", "/", "#", "private ")):
            continue
        doc = _block_comment(body, index)
        doc = doc.replace("@deprecated Renamed", "Deprecated: renamed").replace("@deprecated Use", "Deprecated: use")
        doc = doc.replace("@deprecated", "Deprecated:")
        if "@internal" in doc or not re.match(r"(static |get |readonly |constructor|\w+\??[(:])", text):
            continue
        text = _balanced(body, index, ";")
        value = re.match(r"static (\w+) : (\w+)$", text)
        if value and value[2] == entry.name:
            entry.kind = "enum"
            entry.members.append(Member(value[1], "value", f"{entry.name}.{value[1]}", doc))
            continue
        if constants:
            name = text.split(":")[0]
            entry.members.append(Member(name, "value", f"{entry.name}.{name}", doc))
            continue
        if entry.kind == "enum" and text.startswith("constructor"):
            continue
        name = re.match(r"(?:static |get |readonly )*(\w+)", text)[1]
        kind = "constructor" if name == "constructor" else "static" if text.startswith("static ") else \
            "property" if text.startswith(("get ", "readonly ")) or re.match(r"\w+\??:", text) else "method"
        if text.startswith("get "):
            text = "readonly " + text[4:].replace("()", "", 1)
        if kind == "constructor":
            name, text = entry.name, "new " + entry.name + text.removeprefix("constructor")
        previous = next((m for m in entry.members if m.name == name and m.kind == kind), None)
        if previous:
            previous.signature += "\n" + text
        else:
            entry.members.append(Member(name, kind, text, doc))


@cache
def typescript_api():
    package = BINDINGS / "js"
    types = _typescript_file(package / "raw.d.mts")
    types.update(_typescript_file(package / "errors.d.mts"))
    types.update(_typescript_file(package / "http.d.mts"))
    types.update(_typescript_file(package / "index.d.mts"))
    # `VatCategoryValue` is the type of `VatCategory.value`; show it on that page.
    for name in [n for n in types if n.endswith("Value") and n.removesuffix("Value") in types]:
        alias, owner = types.pop(name), types[name.removesuffix("Value")]
        owner.members.append(Member(name, "type", alias.signature, alias.doc))
    for name in ("BindingError", "ZatcaClientBuilder"):  # The builder is only in `fatoority/raw`.
        types.pop(name, None)
    return list(types.values())


# ---------------------------------------------------------------- C#

def _xml_doc(lines, index):
    start = index
    index -= 1
    doc = []
    while index >= 0 and lines[index].strip().startswith(("///", "[")):
        if lines[index].strip().startswith("///"):
            doc.insert(0, lines[index].strip()[3:].strip())
        index -= 1
    text = "\n".join(doc)
    text = re.sub(r'<see (?:cref|langword)="(?:\w:)?([^"]+)"\s*/>', lambda m: f"`{m[1].split('(')[0]}`", text)
    text = re.sub(r'<paramref name="(\w+)"\s*/>', r"`\1`", text)
    text = re.sub(r"</?c>", "`", text)
    text = re.sub(r"<br\s*/>", "", text)
    text = re.sub(r"\s*</?para>\s*", "\n\n", text)
    exceptions = re.findall(r'<exception cref="([\w.]+)">(.*?)</exception>', text, re.S)
    summary = re.search(r"<summary>(.*?)</summary>", text, re.S)
    remarks = re.search(r"<remarks>(.*?)</remarks>", text, re.S)
    parts = [m[1].strip() for m in (summary, remarks) if m]
    if obsolete := next((m for line in lines[index + 1:start]
                         if (m := re.match(r'\s*\[Obsolete\("(Renamed to|Use) (.+)\."\)\]', line))), None):
        names = " or ".join(f"`{name}`" for name in obsolete[2].split(" or "))
        parts.insert(0, f"Deprecated: {obsolete[1].lower()} {names}.")
    elif advice := next((m for line in lines[index + 1:start] if (m := re.match(r'\s*\[Obsolete\("(.+)"\)\]', line))), None):
        parts = [f"Deprecated: {advice[1]}"]
    parts += [f"Throws `{name}` when {detail.strip()[0].lower() + detail.strip()[1:]}" if not detail.strip().startswith("`")
              else f"Throws `{name}`: {detail.strip()}" for name, detail in exceptions if detail.strip()]
    return "\n\n".join(p for p in parts if p)


CSHARP_HIDDEN = {"BindingError", "BorrowLease", "NativeLib", "RustHandle", "RustVec", "Utf8"}


def csharp_api():
    package = BINDINGS / "dotnet"
    types = {}
    for path in sorted((package / "generated").glob("*.cs")) + sorted((package / "src").glob("*.cs")):
        if path.stem.startswith(("Diplomat", "Raw")) or path.stem in CSHARP_HIDDEN:
            continue
        lines, current = path.read_text().split("\n"), None
        for index, line in enumerate(lines):
            header = re.match(r"public (?:partial |static |sealed |abstract )*(class|enum|record) (\w+)(.*)", line)
            if header:
                kind, name = header[1].replace("record", "class"), header[2]
                doc = _xml_doc(lines, index)
                signature = re.sub(r"\bpartial |: int$", "", line.split("{")[0]).strip()
                if name in types:
                    current = types[name]
                    current.doc = current.doc or doc
                else:
                    current = types[name] = Type(name, kind, signature.replace(": IDisposable", " : IDisposable"), doc)
                continue
            if current is None:
                continue
            if current.kind == "enum":
                value = re.match(r"    (\w+) = (-?\d+),", line)
                if value:
                    current.members.append(Member(value[1], "value", f"{current.name}.{value[1]} = {value[2]}", _xml_doc(lines, index)))
                continue
            case = re.match(r"    public (sealed record (\w+)\(.*);$", line)
            if case:
                current.members.append(Member(case[2], "type", case[1], _xml_doc(lines, index)))
                continue
            if not re.match(r"    public (?!unsafe)", line) or "operator" in line:
                continue
            text = _balanced(lines, index, "{;=" if "(" not in line else "{;")
            text = re.sub(r"\) (: base\(.*|=> .*)$", ")", text).split(" => ")[0].removeprefix("public ").strip()
            if "(" in text:
                name = re.search(r"(\w+)\(", text)[1]
                kind = "constructor" if text.startswith(name + "(") else "static" if text.startswith("static ") else "method"
            else:
                name = text.split()[-1]
                accessors = re.search(r"\{ get; (?:init|set); \}", line)
                kind, text = "property", text + " " + (accessors[0] if accessors else "{ get; }")
            doc = _xml_doc(lines, index)
            if name == "Dispose":
                doc = "Release the native object. Safe to call twice; `using` calls it for you."
            if not any(m.name == name and m.signature == text for m in current.members):
                current.members.append(Member(name, kind, text, doc))
    return list(types.values())


# ---------------------------------------------------------------- Kotlin and Java

KOTLIN_HIDDEN = {"NativeResource"}


@cache
def kotlin_api():
    package = BINDINGS / "kotlin"
    types = {}
    facade = sorted((package / "generated/facade/com/fatoora").glob("*.kt"))
    source = package / "src/main/kotlin/com/fatoora"
    for path in facade + [source / "Errors.kt", source / "RenewalOutcome.kt", source / "ZatcaClientBuilder.kt",
                          source / "ZatcaValidationOptions.kt"]:
        lines, current, companion = path.read_text().split("\n"), None, False
        for index, line in enumerate(lines):
            header = re.match(r"(?:open )?(enum class|sealed class|class|object|data class) (\w+)", line)
            if header:
                name = header[2]
                current = types[name] = Type(name, "enum" if header[1] == "enum class" else "class", "", _block_comment(lines, index))
                supertype = re.search(r"\) :\s*(\w+)", " ".join(lines[index:index + 2]))
                supertype = {"NativeResource": "AutoCloseable"}.get(supertype[1], supertype[1]) if supertype else ""
                current.signature = f"{header[1]} {name}" + (f" : {supertype}" if supertype else "")
                if supertype == "AutoCloseable":
                    current.members.append(Member("close", "method", "fun close()", "Release the native object. Safe to call twice."))
                constructor = re.search(r"constructor\(", line)
                if constructor and not re.search(r"(internal|private) constructor", line):
                    if line.endswith("("):  # One property a line, each with its own comment: they are read below.
                        code = [text for text in lines[index + 1:lines.index(")", index)]
                                if not text.strip().startswith(("/**", "*"))]
                        parameters = " ".join(text.strip() for text in code).rstrip(",")
                    else:
                        parameters = _balanced([line[constructor.end():] if ") :" in line else line[constructor.end():] + " " + lines[index + 1]], 0, ")")
                    clean = re.sub(r"\b(override )?val ", "", parameters)
                    entry = Member(name, "constructor", f"{name}({clean})".replace("java.time.", ""))
                    entry.overloads = "@JvmOverloads" in line
                    current.members.append(entry)
                    for item in re.findall(r"(?:override )?val (\w+: [\w.]+\??)", "" if line.endswith("(") else parameters):
                        current.members.append(Member(item.split(":")[0], "property", "val " + item.replace("java.time.", "")))
                inline = re.search(r"\{ ([^}]+) \}$", line) if current.kind == "enum" else None
                for value in inline[1].split(", ") if inline else ():
                    current.members.append(Member(value, "value", f"{name}.{value}"))
                if current.kind == "enum" and "val code: Int" in line:
                    current.members.append(Member("code", "property", "val code: Int"))
                companion = False
                continue
            if current is None:
                continue
            case = re.match(r"    (data class (\w+)\(.*)", line)
            if case:
                current.members.append(Member(case[2], "type", case[1].removesuffix("()"), _block_comment(lines, index)))
                continue
            if line == "}":  # What follows is not a member.
                current = None
                continue
            if line.startswith("    companion object"):
                companion = True
            elif line == "    }":
                companion = False
            if current.kind == "enum" and re.match(r"    [A-Z]\w*(\(\d+\))?[,;]", line):
                for value in re.findall(r"([A-Z]\w*)(?:\(\d+\))?[,;]?", line):
                    current.members.append(Member(value, "value", f"{current.name}.{value}", _block_comment(lines, index)))
                continue
            member = re.match(r"(    |        )(fun|val) (\w+)", line)
            if not member or (member[1] == "        ") != companion:
                continue
            text = _balanced(lines, index, "={" if member[2] == "val" else "{") if "(" not in line else _kotlin_function(lines, index)
            text = re.sub(r" get\(\).*", "", text).removesuffix(",")
            kind = "static" if companion else "property" if member[2] == "val" else "method"
            text = text.replace("java.math.", "").replace("java.time.", "")
            synthetic = any("@JvmSynthetic" in lines[i] for i in range(max(0, index - 2), index))
            entry = Member(member[3], kind, text, _block_comment(lines, index))
            entry.synthetic = synthetic
            entry.java_only = any("@SinceKotlin" in lines[i] for i in range(max(0, index - 2), index))
            entry.overloads = any("@JvmOverloads" in lines[i] for i in range(max(0, index - 2), index))
            current.members.append(entry)
    lines = (source / "Coroutines.kt").read_text().split("\n")
    for index, line in enumerate(lines):
        match = re.match(r"suspend fun (\w+)\.(\w+)", line)
        if match:
            text = _kotlin_function(lines, index).replace(match[1] + ".", "", 1)
            entry = Member(match[2], "method", text, "Runs the blocking call on `Dispatchers.IO`. Cancelling does not interrupt a request already sent.")
            entry.synthetic = True
            types[match[1]].members.append(entry)
    return list(types.values())


def _kotlin_function(lines, index):
    text = " ".join(line.strip() for line in lines[index:index + 10])
    depth = 0
    for position, char in enumerate(text):
        depth += (char == "(") - (char == ")")
        if char == ")" and depth == 0:
            rest = re.match(r"(: [\w.<>?]+)?", text[position + 1:])[0]
            return (re.sub(r",? \)$", ")", text[:position + 1]).replace("( ", "(") + rest).removesuffix(": Unit")
    raise ValueError(text)


JAVA_TYPES = {"Int": "int", "Long": "long", "Boolean": "boolean", "ByteArray": "byte[]", "Unit": "void", "UByte": "byte"}


def _java_type(name):
    if generic := re.fullmatch(r"List<(.+)>\??", name):
        return f"List<{_java_type(generic[1])}>"
    return JAVA_TYPES.get(name.removesuffix("?"), name.removesuffix("?"))


def _java_parameters(text, skip_defaults=False):
    result = []
    for part in re.findall(r"(\w+): ([\w.?]+)( = [^,]+)?", text):
        if not (skip_defaults and part[2]):
            result.append(f"{_java_type(part[1])} {part[0]}")
    return ", ".join(result)


def kotlin_types():
    """`kotlin_api` without the classes whose factory is hidden from Kotlin, for Java."""
    return [t for t in kotlin_api() if not any(getattr(m, "java_only", False) for m in t.members)]


def java_api():
    result = []
    for kotlin in kotlin_api():
        supertype = kotlin.signature.partition(" : ")[2]
        keyword = "enum" if kotlin.kind == "enum" else "abstract class" if kotlin.signature.startswith("sealed") else "class"
        relation = "" if not supertype else f" implements {supertype}" if supertype == "AutoCloseable" else f" extends {supertype}"
        java = Type(kotlin.name, kotlin.kind, f"{keyword} {kotlin.name}{relation}", kotlin.doc)
        for member in kotlin.members:
            if getattr(member, "synthetic", False):
                continue
            if member.kind in ("value",):
                java.members.append(member)
                continue
            if member.kind == "type":
                name, type_ = re.search(r"\(val (\w+): (\w+)\)", member.signature).groups()
                java.members.append(Member(member.name, "type", f"class {kotlin.name}.{member.name} extends {kotlin.name}\n"
                                           f"{type_} get{name[0].upper() + name[1:]}()", member.doc))
                continue
            if member.kind == "property":
                name, type_ = re.match(r"val (\w+): ([\w.<>?]+)", member.signature).groups()
                getter = name if re.match(r"(is|has)[A-Z]", name) and type_ == "Boolean" else "get" + name[0].upper() + name[1:]
                if type_ == "Boolean" and name.startswith("has"):
                    getter = "get" + name[0].upper() + name[1:]
                getter = _jvm_name(kotlin.name, name) or getter
                java.members.append(Member(getter, "method", f"{_java_type(type_)} {getter}()", member.doc))
                continue
            if member.kind == "constructor":
                inner = member.signature[len(kotlin.name) + 1:-1]
                parameters = inner.split(", ")
                required = sum(" = " not in part for part in parameters)
                counts = range(required if member.overloads else len(parameters), len(parameters) + 1)
                forms = [f"new {kotlin.name}({_java_parameters(', '.join(parameters[:count]))})" for count in counts]
                java.members.append(Member(kotlin.name, "constructor", "\n".join(forms), member.doc))
                continue
            match = re.match(r"fun (\w+)\((.*)\)(?:: ([\w.<>?]+))?$", member.signature)
            prefix = "static " if member.kind == "static" else ""
            returns = _java_type(match[3] or "Unit")
            forms = [f"{prefix}{returns} {match[1]}({_java_parameters(match[2])})"]
            if getattr(member, "overloads", False) and " = " in match[2]:
                forms.insert(0, f"{prefix}{returns} {match[1]}({_java_parameters(match[2], skip_defaults=True)})")
            java.members.append(Member(match[1], member.kind, "\n".join(forms), member.doc))
        for member in java.members:  # The new lists are properties in Kotlin.
            if member.doc.startswith("Deprecated: use"):
                member.doc = re.sub(r"`(\w)(\w*)`", lambda m: f"`get{m[1].upper()}{m[2]}()`", member.doc)
        result.append(java)
    return result


@cache
def _jvm_names():
    names = {}
    for path in (BINDINGS / "kotlin/generated/facade/com/fatoora").glob("*.kt"):
        for jvm, name in re.findall(r'@get:JvmName\("(\w+)"\)\s*(?:@\S+\s*)*val (\w+)', path.read_text()):
            names[path.stem, name] = jvm
    return names


def _jvm_name(owner, name):
    return _jvm_names().get((owner, name))


# ---------------------------------------------------------------- C

def c_api():
    text = (BINDINGS / "c/fatoora.h").read_text()
    types = {}
    for name, body in re.findall(r"typedef enum (\w+) \{(.*?)\} \1;", text, re.S):
        types[name] = Type(name, "enum", f"typedef enum {name}")
        for value, number in re.findall(r"(\w+) = (\d+)", body):
            types[name].members.append(Member(value, "value", f"{value} = {number}"))
    status = re.search(r"typedef int32_t FatooraStatus;\nenum \{(.*?)\};", text, re.S)
    types["FatooraStatus"] = Type("FatooraStatus", "enum", "typedef int32_t FatooraStatus", "Result of every operation. Unknown native codes are preserved.",
                                  [Member(v, "value", f"{v} = {n}") for v, n in re.findall(r"(\w+) = (\d+)", status[1])])
    for name, body in re.findall(r"typedef struct (\w+) \{(.*?)\} \1;", text, re.S):
        fields = [line.strip() for line in body.replace("; ", ";\n").split("\n") if line.strip()]
        types[name] = Type(name, "struct", f"typedef struct {name}")
        types[name].members = [Member(re.search(r"(\w+);$", f)[1], "property", f) for f in fields]
    handles = [name for name in re.findall(r"typedef struct \w+ (Fatoora\w+);", text)]
    for name in handles:
        types.setdefault(name, Type(name, "class", f"typedef struct {name} {name}", "Opaque handle."))
    snake = {re.sub(r"(?<=[a-z0-9])(?=[A-Z])", "_", h.removeprefix("Fatoora")).lower(): h for h in handles}
    xml = types["fatoora_xml"] = Type("fatoora_xml", "group", "", "Functions that work on invoice XML text, without an invoice handle.")
    options = {"FatooraAddressOptions": "FatooraAddress", "FatooraCsrOptions": "FatooraCsrProperties"}
    for match in re.finditer(r"^((?:FatooraStatus|void|const char \*) ?(fatoora_\w+)\(.*?\);)", text, re.S | re.M):
        signature, name = re.sub(r"\n\s+", "\n    ", match[1]), match[2]
        suffix = name.removeprefix("fatoora_")
        owner = max((s for s in snake if suffix.startswith(s + "_")), key=len, default=None)
        target = types[snake[owner]] if owner else xml if suffix.startswith("xml_") else None
        if target is None:
            target = types.setdefault("fatoora_string_free", Type("fatoora_string_free", "group", "", ""))
        kind = "static" if owner and "*self" not in signature and owner != "error" else "method"
        doc = "Free the handle. Accepts `NULL`." if name.endswith("_free") else ""
        if note := re.search(r"/\* (Deprecated: .*) \*/\n$", text[:match.start()]):
            doc = re.sub(r"(fatoora_\w+)", r"`\1`", note[1])
        target.members.append(Member(name, kind, signature, doc))
    return list(types.values())


# ---------------------------------------------------------------- Grouping and shared descriptions

GROUPS = {
    "Building invoices": "InvoiceBuilder ChainPosition LineItemBuilder Address Party Identifier OtherId VatId InvoiceNote OriginalInvoiceRef "
                         "PaymentMeans Adjustment AllowanceCharge TaxExemption VatBreakdown InvoiceOptions AddressOptions PartyOptions LineItemOptions",
    "Reading invoices": "FinalizedInvoice SignedInvoice InvoiceData InvoiceLineItem InvoiceTotals",
    "Invoice codes": "InvoiceTypeKind InvoiceSubType InvoiceFlag VatCategory AdjustmentKind",
    "Keys, certificates and CSRs": "SigningKey PublicKey Certificate CsrProperties CsrOptions Csr PendingCsrSignature",
    "Signing": "InvoiceSigner PendingInvoiceSignature PendingXmlSignature begin_signing_xml begin_signing_xml_at",
    "XML and validation": "Xml fatoora_xml validate_xml validate_zatca LocallyValidatedInvoice IssuanceReport IssuanceOutcome IssuanceValidationOptions compute_invoice_hash hash_xml ZatcaReport ZatcaValidationReport ZatcaValidationOptions ZatcaStageReport "
                          "ZatcaFinding ZatcaRuleSource ZatcaFindingLocation ValidationLocation ZatcaStage ZatcaStageStatus Severity ValidationLayer ValidationLocationKind",
    "ZATCA API": "ZatcaClient ZatcaClientBuilder ZatcaClientOptions AsyncZatcaClient Config Environment ZatcaEnvironment ComplianceCsid ProductionCsid RenewalOutcome ComplianceRequired Renewed decode_renewal_response decodeRenewalResponse ValidationResponse ClearedInvoice "
                 "ValidationResults ValidationMessage InvoiceOperation InvoiceOutcome ReportingStatus ClearanceStatus ValidationStatus MessageType ComplianceRequest "
                 "ProductionRequest RenewalRequest InvoiceRequest PreparedRequest HttpResponse ZatcaHttpResponse RequestOptions ClientOptions TransportOptions sendPrepared",
    "Errors": "",
    "Memory": "Bytes BytesList BytesView fatoora_string_free",
}

# Descriptions for types whose source has none, shared by every language.
SUMMARIES = {
    "InvoiceBuilder": "Collects invoice fields and lines, then calculates totals and VAT when you build.",
    "LineItemBuilder": "Builds one line with price bases, gross prices, allowances or charges.",
    "Address": "A postal address.",
    "Party": "A seller or buyer.",
    "Identifier": "An identifier and its scheme, such as a commercial registration number.",
    "OtherId": "An identifier and its scheme, such as a commercial registration number.",
    "VatId": "A VAT registration number.",
    "InvoiceNote": "A note and its language.",
    "OriginalInvoiceRef": "A reference to an earlier invoice, for credit notes, debit notes and prepayments.",
    "PaymentMeans": "A payment method code with optional instructions and account.",
    "Adjustment": "A discount or surcharge, as an amount or a percentage of a base.",
    "AllowanceCharge": "A document-level discount or surcharge with its VAT category and rate.",
    "TaxExemption": "Why a line or VAT group is exempt or zero-rated.",
    "VatBreakdown": "Taxable amount and VAT for one category and rate.",
    "FinalizedInvoice": "A built, unsigned invoice with calculated totals.",
    "SignedInvoice": "A signed invoice: the exact signed XML with its hash, signature and QR payload.",
    "InvoiceData": "The fields of an invoice.",
    "InvoiceLineItem": "One invoice line with its calculated amounts.",
    "InvoiceTotals": "The document totals.",
    "InvoiceTypeKind": "Tax invoice, prepayment, credit note or debit note.",
    "InvoiceSubType": "Standard (B2B) or simplified (B2C).",
    "InvoiceFlag": "Optional invoice flags, such as export or self-billed.",
    "VatCategory": "VAT category of a line or adjustment.",
    "SigningKey": "A secp256k1 private key.",
    "PublicKey": "A secp256k1 public key, from a certificate or for a key held in an HSM or KMS.",
    "LocallyValidatedInvoice": "A signed invoice that passed the strict local check before issuance.",
    "IssuanceOutcome": "How the strict local check before issuance ended: passed, rejected or incomplete.",
    "ChainPosition": "The invoice counter and previous invoice hash that an invoice must have.",
    "Certificate": "An X.509 certificate, such as the one ZATCA issues to a device.",
    "CsrProperties": "The device and organization details that go into a certificate request.",
    "Csr": "A certificate signing request.",
    "PendingCsrSignature": "A certificate request waiting for an external signature.",
    "PendingInvoiceSignature": "An invoice waiting for an external signature.",
    "PendingXmlSignature": "Invoice XML waiting for an external signature.",
    "InvoiceSigner": "Signs invoices with a certificate and its matching private key.",
    "Xml": "Validates, hashes and signs invoice XML text.",
    "ZatcaValidationReport": "Result of the local ZATCA checks.",
    "ZatcaStageReport": "Result of one validation stage.",
    "ZatcaFinding": "One rule finding.",
    "ZatcaRuleSource": "Identifies the pinned rule file a stage used.",
    "ZatcaStage": "A validation stage.",
    "ZatcaStageStatus": "How far a validation stage got.",
    "Severity": "Whether a finding is a warning or an error.",
    "ValidationLayer": "Which kind of check produced a finding.",
    "ValidationLocationKind": "How a finding's location is expressed.",
    "ValidationLocation": "Where a finding points.",
    "IssuanceValidationOptions": "Options of the strict check before issuance.",
    "ZatcaValidationOptions": "Context for the local ZATCA checks.",
    "ZatcaClient": "Sends onboarding, compliance, reporting and clearance requests to ZATCA.",
    "ZatcaClientBuilder": "Settings for a client: time limits, the endpoint, the proxy and the largest response.",
    "ZatcaClientOptions": "Settings for a client: time limits, the endpoint, the proxy and the largest response.",
    "Config": "Selects the ZATCA environment.",
    "Environment": "ZATCA environment: sandbox, simulation or production.",
    "ZatcaEnvironment": "ZATCA environment: sandbox, simulation or production.",
    "ComplianceCsid": "Compliance credentials, used only for ZATCA's onboarding checks.",
    "ProductionCsid": "Production-type credentials, used for reporting and clearance.",
    "RenewalOutcome": "What ZATCA returned for a renewal: compliance credentials to check first, or new production credentials.",
    "ValidationResponse": "ZATCA's answer to a compliance, reporting or clearance request.",
    "ClearedInvoice": "The invoice that ZATCA returned for a clearance request, matched with the submitted one.",
    "ValidationResults": "The messages in a ZATCA response.",
    "ValidationMessage": "One message in a ZATCA response.",
    "InvoiceOperation": "Which invoice request a stored response answers.",
    "HttpResponse": "ZATCA's answer as it arrived, before it is decoded.",
    "ZatcaHttpResponse": "ZATCA's answer as it arrived, before it is decoded.",
    "InvoiceOutcome": "Whether ZATCA accepted the invoice.",
    "ReportingStatus": "Reporting status in a ZATCA response.",
    "ClearanceStatus": "Clearance status in a ZATCA response.",
    "ValidationStatus": "Validation status in a ZATCA response.",
    "MessageType": "Type of a message in a ZATCA response.",
    "ComplianceRequest": "A prepared request for compliance credentials, to send with your own HTTP client.",
    "ProductionRequest": "A prepared request for production credentials, to send with your own HTTP client.",
    "RenewalRequest": "A prepared request to renew production credentials, to send with your own HTTP client.",
    "InvoiceRequest": "A prepared invoice request, to send with your own HTTP client.",
    "RequestOptions": "Options accepted by every request.",
    "ClientOptions": "Settings for a client.",
    "TransportOptions": "Options for sending a request.",
    "sendPrepared": "Send a prepared request and decode the response.",
    "AdjustmentKind": "Whether a document-level adjustment is a discount or a surcharge.",
    "Bytes": "Binary output owned by the library.",
    "BytesList": "A list of binary values.",
    "BytesView": "A borrowed view of bytes.",
    "InvoiceOptions": "Arguments for creating an invoice builder.",
    "AddressOptions": "Arguments for creating an address.",
    "PartyOptions": "Arguments for setting a seller or buyer.",
    "LineItemOptions": "Arguments for adding a line.",
    "CsrOptions": "Arguments for creating CSR properties.",
    "ErrorKind": "Category of a library failure.",
    "FatooraErrorOptions": "Options for creating an error.",
    "Error": "Details of a failed operation.",
    "fatoora_string_free": "Free text returned by the library. Accepts `NULL`.",
}
EXPLICIT = {"InvoiceFlag", "Environment", "ZatcaEnvironment", "Config"}  # Source comments describe the FFI, not the type.


# Plain copies in C#, Kotlin and Java, next to the class that they are copied from.
COPIES = {f"{name}Data" for name in bridge_lists.DATA}


def canonical(name):
    return name if name.startswith("fatoora_") else name.removeprefix("Fatoora") or name


def group_of(name):
    short = canonical(name)
    if short in COPIES:
        short = short.removesuffix("Data")
    for group, names in GROUPS.items():
        if short in names.split():
            return group
    if re.search(r"(Error|Exception|ErrorKind|Status|ErrorOptions)$", name):
        return "Errors"
    raise ValueError(f"no reference group for {name}; add it to GROUPS")


def _key(name):
    """`toPem`, `ToPem`, `to_pem` and `getSubject` share one key per member."""
    return re.sub(r"_", "", name).lower()


@cache
def _member_docs():
    docs = {}
    for type_ in typescript_api():
        for member in type_.members:
            if member.doc:
                docs[type_.name, _key(member.name)] = member.doc
    return docs


def _literal_block(match):
    code = "\n".join(line.removeprefix("    ") for line in match[1].rstrip().split("\n"))
    return f":\n\n```python\n{code}\n```\n\n"


def clean_doc(text, language, names):
    """Turn Rust spellings in shared source comments into the page's language."""
    text = re.sub(r"\[([A-Za-z_][\w.]*)\]\(?(?!\()", r"`\1`", text) if language in ("kotlin", "java") else text
    text = re.sub(r"\n+((?:@param .*\n(?:  .*\n?)*)+)", lambda m: "\n\n" + re.sub(r"^@param (\w+) ", r"- `\1`: ", m[1], flags=re.M), text)
    text = re.sub(r"^@throws (\w+) ", r"\nThrows `\1` ", text, flags=re.M)
    text = re.sub(r":\w+:`~?([\w.]+)`", r"`\1`", text)  # Sphinx roles.
    text = re.sub(r"::\n\n((?:    .*\n?|\n)+)", _literal_block, text)
    text = re.sub(r"``([^`\n]+)``", r"`\1`", text)

    def convert(match):
        owner, name = match[1], match[2]
        parts = name.split("_")
        camel = parts[0] + "".join(p.title() for p in parts[1:])
        spelling = {"csharp": camel[0].upper() + camel[1:], "python": name, "c": name}.get(language, camel)
        return f"`{owner}.{spelling}`" if language != "c" else f"`{spelling}`"

    text = re.sub(r",? mirroring (?:core|Rust) `[\w:]+`", "", text)
    text = text.replace("reported by Rust", "reported by the library")
    text = re.sub(r"`([A-Z]\w+)::(\w+)`", convert, text)
    text = re.sub(r"\s*like the\s+core's `Other\(String\)` variant:?", "", text)
    if language not in ("python", "c"):
        text = text.replace("sibling `*_raw` getter", "matching `...Raw` property")
        text = re.sub(r"\s*Discriminants match the `u8` codes used before 0\.6\.", "", text)
    text = re.sub(r"\n+(?=Throws `)", "\n\n", text)
    parts = re.split(r"(```.*?```)", text, flags=re.S)  # Unwrap lines, but not in code.
    parts[::2] = [re.sub(r"(?<!\n)\n(?!\n|[-*] |\s*$)", " ", part) if "\n- " not in part else part for part in parts[::2]]
    return "".join(parts)


READERS = {"python": python_api, "javascript": typescript_api, "csharp": csharp_api,
           "kotlin": kotlin_types, "java": java_api, "c": c_api}


@cache
def api(language):
    types = READERS[language]()
    names = {t.name for t in types}
    for type_ in types:
        short = canonical(type_.name)
        if not type_.doc or type_.doc == "Opaque handle." or short in EXPLICIT:
            type_.doc = SUMMARIES.get(short, type_.doc)
        type_.doc = clean_doc(type_.doc, language, names)
        prefix = "fatoora_" + re.sub(r"(?<=[a-z0-9])(?=[A-Z])", "_", short).lower() + "_"
        for member in type_.members:
            if not member.doc and member.kind != "value":
                name = member.name.removeprefix(prefix)
                shared = _member_docs().get((short, _key(name))) or _member_docs().get((short, _key(name.removeprefix("get"))))
                if shared and "host" not in shared:
                    member.doc = shared
            member.doc = clean_doc(member.doc, language, names)
    return types


def inventory(language):
    """Names to link: `{type: url}`, relative to the language's site root."""
    path = Path(__file__).with_name("inventory") / f"{language}.json"
    if path.is_file():
        return json.loads(path.read_text())
    if language not in READERS:
        return {}
    links = {}
    for type_ in api(language):
        page = f"reference/api/{type_.name}/"
        if type_.kind != "group":
            links[type_.name] = page
        for member in type_.members:
            if language == "c" or member.kind == "type":
                links.setdefault(member.name, f"{page}#{member.name}")
            else:
                links.setdefault(f"{type_.name}.{member.name}", f"{page}#{member.name}")
    return links


SECTIONS = (("constructor", "Constructor"), ("static", "Create"), ("property", "Properties"),
            ("method", "Methods"), ("type", "Types"))


def render(type_, fence, language):
    lines = ["[All types](index.md){ .fy-back }", "", f"# {type_.name}", ""]
    if type_.doc:
        lines += [type_.doc, ""]
    if type_.signature and not re.fullmatch(r"[a-z ]*(?:class|enum|interface|struct) \w+;?", type_.signature):
        lines += [f"```{fence}", type_.signature, "```", ""]
    values = [m for m in type_.members if m.kind == "value"]
    if values:
        lines += ["## Values", ""]
        described = any(m.doc for m in values)
        lines += ["| Value | Meaning |", "| --- | --- |"] if described else ["| Value |", "| --- |"]
        for member in values:
            row = f'| <span id="{member.name}"></span>{_cell(member.signature)} |'
            lines.append(row + (f" {' '.join(member.doc.split())} |" if described else ""))
        lines.append("")
    seen = set()
    for kind, title in SECTIONS:
        members = [m for m in type_.members if m.kind == kind]
        if not members:
            continue
        if kind == "static" and type_.name in ("Xml", "ErrorKind"):
            title = "Functions"
        if type_.kind == "struct":
            title = "Fields"
        if kind == "property":
            lines += [f"## {title}", ""]
            # A column for descriptions only when most have one; otherwise they go under the name.
            described = sum(bool(m.doc) for m in members) * 2 > len(members)
            lines += [f"| {title[:-1] if title != 'Properties' else 'Property'} |" + (" Description |" if described else ""),
                      "| --- |" + (" --- |" if described else "")]
            for m in members:
                signature = m.signature.removeprefix("readonly ").removeprefix("val ").removesuffix(";")
                if language == "csharp":
                    signature = signature.removesuffix(" { get; }")
                doc = " ".join(m.doc.split()) if m.doc else ""
                separator = " | " if described else "<br>" if doc else ""
                lines.append(f'| <span id="{m.name}"></span>{_cell(signature)}{separator}{doc} |')
            lines.append("")
            continue
        lines += [f"## {title}", ""]
        for member in members:
            anchor = "" if member.name in seen else f" {{ #{member.name} }}"
            seen.add(member.name)
            lines += [f"### `{member.name}`{anchor}", "", f"```{fence}", *_wrap(member.signature), "```", ""]
            if member.doc:
                lines += [member.doc, ""]
    return "\n".join(lines) + "\n"


def _cell(code):
    """Code in a table, where a backtick span cannot hold a pipe."""
    if "|" not in code:
        return f"`{code}`"
    return "<code>" + html.escape(code, quote=False).replace("|", "&#124;") + "</code>"


def _wrap(signature, width=84):
    """Put one parameter per line when a signature is too long to read on one."""
    result = []
    for line in signature.split("\n"):
        if len(line) <= width or "(" not in line or "\n    " in signature:
            result.append(line)
            continue
        head, _, rest = line.partition("(")
        depth, part, parts = 0, "", []
        for position, char in enumerate(rest):
            if char == ")" and depth == 0:
                tail = rest[position:]
                break
            depth += (char in "([<{") - (char in ")]>}" and rest[position - 1:position] not in "-=")
            if char == "," and depth == 0:
                parts.append(part.strip())
                part = ""
            else:
                part += char
        else:
            tail = ")"
        if part.strip():
            parts.append(part.strip())
        result += [head + "("] + [f"    {p}," for p in parts[:-1]] + [f"    {parts[-1]}", tail]
    return result


def pages(language, fence, display):
    """Yield `(path, markdown)` for the generated reference."""
    types = api(language)
    groups = {}
    for type_ in types:
        groups.setdefault(group_of(type_.name), []).append(type_)
    index = ["---", "title: All types", f"description: Every public type and function in the fatoority {display} package.",
             "---", "", "# All types", "", f"Every public type in the {display} package, grouped by task.", ""]
    for group in GROUPS:
        if group not in groups:
            continue
        index += [f"## {group}", "", "| Name | Description |", "| --- | --- |"]
        for type_ in groups[group]:
            summary = re.split(r"(?<=[.])\s", " ".join(type_.doc.split()), maxsplit=1)[0].replace("|", "\\|")
            index.append(f"| [`{type_.name}`]({type_.name}.md) | {summary} |")
        index.append("")
    yield "reference/api/index.md", "\n".join(index)
    for type_ in types:
        meta = f"---\ntitle: {type_.name}\ndescription: {type_.name} in the fatoority {display} package.\nsearch:\n  boost: 0.7\n---\n\n"
        yield f"reference/api/{type_.name}.md", meta + render(type_, fence, display)


if __name__ == "__main__":
    for name in READERS:
        types = api(name)
        print(name, len(types), "types,", sum(len(t.members) for t in types), "members")
