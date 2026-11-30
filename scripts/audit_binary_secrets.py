#!/usr/bin/env python3
"""Fail the build when a release binary or APK contains something that looks
like a secret. A guard against accidents, not proof that no secret exists:
it only knows the shapes listed below, and a determined author can hide a
key from it. The licence PUBLIC key is raw bytes and is meant to be shipped.

usage: audit_binary_secrets.py FILE [FILE ...]   (an .apk or .zip is opened)
exit 0 = nothing found, 1 = a match (printed as kind, file, offset, with the
value masked), 2 = bad usage.
"""
import re
import sys
import zipfile

PATTERNS = {
    "openai_style_key": rb"(?<![A-Za-z0-9_\-])sk-(?=[A-Za-z0-9_\-]*[0-9])[A-Za-z0-9_\-]{20,100}(?![A-Za-z0-9_\-])",
    "github_token": rb"gh[pousr]_[A-Za-z0-9]{30,}",
    "slack_token": rb"xox[abprs]-[A-Za-z0-9\-]{20,}",
    "aws_access_key": rb"(?<![A-Za-z0-9])AKIA[0-9A-Z]{16}(?![A-Za-z0-9])",
    "google_api_key": rb"(?<![A-Za-z0-9_\-])AIza[0-9A-Za-z_\-]{30,60}(?![A-Za-z0-9_\-])",
    "private_key_block": rb"-----BEGIN [A-Z ]*PRIVATE KEY-----",
    "bearer_literal": rb"Bearer [A-Za-z0-9_\-\.]{30,}",
    "named_secret_value": rb"(?i)(admin_token|reg_secret|api_key|secret_key|password)[\"']?\s*[:=]\s*[\"'][A-Za-z0-9_\-\.\/+=]{16,}[\"']",
}
COMPILED = {k: re.compile(v) for k, v in PATTERNS.items()}


def masked(b: bytes) -> str:
    s = b.decode("latin-1", "replace")
    return s[:4] + "..." + f"({len(s)} chars)"


def mixed(tok: bytes) -> bool:
    """A real token mixes lower case, upper case and digits; words glued
    together in a string table usually do not."""
    return bool(re.search(rb"[a-z]", tok) and re.search(rb"[A-Z]", tok) and re.search(rb"[0-9]", tok))


def scan(name: str, data: bytes) -> int:
    hits = 0
    for kind, rx in COMPILED.items():
        for m in rx.finditer(data):
            if kind == "bearer_literal" and not mixed(m.group(0)[7:]):
                continue
            hits += 1
            print(f"FOUND {kind} in {name} at offset {m.start()}: {masked(m.group(0))}")
    return hits


def main(paths) -> int:
    if not paths:
        print(__doc__)
        return 2
    hits = 0
    for p in paths:
        if p.lower().endswith((".apk", ".zip", ".aab")):
            with zipfile.ZipFile(p) as z:
                for info in z.infolist():
                    if not info.is_dir():
                        hits += scan(f"{p}!{info.filename}", z.read(info))
        else:
            with open(p, "rb") as f:
                hits += scan(p, f.read())
    print(f"audit: {hits} match(es) in {len(paths)} file(s)")
    return 1 if hits else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
