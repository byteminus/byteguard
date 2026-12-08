#!/usr/bin/env python3
"""Join Laravel Rust route listing JSON with current access declarations."""

import argparse
import json
from pathlib import Path
import re
import sys
import unicodedata

METHODS = frozenset(
    ("GET", "HEAD", "POST", "PUT", "PATCH", "DELETE", "OPTIONS", "CONNECT", "TRACE")
)
ACCESS = re.compile(r"(?:public|authenticated|policy:[A-Za-z0-9_.:-]+)\Z")


def route_key(method, uri, location):
    if not isinstance(method, str) or method not in METHODS:
        raise ValueError(
            f"{location}: unsupported method {method!r}; declare explicit methods"
        )
    if (
        not isinstance(uri, str)
        or not uri.startswith("/")
        or uri.startswith("//")
        or any(
            char in "?#\\"
            or char.isspace()
            or unicodedata.category(char) in {"Cc", "Cs"}
            for char in uri
        )
    ):
        raise ValueError(f"{location}: unsupported ByteGuard path template {uri!r}")
    return method, uri


def unique_json_object(fields):
    result = {}
    for key, value in fields:
        if key in result:
            raise ValueError(f"duplicate JSON field {key!r}")
        result[key] = value
    return result


def reject_nonfinite(value):
    raise ValueError(f"invalid JSON constant {value!r}")


def read_routes(source):
    rows = json.loads(
        source, object_pairs_hook=unique_json_object, parse_constant=reject_nonfinite
    )
    if not isinstance(rows, list) or not rows:
        raise ValueError("route listing must be a nonempty JSON array")
    keys = set()
    for index, record in enumerate(rows, start=1):
        location = f"route entry {index}"
        if not isinstance(record, dict):
            raise ValueError(f"{location}: expected an object")
        if "domain" not in record:
            raise ValueError(f"{location}: missing domain field")
        if record["domain"] is not None:
            raise ValueError(f"{location}: domain-scoped routes are unsupported")
        methods = record.get("methods")
        if not isinstance(methods, list) or not methods:
            raise ValueError(f"{location}: expected a nonempty methods array")
        for method in methods:
            key = route_key(method, record.get("uri"), location)
            if key in keys:
                raise ValueError(f"{location}: duplicate route {key[0]} {key[1]}")
            keys.add(key)
    return keys


def read_declarations(source):
    declarations = {}
    for index, line in enumerate(source.replace("\r\n", "\n").split("\n"), start=1):
        if not line.strip() or line.lstrip().startswith("#"):
            continue
        location = f"access declaration line {index}"
        fields = line.split("\t")
        if len(fields) != 3:
            raise ValueError(f"{location}: expected three tab-separated fields")
        method, uri, access = fields
        key = route_key(method, uri, location)
        if not ACCESS.fullmatch(access):
            raise ValueError(f"{location}: invalid access declaration")
        if key in declarations:
            raise ValueError(f"{location}: duplicate access declaration for {method} {uri}")
        declarations[key] = access
    if not declarations:
        raise ValueError("current access declarations are empty")
    return declarations


def inventory(source, declarations):
    listed = read_routes(source)
    declared = read_declarations(declarations)
    missing = sorted(listed - declared.keys())
    stale = sorted(declared.keys() - listed)
    mismatches = [f"missing access declaration for {method} {uri}" for method, uri in missing]
    mismatches.extend(f"stale access declaration for {method} {uri}" for method, uri in stale)
    if mismatches:
        raise ValueError("\n".join(mismatches))
    return "".join(
        f"{method}\t{uri}\t{declared[method, uri]}\n" for method, uri in sorted(listed)
    )


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("route_list_json", type=Path)
    parser.add_argument("current_access_tsv", type=Path)
    args = parser.parse_args(argv)
    try:
        result = inventory(
            args.route_list_json.read_text(encoding="utf-8"),
            args.current_access_tsv.read_bytes().decode("utf-8"),
        )
    except (OSError, ValueError) as error:
        print(f"export_inventory: {error}", file=sys.stderr)
        return 2
    sys.stdout.write(result)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
