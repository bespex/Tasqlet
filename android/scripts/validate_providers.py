#!/usr/bin/env python3
"""Check providers/providers.json against providers/schema.json, plus rules a schema cannot express.

Usage: python3 scripts/validate_providers.py   (needs the `jsonschema` package)
"""
import json
import re
import sys
from pathlib import Path

from jsonschema import Draft202012Validator, FormatChecker

root = Path(__file__).resolve().parent.parent / "providers"
schema = json.loads((root / "schema.json").read_text(encoding="utf-8"))
data = json.loads((root / "providers.json").read_text(encoding="utf-8"))

errors = [f"{'/'.join(map(str, e.absolute_path)) or '<root>'}: {e.message}"
          for e in Draft202012Validator(schema, format_checker=FormatChecker()).iter_errors(data)]

seen = set()
for p in data.get("providers", []):
    pid = p.get("id", "?")
    if pid in seen:
        errors.append(f"{pid}: duplicate id")
    seen.add(pid)
    keys = {f["key"] for f in p.get("fields", [])}
    regions = bool(p.get("endpoint", {}).get("regions"))
    for ph in re.findall(r"\{(\w+)\}", p.get("endpoint", {}).get("template", "")):
        if ph == "region":
            if not regions:
                errors.append(f"{pid}: endpoint uses {{region}} but lists no regions")
        elif ph not in keys:
            errors.append(f"{pid}: endpoint placeholder {{{ph}}} has no field")
    if len(keys) != len(p.get("fields", [])):
        errors.append(f"{pid}: duplicate field key")
    if p.get("kind") == "s3" and not {"bucket", "access_key_id", "secret_access_key"} <= keys:
        errors.append(f"{pid}: an s3 provider needs the fields bucket, access_key_id, secret_access_key")
    for f in p.get("fields", []):
        if f["key"] == "secret_access_key" and not f["secret"]:
            errors.append(f"{pid}: secret_access_key must be marked secret")

if errors:
    print("\n".join(errors), file=sys.stderr)
    sys.exit(1)
print(f"ok: {len(data['providers'])} providers")
