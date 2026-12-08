import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

from export_inventory import inventory

DIRECTORY = Path(__file__).resolve().parent


def route(*methods, uri="/orders", domain=None, middleware=None):
    return {
        "methods": list(methods),
        "uri": uri,
        "domain": domain,
        "middleware": middleware or [],
    }


class InventoryTests(unittest.TestCase):
    def test_join_uses_explicit_access_and_sorts_method_path_keys(self):
        routes = [
            route("POST", "GET", "HEAD", middleware=["some_middleware"]),
            route("GET", uri="/public"),
        ]
        declarations = (
            "GET\t/public\tpublic\r\n"
            "GET\t/orders\tpublic\r\n"
            "HEAD\t/orders\tpublic\r\n"
            "POST\t/orders\tpolicy:orders.create\r\n"
        )
        self.assertEqual(
            inventory(json.dumps(routes), declarations),
            "GET\t/orders\tpublic\nGET\t/public\tpublic\n"
            "HEAD\t/orders\tpublic\nPOST\t/orders\tpolicy:orders.create\n",
        )

    def test_reports_missing_and_stale_declarations(self):
        with self.assertRaisesRegex(
            ValueError,
            "missing access declaration for GET /orders\nstale access declaration for GET /old",
        ):
            inventory(json.dumps([route("GET")]), "GET\t/old\tpublic")

    def test_rejects_wildcards_domains_and_incompatible_patterns(self):
        cases = [
            (route("ANY"), "unsupported method"),
            (route("GET|HEAD"), "unsupported method"),
            (route("GET", domain="{account}.example.com"), "domain-scoped"),
            (route("GET", uri="/orders/{id?}"), "unsupported ByteGuard path"),
            (route("GET", uri="/orders\n/admin"), "unsupported ByteGuard path"),
        ]
        for listing, error in cases:
            with self.subTest(listing=listing), self.assertRaisesRegex(ValueError, error):
                inventory(json.dumps([listing]), "GET\t/orders\tpublic")

    def test_rejects_duplicates_in_either_input(self):
        access = "GET\t/orders\tpublic"
        for routes in [[route("GET", "GET")], [route("GET"), route("GET")]]:
            with self.assertRaisesRegex(ValueError, "duplicate route"):
                inventory(json.dumps(routes), access)
        with self.assertRaisesRegex(ValueError, "duplicate access declaration"):
            inventory(json.dumps([route("GET")]), f"{access}\n{access}")
        with self.assertRaisesRegex(ValueError, "duplicate JSON field"):
            inventory('[{"methods":["GET"],"methods":["POST"],"uri":"/orders"}]', access)

    def test_rejects_empty_malformed_and_invalid_access(self):
        for listing in [
            "[]",
            "{}",
            "{",
            '[{"methods":[],"uri":"/orders","domain":null}]',
            '[{"methods":["GET"],"uri":"/orders"}]',
            '[{"methods":["GET"],"uri":"/orders","domain":null,"extra":NaN}]',
        ]:
            with self.subTest(listing=listing), self.assertRaises(ValueError):
                inventory(listing, "GET\t/orders\tpublic")
        with self.assertRaisesRegex(ValueError, "invalid access declaration"):
            inventory(json.dumps([route("GET")]), "GET\t/orders\tguess")

    def test_cli_keeps_stdout_empty_on_mismatch(self):
        with tempfile.TemporaryDirectory() as directory:
            declarations = Path(directory) / "stale.tsv"
            declarations.write_text("GET\t/old\tpublic\n", encoding="utf-8")
            result = subprocess.run(
                [sys.executable, DIRECTORY / "export_inventory.py", DIRECTORY / "routes.json", declarations],
                capture_output=True,
                text=True,
                check=False,
            )
        self.assertEqual(result.returncode, 2)
        self.assertEqual(result.stdout, "")
        self.assertIn("stale access declaration for GET /old", result.stderr)
