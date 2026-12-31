#!/usr/bin/env python3
"""Lays the licences of what others made into a folder of the app: `notices.py <folder>`.

Only what is linked counts: no build scripts, macros or test tools. The texts are the crates' own files; one that offers MIT and brings
none gets the text of MIT with the authors it names, and one under Apache-2.0, BSL-1.0 or CC0-1.0 the text as it stands. Any other without a file, or with a licence that is not on the list below, stops
this: then somebody has to look.
"""
import json
import os
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OUT = Path(sys.argv[1])
# what is in the app: the manifest, the crate, the target
PARTS = [(ROOT / f"rust/{c}/Cargo.toml", c, "aarch64-apple-darwin") for c in ("meownitor-core", "meownitor-scene")]
GOOD = {"MIT", "Apache-2.0", "BSD-2-Clause", "BSD-3-Clause", "ISC", "Zlib", "0BSD", "Unlicense", "CC0-1.0", "Unicode-3.0", "BSL-1.0", "MIT-0",
        "Apache-2.0 WITH LLVM-exception", "BSD-2-Clause-Patent", "OFL-1.1", "Ubuntu-font-1.0"}
NAMES = ("LICENSE", "LICENCE", "COPYING", "NOTICE", "UNLICENSE", "COPYRIGHT")

MIT = """Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the
"Software"), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish,
distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the
following conditions:

The above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY
CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE
OR THE USE OR OTHER DEALINGS IN THE SOFTWARE."""


def allowed(said: str) -> bool:
    """An SPDX expression: one side of each OR, all of each AND."""
    said = said.replace("/", " OR ").strip()
    while said.startswith("(") and said.endswith(")") and said.count("(") == 1:
        said = said[1:-1]
    if " AND " in said and said.count("(") <= 1 and not (said.find(" OR ") >= 0 and "(" not in said):
        return all(allowed(part) for part in said.split(" AND "))
    return any(part.strip() in GOOD for part in said.split(" OR "))


def crates(manifest: Path, root: str | None, target: str) -> list[dict]:
    got = json.loads(subprocess.run(["cargo", "metadata", "--locked", "--format-version", "1", "--filter-platform", target, "--manifest-path", str(manifest)],
                                    check=True, capture_output=True, cwd=manifest.parent,
                                    # any will do to read a list; what a rust-toolchain.toml names would be fetched first
                                    env={**os.environ, "RUSTUP_TOOLCHAIN": "stable"}).stdout)
    packages, nodes = ({p["id"]: p for p in got["packages"]}, {n["id"]: n for n in got["resolve"]["nodes"]})
    todo, seen = [p["id"] for p in got["packages"] if (p["name"] == root if root else p["id"] in got["workspace_members"])], set()
    while todo:
        one = todo.pop()
        if one in seen or any("proc-macro" in t["kind"] for t in packages[one]["targets"]):
            continue
        seen.add(one)
        todo += [d["pkg"] for d in nodes[one]["deps"] if any(k["kind"] is None for k in d["dep_kinds"])]
    return [packages[i] for i in seen if packages[i]["source"]]


def texts(crate: dict) -> list[str]:
    folder = Path(crate["manifest_path"]).parent
    # a workspace fetched from Git keeps its licence at the top
    for place in (folder, *folder.parents[:3]):
        files = sorted(p for p in place.iterdir() if p.is_file() and p.name.upper().startswith(NAMES))
        if files or not (crate["source"] or "").startswith("git") or (place / ".git").exists():
            break
    if not files and "MIT" in (crate["license"] or "").replace("/", " ").replace("(", " ").replace(")", " ").split():
        by = ", ".join(crate["authors"]) or f"the authors of {crate['repository']}"
        return [f"MIT License\n\nCopyright (c) {by}\n\n{MIT}"]
    # fonts bring theirs beside them
    files += sorted(p for p in (folder / "fonts").glob("*.txt"))
    return [p.read_text(errors="replace").strip() for p in files]


found = {(c["name"], c["version"]): c for part in PARTS for c in crates(*part)}
shared: dict[str, list[str]] = {}
wrong = []
# texts without a name in them, the same for everybody, as others bring them
begins = {"Apache-2.0": "Apache License", "BSL-1.0": "Boost Software License", "CC0-1.0": "Creative Commons Legal Code"}
standard = {k: next((t for c in found.values() for t in texts(c) if t.lstrip().startswith(v)), None) for k, v in begins.items()}
for (name, version), crate in sorted(found.items()):
    own = texts(crate) or [t for k, t in standard.items() if t and k == crate["license"]]
    if not own and crate["license"] == "CC0-1.0":
        own = ["Given to the public domain by its authors: https://creativecommons.org/publicdomain/zero/1.0/legalcode"]
    if not allowed(crate["license"] or "") or not own:
        wrong.append(f"{name} {version}: {crate['license']}, {len(own)} files, {crate['manifest_path']}")
    for text in own:
        shared.setdefault(text, []).append(f"{name} {version} ({crate['license']})")
if wrong:
    sys.exit("look at these:\n  " + "\n  ".join(wrong))
OUT.mkdir(parents=True, exist_ok=True)
(OUT / "Rust-crates.txt").write_text("\n\n".join("\n".join(names) + "\n\n" + text for text, names in shared.items()) + "\n")

for source, name in [(ROOT / "LICENSE", "Meownitor.txt"), (ROOT / "ASSETS-LICENSE.md", "Meownitor-art.md"), (ROOT / "THIRD_PARTY.md", "THIRD_PARTY.md"),
                     *((p, p.name) for p in (ROOT / "rust/zijing-kit/fonts").glob("*.txt"))]:
    shutil.copy(source, OUT / name)
print(f"{len(found)} crates, {len(list(OUT.iterdir()))} files")
