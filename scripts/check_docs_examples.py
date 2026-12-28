#!/usr/bin/env python3
"""Run every documentation example against the published packages.

Each language gets a temporary project, as the guides describe it. Examples that
call ZATCA (`api`, `onboarding`, `renewal`) are only compiled or type-checked, and the sandbox walkthrough
runs without `--submit`, so nothing is ever sent.

With `--local`, the packages are built from this checkout instead, and the
examples that need an unreleased version run too. Do that before a release. It
needs Rust, and for JavaScript its WASM target. FATOORA_PREBUILT_LIBRARY can name
a native library to use in the C#, Kotlin, Java, Dart and C packages.
"""
import argparse
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
import tomllib

ROOT = Path(__file__).resolve().parents[1]
EXAMPLES = ROOT / "docs/assets/examples"
# The published packages, or the ones of this checkout with --local.
VERSION = PUBLISHED = re.search(r"^version: (\S+)$", (ROOT / "docs/languages.yml").read_text(encoding="utf-8"), re.MULTILINE)[1]
LOCAL = False
# Examples that need a later release than VERSION are skipped until it catches up.
SINCE = {"api": "0.9.0", "api_async": "0.9.0", "creation": "0.9.0", "recipes": "0.9.0", "qr.rs": "0.9.0", "framework": "0.9.0", "journey": "0.9.0", "onboarding": "0.9.0",
         "quickstart": "0.9.0", "recovery": "0.9.0", "renewal": "0.9.0"}
# These take the validation options as types in these languages.
SINCE |= {f"validation.{suffix}": "0.9.0" for suffix in ("cs", "java", "kt", "c")}
# Examples without an entry point.
FUNCTIONS_ONLY = ("onboarding", "renewal")
SAVED = ("Saved signed.xml",)
EXPECTED = {
    "quickstart": ("Net: 100 SAR, VAT: 15 SAR, payable: 115 SAR", "Invoice hash: ", "QR payload: ",
                   "Local ZATCA validation: passed", *SAVED),
    "creation": ("VAT: 15 SAR", "Payable: 115 SAR", "Saved invoice.xml"),
    "recipes": ("price-per-pack: VAT 36, payable 276", "document-discount: VAT 13.5, payable 103.5",
                "mixed-vat: VAT 15, payable 165", "credit-note: VAT 15, payable 115",
                "prepayment: VAT 15, payable 92"),
    "csr": ("Saved csr.pem and key.pem",),
    "signing": SAVED,
    "validation": ("XSD valid",),
    "validation --zatca": ("BR-KSA-",),
    "qr": ("AQ",),
    "recovery": ("Stored the answer.",),
    "recovery after a restart": ("Outcome: ",),
    "external-signing": ("Saved csr.pem", *SAVED),
    "journey": ("Artifacts: runs", "Created: SAR 100 net + SAR 15 VAT = SAR 115 payable",
                "Local validation passed; inspect validation.json for warnings",
                "Local run complete. No reporting request sent. Use --submit with sandbox credentials."),
}
# C examples take their files as arguments and write documents to standard output.
C_ARGS = {"signing": "invoice.xml certificate.pem private-key.pem", "qr": "signed.xml", "csr": "csr.properties",
          "validation": "invoice.xml", "validation --zatca": "invoice.xml previous-hash.txt"}


def tool(name, default):
    """Path of a tool, from an environment variable such as DOTNET or from PATH."""
    return os.environ.get(name) or shutil.which(default)


