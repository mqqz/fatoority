"""Check synchronized stable release metadata; requires Python 3.11+."""

import argparse
import json
from pathlib import Path
import re
import subprocess
import tomllib
import xml.etree.ElementTree as ET


def read_toml(path):
    with path.open("rb") as file:
        return tomllib.load(file)


# Where a page or an example project names the package that it installs.
PINNED = re.compile(r"""(?:fatoority|fatoority-android|fatoora-core)(?![-\w])"""
                    r"""(?:[\s:=@"'{]|--|</?\w+>|version)*(\d+\.\d+\.\d+)""", re.IGNORECASE)
# These show how to install or build this version. Packages carry some of them.
INSTALL_GUIDES = ("README.md", "bindings/kotlin/README.md", "bindings/kotlin/DEVELOPMENT.md", "bindings/dotnet/DEVELOPMENT.md")
CHANGELOGS = {"CHANGELOG.md": "## [{}]", "bindings/dart/CHANGELOG.md": "## {}"}
MANIFESTS = {"Cargo.toml", "build.gradle.kts", "package.json", "pom.xml", "pubspec.yaml", "requirements.txt"}


def check_texts(root, version):
    """The changelogs and install guides belong to the version of the packages."""
    for name, heading in CHANGELOGS.items():
        path, heading = root / name, heading.format(version)
        if path.exists() and not re.search(rf"^{re.escape(heading)}(?:\s|$)", path.read_text(encoding="utf-8"), re.MULTILINE):
            raise ValueError(f"{name} needs the heading {heading!r}")
    for name in INSTALL_GUIDES:
        path = root / name
        pins = PINNED.findall(path.read_text(encoding="utf-8")) if path.exists() else []
        if set(pins) - {version}:
            raise ValueError(f"{name} must install {version}, found {sorted(set(pins))}")


def check_published(root, version):
    """The documentation shows the last published version, which can be older than the packages."""
    languages = root / "docs/languages.yml"
    if not languages.exists():
        return
    match = re.search(r"^version: (\d+\.\d+\.\d+)$", languages.read_text(encoding="utf-8"), re.MULTILINE)
    if not match:
        raise ValueError("docs/languages.yml has no version")
    published = match[1]
    if [int(part) for part in published.split(".")] > [int(part) for part in version.split(".")]:
        raise ValueError(f"docs/languages.yml shows {published}, which is later than {version}")
    for path in sorted((root / "docs/assets/examples").rglob("*")):
        if path.name in MANIFESTS or path.suffix == ".csproj":
            pins = PINNED.findall(path.read_text(encoding="utf-8"))
            if pins != [published]:
                raise ValueError(f"{path.relative_to(root)} must use {published} once, as docs/languages.yml, found {pins}")


