#!/usr/bin/env python3
"""Refresh the names and URLs of the hosted Rust and Dart API docs.

The docs link type and method names to docs.rs and pub.dev. Run this after a
release has been published there, and commit the two JSON files.
"""
import json
import re
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from urllib.request import Request, urlopen

FOLDER = Path(__file__).with_name("inventory")
RUST = "https://docs.rs/fatoora-core/latest/fatoora_core/"
DART = "https://pub.dev/documentation/fatoority/latest/"


def fetch(url):
    with urlopen(Request(url, headers={"User-Agent": "fatoority-docs"}), timeout=60) as response:
        return response.read().decode()


def rust():
    names, ambiguous, pages = {}, set(), []
    for path in re.findall(r'<li><a href="([\w/]*\w+\.\w+\.html)"', fetch(RUST + "all.html")):
        kind, name = re.search(r"(\w+)\.(\w+)\.html", path).groups()
        if kind in ("fn", "constant"):
            module = path.rpartition("/")[0].rpartition("/")[2]
            names[f"{module}.{name}"] = RUST + path
            continue
        if name in names:
            ambiguous.add(name)
        names[name] = RUST + path
        if kind in ("struct", "enum", "trait"):
            pages.append((name, RUST + path))
    with ThreadPoolExecutor(8) as pool:
        for (name, url), text in zip(pages, pool.map(lambda page: fetch(page[1]), pages)):
            own = re.split(r'id="(?:trait|synthetic|blanket)-implementations"', text)[0]
            for anchor, member in re.findall(r'id="((?:method|tymethod|variant|structfield)\.(\w+))"', own):
                names.setdefault(f"{name}.{member}", f"{url}#{anchor}")
    return {k: v for k, v in names.items() if k.split(".")[0] not in ambiguous}


def dart():
    names = {}
    for entry in json.loads(fetch(DART + "index.json")):
        path = entry["qualifiedName"].split(".")[1:]
        if path and "operator" not in entry["qualifiedName"]:
            if len(path) == 3 and path[0] == path[1]:
                path = path[::2]  # `Address.Address.new`
            names.setdefault(".".join(path[:2]), DART + entry["href"])
    return names


if __name__ == "__main__":
    FOLDER.mkdir(exist_ok=True)
    for name, read in {"rust": rust, "dart": dart}.items():
        links = read()
        (FOLDER / f"{name}.json").write_text(json.dumps(dict(sorted(links.items())), indent=0) + "\n")
        print(name, len(links), "names")
