# ByteGuard

**Experimental route authorization regression checks for Rust web applications.**

ByteGuard compares a reviewed route policy baseline against a current route authorization inventory, so an unexpected new endpoint, missing endpoint or changed declared access can fail CI before release. A Laravel Rust example exports the current inventory while the Rust CLI and library remain dependency-free.

## Quick start

Requirements: Rust 1.70 or newer (tested by CI).

```sh
cargo test --locked --all-targets
cargo run --locked --bin byteguard -- examples/policy.tsv examples/routes-pass.tsv
cargo run --locked --bin byteguard -- examples/policy.tsv examples/routes-fail.tsv
```

The first comparison returns 0. The second reports a missing, changed and undeclared route and returns 1.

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

## Laravel Rust

The [route listing exporter](examples/laravel-rust/export_inventory.py) uses Python 3.9 or newer and the Laravel Rust 0.2 [`route:list --json` format](https://laravel.com/rust/docs/routing#listing-your-routes). Run these commands from your Laravel Rust application, with `BYTEGUARD_DIR` pointing to the ByteGuard checkout:

```sh
laravel route:list --json > route-list.json &&
python3 "$BYTEGUARD_DIR/examples/laravel-rust/export_inventory.py" route-list.json current-access.tsv > current-routes.tsv &&
cargo run --locked --manifest-path "$BYTEGUARD_DIR/Cargo.toml" --bin byteguard -- reviewed-policy.tsv current-routes.tsv
```

Keep `current-access.tsv` with the application and update its three TSV columns as routes and intended access change. Declare every listed method, including Laravel's implicit `HEAD` for `GET`. Keep `reviewed-policy.tsv` as a separately reviewed baseline. The exporter joins exact methods and URI templates and ignores middleware names. It stops on missing or stale declarations, duplicates, empty input, domain-scoped routes, `ANY` routes, and templates ByteGuard cannot represent, including optional parameters.

The full Laravel route list may include framework routes or `ANY` fallbacks. An unsupported entry stops the export. For a deliberately scoped check, use Laravel's `--path` filter and keep both declarations and baseline limited to that documented scope. Record the scope in CI because a filtered listing does not cover the whole application.

Explore the [sample route list](examples/laravel-rust/routes.json), [current declarations](examples/laravel-rust/current-access.tsv), and [independent baseline](examples/laravel-rust/reviewed-policy.tsv) together.

## Integrate into other Rust applications

1. Produce a complete, trusted inventory of registered routes and declared authorization from the application. Outside the Laravel Rust example, supply this inventory from your own application.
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

This is an experimental Byteminus package. It compares declared authorization and depends on the completeness of the current inventory. Runtime enforcement, changes inside a policy, and tenant isolation require separate checks. Do not treat a passing comparison as evidence that an application is secure.

[GitHub Actions](https://github.com/byteminus/byteguard/actions) verifies the Rust tests on stable and Rust 1.70 and exercises the example export through the ByteGuard CLI. Releases are available on GitHub. Publishing to crates.io is disabled.

## Next milestones

See [ROADMAP.md](ROADMAP.md) and [CONTRIBUTING.md](CONTRIBUTING.md).

MIT license. A Byteminus open-source initiative; not affiliated with Laravel.
