# ByteGuard

**Experimental route authorization regression checks for Rust web applications.**

ByteGuard compares a reviewed route policy baseline against a current route authorization inventory, so an unexpected new endpoint, missing endpoint or changed declared access can fail CI before release. The intended first integration is Laravel Rust; the core deliberately has no framework dependencies.

## Quick start

Requirements: Rust 1.70 or newer (intended MSRV; CI verification pending).

```sh
cargo test --locked --all-targets
cargo run --locked --bin byteguard -- examples/policy.tsv examples/routes-pass.tsv
cargo run --locked --bin byteguard -- examples/policy.tsv examples/routes-fail.tsv
```

The first comparison should return 0; the second should report a missing, changed and undeclared route and return 1. These are intended behaviors, not results of an executed build.

## Input contract

Each UTF-8 manifest contains three tab-separated fields, without a header (comments beginning with `#` are allowed):

```text
GET	/health	public
GET	/orders	authenticated
POST	/orders	policy:orders.create
```

- `public`, `authenticated`, and `policy:<name>` are explicit access declarations.
- Methods must be standard uppercase HTTP methods. Export wildcard or implicit routes as explicit method/path pairs.
- Paths are exact strings, not URL matching patterns. The exporter must consistently represent path templates.
- Duplicate keys, empty manifests and malformed records are rejected. Comments and blank lines are ignored.
- Changes in either direction require baseline review; there is no implicit policy hierarchy.
- Output ordering is deterministic. Exit codes: 0 = match, 1 = differences, 2 = bad input or usage.

## Integrate into your application

1. Produce a complete, trusted inventory of registered routes and declared authorization from the application. In this prototype you must supply this inventory yourself.
2. Have a reviewer approve the baseline independently and commit it to version control.
3. Regenerate the current inventory in CI and compare it with the baseline. Protect policy baseline edits with code review.
4. Keep runtime authorization, tenant isolation and request-level security tests as independent controls.

```rust
use byteguard::{compare, Inventory};

fn main() -> Result<(), byteguard::ParseError> {
    let expected = Inventory::parse("GET\t/orders\tauthenticated")?;
    let actual = Inventory::parse("GET\t/orders\tpublic")?;
    assert_eq!(compare(&expected, &actual).len(), 1);
    Ok(())
}
```

## Status and limitations

This is a **0.1.0 development prototype**, not an official Laravel package or production security scanner. No automatic Laravel Rust route extraction or source-code analysis is implemented. The package cannot determine whether declared authorization is actually enforced, whether a manifest is incomplete, whether a policy's implementation changed, or whether data access is tenant-safe. Do not treat a passing comparison as evidence that an application is secure.

The Rust toolchain was unavailable in the initial authoring environment; compilation and execution of the included tests have not been verified. CI is supplied for verification once pushed to GitHub. Publishing to crates.io is disabled until the name, API, tests, licensing, and security claims are reviewed.

## Next milestones

See [ROADMAP.md](ROADMAP.md) and [CONTRIBUTING.md](CONTRIBUTING.md).

MIT license. A Byteminus open-source initiative; not affiliated with Laravel.
