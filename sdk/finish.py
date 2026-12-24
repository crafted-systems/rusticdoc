#!/usr/bin/env python3
"""Turns a freshly generated client into a package worth publishing.

The generator writes its own name as the author, a README about itself and
files for services this project does not use. This puts the project's
metadata, README and licence in their place. Called by generate.sh.
"""
import json
import pathlib
import shutil
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
REPOSITORY = "https://github.com/crafted-systems/rusticdoc"
HOMEPAGE = "https://rusticdoc.com"
SUMMARY = (
    "Client for rusticdoc: fill Word, Excel, PowerPoint, HTML and PDF form "
    "templates from JSON, convert them and finish the PDFs."
)
TYPESCRIPT = "5.9.3"
KEYWORDS = ["rusticdoc", "pdf", "docx", "xlsx", "templates", "document-generation", "invoice"]
# Written by the generator for hosts and tools this project does not use.
UNUSED = ["git_push.sh", ".travis.yml", ".gitlab-ci.yml", ".github", "tox.ini", "setup.py", "setup.cfg",
          "requirements.txt", "test-requirements.txt"]

PYPROJECT = """[build-system]
requires = ["setuptools>=77"]
build-backend = "setuptools.build_meta"

[project]
name = "rusticdoc"
version = "{version}"
description = "{summary}"
readme = "README.md"
license = "Apache-2.0"
license-files = ["LICENSE"]
requires-python = ">=3.9"
keywords = {keywords}
classifiers = [
  "Programming Language :: Python :: 3",
  "Typing :: Typed",
]
dependencies = [
  "urllib3 >= 1.25.3, < 3.0.0",
  "python-dateutil >= 2.8.2",
  "pydantic >= 2",
  "typing-extensions >= 4.7.1",
]

[project.urls]
Homepage = "{homepage}"
Documentation = "{homepage}/docs/"
Repository = "{repository}"
Changelog = "{homepage}/docs/project/changelog/"

[tool.setuptools.packages.find]
include = ["rusticdoc*"]

[tool.setuptools.package-data]
rusticdoc = ["py.typed"]
"""


# crates.io takes five keywords at most. `include` names what is published,
# so nothing else the generator writes goes out.
CARGO = """[package]
name = "rusticdoc-client"
version = "{version}"
edition = "2021"
description = "{summary}"
license = "Apache-2.0"
readme = "README.md"
homepage = "{homepage}"
documentation = "https://docs.rs/rusticdoc-client"
repository = "{repository}"
keywords = ["rusticdoc", "pdf", "docx", "templates", "invoice"]
categories = ["api-bindings"]
include = ["src/**/*.rs", "README.md", "LICENSE"]
"""


def common(out: pathlib.Path, language: str, version: str) -> None:
    for name in UNUSED:
        path = out / name
        if path.is_dir():
            shutil.rmtree(path)
        elif path.exists():
            path.unlink()
    readme = (ROOT / "sdk" / "readme" / f"{language}.md").read_text()
    (out / "README.md").write_text(readme.replace("{{version}}", version))
    shutil.copy(ROOT / "LICENSE", out / "LICENSE")


def typescript(out: pathlib.Path, version: str) -> None:
    package = json.loads((out / "package.json").read_text())
    package.update({
        "version": version,
        "description": SUMMARY,
        "author": "Crafted Systems",
        "license": "Apache-2.0",
        "homepage": HOMEPAGE,
        "bugs": f"{REPOSITORY}/issues",
        "repository": {"type": "git", "url": f"git+{REPOSITORY}.git", "directory": "sdk/typescript"},
        "keywords": KEYWORDS,
        "files": ["dist", "README.md", "LICENSE"],
        "engines": {"node": ">=20"},
        "publishConfig": {"access": "public"},
    })
    # `prepare` would build again on every install from a folder; the build is
    # run once, before packing.
    package["scripts"] = {"build": package["scripts"]["build"]}
    # The compiler is the package's only dependency, and only to build it. An
    # exact version and a lock, so `npm ci` installs the same bytes each time.
    package["devDependencies"] = {"typescript": TYPESCRIPT}
    (out / "package.json").write_text(json.dumps(package, indent=2) + "\n")
    lock = json.loads((ROOT / "sdk" / "typescript.lock.json").read_text())
    lock["version"] = lock["packages"][""]["version"] = version
    if lock["packages"][""]["devDependencies"] != package["devDependencies"]:
        sys.exit("sdk/typescript.lock.json is not for this compiler version; make it again (see generate.sh)")
    (out / "package-lock.json").write_text(json.dumps(lock, indent=2) + "\n")


def python(out: pathlib.Path, version: str) -> None:
    (out / "pyproject.toml").write_text(PYPROJECT.format(
        version=version, summary=SUMMARY, keywords=json.dumps(KEYWORDS),
        homepage=HOMEPAGE, repository=REPOSITORY))


def go(out: pathlib.Path, version: str) -> None:
    pass


def rust(out: pathlib.Path, version: str) -> None:
    # The generator writes a path that does not exist for a form field of any
    # JSON type (`data` and `ctx` on a stored template's preview).
    for path in (out / "src" / "apis").glob("*.rs"):
        text = path.read_text()
        if "models::serde_json::" in text:
            path.write_text(text.replace("models::serde_json::", "serde_json::"))
    if any("models::serde_json::" in p.read_text() for p in (out / "src").rglob("*.rs")):
        sys.exit("the Rust client still names models::serde_json, which does not exist")

    # The generator's [package] carries its own name as the author and the
    # API's description; its dependencies and features are kept as written.
    manifest = (out / "Cargo.toml").read_text()
    if "\n[dependencies]\n" not in manifest:
        sys.exit("the Rust client's Cargo.toml has no [dependencies] to keep")
    rest = manifest[manifest.index("\n[dependencies]\n"):]
    (out / "Cargo.toml").write_text(CARGO.format(
        version=version, summary=SUMMARY, homepage=HOMEPAGE, repository=REPOSITORY) + rest)


def main() -> None:
    language, version = sys.argv[1], sys.argv[2]
    out = ROOT / "sdk" / language
    common(out, language, version)
    {"typescript": typescript, "python": python, "go": go, "rust": rust}[language](out, version)


if __name__ == "__main__":
    main()