def execute(command, cwd, ok=(0,)):
    env = {**os.environ, "ZATCA_CERT_PATH": str(cwd / "certificate.pem"), "ZATCA_KEY_PATH": str(cwd / "private-key.pem"),
           "DOTNET_CLI_TELEMETRY_OPTOUT": "1", "DOTNET_NOLOGO": "1"}
    for secret in ("ZATCA_TOKEN", "ZATCA_SECRET"):
        env.pop(secret, None)
    result = subprocess.run([str(part) for part in command], cwd=cwd, env=env, text=True, encoding="utf-8",
                            stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    if result.returncode not in ok:
        raise RuntimeError(f"{' '.join(map(str, command))}: exit {result.returncode}\n{result.stdout[-3000:]}")
    return result.stdout


def build(*command):
    """Run one of the build tools of this repository, with its output in the log."""
    subprocess.run([str(part) for part in command], cwd=ROOT, check=True)


def native_library():
    if prebuilt := os.environ.get("FATOORA_PREBUILT_LIBRARY"):
        return Path(prebuilt).resolve()
    build("cargo", "build", "--release", "--locked", "-p", "fatoora-ffi")
    target = (ROOT / os.environ.get("CARGO_TARGET_DIR", "target")).resolve()
    name = {"win32": "fatoora_ffi.dll", "darwin": "libfatoora_ffi.dylib"}.get(sys.platform, "libfatoora_ffi.so")
    os.environ["FATOORA_PREBUILT_LIBRARY"] = str(target / "release" / name)
    return target / "release" / name


def edit_projects(name, before, after):
    """Make the example projects, which are a copy with --local, use a local package."""
    paths = list(EXAMPLES.rglob(name))
    assert paths, name
    for path in paths:
        text = path.read_text(encoding="utf-8")
        assert before in text, f"{path}: {before} not found"
        path.write_text(text.replace(before, after), encoding="utf-8")


def fixtures(folder):
    for path in EXAMPLES.iterdir():
        if path.is_file():
            shutil.copy(path, folder)


class Python:
    tools = (sys.executable,)
    quickstart, suffix, source = "sdk/python/quickstart.py", "py", "python"
    package = f"fatoority[async]=={VERSION}"

    def local(self, folder):
        """Build the package from this checkout, and use it from now on."""
        self.package = f"{ROOT}/bindings/python[async]"

    def setup(self, folder):
        execute([sys.executable, "-m", "venv", folder / ".venv"], folder)
        self.python = folder / ".venv" / ("Scripts/python.exe" if os.name == "nt" else "bin/python")
        execute([self.python, "-m", "pip", "install", "-q", self.package], folder)

    def run(self, folder, source, args, ok):
        shutil.copy(source, folder)
        return execute([self.python, source.name, *args], folder, ok)

    def check(self, folder, source):
        execute([self.python, "-m", "py_compile", source], folder)

    def journey(self, folder):
        return execute([self.python, "main.py"], folder)

    def framework(self, folder):
        """Compile the example for this language's web framework, if there is one."""


class JavaScript(Python):
    tools = (tool("NODE", "node"), tool("NPM", "npm"))
    quickstart, suffix, source, project = "sdk/typescript/quickstart.ts", "mjs", "javascript", "typescript"
    package = f"fatoority@{VERSION}"

    def local(self, folder):
        build(self.tools[1], "ci", "--prefix", ROOT / "bindings/js")
        build(sys.executable, ROOT / "scripts/build_js.py")
        execute([self.tools[1], "pack", "--pack-destination", folder], ROOT / "bindings/js")
        self.package = (folder / f"fatoority-{VERSION}.tgz").as_uri()
        edit_projects("package.json", f'"fatoority": "{PUBLISHED}"', f'"fatoority": "{self.package}"')

    def setup(self, folder):
        (folder / "package.json").write_text('{"private": true, "type": "module"}')
        execute([self.tools[1], "install", "--silent", self.package], folder)

    def run(self, folder, source, args, ok):
        shutil.copy(source, folder)
        return execute([self.tools[0], source.name, *args], folder, ok)

    def check(self, folder, source):
        execute([self.tools[0], "--check", source], folder)

    def journey(self, folder):
        execute([self.tools[1], "install", "--silent"], folder)
        execute([self.tools[1], "run", "build"], folder)
        return execute([self.tools[1], "start"], folder)


class CSharp(Python):
    tools = (tool("DOTNET", "dotnet"),)
    quickstart, suffix, source = "sdk/csharp/Program.cs", "cs", "csharp"

    def local(self, folder):
        native_library()
        build(sys.executable, ROOT / "scripts/package_dotnet.py", "--output-dir", folder)
        # The published package can have the same version, so use neither its feed nor the user's cache.
        os.environ["NUGET_PACKAGES"] = str(folder / "cache")
        (folder.parent / "NuGet.Config").write_text(f"""<configuration>
  <packageSources>
    <clear />
    <add key="local" value="{folder}" />
    <add key="nuget.org" value="https://api.nuget.org/v3/index.json" />
  </packageSources>
  <packageSourceMapping>
    <packageSource key="local"><package pattern="Fatoority" /></packageSource>
    <packageSource key="nuget.org"><package pattern="*" /></packageSource>
  </packageSourceMapping>
</configuration>
""")
        edit_projects("*.csproj", f'Version="{PUBLISHED}"', f'Version="{VERSION}"')

    def setup(self, folder):
        shutil.copy(EXAMPLES / "journey/csharp/Journey.csproj", folder / "FatoorityGuide.csproj")

    def run(self, folder, source, args, ok):
        shutil.copy(source, folder / "Program.cs")
        return execute([self.tools[0], "run", "--", *args], folder, ok)

    def check(self, folder, source):
        shutil.copy(source, folder / "Program.cs")
        library = ["-p:OutputType=Library"] if source.stem in FUNCTIONS_ONLY else []
        execute([self.tools[0], "build", *library], folder)

    def journey(self, folder):
        return execute([self.tools[0], "run"], folder)

    def framework(self, folder):
        execute([self.tools[0], "new", "web", "-n", "ZatcaWeb", "-o", ".", "--force"], folder)
        execute([self.tools[0], "add", "package", "Fatoority", "-v", VERSION], folder)
        shutil.copy(EXAMPLES / "sdk/csharp/AspNetCore.cs", folder / "Program.cs")
        execute([self.tools[0], "build"], folder)


class Rust(Python):
    tools = (tool("CARGO", "cargo"),)
    quickstart, suffix, source = "sdk/rust/main.rs", "rs", "rust"
    extra = ("external-signing",)
    crate = (f"fatoora-core@={VERSION}",)

    def local(self, folder):
        self.crate = ("--path", ROOT / "fatoora-core")
        path = (ROOT / "fatoora-core").as_posix()
        edit_projects("Cargo.toml", f'fatoora-core = {{ version = "{PUBLISHED}"', f'fatoora-core = {{ path = "{path}"')

    def setup(self, folder):
        cargo = (EXAMPLES / "journey/rust/Cargo.toml").read_text()
        cargo = cargo.replace(f'"{PUBLISHED}"', f'"={VERSION}"') + 'k256 = { version = "0.14", features = ["ecdsa", "pkcs8"] }\n'
        (folder / "Cargo.toml").write_text(cargo)
        (folder / "src/bin").mkdir(parents=True)

    def binary(self, folder, source):
        shutil.copy(source, folder / f"src/bin/{source.stem}.rs")
        return ["--quiet", "--bin", source.stem]

    def run(self, folder, source, args, ok):
        return execute([self.tools[0], "run", *self.binary(folder, source), "--", *args], folder, ok)

    def check(self, folder, source):
        arguments = self.binary(folder, source)
        if source.stem in FUNCTIONS_ONLY:  # A binary needs an entry point.
            with (folder / f"src/bin/{source.stem}.rs").open("a") as file:
                file.write("fn main() {}\n")
        execute([self.tools[0], "check", *arguments], folder)

    def journey(self, folder):
        return execute([self.tools[0], "run", "--quiet"], folder)

    def framework(self, folder):
        execute([self.tools[0], "init", "--quiet", "--name", "zatca-web"], folder)
        shutil.copy(EXAMPLES / "sdk/rust/axum.rs", folder / "src/main.rs")
        for crate, *features in ((self.crate, "chrono,uuid"), (["axum@0.8"],), (["chrono@0.4"],), (["uuid@1"], "v4"),
                                 (["serde@1"], "derive"), (["tokio@1"], "macros,net,rt-multi-thread")):
            execute([self.tools[0], "add", "--quiet", *crate, *(["--features", *features] if features else [])], folder)
        execute([self.tools[0], "check", "--quiet"], folder)


def maven_repository():
    """Build the JAR into a Maven repository in this checkout."""
    native_library()
    build(sys.executable, ROOT / "scripts/build_kotlin.py")
    return ROOT / "bindings/kotlin/build/repository"


class Kotlin(Python):
    tools = (tool("GRADLE", "gradle"),)
    quickstart, suffix, source = "sdk/kotlin/Main.kt", "kt", "kotlin"
    main = "src/main/kotlin/Main.kt"

    def local(self, folder):
        # The published package can have the same version, so do not look for it elsewhere.
        edit_projects("build.gradle.kts", "repositories { mavenCentral() }", f"""repositories {{
    exclusiveContent {{
        forRepository {{ maven {{ url = uri("{maven_repository().as_uri()}") }} }}
        filter {{ includeGroup("com.fatoority") }}
    }}
    mavenCentral()
}}""")
        edit_projects("build.gradle.kts", f"com.fatoority:fatoority:{PUBLISHED}", f"com.fatoority:fatoority:{VERSION}")

    def setup(self, folder):
        (folder / self.main).parent.mkdir(parents=True)
        for name in ("build.gradle.kts", "settings.gradle.kts"):
            shutil.copy(EXAMPLES / "kotlin" / name, folder)

    def run(self, folder, source, args, ok):
        shutil.copy(source, folder / self.main)
        return execute([self.tools[0], "run", "--console=plain", "-q", *([f"--args={' '.join(args)}"] if args else [])],
                       folder, ok)

    def check(self, folder, source):
        shutil.copy(source, folder / self.main)
        execute([self.tools[0], "classes", "--console=plain", "-q"], folder)

    def journey(self, folder):
        return execute([self.tools[0], "run", "--console=plain", "-q"], folder)

    def framework(self, folder):
        for path in (EXAMPLES / "sdk/kotlin/spring-boot").iterdir():
            target = folder / ("src/main/kotlin" if path.suffix == ".kt" else ".")
            target.mkdir(parents=True, exist_ok=True)
            shutil.copy(path, target)
        execute([self.tools[0], "classes", "--console=plain", "-q"], folder)


class Java(Python):
    tools = (tool("MVN", "mvn"),)
    quickstart, suffix, source = "sdk/java/Main.java", "java", "java"
    main = "src/main/java/Main.java"

    def local(self, folder):
        # The published package can have the same version, so do not use the user's cache.
        shutil.copytree(maven_repository() / "com", folder / "com")
        os.environ["MAVEN_OPTS"] = f"{os.environ.get('MAVEN_OPTS', '')} -Dmaven.repo.local={folder}".strip()
        edit_projects("pom.xml", f"<version>{PUBLISHED}</version>", f"<version>{VERSION}</version>")

    def setup(self, folder):
        (folder / self.main).parent.mkdir(parents=True)
        shutil.copy(EXAMPLES / "java/pom.xml", folder)

    def run(self, folder, source, args, ok):
        shutil.copy(source, folder / self.main)
        return execute([self.tools[0], "-q", "compile", "exec:java", f"-Dexec.args={' '.join(args)}"], folder, ok)

    def check(self, folder, source):
        shutil.copy(source, folder / self.main)
        execute([self.tools[0], "-q", "compile"], folder)

    def journey(self, folder):
        return execute([self.tools[0], "-q", "compile", "exec:java"], folder)

    def framework(self, folder):
        source = folder / "src/main/java/com/example/zatca"
        source.mkdir(parents=True)
        shutil.copy(EXAMPLES / "sdk/java/spring-boot/pom.xml", folder)
        shutil.copy(EXAMPLES / "sdk/java/spring-boot/ZatcaApplication.java", source)
        execute([self.tools[0], "-q", "compile"], folder)


class Dart(Python):
    tools = (tool("DART", "dart"),)
    quickstart, suffix, source = "sdk/flutter/quickstart.dart", "dart", ROOT / "bindings/dart/example"

    def local(self, folder):
        native_library()
        build(sys.executable, ROOT / "scripts/build_dart.py")
        path = (ROOT / "bindings/dart").as_posix()
        edit_projects("pubspec.yaml", f"fatoority: {PUBLISHED}", f"fatoority: {{path: '{path}'}}")

    def setup(self, folder):
        shutil.copy(EXAMPLES / "journey/dart/pubspec.yaml", folder)
        (folder / "bin").mkdir()
        execute([self.tools[0], "pub", "get"], folder)

    def run(self, folder, source, args, ok):
        shutil.copy(source, folder / "bin/main.dart")
        return execute([self.tools[0], "run", "bin/main.dart", *args], folder, ok)

    def check(self, folder, source):
        shutil.copy(source, folder / "bin/main.dart")
        execute([self.tools[0], "analyze", "--fatal-infos", "bin"], folder)

    def journey(self, folder):
        execute([self.tools[0], "pub", "get"], folder)
        return execute([self.tools[0], "run", "bin/main.dart"], folder)


class C(Python):
    tools = (os.environ.get("FATOORA_C_DIR"), tool("CC", "cc"))
    quickstart, suffix, source = "sdk/c/quickstart.c", "c", "c"
    library = tools[0]

    def local(self, folder):
        build(sys.executable, ROOT / "scripts/package_c_api.py", folder)
        shutil.copy(native_library(), folder)
        self.library = folder

    def setup(self, folder):
        self.library = Path(self.library).resolve()

    def check(self, folder, source):
        compile = [self.tools[1], "-std=c11", "-Wall", "-Wextra", "-Werror", f"-I{self.library}/include", source]
        if source.stem in FUNCTIONS_ONLY:
            execute([*compile, "-c", "-o", f"{source.stem}.o"], folder)
            return
        execute([*compile, self.library / "src/fatoora.c", f"-L{self.library}", "-lfatoora_ffi",
                 f"-Wl,-rpath,{self.library}", "-o", source.stem], folder)

    def run(self, folder, source, args, ok):
        self.check(folder, source)
        name = " ".join([source.stem, *args])
        output = execute([folder / source.stem, *C_ARGS.get(name, "").split()], folder)
        if name == "signing":  # The guide redirects this to signed.xml.
            assert "<ds:Signature" in output, output[:500]
            return "Saved signed.xml"
        return output

    def journey(self, folder):
        execute(["make", f"FATOORA={self.library}"], folder)
        return execute([folder / "journey"], folder)

    def framework(self, folder):
        shutil.copy(EXAMPLES / "sdk/c/CMakeLists.txt", folder)
        shutil.copy(EXAMPLES / "sdk/c/quickstart.c", folder)
        execute(["cmake", "-S", ".", "-B", "build", f"-DFATOORA_DIR={self.library}"], folder)
        execute(["cmake", "--build", "build"], folder)
        fixtures(folder)
        expect("quickstart", execute([folder / "build/quickstart"], folder))


LANGUAGES = {"python": Python, "javascript": JavaScript, "csharp": CSharp, "rust": Rust,
             "kotlin": Kotlin, "java": Java, "dart": Dart, "c": C}


def normalize(text):
    """`13.50` and `13.5` are the same amount; languages keep different trailing zeros."""
    return re.sub(r"(\.\d*?)0+\b", lambda m: m[1].rstrip("."), text)


def release(version):
    return tuple(map(int, version.split(".")))


def released(name, path=None):
    """Whether VERSION has what this example needs. SINCE can have its stem, or its file name for one language."""
    if path and path.name in SINCE:
        name = path.name
    since = SINCE.get(name, VERSION)
    if not LOCAL and release(VERSION) < release(since):
        print(f"  {name}: skipped, needs {since}", flush=True)
        return False
    return True


def expect(name, output):
    lines = [normalize(line) for line in output.splitlines()]
    for text in EXPECTED[name]:
        if not any(text in line if name.endswith("--zatca") else line.startswith(normalize(text)) for line in lines):
            raise RuntimeError(f"missing {text!r} in output:\n{output[-3000:]}")


def check_language(name, workdir):
    language, folder, failures = LANGUAGES[name](), workdir / name, 0
    shutil.rmtree(folder, ignore_errors=True)
    folder.mkdir(parents=True)
    if LOCAL:
        packages = workdir / f"{name}-package"
        shutil.rmtree(packages, ignore_errors=True)
        packages.mkdir()
        language.local(packages)
    source = language.source if isinstance(language.source, Path) else EXAMPLES / language.source
    language.setup(folder)

    def example(label, action):
        nonlocal failures
        fixtures(folder)
        try:
            action()
            print(f"  {label}: ok", flush=True)
        except (RuntimeError, AssertionError, OSError) as error:
            failures += 1
            print(f"  {label}: FAILED\n{error}", flush=True)

    def run(label, path, *args, ok=(0,)):
        example(label, lambda: expect(label, language.run(folder, path, args, ok)))

    print(name, flush=True)
    if released("quickstart"):
        run("quickstart", EXAMPLES / language.quickstart)
    for stem in ("creation", "recipes", "csr", "signing", "qr", "validation", *getattr(language, "extra", ())):
        path = source / f"{stem}.{language.suffix}"
        if released(stem, path):
            run(stem, path)
    if released("recovery"):
        for label in ("recovery", "recovery after a restart"):
            run(label, source / f"recovery.{language.suffix}")
    # The sample is unsigned, so the full profile reports findings and exits 1.
    path = source / f"validation.{language.suffix}"
    if released("validation", path):
        run("validation --zatca", path, "--zatca", ok=(1,))
    for path in (p for stem in ("api*", *FUNCTIONS_ONLY) for p in sorted(source.glob(f"{stem}.{language.suffix}"))):
        if released(path.stem, path):
            example(f"{path.stem} (compiled only)", lambda path=path: language.check(folder, path))

    project = workdir / f"{name}-journey"
    shutil.rmtree(project, ignore_errors=True)
    shutil.copytree(EXAMPLES / "journey" / getattr(language, "project", name), project)
    shutil.copy(EXAMPLES / "journey/input.json", project)
    fixtures(project)
    if released("journey"):
        example("journey", lambda: expect("journey", language.journey(project)))
    if type(language).framework is not Python.framework:
        web = workdir / f"{name}-framework"
        shutil.rmtree(web, ignore_errors=True)
        web.mkdir()
        if released("framework"):
            example("framework", lambda: language.framework(web))
    return failures


def use_checkout(workdir):
    """Use the packages of this checkout, and a copy of the examples that can be edited."""
    global EXAMPLES, LOCAL, VERSION
    copy = workdir / "examples"
    shutil.rmtree(copy, ignore_errors=True)
    shutil.copytree(EXAMPLES, copy)
    with (ROOT / "fatoora-core/Cargo.toml").open("rb") as file:
        VERSION = tomllib.load(file)["package"]["version"]
    EXAMPLES, LOCAL = copy, True


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--language", nargs="+", choices=LANGUAGES, help="Default: every language with its tools installed")
    parser.add_argument("--workdir", type=Path, help="Keep the projects here, outside this repository, instead of in a temporary folder")
    parser.add_argument("--local", action="store_true", help="Build the packages from this checkout instead")
    args = parser.parse_args()
    if args.workdir and args.workdir.resolve().is_relative_to(ROOT):
        # Runs delete folders in it, and Cargo would add the projects to the workspace.
        parser.error("--workdir must be outside this repository")
    failures = 0
    with tempfile.TemporaryDirectory() as temporary:
        workdir = (args.workdir or Path(temporary)).resolve()
        if args.local:
            # Apart from the other projects, which must not find its NuGet.Config.
            workdir /= "local"
            workdir.mkdir(parents=True, exist_ok=True)
            use_checkout(workdir)
        for name in args.language or LANGUAGES:
            tools = LANGUAGES[name].tools
            if args.local and name == "c":  # Its package is built, not downloaded.
                tools = tools[1:]
            if not all(tools):
                print(f"{name}: skipped, tools not found", flush=True)
                failures += bool(args.language)  # A language asked for by name must run.
                continue
            failures += check_language(name, workdir)
    print(f"{failures} failed" if failures else "All documentation examples passed")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
