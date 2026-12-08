# Contributing

Start by opening an issue with a concrete use case. Keep the core deterministic, framework-neutral and dependency-light. Preserve exact route identity and fail closed on malformed inputs. For each behavioral change, add a positive test and a regression test.

Before a pull request:

```sh
cargo fmt --all
cargo test --locked --all-targets
cargo clippy --locked --all-targets -- -D warnings
```

Do not add credentials, real customer data or sensitive route inventories to public fixtures. Report suspected security vulnerabilities privately to a maintainer rather than disclosing exploit details in a public issue; a verified reporting channel must be configured before public release.