def check_release(root, tag=None):
    workspace = read_toml(root / "Cargo.toml")["workspace"]
    manifests = {
        member: read_toml(root / member / "Cargo.toml")
        for member in workspace["members"]
    }
    versions = {manifest["package"]["version"] for manifest in manifests.values()}
    if len(versions) != 1:
        raise ValueError(f"Cargo package versions disagree: {sorted(versions)}")
    version = versions.pop()
    if not re.fullmatch(r"(?:0|[1-9][0-9]*)\.(?:0|[1-9][0-9]*)\.(?:0|[1-9][0-9]*)", version):
        raise ValueError(f"Expected a stable release version, found {version!r}")
    check_compat(root, version)

    names = {manifest["package"]["name"] for manifest in manifests.values()}
    for member, manifest in manifests.items():
        for section in ("dependencies", "build-dependencies", "dev-dependencies"):
            for name, dependency in manifest.get(section, {}).items():
                if isinstance(dependency, dict) and "path" in dependency:
                    if dependency.get("package", name) not in names or dependency.get("version") != version:
                        raise ValueError(f"{member}: {name} must require workspace version {version}")

    python = read_toml(root / "bindings/python/pyproject.toml")["project"]
    if python["version"] != version:
        raise ValueError(f"Python version {python['version']} differs from Cargo version {version}")

    dotnet_manifest = root / "bindings/dotnet/Fatoora.csproj"
    if dotnet_manifest.exists() and ET.parse(dotnet_manifest).findtext(".//Version") != version:
        raise ValueError("C# package version must match Cargo")

    kotlin_manifest = root / "bindings/kotlin/build.gradle.kts"
    if kotlin_manifest.exists():
        match = re.search(r'^version = "([^"]+)"', kotlin_manifest.read_text(), re.MULTILINE)
        if not match or match[1] != version:
            raise ValueError("Kotlin package version must match Cargo")

    dart_manifest = root / "bindings/dart/pubspec.yaml"
    if dart_manifest.exists():
        match = re.search(r"^version: (\S+)$", dart_manifest.read_text(), re.MULTILINE)
        if not match or match[1] != version:
            raise ValueError("Dart package version must match Cargo")

    js_manifest = root / "bindings/js/package.json"
    if js_manifest.exists():
        js = json.loads(js_manifest.read_text())
        lock = json.loads((js_manifest.parent / "package-lock.json").read_text())
        if js["version"] != version or lock["version"] != version or lock["packages"][""]["version"] != version:
            raise ValueError("JavaScript package and lockfile versions must match Cargo")

    for path, expected in (("Cargo.lock", names), ("bindings/python/uv.lock", {python["name"]})):
        packages = read_toml(root / path)["package"]
        for name in expected:
            entries = [p for p in packages if p["name"] == name and "source" not in p]
            # uv records the editable source, unlike Cargo's workspace entries.
            if path.endswith("uv.lock"):
                entries = [p for p in packages if p["name"] == name]
            if len(entries) != 1 or entries[0]["version"] != version:
                raise ValueError(f"{path}: {name} must be locked at {version}")

    # Independent tooling workspaces keep their own resolutions of path crates.
    # interop/consumer has no lockfile, like a new project, so a local one can be old.
    tool_manifests = [root / "fuzz/Cargo.toml", *root.glob("scripts/*/Cargo.toml"),
                      *(path for path in root.glob("interop/*/Cargo.toml") if path.parent.name != "consumer")]
    for manifest_path in tool_manifests:
        if not manifest_path.exists():
            continue
        manifest = read_toml(manifest_path)
        if "workspace" not in manifest:
            continue
        direct = set()
        for dependency in manifest.get("dependencies", {}).values():
            if isinstance(dependency, dict) and "path" in dependency:
                dependency_manifest = read_toml(manifest_path.parent / dependency["path"] / "Cargo.toml")
                name = dependency_manifest["package"]["name"]
                if name in names:
                    direct.add(name)
        if not direct:
            continue
        lock_path = manifest_path.with_name("Cargo.lock")
        packages = read_toml(lock_path)["package"]
        local = [p for p in packages if p["name"] in names and "source" not in p]
        expected = direct | {p["name"] for p in local}
        for name in expected:
            entries = [p for p in local if p["name"] == name]
            if len(entries) != 1 or entries[0]["version"] != version:
                raise ValueError(f"{lock_path.relative_to(root)}: {name} must be locked at {version}")

    check_texts(root, version)
    check_published(root, version)

    if tag is not None and tag != f"v{version}":
        raise ValueError(f"Release tag must be v{version}, found {tag!r}")
    return version


def check_compat(root, version):
    """Version 1.0 has no code left that is marked as backward compatibility."""
    marker = "COMPAT" + "(1.0)"  # In two parts, so that a search for markers does not find this line.
    # In a container, the checkout can belong to another user, which Git refuses without the setting.
    command = ["git", "-c", "safe.directory=*", "grep", "-nF", marker, "--", ".", ":!*.md"]
    found = subprocess.run(command, cwd=root, capture_output=True, text=True)
    if found.returncode not in (0, 1):  # 1 means that nothing was found.
        raise ValueError(f"Cannot search for {marker}: {found.stderr.strip()}")
    # Earlier versions search too, so that a search that cannot run is noticed before 1.0.
    if found.stdout and not version.startswith("0."):
        raise ValueError(f"{version} must not have code marked {marker}:\n{found.stdout.rstrip()}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--tag", help="Require this tag to match the package versions")
    args = parser.parse_args()
    try:
        version = check_release(Path(__file__).resolve().parents[1], args.tag)
    except (ValueError, KeyError, OSError) as error:
        parser.exit(1, f"Release metadata check failed: {error}\n")
    print(f"Release metadata matches v{version}")


if __name__ == "__main__":
    main()
